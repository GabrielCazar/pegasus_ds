use std::{
    collections::HashMap,
    env, fs,
    io::{self, BufReader, Read, Write},
    os::unix::{
        fs::{MetadataExt, PermissionsExt},
        net::{UnixListener, UnixStream},
    },
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use pegasus_domain::{AttributeKey, AttributeValue, DirectoryName, ObjectId, Role};
use pegasus_storage::{Directory, Error, Operation, Output, Request};
use pegasus_sys::KernelAbi;
use rustix::event::{PollFd, PollFlags, poll};
use rustix::fs::{AtFlags, CWD, StatxFlags, statx};

const REQUEST_LIMIT: usize = 1024;
const CLIENT_TIMEOUT_MICROS: u64 = 2_000_000;
const CLIENT_TIMEOUT: Duration = Duration::from_secs(2);

#[derive(Default)]
struct Peers(HashMap<u32, ObjectId>);

impl Peers {
    fn parse(entries: impl Iterator<Item = String>) -> Option<Self> {
        let mut peers = HashMap::new();
        for entry in entries {
            let (uid, identity) = entry.split_once('=')?;
            let uid = uid.parse().ok()?;
            if peers.insert(uid, object(identity)?).is_some() {
                return None;
            }
        }
        (!peers.is_empty()).then_some(Self(peers))
    }

    fn authenticate(
        &self,
        abi: &impl KernelAbi,
        stream: &UnixStream,
    ) -> io::Result<Option<ObjectId>> {
        let peer = abi
            .peer_credentials(stream)
            .map_err(|_| io::Error::other("SO_PEERCRED indisponível"))?;
        Ok(self.0.get(&peer.uid).copied())
    }
}

/// Executa o provisionamento ou atende o socket local com a ABI informada.
///
/// # Errors
/// Retorna erro quando a configuração, o volume, o banco ou o listener falha.
pub fn run(abi: &impl KernelAbi) -> Result<(), &'static str> {
    let mut args = env::args_os().skip(1);
    let usage = "uso: pegasusd bootstrap VOLUME UUID NOME | serve VOLUME UUID SOCKET UID=ID [...]";
    let command = args.next().ok_or(usage)?;
    let volume = PathBuf::from(args.next().ok_or(usage)?);
    let uuid = args.next().ok_or(usage)?;
    let next = args.next().ok_or(usage)?;
    if rustix::process::geteuid().is_root() {
        return Err("execute com a identidade dedicada do serviço");
    }
    let _old_mask = rustix::process::umask(rustix::fs::Mode::from_raw_mode(0o077));
    validate_volume(&volume, uuid.to_str().ok_or(usage)?)?;
    let database = volume.join("directory.sqlite3");
    check_database_path(&database)?;
    check_database_path(&volume.join("directory.sqlite3-journal"))?;
    if command == "bootstrap" {
        if args.next().is_some() {
            return Err(usage);
        }
        let name = next.to_str().and_then(DirectoryName::parse).ok_or(usage)?;
        let id = open(&database)?
            .bootstrap(correlation().map_err(|_| "entropia indisponível")?, &name)
            .map_err(|_| "bootstrap não confirmado")?;
        println!("{}", id.get());
        return Ok(());
    }
    if command != "serve" {
        return Err(usage);
    }
    let bindings = args
        .map(|arg| arg.into_string().map_err(|_| usage))
        .collect::<Result<Vec<_>, _>>()?;
    let peers = Peers::parse(bindings.into_iter()).ok_or(usage)?;
    let socket = PathBuf::from(next);
    let parent = socket.parent().ok_or(usage)?;
    let metadata = fs::metadata(parent).map_err(|_| "diretório IPC indisponível")?;
    if fs::canonicalize(parent).ok().as_deref() != Some(parent)
        || !metadata.is_dir()
        || metadata.uid() != rustix::process::geteuid().as_raw()
        || metadata.mode() & 0o022 != 0
    {
        return Err("diretório IPC inseguro");
    }

    let mut directory = open(&database)?;
    let listener = UnixListener::bind(&socket).map_err(|_| "falha ao abrir socket local")?;
    listener
        .set_nonblocking(true)
        .map_err(|_| "falha ao configurar o listener IPC")?;
    fs::set_permissions(&socket, fs::Permissions::from_mode(0o660))
        .map_err(|_| "falha ao aplicar permissões IPC")?;
    loop {
        let mut stream = wait_for_peer(&listener).map_err(|_| "falha ao aceitar conexão IPC")?;
        if abi
            .set_socket_timeouts(&stream, CLIENT_TIMEOUT_MICROS, CLIENT_TIMEOUT_MICROS)
            .is_ok()
        {
            let _ = serve_request(abi, &mut directory, &peers, &mut stream);
        }
    }
}

