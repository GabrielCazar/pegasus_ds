use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

use pegasus_core::Directory;

const COMMITTED: &str = "directory.snapshot";
const STAGED: &str = "directory.snapshot.next";

/// Recupera apenas o checkpoint publicado, inclusive se houver gravação interrompida.
pub(super) fn load(root: &Path) -> io::Result<Directory> {
    let mut bytes = Vec::new();
    File::open(root.join(COMMITTED))?
        .take(Directory::SNAPSHOT_BYTE_LIMIT as u64 + 1)
        .read_to_end(&mut bytes)?;
    let text = std::str::from_utf8(&bytes).map_err(io::Error::other)?;
    Directory::decode_snapshot(text)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, format!("{error:?}")))
}

/// Publica um checkpoint em diretório privado, sob controle de um único escritor.
///
/// Um estágio abandonado bloqueia novas gravações até revisão pelo operador.
/// Se o último sync falhar, a publicação tem resultado indeterminado e o
/// chamador deve reabrir o checkpoint para verificar seu estado.
pub(super) fn save(root: &Path, directory: &Directory) -> io::Result<()> {
    let data = directory
        .encode_snapshot()
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, format!("{error:?}")))?;
    let parent = File::open(root)?;
    let staged = root.join(STAGED);
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&staged)?;
    file.write_all(data.as_bytes())?;
    file.sync_all()?;
    fs::rename(staged, root.join(COMMITTED))?;
    parent.sync_all()
}

/// Cria um diretório novo e privado para o exercício local com dados sintéticos.
pub(super) fn exercise(root: &Path) -> io::Result<()> {
    use std::os::unix::fs::DirBuilderExt;

    fs::DirBuilder::new().mode(0o700).create(root)?;
    let admin = pegasus_core::domain::AccountName::parse("diagnostic-admin")
        .map_err(|error| io::Error::other(format!("{error:?}")))?;
    let original = Directory::bootstrap_admin(admin, "Administrador de diagnóstico")
        .map_err(|error| io::Error::other(format!("{error:?}")))?;
    save(root, &original)?;
    load(root)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use pegasus_core::domain::AccountName;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static NEXT: AtomicUsize = AtomicUsize::new(0);

    #[test]
    fn retains_committed_checkpoint_after_interrupted_write() {
        let path = std::env::temp_dir().join(format!(
            "pegasus-checkpoint-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        exercise(&path).unwrap();
        let committed = fs::read(path.join(COMMITTED)).unwrap();
        fs::write(path.join(STAGED), "checkpoint parcial").unwrap();

        assert_eq!(
            load(&path).unwrap().encode_snapshot().unwrap().as_bytes(),
            committed
        );
        let admin = AccountName::parse("new-admin").unwrap();
        let updated = Directory::bootstrap_admin(admin, "Novo administrador").unwrap();
        assert_eq!(
            save(&path, &updated).unwrap_err().kind(),
            io::ErrorKind::AlreadyExists
        );
        assert_eq!(fs::read(path.join(COMMITTED)).unwrap(), committed);

        fs::remove_file(path.join(STAGED)).unwrap();
        save(&path, &updated).unwrap();
        assert_eq!(
            load(&path).unwrap().encode_snapshot(),
            updated.encode_snapshot()
        );
        fs::write(path.join(COMMITTED), "checkpoint corrompido").unwrap();
        assert_eq!(
            load(&path).err().unwrap().kind(),
            io::ErrorKind::InvalidData
        );
        fs::remove_dir_all(path).unwrap();
    }
}
