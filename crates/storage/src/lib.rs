#![forbid(unsafe_code)]
//! Diretório local com transações SQLite e auditoria no mesmo commit.

use std::{path::Path, time::Duration};

use pegasus_domain::{Access, AttributeKey, AttributeValue, DirectoryName, ObjectId, Role};
pub use pegasus_domain::{Group, Identity};
use rusqlite::{
    Connection, ErrorCode, OpenFlags, OptionalExtension, Transaction, TransactionBehavior, params,
};

const APPLICATION_ID: i32 = 0x5044_5331;
const MINIMUM_SQLITE_VERSION: i32 = 3_054_000;
const MIGRATIONS: &[&str] = &[
    include_str!("../migrations/001_directory.sql"),
    include_str!("../migrations/002_audit.sql"),
];

/// Falha pública sem nomes, atributos, caminhos ou mensagens internas do SQL.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    /// Ator ausente, inativo ou sem autorização.
    Denied,
    /// Objeto inexistente.
    Missing,
    /// Operação incompatível com o estado do diretório.
    Conflict,
    /// Banco inacessível, incompatível ou transação sem confirmação.
    Storage,
}

impl From<rusqlite::Error> for Error {
    fn from(_: rusqlite::Error) -> Self {
        Self::Storage
    }
}

/// Identificador de correlação gerado pelo adaptador confiável.
#[derive(Clone, Copy)]
pub struct Request {
    correlation: u128,
    actor: Option<ObjectId>,
}

impl Request {
    /// Associa o ator à requisição depois de validar o transporte e a identidade.
    /// O adaptador pode registrar uma tentativa anônima com `None`.
    #[must_use]
    pub const fn from_verified_transport(correlation: u128, actor: Option<ObjectId>) -> Self {
        Self { correlation, actor }
    }
}

