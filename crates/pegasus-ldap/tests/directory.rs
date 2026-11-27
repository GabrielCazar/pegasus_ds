use pegasus_core::{
    Directory, DirectoryError, DirectoryResponse,
    domain::{AccountName, DirectoryAction, DirectoryRole},
};
use pegasus_ldap::{LdapDirectoryRequest as Request, LdapResultCode as Code, RequestId, dispatch};

struct Fixture {
    directory: Directory,
    admin: AccountName,
    alice: AccountName,
    bob: AccountName,
}

impl Fixture {
    fn new() -> Self {
        let admin = AccountName::parse("admin").unwrap();
        let alice = AccountName::parse("alice").unwrap();
        let bob = AccountName::parse("bob").unwrap();
        let mut directory = Directory::bootstrap_admin(admin.clone(), "Admin").unwrap();
        for (account, display_name) in [(&alice, "Alice"), (&bob, "Bob")] {
            assert_eq!(
                dispatch(
                    &mut directory,
                    RequestId(1),
                    Some(&admin),
                    account,
                    Request::Add(display_name),
                    |_| true,
                ),
                Ok(DirectoryResponse::Updated)
            );
        }
        Self {
            directory,
            admin,
            alice,
            bob,
        }
    }
}

#[test]
fn anonymous_unknown_and_member_requests_fail_closed() {
    let Fixture {
        mut directory,
        alice,
        bob,
        ..
    } = Fixture::new();
    let absent = AccountName::parse("absent").unwrap();
    for actor in [None, Some(&absent), Some(&alice)] {
        for target in [&bob, &absent] {
            assert_eq!(
                dispatch(
                    &mut directory,
                    RequestId(2),
                    actor,
                    target,
                    Request::SearchBase,
                    |event| {
                        assert_eq!(event.request_id, RequestId(2));
                        assert_eq!(event.actor, actor);
                        assert_eq!(event.target, target);
                        assert_eq!(event.action, DirectoryAction::Read);
                        assert_eq!(event.outcome, Err(DirectoryError::AccessDenied));
                        true
                    }
                ),
                Err(Code::InsufficientAccessRights)
            );
        }
    }
    for request in [
        Request::Add("Alice"),
        Request::ReplaceDisplayName("Other"),
        Request::Delete,
    ] {
        assert_eq!(
            dispatch(
                &mut directory,
                RequestId(3),
                Some(&alice),
                &alice,
                request,
                |_| true
            ),
            Err(Code::InsufficientAccessRights)
        );
    }
    assert_eq!(
        dispatch(
            &mut directory,
            RequestId(4),
            Some(&alice),
            &alice,
            Request::SearchBase,
            |_| true
        ),
        Ok(DirectoryResponse::Attribute("Alice".into()))
    );
}

#[test]
fn provisioned_reader_compares_across_accounts_and_revocation_applies_immediately() {
    let Fixture {
        mut directory,
        alice,
        bob,
        ..
    } = Fixture::new();
    directory
        .provision_role(&alice, DirectoryRole::Reader)
        .unwrap();
    for (value, expected) in [("Bob", true), ("bob", false)] {
        assert_eq!(
            dispatch(
                &mut directory,
                RequestId(5),
                Some(&alice),
                &bob,
                Request::CompareDisplayName(value),
                |_| true
            ),
            Ok(DirectoryResponse::Compared(expected))
        );
    }
    assert_eq!(
        dispatch(
            &mut directory,
            RequestId(6),
            Some(&alice),
            &bob,
            Request::Delete,
            |_| true
        ),
        Err(Code::InsufficientAccessRights)
    );
    directory
        .provision_role(&alice, DirectoryRole::Member)
        .unwrap();
    assert_eq!(
        dispatch(
            &mut directory,
            RequestId(7),
            Some(&alice),
            &bob,
            Request::CompareDisplayName("Bob"),
            |_| true
        ),
        Err(Code::InsufficientAccessRights)
    );
}

#[test]
fn administrative_changes_validate_inputs_and_require_audit() {
    let Fixture {
        mut directory,
        admin,
        alice,
        bob,
    } = Fixture::new();
    let mut apply = |target: &AccountName, request, receipt| {
        dispatch(
            &mut directory,
            RequestId(8),
            Some(&admin),
            target,
            request,
            |_| receipt,
        )
    };
    assert_eq!(
        apply(&alice, Request::Add("Duplicate"), true),
        Err(Code::EntryAlreadyExists)
    );
    assert_eq!(
        apply(&admin, Request::Delete, true),
        Err(Code::InsufficientAccessRights)
    );
    assert_eq!(
        apply(&alice, Request::ReplaceDisplayName("bad\nvalue"), true),
        Err(Code::InvalidAttributeSyntax)
    );
    assert_eq!(
        apply(&alice, Request::ReplaceDisplayName("New"), false),
        Err(Code::Unavailable)
    );
    assert_eq!(
        apply(&alice, Request::SearchBase, false),
        Err(Code::Unavailable)
    );
    assert_eq!(
        apply(&alice, Request::SearchBase, true),
        Ok(DirectoryResponse::Attribute("Alice".into()))
    );
    assert_eq!(
        apply(&alice, Request::ReplaceDisplayName("New"), true),
        Ok(DirectoryResponse::Updated)
    );
    assert_eq!(
        apply(&alice, Request::CompareDisplayName("New"), true),
        Ok(DirectoryResponse::Compared(true))
    );
    assert_eq!(
        apply(&bob, Request::Delete, true),
        Ok(DirectoryResponse::Updated)
    );
    assert_eq!(
        apply(&bob, Request::SearchBase, true),
        Err(Code::NoSuchObject)
    );
}
