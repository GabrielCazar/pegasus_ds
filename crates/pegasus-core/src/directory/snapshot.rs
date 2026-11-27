use std::fmt::Write as _;

use super::{Account, AccountName, Directory, DirectoryRole, validate_attribute};

const HEADER: &str = "PEGASUS-DIRECTORY-1";
const END: &str = "END";
const ENTRY_LIMIT: usize = 10_000;
const BYTE_LIMIT: usize = 4 * 1024 * 1024;

/// Falha na codificação ou na validação de um checkpoint local.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SnapshotError {
    /// O checkpoint excede o limite de bytes ou de entradas.
    LimitExceeded,
    /// A versão, estrutura ou conteúdo do checkpoint é inválido.
    Invalid,
    /// O checkpoint não permite recuperar uma conta administrativa.
    MissingAdministrator,
}

impl Directory {
    /// Tamanho máximo, em bytes, de um checkpoint local.
    pub const SNAPSHOT_BYTE_LIMIT: usize = BYTE_LIMIT;

    /// Serializa as contas e papéis em ordem estável para um checkpoint local.
    ///
    /// O destino deve ser armazenamento confiável com acesso restrito.
    ///
    /// # Errors
    ///
    /// Retorna erro se o limite de entradas for excedido ou se o diretório
    /// estiver sem uma conta administrativa.
    pub fn encode_snapshot(&self) -> Result<String, SnapshotError> {
        if self.accounts.len() > ENTRY_LIMIT {
            return Err(SnapshotError::LimitExceeded);
        }
        if !self.has_administrator() {
            return Err(SnapshotError::MissingAdministrator);
        }

        let mut entries: Vec<_> = self.accounts.iter().collect();
        entries.sort_unstable_by_key(|(name, _)| name.as_str());
        let mut data = format!("{HEADER}\t{}\n", entries.len());
        for (name, account) in entries {
            let role = match account.role {
                DirectoryRole::Member => "member",
                DirectoryRole::Reader => "reader",
                DirectoryRole::Administrator => "admin",
            };
            writeln!(data, "{role}\t{}\t{}", name.as_str(), account.display_name)
                .map_err(|_| SnapshotError::Invalid)?;
        }
        writeln!(data, "{END}").map_err(|_| SnapshotError::Invalid)?;
        Ok(data)
    }

    /// Reconstrói um diretório a partir de um checkpoint local confiável.
    ///
    /// # Errors
    ///
    /// Rejeita versões desconhecidas, truncamento, duplicatas, dados fora dos
    /// limites e checkpoints sem uma conta administrativa recuperável.
    pub fn decode_snapshot(data: &str) -> Result<Self, SnapshotError> {
        if data.len() > BYTE_LIMIT {
            return Err(SnapshotError::LimitExceeded);
        }
        let mut lines = data
            .strip_suffix('\n')
            .ok_or(SnapshotError::Invalid)?
            .split('\n');
        let header = lines.next().ok_or(SnapshotError::Invalid)?;
        let (version, count) = header.split_once('\t').ok_or(SnapshotError::Invalid)?;
        if version != HEADER {
            return Err(SnapshotError::Invalid);
        }
        let count = count.parse::<usize>().map_err(|_| SnapshotError::Invalid)?;
        if count > ENTRY_LIMIT {
            return Err(SnapshotError::LimitExceeded);
        }

        let mut directory = Self::default();
        for _ in 0..count {
            let line = lines.next().ok_or(SnapshotError::Invalid)?;
            let (role, entry) = line.split_once('\t').ok_or(SnapshotError::Invalid)?;
            let (name, value) = entry.split_once('\t').ok_or(SnapshotError::Invalid)?;
            let role = match role {
                "member" => DirectoryRole::Member,
                "reader" => DirectoryRole::Reader,
                "admin" => DirectoryRole::Administrator,
                _ => return Err(SnapshotError::Invalid),
            };
            let name = AccountName::parse(name).map_err(|_| SnapshotError::Invalid)?;
            validate_attribute(value).map_err(|_| SnapshotError::Invalid)?;
            if directory
                .accounts
                .insert(
                    name,
                    Account {
                        role,
                        display_name: value.into(),
                    },
                )
                .is_some()
            {
                return Err(SnapshotError::Invalid);
            }
        }
        if lines.next() != Some(END) || lines.next().is_some() {
            return Err(SnapshotError::Invalid);
        }
        if !directory.has_administrator() {
            return Err(SnapshotError::MissingAdministrator);
        }
        Ok(directory)
    }

    fn has_administrator(&self) -> bool {
        self.accounts
            .values()
            .any(|account| account.role == DirectoryRole::Administrator)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{DirectoryRequest, DirectoryResponse};
    use pegasus_protocol::RequestId;

    #[test]
    fn recovers_attributes_and_authorization() {
        let admin = AccountName::parse("z-admin").unwrap();
        let reader = AccountName::parse("a-reader").unwrap();
        let mut source = Directory::bootstrap_admin(admin.clone(), "Admin").unwrap();
        source
            .execute(
                RequestId(1),
                Some(&admin),
                &reader,
                DirectoryRequest::Add("Leitor"),
                |_| true,
            )
            .unwrap();
        source
            .provision_role(&reader, DirectoryRole::Reader)
            .unwrap();

        let snapshot = source.encode_snapshot().unwrap();
        let mut recovered = Directory::decode_snapshot(&snapshot).unwrap();
        assert_eq!(recovered.encode_snapshot().unwrap(), snapshot);
        assert_eq!(
            recovered.execute(
                RequestId(2),
                Some(&reader),
                &admin,
                DirectoryRequest::Read,
                |_| true
            ),
            Ok(DirectoryResponse::Attribute("Admin".into()))
        );
        assert!(
            recovered
                .execute(
                    RequestId(3),
                    Some(&reader),
                    &admin,
                    DirectoryRequest::Modify("Alterado"),
                    |_| true
                )
                .is_err()
        );
    }

    #[test]
    fn denies_incomplete_or_invalid_recovery() {
        for data in [
            "PEGASUS-DIRECTORY-1\t1\nadmin\ta\tAdmin\n",
            "PEGASUS-DIRECTORY-2\t1\nadmin\ta\tAdmin\nEND\n",
            "PEGASUS-DIRECTORY-1\t2\nadmin\ta\tAdmin\nmember\ta\tDupla\nEND\n",
            "PEGASUS-DIRECTORY-1\t1\nadmin\ta\tAdmin\nEND\nextra\n",
            "PEGASUS-DIRECTORY-1\t1\nmember\ta\tMembro\nEND\n",
        ] {
            assert!(Directory::decode_snapshot(data).is_err());
        }
        assert_eq!(
            Directory::decode_snapshot(&"x".repeat(BYTE_LIMIT + 1)).err(),
            Some(SnapshotError::LimitExceeded)
        );
    }
}
