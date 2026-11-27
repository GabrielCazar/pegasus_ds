use pegasus_core::{
    Directory, DirectoryError,
    DirectoryResponse::{Attribute, Compared, Updated},
    domain::AccountName,
};
use pegasus_ldap::{LdapDirectoryRequest as Request, LdapResultCode as Code, RequestId, dispatch};

pub fn run() -> Result<(), &'static str> {
    let admin = AccountName::parse("diagnostic-admin").map_err(|_| "admin")?;
    let member = AccountName::parse("diagnostic-member").map_err(|_| "membro")?;
    let mut directory = Directory::bootstrap_admin(admin.clone(), "Admin de diagnóstico")
        .map_err(|_| "provisionamento")?;

    let mut audit_count = 0;
    let mut invoke = |id, actor, request, audit_available| {
        dispatch(
            &mut directory,
            RequestId(id),
            actor,
            &member,
            request,
            |event| {
                if event.request_id != RequestId(id)
                    || event.actor != actor
                    || event.target != &member
                {
                    return false;
                }
                audit_count += 1;
                audit_available
            },
        )
    };

    if invoke(1, None, Request::SearchBase, true) != Err(Code::InsufficientAccessRights) {
        return Err("recusa anônima");
    }
    if invoke(2, Some(&admin), Request::Add("Original"), true) != Ok(Updated) {
        return Err("inclusão");
    }
    if invoke(3, Some(&member), Request::SearchBase, true) != Ok(Attribute("Original".into())) {
        return Err("consulta do próprio registro");
    }
    if invoke(
        4,
        Some(&admin),
        Request::ReplaceDisplayName("Descartar"),
        false,
    ) != Err(Code::from(DirectoryError::AuditUnavailable))
    {
        return Err("indisponibilidade de auditoria");
    }
    if invoke(
        5,
        Some(&admin),
        Request::CompareDisplayName("Original"),
        true,
    ) != Ok(Compared(true))
    {
        return Err("preservação do registro");
    }
    if invoke(
        6,
        Some(&admin),
        Request::ReplaceDisplayName("Atualizado"),
        true,
    ) != Ok(Updated)
        || invoke(
            7,
            Some(&member),
            Request::CompareDisplayName("Atualizado"),
            true,
        ) != Ok(Compared(true))
    {
        return Err("alteração");
    }
    if invoke(8, Some(&admin), Request::Delete, true) != Ok(Updated)
        || invoke(9, Some(&admin), Request::SearchBase, true) != Err(Code::NoSuchObject)
    {
        return Err("exclusão");
    }
    if audit_count != 9 {
        return Err("correlação de auditoria");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn local_directory_diagnostic() {
        assert_eq!(super::run(), Ok(()));
    }
}