/// Operações da API local do diretório.
#[derive(Clone, Copy)]
pub enum Operation<'a> {
    /// Cria uma identidade com o papel de membro.
    CreateIdentity(&'a DirectoryName),
    /// Consulta o perfil de uma identidade.
    ReadIdentity(ObjectId),
    /// Altera o nome de login de um membro.
    RenameIdentity(ObjectId, &'a DirectoryName),
    /// Ativa ou desativa um membro.
    SetActive(ObjectId, bool),
    /// Define ou remove um atributo de um membro.
    SetAttribute(ObjectId, AttributeKey, Option<&'a AttributeValue>),
    /// Cria um grupo.
    CreateGroup(&'a DirectoryName),
    /// Consulta um grupo.
    ReadGroup(ObjectId),
    /// Altera o nome de um grupo.
    RenameGroup(ObjectId, &'a DirectoryName),
    /// Remove um grupo e suas associações.
    DeleteGroup(ObjectId),
    /// Adiciona ou remove uma associação direta entre identidade e grupo.
    SetMembership {
        /// Grupo de destino.
        group: ObjectId,
        /// Identidade a associar.
        identity: ObjectId,
        /// Presença desejada.
        present: bool,
    },
}

/// Resultado de uma operação confirmada junto com seu evento.
pub enum Output {
    /// Alteração confirmada.
    Changed,
    /// Identificador do objeto criado.
    Created(ObjectId),
    /// Perfil consultado.
    Identity(Identity),
    /// Grupo consultado.
    Group(Group),
}

/// Conexão exclusiva do objeto Rust para um banco local de domínio único.
pub struct Directory {
    connection: Connection,
}

impl Directory {
    /// Abre ou inicializa um banco no diretório privado provisionado pelo serviço.
    ///
    /// # Errors
    ///
    /// Retorna `Error::Storage` se o SQLite carregado for anterior a 3.54.0
    /// ou se o banco ou uma migração não puder ser validado.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, Error> {
        if rusqlite::version_number() < MINIMUM_SQLITE_VERSION {
            return Err(Error::Storage);
        }
        let mut connection = Connection::open_with_flags(
            path,
            OpenFlags::default() | OpenFlags::SQLITE_OPEN_NOFOLLOW,
        )?;
        connection.busy_timeout(Duration::from_secs(5))?;
        connection.execute_batch(
            "PRAGMA foreign_keys = ON; PRAGMA trusted_schema = OFF; PRAGMA synchronous = EXTRA; PRAGMA temp_store = MEMORY;",
        )?;
        let mode: String = connection.query_row("PRAGMA journal_mode", [], |row| row.get(0))?;
        let foreign_keys: i32 =
            connection.pragma_query_value(None, "foreign_keys", |row| row.get(0))?;
        if mode != "delete" || foreign_keys != 1 {
            return Err(Error::Storage);
        }
        migrate(&mut connection)?;
        Ok(Self { connection })
    }

    /// Inicializa o primeiro operador uma única vez em banco vazio.
    /// Restrito ao provisionador local, antes de aceitar tráfego.
    ///
    /// # Errors
    ///
    /// Retorna conflito se o banco já foi inicializado e falha de storage
    /// se a transação ou sua auditoria não puderem ser confirmadas.
    pub fn bootstrap(
        &mut self,
        correlation: u128,
        name: &DirectoryName,
    ) -> Result<ObjectId, Error> {
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let exists: bool =
            tx.query_row("SELECT EXISTS(SELECT 1 FROM identities)", [], |r| r.get(0))?;
        if exists {
            audit(
                &tx,
                Request {
                    correlation,
                    actor: None,
                },
                "bootstrap",
                None,
                None,
                "rejected",
                "already_initialized",
            )?;
            tx.commit()?;
            return Err(Error::Conflict);
        }
        tx.execute(
            "INSERT INTO identities(name, operator) VALUES (?1, 1)",
            [name.as_str()],
        )?;
        let id = object_id(tx.last_insert_rowid())?;
        audit(
            &tx,
            Request {
                correlation,
                actor: None,
            },
            "bootstrap",
            Some(id),
            None,
            "committed",
            "local_provisioning",
        )?;
        tx.commit()?;
        Ok(id)
    }

    /// Registra recusa de autenticação ou quadro inválido sem guardar o conteúdo.
    ///
    /// # Errors
    ///
    /// Retorna falha de armazenamento se o evento não puder ser confirmado.
    pub fn record_transport_rejection(
        &mut self,
        request: Request,
        unauthenticated: bool,
    ) -> Result<(), Error> {
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let (outcome, reason) = if unauthenticated {
            ("denied", "unmapped_peer")
        } else {
            ("rejected", "invalid_frame")
        };
        audit(&tx, request, "ipc_request", None, None, outcome, reason)?;
        tx.commit()?;
        Ok(())
    }

    /// Autoriza e executa uma operação. Só entrega o resultado após o commit
    /// da auditoria. O ator é verificado novamente dentro da transação.
    ///
    /// # Errors
    ///
    /// Retorna recusa, alvo ausente, conflito ou falha na confirmação.
    pub fn execute(&mut self, request: Request, operation: Operation<'_>) -> Result<Output, Error> {
        let (action, mut identity, mut group) = operation.audit_target();
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let result = if authorized(&tx, request, &operation)? {
            apply(&tx, operation)
        } else {
            Err(Error::Denied)
        };
        if let Ok(Output::Created(id)) = result {
            if action == "create_identity" {
                identity = Some(id);
            } else {
                group = Some(id);
            }
        }
        let (outcome, reason) = match result {
            Ok(_) => ("committed", "policy_allowed"),
            Err(Error::Denied) => ("denied", "policy_denied"),
            Err(Error::Missing) => ("rejected", "missing_target"),
            Err(Error::Conflict) => ("rejected", "conflict"),
            Err(Error::Storage) => return Err(Error::Storage),
        };
        audit(&tx, request, action, identity, group, outcome, reason)?;
        tx.commit()?;
        result
    }
}

fn migrate(connection: &mut Connection) -> Result<(), Error> {
    let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let application: i32 = tx.pragma_query_value(None, "application_id", |r| r.get(0))?;
    let raw_version: i32 = tx.pragma_query_value(None, "user_version", |r| r.get(0))?;
    let version = usize::try_from(raw_version).map_err(|_| Error::Storage)?;
    if application != APPLICATION_ID {
        let empty: bool =
            tx.query_row("SELECT NOT EXISTS(SELECT 1 FROM sqlite_schema)", [], |r| {
                r.get(0)
            })?;
        if application != 0 || version != 0 || !empty {
            return Err(Error::Storage);
        }
        tx.pragma_update(None, "application_id", APPLICATION_ID)?;
    }
    for (offset, sql) in MIGRATIONS
        .get(version..)
        .ok_or(Error::Storage)?
        .iter()
        .enumerate()
    {
        tx.execute_batch(sql)?;
        let next = i32::try_from(version + offset + 1).map_err(|_| Error::Storage)?;
        tx.pragma_update(None, "user_version", next)?;
    }
    tx.commit()?;
    Ok(())
}

fn object_id(value: i64) -> Result<ObjectId, Error> {
    ObjectId::new(value).ok_or(Error::Storage)
}

fn authorized(
    tx: &Transaction<'_>,
    request: Request,
    operation: &Operation<'_>,
) -> Result<bool, Error> {
    let Some(actor) = request.actor else {
        return Ok(false);
    };
    let state: Option<(i64, i64)> = tx
        .query_row(
            "SELECT operator, active FROM identities WHERE id = ?1",
            [actor.get()],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?;
    let access = match operation {
        Operation::ReadIdentity(id) => Access::ReadIdentity(*id),
        _ => Access::OperateDirectory,
    };
    let Some((operator, active)) = state else {
        return Ok(false);
    };
    Ok(pegasus_domain::permits(
        actor,
        role(stored_flag(operator)?),
        stored_flag(active)?,
        access,
    ))
}

fn stored_flag(value: i64) -> Result<bool, Error> {
    match value {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(Error::Storage),
    }
}

fn role(operator: bool) -> Role {
    if operator {
        Role::Operator
    } else {
        Role::Member
    }
}

impl Operation<'_> {
    fn audit_target(&self) -> (&'static str, Option<ObjectId>, Option<ObjectId>) {
        match self {
            Self::CreateIdentity(_) => ("create_identity", None, None),
            Self::ReadIdentity(id) => ("read_identity", Some(*id), None),
            Self::RenameIdentity(id, _) => ("rename_identity", Some(*id), None),
            Self::SetActive(id, _) => ("set_active", Some(*id), None),
            Self::SetAttribute(id, _, _) => ("set_attribute", Some(*id), None),
            Self::CreateGroup(_) => ("create_group", None, None),
            Self::ReadGroup(id) => ("read_group", None, Some(*id)),
            Self::RenameGroup(id, _) => ("rename_group", None, Some(*id)),
            Self::DeleteGroup(id) => ("delete_group", None, Some(*id)),
            Self::SetMembership {
                group, identity, ..
            } => ("set_membership", Some(*identity), Some(*group)),
        }
    }
}

fn audit(
    tx: &Transaction<'_>,
    request: Request,
    operation: &str,
    identity: Option<ObjectId>,
    group: Option<ObjectId>,
    outcome: &str,
    reason: &str,
) -> Result<(), Error> {
    tx.execute(
        "INSERT INTO audit(request_id,actor_id,operation,identity_id,group_id,outcome,reason)
        VALUES (?1,?2,?3,?4,?5,?6,?7)",
        params![
            format!("{:032x}", request.correlation),
            request.actor.map(ObjectId::get),
            operation,
            identity.map(ObjectId::get),
            group.map(ObjectId::get),
            outcome,
            reason
        ],
    )?;
    Ok(())
}

fn apply(tx: &Transaction<'_>, operation: Operation<'_>) -> Result<Output, Error> {
    let change = match operation {
        Operation::ReadIdentity(id) => return read_identity(tx, id).map(Output::Identity),
        Operation::ReadGroup(id) => return read_group(tx, id).map(Output::Group),
        Operation::CreateIdentity(name) => {
            return create(tx, "INSERT INTO identities(name) VALUES (?1)", name);
        }
        Operation::CreateGroup(name) => {
            return create(tx, "INSERT INTO groups(name) VALUES (?1)", name);
        }
        Operation::RenameIdentity(id, name) => tx.execute(
            "UPDATE identities SET name = ?2 WHERE id = ?1 AND operator = 0",
            params![id.get(), name.as_str()],
        ),
        Operation::SetActive(id, active) => tx.execute(
            "UPDATE identities SET active = ?2 WHERE id = ?1 AND operator = 0",
            params![id.get(), active],
        ),
        Operation::SetAttribute(id, key, value) => return set_attribute(tx, id, key, value),
        Operation::RenameGroup(id, name) => tx.execute(
            "UPDATE groups SET name = ?2 WHERE id = ?1",
            params![id.get(), name.as_str()],
        ),
        Operation::DeleteGroup(id) => tx.execute("DELETE FROM groups WHERE id = ?1", [id.get()]),
        Operation::SetMembership {
            group,
            identity,
            present,
        } => return set_membership(tx, group, identity, present),
    };
    if change.map_err(|error| write_error(&error))? == 0 {
        return Err(Error::Missing);
    }
    Ok(Output::Changed)
}

fn set_membership(
    tx: &Transaction<'_>,
    group: ObjectId,
    identity: ObjectId,
    present: bool,
) -> Result<Output, Error> {
    let targets_exist: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM groups WHERE id = ?1) AND
                EXISTS(SELECT 1 FROM identities WHERE id = ?2 AND operator = 0)",
        params![group.get(), identity.get()],
        |r| r.get(0),
    )?;
    if !targets_exist {
        return Err(Error::Missing);
    }
    let sql = if present {
        "INSERT INTO memberships(group_id,identity_id) VALUES (?1,?2)
         ON CONFLICT(group_id,identity_id) DO NOTHING"
    } else {
        "DELETE FROM memberships WHERE group_id = ?1 AND identity_id = ?2"
    };
    tx.execute(sql, params![group.get(), identity.get()])?;
    Ok(Output::Changed)
}

fn write_error(error: &rusqlite::Error) -> Error {
    // Restrict expected conflicts to UNIQUE. Other SQL errors require rollback.
    if matches!(error, rusqlite::Error::SqliteFailure(code, _) if code.code == ErrorCode::ConstraintViolation && code.extended_code == rusqlite::ffi::SQLITE_CONSTRAINT_UNIQUE)
    {
        Error::Conflict
    } else {
        Error::Storage
    }
}

fn create(tx: &Transaction<'_>, sql: &str, name: &DirectoryName) -> Result<Output, Error> {
    tx.execute(sql, [name.as_str()])
        .map_err(|error| write_error(&error))?;
    Ok(Output::Created(object_id(tx.last_insert_rowid())?))
}

fn attribute_name(key: AttributeKey) -> &'static str {
    match key {
        AttributeKey::DisplayName => "display_name",
        AttributeKey::Department => "department",
    }
}