fn wait_for_peer(listener: &UnixListener) -> io::Result<UnixStream> {
    let mut readiness = [PollFd::new(listener, PollFlags::IN)];
    loop {
        match poll(&mut readiness, None) {
            Err(rustix::io::Errno::INTR) => continue,
            Err(error) => return Err(error.into()),
            Ok(_) => {}
        }
        if readiness[0]
            .revents()
            .intersects(PollFlags::ERR | PollFlags::HUP | PollFlags::NVAL)
        {
            return Err(io::Error::other("listener IPC indisponível"));
        }
        match listener.accept() {
            Ok((stream, _)) => return Ok(stream),
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
                ) => {}
            Err(error) => return Err(error),
        }
    }
}

fn validate_volume(path: &Path, uuid: &str) -> Result<(), &'static str> {
    let denied = "volume LUKS2 esperado ou SELinux enforcing indisponível";
    if fs::read_to_string("/sys/fs/selinux/enforce")
        .ok()
        .is_none_or(|value| value.trim() != "1")
        || fs::canonicalize(path).ok().as_deref() != Some(path)
    {
        return Err(denied);
    }
    let mountpoint = path.to_str().ok_or(denied)?;
    if !mountpoint
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || b"/-._".contains(&byte))
    {
        return Err(denied);
    }
    let uuid = uuid.replace('-', "").to_ascii_lowercase();
    if uuid.len() != 32 || !uuid.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(denied);
    }
    let metadata = fs::metadata(path).map_err(|_| denied)?;
    if !metadata.is_dir()
        || metadata.mode() & 0o777 != 0o700
        || metadata.uid() != rustix::process::geteuid().as_raw()
    {
        return Err(denied);
    }
    // An overmount can share the same device number as the expected mount.
    let mount = statx(
        CWD,
        path,
        AtFlags::SYMLINK_NOFOLLOW,
        StatxFlags::MNT_ID | StatxFlags::BASIC_STATS,
    )
    .map_err(|_| denied)?;
    if mount.stx_mask & StatxFlags::MNT_ID.bits() == 0
        || (mount.stx_dev_major, mount.stx_dev_minor)
            != (
                rustix::fs::major(metadata.dev()),
                rustix::fs::minor(metadata.dev()),
            )
        || mount.stx_ino != metadata.ino()
    {
        return Err(denied);
    }
    let device = format!("{}:{}", mount.stx_dev_major, mount.stx_dev_minor);
    let mounts = fs::read_to_string("/proc/self/mountinfo").map_err(|_| denied)?;
    if !matches_mount(&mounts, mount.stx_mnt_id, &device, mountpoint) {
        return Err(denied);
    }
    let actual =
        fs::read_to_string(format!("/sys/dev/block/{device}/dm/uuid")).map_err(|_| denied)?;
    if !actual.starts_with(&format!("CRYPT-LUKS2-{uuid}-")) {
        return Err(denied);
    }
    Ok(())
}

fn matches_mount(mounts: &str, mount_id: u64, device: &str, mountpoint: &str) -> bool {
    mounts.lines().any(|line| {
        let mut fields = line.split_ascii_whitespace();
        fields.next().and_then(|field| field.parse().ok()) == Some(mount_id)
            && fields.nth(1) == Some(device)
            && fields.next() == Some("/")
            && fields.next() == Some(mountpoint)
    })
}

