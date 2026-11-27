//! Servidor userspace do protocolo `AF_UNIX` `SOCK_SEQPACKET` v1 do `CarlIO` OS.

use rustix::{event, io, net};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::File,
    io::{Error, ErrorKind, Read},
    path::Path,
    time::{Duration, Instant},
};

const HEADER: usize = 32;
const MAX_PACKET: usize = 1024;
const MAX_MAPPING: u64 = 1024 * 1024;
const SOCKET: &str = "/run/carlio/dircache.sock";
const CLIENT_TIMEOUT: Duration = Duration::from_secs(1);

#[derive(Default)]
struct Identities(BTreeMap<String, (u32, u32)>);

fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 255
        && !name.contains('/')
        && !name.chars().any(char::is_control)
}

impl Identities {
    // The deployment provisions this mapping. A listening client cannot modify it.
    fn parse(input: &str) -> Option<Self> {
        let mut identities = BTreeMap::new();
        let mut uids = BTreeSet::new();
        for line in input.lines() {
            let mut fields = line.split('\t');
            let (name, uid, gid) = (fields.next()?, fields.next()?, fields.next()?);
            let (uid, gid) = (uid.parse::<u32>().ok()?, gid.parse::<u32>().ok()?);
            if fields.next().is_some()
                || !valid_name(name)
                || !(1000..u32::MAX).contains(&uid)
                || !(1000..u32::MAX).contains(&gid)
                || !uids.insert(uid)
                || identities.insert(name.to_owned(), (uid, gid)).is_some()
            {
                return None;
            }
        }
        Some(Self(identities))
    }

    fn reply(&self, packet: &[u8]) -> Option<Vec<u8>> {
        let header = packet.get(..HEADER)?;
        let word = |offset: usize| {
            u32::from_le_bytes(
                header[offset..offset + 4]
                    .try_into()
                    .expect("verified header"),
            )
        };
        let name = std::str::from_utf8(packet.get(HEADER..)?).ok()?;
        if packet.len() > MAX_PACKET
            || word(0) != 0x0001_0001
            || usize::try_from(word(4)).ok()? != packet.len()
            || header[8..16] == [0; 8]
            || header[16..24] == [0; 8]
            || usize::try_from(word(24)).ok()? != name.len()
            || word(28) != 0
            || !valid_name(name)
        {
            return None;
        }
        let (status, payload) = self.0.get(name).map_or_else(
            || (1_u32, String::new()),
            |(uid, gid)| (0_u32, format!("{name}\t{uid}\t{gid}")),
        );
        let mut response = Vec::with_capacity(HEADER + payload.len());
        response.extend_from_slice(&0x0002_0001_u32.to_le_bytes());
        response.extend_from_slice(&u32::try_from(HEADER + payload.len()).ok()?.to_le_bytes());
        response.extend_from_slice(&header[8..24]);
        response.extend_from_slice(&status.to_le_bytes());
        // Cache only for this lookup. A changed mapping takes effect on restart.
        response.extend_from_slice(&0_u32.to_le_bytes());
        response.extend_from_slice(payload.as_bytes());
        Some(response)
    }
}

pub(super) fn run(path: &Path) -> std::io::Result<()> {
    let mut input = String::new();
    File::open(path)?
        .take(MAX_MAPPING + 1)
        .read_to_string(&mut input)?;
    let identities = Identities::parse(&input)
        .filter(|_| u64::try_from(input.len()).is_ok_and(|length| length <= MAX_MAPPING))
        .ok_or_else(|| Error::new(ErrorKind::InvalidData, "mapeamento POSIX inválido"))?;
    let flags = net::SocketFlags::CLOEXEC | net::SocketFlags::NONBLOCK;
    let listener = net::socket_with(
        net::AddressFamily::UNIX,
        net::SocketType::SEQPACKET,
        flags,
        None,
    )?;
    net::bind(&listener, &net::SocketAddrUnix::new(SOCKET)?)?;
    net::listen(&listener, 8)?;
    loop {
        match net::accept_with(&listener, flags) {
            Ok(connection) => serve(&connection, &identities),
            Err(io::Errno::AGAIN | io::Errno::INTR) => {
                wait_readable(&listener, None)?;
            }
            Err(error) => return Err(error.into()),
        }
    }
}

