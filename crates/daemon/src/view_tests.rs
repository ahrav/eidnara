//! What the daemon reads for a project in a view: a mount that follows no link, as a daemon under a user of its own has
//! the home of the person whom it serves. Each test mounts one, which needs root.

use std::sync::Mutex;

use kernel::applicability::{EvalBudget, snapshot_checkout};
use rustix::mount::{MountFlags, UnmountFlags};

use super::config::{ConfigCache, read_tier};
use super::kernel_routes::ProjectBinding;
use super::repository_identity::{MAX_ROOT_WALK_COMMITS, RepositoryIdentity, derive};
use super::*;

/// `top/home` is a mount of its own on the file system of `top/outside` beside it, as the product's is on that of the home.
struct View {
    top: PathBuf,
    _scratch: tempfile::TempDir,
}

impl View {
    /// A home that `fill` has put its files in. It is no view yet.
    fn of(fill: impl FnOnce(&Path, &Path)) -> Self {
        assert!(
            rustix::process::geteuid().is_root(),
            "this test mounts a view"
        );
        let scratch = tempfile::tempdir().unwrap();
        let top = scratch.path().canonicalize().unwrap();
        let view = Self {
            top,
            _scratch: scratch,
        };
        for folder in [view.home(), view.outside()] {
            std::fs::create_dir(folder).unwrap();
        }
        fill(&view.home(), &view.outside());
        rustix::mount::mount_bind(view.home(), view.home()).unwrap();
        view
    }

    fn home(&self) -> PathBuf {
        self.top.join("home")
    }

    fn outside(&self) -> PathBuf {
        self.top.join("outside")
    }

    /// Makes the home a view. Each test asks ahead of this as well, and so shows that the view alone changes its answer.
    fn seal(&self) {
        // `MS_NOSYMFOLLOW` of mount(2).
        let no_links = MountFlags::from_bits_retain(0x100);
        let flags = MountFlags::BIND | MountFlags::RDONLY | no_links;
        rustix::mount::mount_remount(self.home(), flags, "").unwrap();
    }
}

impl Drop for View {
    fn drop(&mut self) {
        let _ = rustix::mount::unmount(self.home(), UnmountFlags::DETACH);
    }
}