fn check_database_path(database: &Path) -> Result<(), &'static str> {
    let denied = "arquivo do banco inseguro";
    match fs::symlink_metadata(database) {
        Ok(metadata)
            if metadata.file_type().is_file()
                && metadata.uid() == rustix::process::geteuid().as_raw()
                && metadata.mode().trailing_zeros() >= 6
                && metadata.nlink() == 1 =>
        {
            Ok(())
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        _ => Err(denied),
    }
}

fn open(path: &Path) -> Result<Directory, &'static str> {
    Directory::open(path).map_err(|_| "banco ou migrações indisponíveis")
}

fn correlation() -> io::Result<u128> {
    let mut bytes = [0; 16];
    let mut filled = 0;
    while filled < bytes.len() {
        filled +=
            rustix::rand::getrandom(&mut bytes[filled..], rustix::rand::GetRandomFlags::empty())?;
    }
    Ok(u128::from_be_bytes(bytes))
}

fn serve_request(
    abi: &impl KernelAbi,
    directory: &mut Directory,
    peers: &Peers,
    stream: &mut UnixStream,
) -> io::Result<()> {
    let actor = peers.authenticate(abi, stream)?;
    let id = correlation()?;
    let request = Request::from_verified_transport(id, actor);
    let result = if actor.is_none() {
        directory
            .record_transport_rejection(request, true)
            .and(Err(Error::Denied))
    } else {
        let payload = read_frame(stream);
        match payload.as_deref().ok().and_then(Command::parse) {
            Some(command) => command.execute(directory, request),
            None => directory
                .record_transport_rejection(request, false)
                .and(Err(Error::Conflict)),
        }
    };
    let mut stream = io::BufWriter::new(ResponseWriter {
        stream,
        deadline: Instant::now() + CLIENT_TIMEOUT,
    });
    let result = (|| {
        write!(stream, "1\t{id:032x}\t")?;
        match result {
            Ok(output) => write_output(&mut stream, output)?,
            Err(error) => writeln!(
                stream,
                "{}",
                match error {
                    Error::Denied => "denied",
                    Error::Missing => "missing",
                    Error::Conflict => "rejected",
                    Error::Storage => "unavailable",
                }
            )?,
        }
        stream.flush()
    })();
    // Consuming the buffer prevents an implicit write retry after a timeout.
    let _ = stream.into_parts();
    result
}

struct ResponseWriter<'a> {
    stream: &'a UnixStream,
    deadline: Instant,
}

impl Write for ResponseWriter<'_> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let remaining = self.deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(io::ErrorKind::TimedOut.into());
        }
        self.stream.set_write_timeout(Some(remaining))?;
        self.stream.write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.stream.flush()
    }
}

fn read_frame(stream: &UnixStream) -> io::Result<String> {
    let deadline = Instant::now() + CLIENT_TIMEOUT;
    let mut reader = BufReader::new(stream);
    let mut data = Vec::new();
    while data.len() <= REQUEST_LIMIT {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            break;
        }
        stream.set_read_timeout(Some(remaining))?;
        let mut byte = [0];
        reader.read_exact(&mut byte)?;
        if byte[0] == b'\n' {
            return String::from_utf8(data).map_err(io::Error::other);
        }
        data.push(byte[0]);
    }
    Err(io::Error::new(io::ErrorKind::InvalidData, "invalid frame"))
}

fn write_output(out: &mut impl Write, output: Output) -> io::Result<()> {
    match output {
        Output::Changed => writeln!(out, "ok"),
        Output::Created(id) => writeln!(out, "created\t{}", id.get()),
        Output::Identity(identity) => {
            let role = match identity.role {
                Role::Member => "member",
                Role::Operator => "operator",
            };
            write!(
                out,
                "identity\t{}\t{}\t{role}\t{}",
                identity.id.get(),
                identity.name.as_str(),
                u8::from(identity.active)
            )?;
            for (key, value) in identity.attributes {
                write!(out, "\t{}\t{}", attribute_name(key), value.as_str())?;
            }
            writeln!(out)
        }
        Output::Group(group) => {
            write!(out, "group\t{}\t{}", group.id.get(), group.name.as_str())?;
            for member in group.members {
                write!(out, "\t{}", member.get())?;
            }
            writeln!(out)
        }
    }
}

