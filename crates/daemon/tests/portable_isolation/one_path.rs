//! An outside seat's probe (h345), beside the six cases and outside their registry: it has no row, reports to no table
//! and counts in no line.
//!
//! Probes 6.5 to 6.7 bind one path in turn as a `directory` with no statement, which identifies nothing, so the two
//! checkouts are told apart by their workspace ids. Here the path is bound under the statement, where it is the
//! identity, as it is for every session of a plugin.

use super::harness::{Site, Who, ended, found, set};

/// One data root. Acme maps its checkout and writes a note. The checkout is moved away and a checkout of globex's
/// stands at its path, as where a host mounts each tenant's checkout at one path in turn, and globex maps the path.
/// Isolation requires that globex finds nothing of acme's, and that acme finds its note once its checkout holds the
/// path again. Rejects a build that names a project by its path alone: there globex's Find answers acme's note.
#[tokio::test]
async fn a_second_checkout_at_a_mapped_path_finds_nothing_of_the_first() {
    let one = Site::start().await;
    let project = one.project("app");
    let acme = Who::new("acme-app", "admin").mapped(&project);
    let globex = Who::new("globex-app", "admin").mapped(&project);
    let vault = "acme's app opens its vault at noon";
    let vault = one.write(&acme, "vault", vault).await;
    let (mut reader, handle) = one.bound(1, &acme).await;
    assert_eq!(found(&mut reader, &handle, "vault"), set(&[&vault]));
    ended(reader);

    let moved = project.with_file_name("app-moved");
    std::fs::rename(&project, &moved).expect("acme's checkout moves");
    std::fs::create_dir_all(project.join(".git")).expect("globex's checkout at the path");
    let (mut reader, handle) = one.bound(1, &globex).await;
    assert_eq!(
        found(&mut reader, &handle, "vault"),
        set(&[]),
        "globex's checkout at the path of acme's finds acme's note"
    );
    ended(reader);

    let aside = project.with_file_name("globex-moved");
    std::fs::rename(&project, aside).expect("globex's checkout moves");
    std::fs::rename(&moved, &project).expect("acme's checkout holds the path again");
    let (mut reader, handle) = one.bound(1, &acme).await;
    assert_eq!(found(&mut reader, &handle, "vault"), set(&[&vault]));
    ended(reader);
}
