mod snapshot;
pub use snapshot::SnapshotError;

use std::collections::HashMap;

use pegasus_domain::{AccountName, DirectoryAction, DirectoryRole};
use pegasus_protocol::RequestId;

/// Operação tipada recebida do adaptador de entrada.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DirectoryRequest<'a> {
    /// Busca pontual pelo nome canônico.
    Read,
    /// Compara o atributo de apresentação com o valor fornecido.
    Compare(&'a str),
    /// Cria uma conta com papel de membro.
    Add(&'a str),
    /// Substitui o atributo de apresentação.
    Modify(&'a str),
    /// Exclui uma conta com papel de membro.
    Delete,
}

impl DirectoryRequest<'_> {
    const fn action(self) -> DirectoryAction {
        match self {
            Self::Read => DirectoryAction::Read,
            Self::Compare(_) => DirectoryAction::Compare,
            Self::Add(_) => DirectoryAction::Add,
            Self::Modify(_) => DirectoryAction::Modify,
            Self::Delete => DirectoryAction::Delete,
        }
    }
}

/// Dados públicos de uma entrada para um leitor autorizado.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DirectoryResponse {
    /// Valor do atributo de apresentação.
    Attribute(String),
    /// Resultado da comparação literal do atributo.
    Compared(bool),
    /// Alteração aplicada.
    Updated,
}

/// Resultado de erro do diretório.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DirectoryError {
    /// Identidade ausente ou sem autorização para a ação e o recurso.
    AccessDenied,
    /// A entrada solicitada não existe.
    NotFound,
    /// A entrada a criar já existe.
    AlreadyExists,
    /// O atributo não atende ao limite ou à sintaxe aceita.
    InvalidAttribute,
    /// O registro do resultado falhou e a operação foi bloqueada.
    AuditUnavailable,
}

/// Registro de uma decisão antes da entrega da resposta ou alteração de estado.
#[derive(Debug)]
pub struct DirectoryAudit<'a> {
    /// Identificador de correlação fornecido pelo chamador.
    pub request_id: RequestId,
    /// Conta autenticada pelo chamador, se houver.
    pub actor: Option<&'a AccountName>,
    /// Entrada solicitada.
    pub target: &'a AccountName,
    /// Ação solicitada.
    pub action: DirectoryAction,
    /// Resultado avaliado para a operação.
    pub outcome: Result<(), DirectoryError>,
}

#[derive(Clone)]
struct Account {
    role: DirectoryRole,
    display_name: String,
}

/// Diretório volátil para um único domínio, com autorização em cada operação.
#[derive(Default)]
pub struct Directory {
    accounts: HashMap<AccountName, Account>,
}

impl Directory {
    /// Inicializa um diretório com uma conta administrativa provisionada localmente.
    ///
    /// O nome deve vir de configuração confiável. Esta operação não cria credenciais.
    ///
    /// # Errors
    ///
    /// Retorna [`DirectoryError::InvalidAttribute`] se o nome de apresentação for inválido.
    pub fn bootstrap_admin(name: AccountName, display_name: &str) -> Result<Self, DirectoryError> {
        validate_attribute(display_name)?;
        Ok(Self {
            accounts: HashMap::from([(
                name,
                Account {
                    role: DirectoryRole::Administrator,
                    display_name: display_name.into(),
                },
            )]),
        })
    }

    /// Aplica um papel a uma conta existente pelo canal local de provisionamento.
    ///
    /// O chamador deve restringir esta API à configuração confiável do serviço.
    /// Para alterar a política durante o atendimento, suspenda as sessões afetadas.
    ///
    /// # Errors
    ///
    /// Retorna [`DirectoryError::NotFound`] se a conta não existir.
    pub fn provision_role(
        &mut self,
        account: &AccountName,
        role: DirectoryRole,
    ) -> Result<(), DirectoryError> {
        self.accounts
            .get_mut(account)
            .ok_or(DirectoryError::NotFound)?
            .role = role;
        Ok(())
    }