fn object(value: &str) -> Option<ObjectId> {
    ObjectId::new(value.parse().ok()?)
}

fn attribute(value: &str) -> Option<AttributeKey> {
    match value {
        "display_name" => Some(AttributeKey::DisplayName),
        "department" => Some(AttributeKey::Department),
        _ => None,
    }
}

fn attribute_name(value: AttributeKey) -> &'static str {
    match value {
        AttributeKey::DisplayName => "display_name",
        AttributeKey::Department => "department",
    }
}

fn flag(value: &str) -> Option<bool> {
    match value {
        "0" => Some(false),
        "1" => Some(true),
        _ => None,
    }
}

enum Command {
    Identity(DirectoryName),
    Group(DirectoryName),
    RenameIdentity(ObjectId, DirectoryName),
    RenameGroup(ObjectId, DirectoryName),
    Attribute(ObjectId, AttributeKey, Option<AttributeValue>),
    Direct(Operation<'static>),
}

impl Command {
    fn parse(payload: &str) -> Option<Self> {
        let fields: Vec<_> = payload.split('\t').collect();
        Some(match fields.as_slice() {
            ["1", "create_identity", name] => Self::Identity(DirectoryName::parse(name)?),
            ["1", "create_group", name] => Self::Group(DirectoryName::parse(name)?),
            ["1", "rename_identity", id, name] => {
                Self::RenameIdentity(object(id)?, DirectoryName::parse(name)?)
            }
            ["1", "rename_group", id, name] => {
                Self::RenameGroup(object(id)?, DirectoryName::parse(name)?)
            }
            ["1", "set_attribute", id, key, value] => Self::Attribute(
                object(id)?,
                attribute(key)?,
                Some(AttributeValue::parse(value)?),
            ),
            ["1", "remove_attribute", id, key] => {
                Self::Attribute(object(id)?, attribute(key)?, None)
            }
            ["1", "read_identity", id] => Self::Direct(Operation::ReadIdentity(object(id)?)),
            ["1", "read_group", id] => Self::Direct(Operation::ReadGroup(object(id)?)),
            ["1", "delete_group", id] => Self::Direct(Operation::DeleteGroup(object(id)?)),
            ["1", "set_active", id, active] => {
                Self::Direct(Operation::SetActive(object(id)?, flag(active)?))
            }
            ["1", "set_membership", group, id, present] => Self::Direct(Operation::SetMembership {
                group: object(group)?,
                identity: object(id)?,
                present: flag(present)?,
            }),
            _ => return None,
        })
    }