fn wait_readable(fd: &impl std::os::fd::AsFd, timeout: Option<&event::Timespec>) -> io::Result<()> {
    let mut fds = [event::PollFd::new(fd, event::PollFlags::IN)];
    match event::poll(&mut fds, timeout) {
        Ok(_) | Err(io::Errno::INTR) => Ok(()),
        Err(error) => Err(error),
    }
}

fn serve(connection: &impl std::os::fd::AsFd, identities: &Identities) {
    let deadline = Instant::now() + CLIENT_TIMEOUT;
    let mut packet = [0_u8; MAX_PACKET + 1];
    while Instant::now() < deadline {
        match io::read(connection, &mut packet) {
            Ok(length) => {
                if let Some(response) = identities.reply(&packet[..length]) {
                    // Each write is one record. The kernel treats a closed
                    // connection or missing response as unavailable.
                    let _ = io::write(connection, &response);
                }
                return;
            }
            Err(io::Errno::AGAIN | io::Errno::INTR) => {
                let remaining = deadline.saturating_duration_since(Instant::now());
                let timeout = event::Timespec {
                    tv_sec: i64::try_from(remaining.as_secs()).unwrap_or_default(),
                    tv_nsec: i64::from(remaining.subsec_nanos()),
                };
                if wait_readable(connection, Some(&timeout)).is_err() {
                    return;
                }
            }
            Err(_) => return,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lookup() -> Vec<u8> {
        let mut packet = vec![1, 0, 1, 0, 37, 0, 0, 0];
        packet.extend_from_slice(&9_u64.to_le_bytes());
        packet.extend_from_slice(&42_u64.to_le_bytes());
        packet.extend_from_slice(&5_u32.to_le_bytes());
        packet.extend_from_slice(&0_u32.to_le_bytes());
        packet.extend_from_slice(b"alice");
        packet
    }

    #[test]
    fn preserves_kernel_ticket_and_returns_explicit_identity() {
        let identities = Identities::parse("alice\t1001\t1002\n").unwrap();
        let query = lookup();
        let reply = identities.reply(&query).unwrap();
        assert_eq!(&reply[..4], &[1, 0, 2, 0]);
        assert_eq!(&reply[8..24], &query[8..24]);
        assert_eq!(&reply[24..32], &[0; 8]);
        assert_eq!(&reply[32..], b"alice\t1001\t1002");
        let absent = Identities::default().reply(&query).unwrap();
        assert_eq!(&absent[24..], &[1, 0, 0, 0, 0, 0, 0, 0]);
    }

    #[test]
    fn serves_one_record_over_seqpacket() {
        let (client, server) = net::socketpair(
            net::AddressFamily::UNIX,
            net::SocketType::SEQPACKET,
            net::SocketFlags::CLOEXEC | net::SocketFlags::NONBLOCK,
            None,
        )
        .unwrap();
        let query = lookup();
        assert_eq!(io::write(&client, &query).unwrap(), query.len());
        serve(&server, &Identities::parse("alice\t1001\t1002\n").unwrap());
        drop(server);
        let mut bytes = [0_u8; MAX_PACKET];
        let size = io::read(&client, &mut bytes).unwrap();
        assert_eq!(&bytes[32..size], b"alice\t1001\t1002");
        assert_eq!(io::read(&client, &mut bytes).unwrap(), 0);
    }

    #[test]
    fn rejects_bad_frames_and_privileged_or_ambiguous_mappings() {
        let mut query = lookup();
        assert!(Identities::default().reply(&query[..31]).is_none());
        query[28] = 1;
        assert!(Identities::default().reply(&query).is_none());
        assert!(Identities::parse("alice\t0\t1001").is_none());
        assert!(Identities::parse("alice\t1001\t1001\nbob\t1001\t1002").is_none());
    }
}