fn set_attribute(
    tx: &Transaction<'_>,
    id: ObjectId,
    key: AttributeKey,
    value: Option<&AttributeValue>,
) -> Result<Output, Error> {
    let exists: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM identities WHERE id = ?1 AND operator = 0)",
        [id.get()],
        |r| r.get(0),
    )?;
    if !exists {
        return Err(Error::Missing);
    }
    let key = attribute_name(key);
    if let Some(value) = value {
        tx.execute(
            "INSERT INTO attributes(identity_id,kind,value) VALUES (?1,?2,?3)
            ON CONFLICT(identity_id,kind) DO UPDATE SET value = excluded.value",
            params![id.get(), key, value.as_str()],
        )?;
    } else {
        tx.execute(
            "DELETE FROM attributes WHERE identity_id = ?1 AND kind = ?2",
            params![id.get(), key],
        )?;
    }
    Ok(Output::Changed)
}

fn stored_name(value: &str) -> Result<DirectoryName, Error> {
    DirectoryName::parse(value)
        .filter(|name| name.as_str() == value)
        .ok_or(Error::Storage)
}

fn read_identity(tx: &Transaction<'_>, id: ObjectId) -> Result<Identity, Error> {
    let (name, operator, active): (String, i64, i64) = tx
        .query_row(
            "SELECT name, operator, active FROM identities WHERE id = ?1",
            [id.get()],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()?
        .ok_or(Error::Missing)?;
    let mut statement =
        tx.prepare("SELECT kind,value FROM attributes WHERE identity_id = ?1 ORDER BY kind")?;
    let mut rows = statement.query([id.get()])?;
    let mut attributes = Vec::new();
    while let Some(row) = rows.next()? {
        let key = match row.get_ref(0)?.as_str().map_err(|_| Error::Storage)? {
            "display_name" => AttributeKey::DisplayName,
            "department" => AttributeKey::Department,
            _ => return Err(Error::Storage),
        };
        let text = row.get_ref(1)?.as_str().map_err(|_| Error::Storage)?;
        let value = AttributeValue::parse(text)
            .filter(|value| value.as_str() == text)
            .ok_or(Error::Storage)?;
        attributes.push((key, value));
    }
    Ok(Identity {
        id,
        name: stored_name(&name)?,
        role: role(stored_flag(operator)?),
        active: stored_flag(active)?,
        attributes,
    })
}

fn read_group(tx: &Transaction<'_>, id: ObjectId) -> Result<Group, Error> {
    let name: String = tx
        .query_row("SELECT name FROM groups WHERE id = ?1", [id.get()], |r| {
            r.get(0)
        })
        .optional()?
        .ok_or(Error::Missing)?;
    let mut statement =
        tx.prepare("SELECT identity_id FROM memberships WHERE group_id = ?1 ORDER BY identity_id")?;
    let members = statement
        .query_map([id.get()], |r| r.get(0))?
        .map(|row| object_id(row?))
        .collect::<Result<_, Error>>()?;
    Ok(Group {
        id,
        name: stored_name(&name)?,
        members,
    })
}

#[cfg(test)]
mod tests;