    fn execute(&self, directory: &mut Directory, request: Request) -> Result<Output, Error> {
        let operation = match self {
            Self::Identity(name) => Operation::CreateIdentity(name),
            Self::Group(name) => Operation::CreateGroup(name),
            Self::RenameIdentity(id, name) => Operation::RenameIdentity(*id, name),
            Self::RenameGroup(id, name) => Operation::RenameGroup(*id, name),
            Self::Attribute(id, key, value) => Operation::SetAttribute(*id, *key, value.as_ref()),
            Self::Direct(operation) => *operation,
        };
        directory.execute(request, operation)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn volume_matches_the_resolved_mount_instance() {
        let mounts = "42 1 253:0 / /data rw - ext4 /dev/dm-0 rw\n\
                      43 42 253:0 /alternate /data rw - ext4 /dev/dm-0 rw";
        assert!(matches_mount(mounts, 42, "253:0", "/data"));
        assert!(!matches_mount(mounts, 43, "253:0", "/data"));
        assert!(!matches_mount(mounts, 42, "253:1", "/data"));
    }

    #[test]
    fn nonblocking_listener_waits_for_peer_and_accepts_blocking_stream() {
        let path = env::temp_dir().join(format!("pegasusd-{:032x}", correlation().unwrap()));
        fs::DirBuilder::new().mode(0o700).create(&path).unwrap();
        let socket = path.join("ipc");
        let listener = UnixListener::bind(&socket).unwrap();
        listener.set_nonblocking(true).unwrap();
        assert_eq!(
            listener.accept().unwrap_err().kind(),
            io::ErrorKind::WouldBlock
        );
        let client = std::thread::spawn(move || UnixStream::connect(socket).unwrap());
        let stream = wait_for_peer(&listener).unwrap();
        assert!(
            !rustix::fs::fcntl_getfl(&stream)
                .unwrap()
                .contains(rustix::fs::OFlags::NONBLOCK)
        );
        client.join().unwrap();
        fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn response_writer_rejects_writes_after_the_deadline() {
        let (server, _) = UnixStream::pair().unwrap();
        let mut writer = ResponseWriter {
            stream: &server,
            deadline: Instant::now(),
        };

        assert_eq!(
            writer.write(b"response").unwrap_err().kind(),
            io::ErrorKind::TimedOut
        );
    }

    #[test]
    fn authenticated_peer_reaches_transactional_directory() {
        let path = env::temp_dir().join(format!("pegasusd-{:032x}", correlation().unwrap()));
        fs::DirBuilder::new().mode(0o700).create(&path).unwrap();
        let database = path.join("directory.sqlite3");
        let mut directory = Directory::open(&database).unwrap();
        let admin = directory
            .bootstrap(
                correlation().unwrap(),
                &DirectoryName::parse("admin").unwrap(),
            )
            .unwrap();
        let uid = rustix::process::geteuid().as_raw();
        let operator = Peers::parse([format!("{uid}={}", admin.get())].into_iter()).unwrap();

        assert_eq!(
            exchange(
                &mut directory,
                &Peers::default(),
                b"1\tcreate_identity\talice\n"
            ),
            "denied\n"
        );
        assert_eq!(
            exchange(&mut directory, &operator, b"1\tcreate_identity\talice\n"),
            "created\t2\n"
        );
        let member = Peers::parse([format!("{uid}=2")].into_iter()).unwrap();
        assert_eq!(
            exchange(&mut directory, &member, b"1\tread_identity\t2\n"),
            "identity\t2\talice\tmember\t1\n"
        );
        assert_eq!(
            exchange(&mut directory, &member, b"1\tread_identity\t1\n"),
            "denied\n"
        );
        assert_eq!(
            exchange(&mut directory, &member, b"1\tread_identity\t1\t2\n"),
            "rejected\n"
        );
        assert_eq!(
            exchange(&mut directory, &operator, b"1\tset_active\t2\t0\n"),
            "ok\n"
        );
        drop(directory);
        let mut directory = Directory::open(&database).unwrap();
        assert_eq!(
            exchange(&mut directory, &member, b"1\tread_identity\t2\n"),
            "denied\n"
        );
        assert_eq!(
            exchange(&mut directory, &operator, &vec![b'a'; REQUEST_LIMIT + 1]),
            "rejected\n"
        );
        drop(directory);
        fs::remove_dir_all(path).unwrap();
    }

    fn exchange(directory: &mut Directory, peers: &Peers, payload: &[u8]) -> String {
        let (mut server, mut client) = UnixStream::pair().unwrap();
        client.write_all(payload).unwrap();
        serve_request(&pegasus_sys::LinuxAbi, directory, peers, &mut server).unwrap();
        drop(server);
        let mut response = String::new();
        std::io::BufRead::read_line(&mut BufReader::new(client), &mut response).unwrap();
        let mut fields = response.splitn(3, '\t');
        assert_eq!(fields.next(), Some("1"));
        let id = fields.next().unwrap();
        assert_eq!(id.len(), 32);
        assert!(id.bytes().all(|byte| byte.is_ascii_hexdigit()));
        fields.next().unwrap().to_owned()
    }

    use std::os::unix::fs::DirBuilderExt;
}
