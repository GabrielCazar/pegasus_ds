use super::*;
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};

struct TestDatabase(PathBuf);

impl TestDatabase {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        loop {
            let suffix = NEXT.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir()
                .join(format!("pegasus-ds-test-{}-{suffix}", std::process::id()));
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(error) => panic!("diretório de teste: {error}"),
            }
        }
    }

    fn path(&self) -> PathBuf {
        self.0.join("directory.sqlite3")
    }
}

impl Drop for TestDatabase {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn name(value: &str) -> DirectoryName {
    DirectoryName::parse(value).unwrap()
}

fn request(actor: ObjectId) -> Request {
    Request::from_verified_transport(10, Some(actor))
}

fn created(output: Result<Output, Error>) -> ObjectId {
    match output.unwrap() {
        Output::Created(id) => id,
        _ => panic!("criação esperada"),
    }
}

#[cfg(unix)]
#[test]
fn database_open_rejects_symbolic_links() {
    let file = TestDatabase::new();
    let database = file.path();
    drop(Directory::open(&database).unwrap());
    let alias = file.0.join("alias.sqlite3");
    std::os::unix::fs::symlink(&database, &alias).unwrap();

    assert!(matches!(Directory::open(alias), Err(Error::Storage)));
    assert!(Directory::open(database).is_ok());
}

#[test]
fn lifecycle_persists_and_group_membership_never_grants_authority() {
    let file = TestDatabase::new();
    let mut directory = Directory::open(file.path()).unwrap();
    let root = directory.bootstrap(1, &name("Provisioner")).unwrap();
    let admin = request(root);
    let member = created(directory.execute(admin, Operation::CreateIdentity(&name("Alice"))));
    let group = created(directory.execute(admin, Operation::CreateGroup(&name("Operators"))));
    let attribute = AttributeValue::parse("Pesquisa").unwrap();
    directory
        .execute(
            admin,
            Operation::SetAttribute(member, AttributeKey::Department, Some(&attribute)),
        )
        .unwrap();
    let association = || Operation::SetMembership {
        group,
        identity: member,
        present: true,
    };
    directory.execute(admin, association()).unwrap();
    directory.execute(admin, association()).unwrap();
    directory
        .execute(
            admin,
            Operation::RenameIdentity(member, &name("alice-silva")),
        )
        .unwrap();
    directory
        .execute(admin, Operation::RenameGroup(group, &name("staff")))
        .unwrap();
    assert!(matches!(
        directory.execute(admin, Operation::CreateIdentity(&name("ALICE-SILVA"))),
        Err(Error::Conflict)
    ));
    assert!(matches!(
        directory.execute(request(member), Operation::ReadGroup(group)),
        Err(Error::Denied)
    ));
    assert!(matches!(
        directory.execute(request(member), Operation::ReadIdentity(root)),
        Err(Error::Denied)
    ));
    drop(directory);

    let mut reopened = Directory::open(file.path()).unwrap();
    let Output::Identity(profile) = reopened
        .execute(request(member), Operation::ReadIdentity(member))
        .unwrap()
    else {
        panic!("perfil esperado");
    };
    assert_eq!(profile.name.as_str(), "alice-silva");
    assert_eq!(profile.role, Role::Member);
    assert_eq!(profile.attributes[0].1.as_str(), "Pesquisa");
    let Output::Group(profile) = reopened
        .execute(admin, Operation::ReadGroup(group))
        .unwrap()
    else {
        panic!("grupo esperado");
    };
    assert_eq!(profile.name.as_str(), "staff");
    assert_eq!(profile.members, [member]);
    reopened
        .execute(admin, Operation::SetActive(member, false))
        .unwrap();
    assert!(matches!(
        reopened.execute(request(member), Operation::ReadIdentity(member)),
        Err(Error::Denied)
    ));
    reopened
        .execute(admin, Operation::SetActive(member, true))
        .unwrap();
    reopened
        .execute(
            admin,
            Operation::SetAttribute(member, AttributeKey::Department, None),
        )
        .unwrap();
    reopened
        .execute(admin, Operation::DeleteGroup(group))
        .unwrap();
    let next_group = created(reopened.execute(admin, Operation::CreateGroup(&name("staff"))));
    assert!(next_group.get() > group.get());
    let associations: i64 = reopened
        .connection
        .query_row("SELECT count(*) FROM memberships", [], |r| r.get(0))
        .unwrap();
    assert_eq!(associations, 0);
    let outcomes: Vec<String> = reopened
        .connection
        .prepare("SELECT outcome FROM audit WHERE outcome != 'committed' ORDER BY sequence")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(outcomes, ["rejected", "denied", "denied", "denied"]);
}

#[test]
fn audit_failure_rolls_back_write_and_does_not_disclose_read() {
    let file = TestDatabase::new();
    let mut directory = Directory::open(file.path()).unwrap();
    let root = directory.bootstrap(1, &name("root")).unwrap();
    assert!(matches!(
        directory.bootstrap(2, &name("other")),
        Err(Error::Conflict)
    ));
    assert!(matches!(
        directory.execute(
            Request::from_verified_transport(3, None),
            Operation::ReadIdentity(root)
        ),
        Err(Error::Denied)
    ));
    assert!(
        directory
            .connection
            .execute("DELETE FROM audit", [])
            .is_err()
    );
    assert!(
        directory
            .connection
            .execute("UPDATE audit SET reason = 'forged'", [])
            .is_err()
    );
    directory
        .connection
        .execute_batch(
            "CREATE TEMP TRIGGER reject_audit BEFORE INSERT ON audit
         BEGIN SELECT RAISE(ABORT, 'simulated audit failure'); END;",
        )
        .unwrap();
    assert!(matches!(
        directory.execute(request(root), Operation::CreateGroup(&name("rolled-back"))),
        Err(Error::Storage)
    ));
    assert!(matches!(
        directory.execute(request(root), Operation::ReadIdentity(root)),
        Err(Error::Storage)
    ));
    drop(directory);
    let directory = Directory::open(file.path()).unwrap();
    let groups: i64 = directory
        .connection
        .query_row("SELECT count(*) FROM groups", [], |r| r.get(0))
        .unwrap();
    let events: i64 = directory
        .connection
        .query_row("SELECT count(*) FROM audit", [], |r| r.get(0))
        .unwrap();
    assert_eq!((groups, events), (0, 3));
}

#[test]
fn migration_preserves_data_and_rolls_back_failed_ddl() {
    let file = TestDatabase::new();
    let connection = Connection::open(file.path()).unwrap();
    connection
        .pragma_update(None, "application_id", APPLICATION_ID)
        .unwrap();
    connection.pragma_update(None, "user_version", 1).unwrap();
    connection.execute_batch(MIGRATIONS[0]).unwrap();
    connection
        .execute(
            "INSERT INTO identities(name, operator) VALUES ('root', 1)",
            [],
        )
        .unwrap();
    // Obstacle after CREATE TABLE proves migration DDL is rolled back too.
    connection
        .execute_batch(
            "CREATE TRIGGER audit_no_update AFTER INSERT ON identities BEGIN SELECT 1; END;",
        )
        .unwrap();
    assert!(matches!(Directory::open(file.path()), Err(Error::Storage)));
    let version: i32 = connection
        .pragma_query_value(None, "user_version", |r| r.get(0))
        .unwrap();
    assert_eq!(version, 1);
    let has_audit: bool = connection
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name = 'audit')",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert!(!has_audit);
    connection
        .execute_batch("DROP TRIGGER audit_no_update")
        .unwrap();
    let mut upgraded = Directory::open(file.path()).unwrap();
    let root = ObjectId::new(1).unwrap();
    assert!(matches!(
        upgraded.execute(request(root), Operation::ReadIdentity(root)),
        Ok(Output::Identity(_))
    ));
    drop(upgraded);
    connection.pragma_update(None, "user_version", 3).unwrap();
    assert!(matches!(Directory::open(file.path()), Err(Error::Storage)));
}

#[test]
fn concurrent_provisioners_commit_exactly_one_operator() {
    let file = TestDatabase::new();
    let mut first = Directory::open(file.path()).unwrap();
    let mut second = Directory::open(file.path()).unwrap();
    let barrier = std::sync::Barrier::new(2);
    let results = std::thread::scope(|scope| {
        let start = &barrier;
        let worker = scope.spawn(move || {
            start.wait();
            first.bootstrap(1, &name("first"))
        });
        barrier.wait();
        let second = second.bootstrap(2, &name("second"));
        [worker.join().unwrap(), second]
    });
    assert_eq!(results.iter().filter(|result| result.is_ok()).count(), 1);
    assert!(results.contains(&Err(Error::Conflict)));
}