fn write(path: PathBuf, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// A root that is a link, or that lies behind one, is a project of its own name. It is not the one that the link leads
/// to, whose settings and memory the person may have no right to.
#[test]
#[ignore = "needs root: the continuous integration runs it in a step of its own"]
fn a_linked_root_in_a_view_is_not_the_project_behind_the_link() {
    let view = View::of(|home, outside| {
        std::fs::create_dir_all(outside.join("project")).unwrap();
        std::fs::create_dir(home.join("project")).unwrap();
        std::os::unix::fs::symlink(outside, home.join("link")).unwrap();
        std::os::unix::fs::symlink(outside.join("gone"), home.join("dangling")).unwrap();
    });
    let (home, outside) = (view.home(), view.outside());
    let linked = home.join("link").join("project");
    let missing = home.join("dangling").join("absent");
    let digest = |root: &Path| ProjectBinding::new(root).digest().to_owned();
    assert_eq!(digest(&linked), digest(&outside.join("project")));
    assert_eq!(lineage_root(&missing), outside.join("gone").join("absent"));
    view.seal();
    assert_eq!(ProjectBinding::new(&linked).root(), linked);
    assert_ne!(digest(&linked), digest(&outside.join("project")));
    assert_eq!(lineage_root(&missing), missing);
    // One project has one name, however its root is spelled.
    let own = home.join("project");
    assert_eq!(ProjectBinding::new(&own).root(), own);
    assert_eq!(digest(&home.join("./project/")), digest(&own));
}

/// The person's settings name a file by its words, which no mount option holds back.
#[test]
#[ignore = "needs root: the continuous integration runs it in a step of its own"]
fn settings_in_a_view_name_no_file_outside_one() {
    let text = "## Eidnara\n\nFrom a file.";
    for (named, is_outside) in [
        ("guide.md", false),
        ("../../notes/guide.md", false),
        ("../../../outside/guide.md", true),
        ("{outside}/guide.md", true),
    ] {
        let view = View::of(|home, outside| {
            let named = named.replace("{outside}", outside.to_str().unwrap());
            let settings = json!({ "prompt_surface": { "guidance_override_path": named } });
            let folder = home.join(".config").join("eidnara");
            write(folder.join("eidnara.jsonc"), &settings.to_string());
            for folder in [&folder, &home.join("notes"), outside] {
                write(folder.join("guide.md"), text);
            }
        });
        let home = view.home();
        let guidance = || {
            let tier = ConfigCache::default().user_tier(None, Some(home.as_os_str()));
            tier.prompt_surface_guidance_override.clone()
        };
        assert!(guidance().is_some(), "{named}");
        view.seal();
        assert_eq!(guidance().is_none(), is_outside, "{named}");
    }
}

/// A checkout above a view is not the one that holds a project in it, and its settings say nothing there.
#[test]
#[ignore = "needs root: the continuous integration runs it in a step of its own"]
fn a_project_in_a_view_lies_in_no_checkout_above_it() {
    let off = r#"{ "memory": { "enabled": false } }"#;
    let view = View::of(|home, _| {
        let top = home.parent().unwrap();
        for checkout in [top, &home.join("held")] {
            std::fs::create_dir_all(checkout.join(".git")).unwrap();
            write(checkout.join(".eidnara").join("eidnara.jsonc"), off);
        }
        for project in ["project", "held/project"] {
            std::fs::create_dir(home.join(project)).unwrap();
        }
    });
    let enabled = |project: &str| {
        let root = view.home().join(project);
        ConfigCache::effective_for_project(&Mutex::default(), &read_tier, &root).memory_enabled
    };
    assert_eq!([enabled("project"), enabled("held/project")], [false; 2]);
    view.seal();
    assert_eq!([enabled("project"), enabled("held/project")], [true, false]);
}

/// Git's own files name directories by their words. A repository that is read from one outside the view is none.
#[test]
#[ignore = "needs root: the continuous integration runs it in a step of its own"]
fn a_repository_in_a_view_is_read_from_nothing_outside_it() {
    let git = |at: &Path, arguments: &[&str]| {
        let mut git = std::process::Command::new("git");
        let named = ["user.name=t", "user.email=t@t", "commit.gpgsign=false"];
        for setting in named {
            git.args(["-c", setting]);
        }
        let done = git.arg("-C").arg(at).args(arguments).output().unwrap();
        assert!(done.status.success(), "{arguments:?}: {done:?}");
    };
    let commit = |at: &Path| {
        std::fs::create_dir_all(at).unwrap();
        git(at, &["init", "-q"]);
        git(at, &["commit", "-q", "--allow-empty", "-m", "first"]);
    };
    let pointers = ["pointer", "common", "alternate", "worktree", "above"];
    let view = View::of(|home, outside| {
        let text = |path: PathBuf| path.to_str().unwrap().to_owned();
        for repository in [outside, home.parent().unwrap(), &home.join("own")] {
            commit(repository);
        }
        write(
            home.join("pointer/.git"),
            &format!("gitdir: {}\n", text(outside.join(".git"))),
        );
        write(
            home.join("inside/.git"),
            &format!("gitdir: {}\n", text(home.join("own/.git"))),
        );
        for name in ["common", "alternate", "worktree"] {
            commit(&home.join(name));
        }
        write(
            home.join("common/.git/commondir"),
            &text(outside.join(".git")),
        );
        let alternates = home.join("alternate/.git/objects/info/alternates");
        write(alternates, &text(outside.join(".git/objects")));
        git(
            &home.join("worktree"),
            &["config", "core.worktree", outside.to_str().unwrap()],
        );
        std::fs::create_dir(home.join("above")).unwrap();
    });
    let bound = std::num::NonZeroU64::new(1 << 20).unwrap();
    let is_read = |name: &str| {
        let root = view.home().join(name);
        let identity = derive(&root, &EvalBudget::unbounded(), MAX_ROOT_WALK_COMMITS).unwrap();
        // A root without a `.git` of its own has no repository for the two others.
        let others = git_sources::open(&root, bound).is_ok() || name == "above";
        let snapshot =
            snapshot_checkout(&root, &EvalBudget::unbounded()).is_ok() || name == "above";
        [identity != RepositoryIdentity::Fallback, others, snapshot]
    };
    for name in pointers.iter().chain(&["inside", "own"]) {
        assert_eq!(is_read(name), [true; 3], "{name} ahead of the view");
    }
    view.seal();
    for name in ["inside", "own"] {
        assert_eq!(is_read(name), [true; 3], "{name}");
    }
    for name in pointers {
        assert_eq!(
            is_read(name),
            [false, name == "above", name == "above"],
            "{name}"
        );
    }
}