    /// Executa uma operação sob a identidade autenticada pelo adaptador confiável.
    ///
    /// O adaptador deve revalidar a autenticação por requisição e passar `None`
    /// quando ausente ou inválida. O callback deve confirmar o registro de auditoria.
    ///
    /// # Errors
    ///
    /// Retorna [`DirectoryError`] em caso de recusa, entrada inválida, conflito,
    /// entrada ausente ou falha no registro da decisão.
    pub fn execute(
        &mut self,
        request_id: RequestId,
        actor: Option<&AccountName>,
        target: &AccountName,
        request: DirectoryRequest<'_>,
        record: impl FnOnce(DirectoryAudit<'_>) -> bool,
    ) -> Result<DirectoryResponse, DirectoryError> {
        let action = request.action();
        let decision = self.evaluate(actor, target, request);
        if !record(DirectoryAudit {
            request_id,
            actor,
            target,
            action,
            outcome: decision.as_ref().map(|_| ()).map_err(|error| *error),
        }) {
            return Err(DirectoryError::AuditUnavailable);
        }

        let response = decision?;
        self.apply(target, request);
        Ok(response)
    }

    /// Avalia uma operação e publica a alteração local somente após o commit.
    ///
    /// O callback recebe a auditoria e, para mutações aceitas, o checkpoint
    /// resultante. O adaptador deve validar a revisão usada na avaliação e
    /// persistir ambos na mesma transação. Leituras e recusas também precisam
    /// de commit da auditoria antes da resposta. A identidade deve vir de um
    /// adaptador autenticado e confiável.
    ///
    /// # Errors
    ///
    /// Falha de serialização ou commit resulta em
    /// [`DirectoryError::AuditUnavailable`]. Se o estado do commit for incerto,
    /// o chamador deve descartar esta instância e recuperar o estado do backend
    /// antes de aceitar novas requisições. Recusas do diretório são retornadas
    /// somente após a confirmação da auditoria.
    pub fn execute_transaction(
        &mut self,
        request_id: RequestId,
        actor: Option<&AccountName>,
        target: &AccountName,
        request: DirectoryRequest<'_>,
        commit: impl FnOnce(DirectoryAudit<'_>, Option<&str>) -> bool,
    ) -> Result<DirectoryResponse, DirectoryError> {
        let decision = self.evaluate(actor, target, request);
        let staged = if matches!(decision, Ok(DirectoryResponse::Updated)) {
            let mut directory = Self {
                accounts: self.accounts.clone(),
            };
            directory.apply(target, request);
            let snapshot = directory
                .encode_snapshot()
                .map_err(|_| DirectoryError::AuditUnavailable)?;
            Some((directory, snapshot))
        } else {
            None
        };
        let snapshot = staged.as_ref().map(|(_, snapshot)| snapshot.as_str());
        if !commit(
            DirectoryAudit {
                request_id,
                actor,
                target,
                action: request.action(),
                outcome: decision.as_ref().map(|_| ()).map_err(|error| *error),
            },
            snapshot,
        ) {
            return Err(DirectoryError::AuditUnavailable);
        }
        if let Some((directory, _)) = staged {
            *self = directory;
        }
        decision
    }

    fn apply(&mut self, target: &AccountName, request: DirectoryRequest<'_>) {
        match request {
            DirectoryRequest::Add(value) => {
                self.accounts.insert(
                    target.clone(),
                    Account {
                        role: DirectoryRole::Member,
                        display_name: value.into(),
                    },
                );
            }
            DirectoryRequest::Modify(value) => {
                if let Some(entry) = self.accounts.get_mut(target) {
                    value.clone_into(&mut entry.display_name);
                }
            }
            DirectoryRequest::Delete => {
                self.accounts.remove(target);
            }
            DirectoryRequest::Read | DirectoryRequest::Compare(_) => {}
        }
    }

    fn evaluate(
        &self,
        actor: Option<&AccountName>,
        target: &AccountName,
        request: DirectoryRequest<'_>,
    ) -> Result<DirectoryResponse, DirectoryError> {
        let actor = actor.ok_or(DirectoryError::AccessDenied)?;
        let role = self
            .accounts
            .get(actor)
            .ok_or(DirectoryError::AccessDenied)?
            .role;
        if !role.allows(request.action(), actor == target) {
            return Err(DirectoryError::AccessDenied);
        }

        if let DirectoryRequest::Add(value) = request {
            validate_attribute(value)?;
            return if self.accounts.contains_key(target) {
                Err(DirectoryError::AlreadyExists)
            } else {
                Ok(DirectoryResponse::Updated)
            };
        }

        let entry = self.accounts.get(target).ok_or(DirectoryError::NotFound)?;
        match request {
            DirectoryRequest::Read => Ok(DirectoryResponse::Attribute(entry.display_name.clone())),
            DirectoryRequest::Compare(value) => {
                validate_attribute(value)?;
                Ok(DirectoryResponse::Compared(entry.display_name == value))
            }
            DirectoryRequest::Modify(value) => {
                validate_attribute(value)?;
                Ok(DirectoryResponse::Updated)
            }
            DirectoryRequest::Delete if entry.role != DirectoryRole::Member => {
                Err(DirectoryError::AccessDenied)
            }
            DirectoryRequest::Delete => Ok(DirectoryResponse::Updated),
            DirectoryRequest::Add(_) => Err(DirectoryError::AlreadyExists),
        }
    }
}

fn validate_attribute(value: &str) -> Result<(), DirectoryError> {
    if value.is_empty() || value.len() > 256 || value.chars().any(char::is_control) {
        return Err(DirectoryError::InvalidAttribute);
    }
    Ok(())
}

#[cfg(test)]
mod transaction_tests {
    use super::*;

    #[test]
    fn operation_and_audit_are_submitted_together_before_publication() {
        let admin = AccountName::parse("admin").unwrap();
        let target = AccountName::parse("member").unwrap();
        let mut directory = Directory::bootstrap_admin(admin.clone(), "Admin").unwrap();
        let request = DirectoryRequest::Add("Member");

        for committed in [false, true] {
            let result = directory.execute_transaction(
                RequestId(42),
                Some(&admin),
                &target,
                request,
                |audit, snapshot| {
                    assert_eq!(audit.request_id, RequestId(42));
                    assert_eq!(audit.actor, Some(&admin));
                    assert_eq!(audit.target, &target);
                    assert_eq!(audit.action, DirectoryAction::Add);
                    assert_eq!(audit.outcome, Ok(()));
                    let recovered = Directory::decode_snapshot(snapshot.unwrap()).unwrap();
                    assert!(recovered.accounts.contains_key(&target));
                    committed
                },
            );
            assert_eq!(directory.accounts.contains_key(&target), committed);
            assert_eq!(
                result,
                if committed {
                    Ok(DirectoryResponse::Updated)
                } else {
                    Err(DirectoryError::AuditUnavailable)
                }
            );
        }

        let result = directory.execute_transaction(
            RequestId(43),
            None,
            &target,
            DirectoryRequest::Read,
            |audit, snapshot| {
                assert_eq!(audit.outcome, Err(DirectoryError::AccessDenied));
                assert!(snapshot.is_none());
                true
            },
        );
        assert_eq!(result, Err(DirectoryError::AccessDenied));
    }
}
