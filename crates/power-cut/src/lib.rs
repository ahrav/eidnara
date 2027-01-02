//! The states a power cut may leave of a store's files, built from one traced run.
//!
//! A process that ends keeps every byte it wrote, because the page cache outlives it. A power cut keeps what a sync
//! call reached and may lose the rest, a file at a time and a directory at a time. The method is the one of ALICE
//! (Pillai et al., OSDI 2014) and of SQLite's crash tests: record the file operations of one run, rebuild from the
//! record the states a cut may leave, and start the store on each.
//!
//! A test file gives two child roles of its own binary and calls [`check_the_states`]. The run role works on the
//! store under [`root`] and calls [`acknowledge`] with each line it has been answered. It runs once, under `strace`.
//! The states, for a cut behind each operation the trace records:
//!
//! - `kill`: every operation so far stands, as behind the end of the process.
//! - `bytes`: as `kill`, and one file holds the bytes of its own last sync alone, none where it has had no sync,
//!   while its name stands. A file system that allocates late leaves such a file.
//! - `names`: as `kill`, and no name made, moved or removed since the last sync call on any file stands. A journal
//!   that orders its metadata commits it at a sync of any file, so this is the least it loses.
//! - `dir`: as `kill`, and one directory holds the names of its own last sync alone, which is what POSIX promises.
//! - `unsynced`: nothing stands that no sync of its own file or directory reached.
//!
//! The check role runs on a copy of each distinct state: it reads [`acknowledged`], the lines the run had been
//! answered before that cut, opens the store under [`root`], and gives [`answer`] what the store fails to do.
//!
//! What a pass leaves open: a write that lands in part, a write at an offset that a read moved, the unsynced writes
//! of one file landing out of order, two
//! files losing bytes in one cut short of `unsynced`, and any path the run does not take. `names` takes a sync of
//! data alone for a commit of the journal, which a file system need not make. No state loses a change of mode, and a
//! rename between two directories is kept or lost whole. What one thread does while another's sync runs counts as
//! synced. The record follows the run role and each process it starts, by the descriptors each inherits at its start.
//! A traced call that the record does not model, or on a descriptor that reached a process another way, fails the test;
//! a name made by a call outside the traced ones, as a socket's `bind` makes it, stands in no state and no count. A
//! file written through a mapping, as SQLite's shared-memory file is, holds none of those bytes in a state.
//!
//! The harness needs `strace` on the `PATH` with leave to trace a child of its own. `EIDNARA_TEST_POWER_CUT_REPORT`
//! names a file for the table, with one line for each state in a second file beside it;
//! `EIDNARA_TEST_POWER_CUT_KEEP` names a directory that keeps the trace and the tree of each distinct state the
//! store fails behind, with the lines acknowledged before it and the answer. With either, run one test by its name. A
//! record too long to check whole is thinned to the states behind every n-th operation and each answer: a test gives
//! [`check_the_states`] its own n, and `EIDNARA_TEST_POWER_CUT_EVERY=n` stands in its place.

#![cfg(target_os = "linux")]
#![forbid(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::hash::{Hash as _, Hasher as _};
use std::io::Write as _;
use std::os::unix::fs::{DirBuilderExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

const ROOT_ENV: &str = "EIDNARA_TEST_POWER_CUT_ROOT";
const ACKS_ENV: &str = "EIDNARA_TEST_POWER_CUT_ACKS";
const VERDICT_ENV: &str = "EIDNARA_TEST_POWER_CUT_VERDICT";
const REPORT_ENV: &str = "EIDNARA_TEST_POWER_CUT_REPORT";
const KEEP_ENV: &str = "EIDNARA_TEST_POWER_CUT_KEEP";
const EVERY_ENV: &str = "EIDNARA_TEST_POWER_CUT_EVERY";

fn path_of(name: &str) -> PathBuf {
    PathBuf::from(std::env::var_os(name).unwrap_or_else(|| panic!("{name} is unset")))
}

/// In either role: the directory the store under test stands in. Its parent is a directory of the harness.
pub fn root() -> PathBuf {
    path_of(ROOT_ENV)
}

/// In the run role: one line the run has been answered, a word and the fields behind it. It is a write to a file
/// outside the root, which the trace records in its place among the store's operations.
pub fn acknowledge(line: &str) {
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path_of(ACKS_ENV))
        .expect("the file of acknowledgements");
    file.write_all(format!("{line}\n").as_bytes())
        .expect("an acknowledgement");
}

/// In the check role: the lines the run had been answered before the cut.
pub fn acknowledged() -> String {
    std::fs::read_to_string(path_of(ACKS_ENV)).expect("the acknowledged lines")
}

/// The acknowledged lines that start with `word`, each as the two fields behind it.
pub fn answered<'a>(
    acknowledged: &'a str,
    word: &'a str,
) -> impl Iterator<Item = (&'a str, &'a str)> {
    acknowledged
        .lines()
        .filter_map(move |line| line.strip_prefix(word)?.strip_prefix(' ')?.split_once(' '))
}

/// In the check role: what the store fails to do behind the cut, one line for each fault; none is a pass.
pub fn answer(mut faults: Vec<String>) {
    if faults.is_empty() {
        faults.push("OK".to_owned());
    }
    std::fs::write(path_of(VERDICT_ENV), faults.join("\n")).expect("the answer");
}

/// A directory of the harness under the temporary directory, removed when the value drops.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let named = format!("power-cut-{}-{name}", std::process::id());
        let path = (0..100)
            .map(|turn| std::env::temp_dir().join(format!("{named}{turn}")))
            .find(|path| {
                let made = std::fs::DirBuilder::new().mode(0o700).create(path);
                !made.is_err_and(|error| error.kind() == std::io::ErrorKind::AlreadyExists)
            })
            .expect("a scratch name that is free");
        Self(std::fs::canonicalize(&path).expect("the scratch directory's path"))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

type Ino = usize;

/// One recorded operation on the files under the scratch directory, by the inodes the record numbers.
#[derive(Clone, Debug)]
enum Op {
    Mkdir {
        dir: Ino,
        name: String,
        ino: Ino,
        mode: u32,
    },
    Create {
        dir: Ino,
        name: String,
        ino: Ino,
        mode: u32,
    },
    Link {
        dir: Ino,
        name: String,
        ino: Ino,
    },
    Rename {
        from_dir: Ino,
        from: String,
        to_dir: Ino,
        to: String,
        ino: Ino,
    },
    Unlink {
        dir: Ino,
        name: String,
    },
    Write {
        ino: Ino,
        offset: u64,
        data: Vec<u8>,
    },
    Truncate {
        ino: Ino,
        size: u64,
    },
    Mode {
        ino: Ino,
        mode: u32,
    },
    Sync {
        ino: Ino,
    },
    Ack(String),
}

/// Splits one finished call of the trace into its name, its arguments and what follows its ` = `.
fn call(line: &str) -> Option<(&str, Vec<&str>, &str)> {
    let open = line.find('(')?;
    let (mut depth, mut quoted, mut start) = (0_usize, false, open + 1);
    let mut args = Vec::new();
    for (at, byte) in line.bytes().enumerate().skip(open + 1) {
        match byte {
            b'"' => quoted = !quoted,
            _ if quoted => {}
            b'(' | b'[' | b'{' | b'<' => depth += 1,
            b']' | b'}' | b'>' => depth = depth.saturating_sub(1),
            b')' if depth > 0 => depth -= 1,
            b')' => {
                if start < at {
                    args.push(line[start..at].trim());
                }
                let result = line[at + 1..].trim_start().strip_prefix('=')?.trim();
                return Some((&line[..open], args, result));
            }
            b',' if depth == 0 => {
                args.push(line[start..at].trim());
                start = at + 1;
            }
            _ => {}
        }
    }
    None
}

/// The bytes of a quoted argument or of a descriptor's path, where the trace writes each as `\x41`.
fn bytes_of(text: &str) -> Vec<u8> {
    let (raw, mut out, mut at) = (text.as_bytes(), Vec::new(), 0);
    while at < raw.len() {
        if raw[at] == b'\\' && raw.get(at + 1) == Some(&b'x') && at + 3 < raw.len() {
            out.push(u8::from_str_radix(&text[at + 2..at + 4], 16).expect("two hex digits"));
            at += 4;
        } else {
            out.push(raw[at]);
            at += 1;
        }
    }
    out
}

/// The bytes of every quoted run of an argument: one string, or the buffers of a vector of them.
fn quoted(arg: &str) -> Vec<u8> {
    arg.split('"')
        .skip(1)
        .step_by(2)
        .flat_map(bytes_of)
        .collect()
}

fn text(arg: &str) -> String {
    String::from_utf8_lossy(&quoted(arg)).into_owned()
}

/// A descriptor argument, `7<\x2f...>` or `AT_FDCWD<\x2f...>`: its number, and the path the trace gives it.
fn descriptor(arg: &str) -> (Option<i64>, String) {
    let (number, path) = arg.split_once('<').unwrap_or((arg, ""));
    let path = path.strip_suffix('>').unwrap_or(path);
    (
        number.parse().ok(),
        String::from_utf8_lossy(&bytes_of(path)).into_owned(),
    )
}

fn leading_number(result: &str) -> Option<u64> {
    let digits = result.split(|c: char| !c.is_ascii_digit()).next()?;
    digits.parse().ok()
}

fn octal(arg: &str) -> u32 {
    u32::from_str_radix(arg.trim_start_matches("0o").trim_start_matches('0'), 8).unwrap_or(0)
}

/// `name` read from the directory `base`, with `.` and `..` taken out by their letters.
fn join(base: &str, name: &str) -> String {
    let mut parts: Vec<&str> = if name.starts_with('/') {
        Vec::new()
    } else {
        base.split('/').filter(|part| !part.is_empty()).collect()
    };
    for part in name.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            part => parts.push(part),
        }
    }
    format!("/{}", parts.join("/"))
}

#[derive(Clone, Copy)]
enum Handle {
    Acks,
    File {
        ino: Ino,
        position: usize,
        append: bool,
    },
}

/// The record of one traced run: its operations with the trace line of each, and what the inodes are.
struct Record {
    ops: Vec<(Op, usize)>,
    is_dir: Vec<bool>,
    /// The path under the scratch directory at which each inode was first seen, for the report.
    seen_at: Vec<String>,
    /// Calls of the trace the record does not model, by name.
    unread: BTreeMap<String, usize>,
}

/// Reads the trace's calls in their order into a [`Record`].
struct Reader<'a> {
    scratch: &'a str,
    acks: &'a str,
    umask: u32,
    live: HashMap<String, Ino>,
    sizes: Vec<u64>,
    /// The descriptors of the process whose call is being read.
    handles: HashMap<i64, Handle>,
    /// The offset of each open, which the descriptors copied from one another share.
    positions: Vec<u64>,
    /// The descriptor tables of the other processes, and which table each process id reads.
    parked: Vec<HashMap<i64, Handle>>,
    current: usize,
    table_of: HashMap<String, usize>,
    line: usize,
    record: Record,
}

impl Reader<'_> {
    fn inode(&mut self, dir: bool, path: &str) -> Ino {
        self.sizes.push(0);
        self.record.is_dir.push(dir);
        let under = path.strip_prefix(self.scratch).unwrap_or(path);
        self.record.seen_at.push(under.to_owned());
        self.sizes.len() - 1
    }

    fn push(&mut self, op: Op) {
        self.record.ops.push((op, self.line));
    }

    fn skip(&mut self, what: &str) {
        *self.record.unread.entry(what.to_owned()).or_default() += 1;
    }

    fn inside(&self, path: &str) -> bool {
        path.strip_prefix(self.scratch)
            .is_some_and(|rest| rest.starts_with('/'))
    }

    /// Whether the path the trace gives a descriptor is one a file of the record can stand at: below the scratch
    /// directory, or that directory itself, whose sync holds the names made in it.
    fn held_at(&self, path: &str) -> bool {
        self.inside(path) || path == self.scratch
    }

    /// The directory's inode and the last name of a path whose directory the record holds.
    fn slot(&self, path: &str) -> Option<(Ino, String)> {
        let (dir, name) = path.rsplit_once('/')?;
        Some((*self.live.get(dir)?, name.to_owned()))
    }

    /// The file behind a descriptor argument. A number that an untraced call has since given to something else,
    /// which the path beside it shows, holds no file of the record.
    fn file(&mut self, descriptor_arg: &str) -> Option<Ino> {
        let (fd, path) = descriptor(descriptor_arg);
        match self.handles.get(&fd?) {
            Some(Handle::File { ino, .. }) if self.held_at(&path) => Some(*ino),
            Some(Handle::File { .. }) => None,
            _ => {
                if self.inside(&path) {
                    self.skip("a call on a descriptor the record does not hold");
                }
                None
            }
        }
    }

    /// Gives the process `child` its descriptors: the table of `parent` itself where the two share it, as threads
    /// do, and a copy of it otherwise.
    fn adopt(&mut self, child: &str, parent: &str, shares: bool) {
        let from = self.table_of.get(parent).copied().unwrap_or(self.current);
        let table = if shares {
            from
        } else {
            let copy = if from == self.current {
                self.handles.clone()
            } else {
                self.parked[from].clone()
            };
            self.parked.push(copy);
            self.parked.len() - 1
        };
        self.table_of.insert(child.to_owned(), table);
    }

    /// Makes the descriptors of the process `pid` the ones the next call is read with.
    fn enter(&mut self, pid: &str) {
        let table = match self.table_of.get(pid) {
            Some(table) => *table,
            None => {
                if !self.table_of.is_empty() {
                    self.skip("a process of no parent the record knows");
                    self.parked.push(HashMap::new());
                }
                let table = self.parked.len() - 1;
                self.table_of.insert(pid.to_owned(), table);
                table
            }
        };
        if table != self.current {
            std::mem::swap(&mut self.handles, &mut self.parked[self.current]);
            std::mem::swap(&mut self.handles, &mut self.parked[table]);
            self.current = table;
        }
    }

    fn open(&mut self, path: &str, flags: &str, mode: u32, result: &str) {
        let Some(fd) = leading_number(result).and_then(|fd| i64::try_from(fd).ok()) else {
            return;
        };
        self.handles.remove(&fd);
        if path == self.acks {
            self.handles.insert(fd, Handle::Acks);
            return;
        }
        if !self.inside(path) && path != self.scratch {
            return;
        }
        let ino = if flags.contains("TMPFILE") {
            let ino = self.inode(false, &format!("{path}/(unnamed)"));
            self.push(Op::Mode {
                ino,
                mode: mode & !self.umask,
            });
            ino
        } else if let Some(&ino) = self.live.get(path) {
            if flags.contains("O_TRUNC") && !self.record.is_dir[ino] && self.sizes[ino] > 0 {
                self.sizes[ino] = 0;
                self.push(Op::Truncate { ino, size: 0 });
            }
            ino
        } else if flags.contains("O_CREAT") {
            let Some((dir, name)) = self.slot(path) else {
                return self.skip("a create whose directory the record does not hold");
            };
            let ino = self.inode(false, path);
            self.live.insert(path.to_owned(), ino);
            self.push(Op::Create {
                dir,
                name,
                ino,
                mode: mode & !self.umask,
            });
            ino
        } else {
            return self.skip("an open of a path the record does not hold");
        };
        let append = flags.contains("O_APPEND");
        self.positions.push(0);
        self.handles.insert(
            fd,
            Handle::File {
                ino,
                position: self.positions.len() - 1,
                append,
            },
        );
    }

    fn write(&mut self, name: &str, args: &[&str], result: &str) {
        let (fd, path) = descriptor(args[0]);
        let (Some(fd), Some(written)) = (fd, leading_number(result)) else {
            return;
        };
        let held = match self.handles.get(&fd).copied() {
            Some(Handle::Acks) if path == self.acks => Some(Handle::Acks),
            Some(handle @ Handle::File { .. }) if self.held_at(&path) => Some(handle),
            _ => None,
        };
        if held.is_none() {
            if self.inside(&path) || path == self.acks {
                self.skip("a write on a descriptor the record does not hold");
            }
            return;
        }
        let mut data = quoted(args[1]);
        let length = usize::try_from(written).expect("a length");
        assert!(
            data.len() >= length,
            "trace line {}: the trace cut a write's bytes",
            self.line
        );
        data.truncate(length);
        match held {
            Some(Handle::Acks) => {
                for line in String::from_utf8_lossy(&data).lines() {
                    self.push(Op::Ack(line.to_owned()));
                }
            }
            Some(Handle::File {
                ino,
                position,
                append,
            }) => {
                let positioned = name.starts_with('p');
                let offset = match (positioned, append) {
                    (true, _) => args[3].parse().expect("an offset"),
                    (false, true) => self.sizes[ino],
                    (false, false) => self.positions[position],
                };
                if !positioned {
                    self.positions[position] = offset + written;
                }
                self.sizes[ino] = self.sizes[ino].max(offset + written);
                self.push(Op::Write { ino, offset, data });
            }
            None => {}
        }
    }

    /// Reads a `copy_file_range` between two files of the record as one write to the target: of the bytes that the
    /// record's calls left in the source, and of zeros where the source holds bytes that no traced call wrote, as a
    /// file written through a mapping does. A copy at a stated offset, or on a descriptor the record does not hold,
    /// is not read.
    fn copy(&mut self, args: &[&str], result: &str) {
        let (from, from_path) = descriptor(args[0]);
        let (to, to_path) = descriptor(args[2]);
        let Some(copied) = leading_number(result) else {
            return;
        };
        let handles = (
            from.and_then(|fd| self.handles.get(&fd).copied()),
            to.and_then(|fd| self.handles.get(&fd).copied()),
        );
        let (
            Some(Handle::File {
                ino: source,
                position: read_at,
                ..
            }),
            Some(Handle::File {
                ino,
                position,
                append,
            }),
        ) = handles
        else {
            if self.inside(&to_path) {
                self.skip("copy_file_range on a descriptor the record does not hold");
            }
            return;
        };
        if !self.held_at(&from_path) || !self.held_at(&to_path) {
            return self.skip("copy_file_range across the scratch directory's edge");
        }
        if args[1] != "NULL" || args[3] != "NULL" {
            return self.skip("copy_file_range at a stated offset");
        }
        let start = self.positions[read_at];
        self.positions[read_at] = start + copied;
        if copied == 0 {
            return;
        }
        let mut held: Vec<u8> = Vec::new();
        for (op, _) in &self.record.ops {
            match op {
                Op::Write { ino, offset, data } if *ino == source => {
                    let at = usize::try_from(*offset).expect("an offset");
                    if held.len() < at + data.len() {
                        held.resize(at + data.len(), 0);
                    }
                    held[at..at + data.len()].copy_from_slice(data);
                }
                Op::Truncate { ino, size } if *ino == source => {
                    held.resize(usize::try_from(*size).expect("a size"), 0);
                }
                _ => {}
            }
        }
        let start = usize::try_from(start).expect("an offset");
        let mut data = vec![0; usize::try_from(copied).expect("a length")];
        let known = held.get(start..).unwrap_or(&[]);
        let known = &known[..known.len().min(data.len())];
        data[..known.len()].copy_from_slice(known);
        let offset = if append {
            self.sizes[ino]
        } else {
            self.positions[position]
        };
        self.positions[position] = offset + copied;
        self.sizes[ino] = self.sizes[ino].max(offset + copied);
        self.push(Op::Write { ino, offset, data });
    }

    fn mkdir(&mut self, path: &str, mode: u32) {
        if !self.inside(path) {
            return;
        }
        let Some((dir, name)) = self.slot(path) else {
            return self.skip("a directory made where the record holds none");
        };
        let ino = self.inode(true, path);
        self.live.insert(path.to_owned(), ino);
        self.push(Op::Mkdir {
            dir,
            name,
            ino,
            mode: mode & !self.umask,
        });
    }

    fn rename(&mut self, old: &str, new: &str) {
        if !self.inside(old) && !self.inside(new) {
            return;
        }
        let (Some((from_dir, from)), Some((to_dir, to))) = (self.slot(old), self.slot(new)) else {
            return self.skip("a rename whose directories the record does not hold");
        };
        let Some(ino) = self.live.remove(old) else {
            return self.skip("a rename of a path the record does not hold");
        };
        if self.record.is_dir[ino] {
            let below = format!("{old}/");
            let moved: Vec<String> = self
                .live
                .keys()
                .filter(|path| path.starts_with(&below))
                .cloned()
                .collect();
            for path in moved {
                let child = self.live.remove(&path).expect("a held path");
                self.live
                    .insert(format!("{new}/{}", &path[below.len()..]), child);
            }
        }
        self.live.insert(new.to_owned(), ino);
        self.push(Op::Rename {
            from_dir,
            from,
            to_dir,
            to,
            ino,
        });
    }

    fn link(&mut self, ino: Option<Ino>, new: &str) {
        let (Some(ino), Some((dir, name))) = (ino, self.slot(new)) else {
            return self.skip("a link the record does not hold");
        };
        self.live.insert(new.to_owned(), ino);
        self.push(Op::Link { dir, name, ino });
    }

    fn unlink(&mut self, path: &str) {
        if let (Some(_), Some((dir, name))) = (self.live.remove(path), self.slot(path)) {
            self.push(Op::Unlink { dir, name });
        }
    }

    /// Reads one call that succeeded.
    fn read(&mut self, name: &str, args: &[&str], result: &str) {
        let at = |dir: usize, path: usize| join(&descriptor(args[dir]).1, &text(args[path]));
        let whole = |path: usize| join("/", &text(args[path]));
        let mode = |arg: usize| args.get(arg).map_or(0, |mode| octal(mode));
        match name {
            "openat" => self.open(&at(0, 1), args[2], mode(3), result),
            "openat2" => {
                let stated = args[2].split("mode=").nth(1).unwrap_or("0");
                let stated = stated
                    .split(|c: char| !c.is_ascii_digit())
                    .next()
                    .unwrap_or("0");
                self.open(&at(0, 1), args[2], octal(stated), result);
            }
            "open" => self.open(&whole(0), args[1], mode(2), result),
            "creat" => self.open(&whole(0), "O_CREAT|O_TRUNC", mode(1), result),
            "write" | "pwrite64" | "writev" | "pwritev" | "pwritev2" => {
                self.write(name, args, result);
            }
            "copy_file_range" => self.copy(args, result),
            "lseek" => {
                let moved = (descriptor(args[0]).0, leading_number(result));
                if let (Some(fd), Some(to)) = moved
                    && let Some(Handle::File { position, .. }) = self.handles.get(&fd)
                {
                    self.positions[*position] = to;
                }
            }
            "ftruncate" => {
                if let Some(ino) = self.file(args[0]) {
                    let size = args[1].parse().expect("a size");
                    self.sizes[ino] = size;
                    self.push(Op::Truncate { ino, size });
                }
            }
            "fallocate" => {
                if let Some(ino) = self.file(args[0]) {
                    let end = args[2].parse::<u64>().expect("an offset")
                        + args[3].parse::<u64>().expect("a length");
                    if args[1] != "0" {
                        self.skip("fallocate with a mode");
                    } else if end > self.sizes[ino] {
                        self.sizes[ino] = end;
                        self.push(Op::Truncate { ino, size: end });
                    }
                }
            }
            "fsync" | "fdatasync" => {
                if let Some(ino) = self.file(args[0]) {
                    self.push(Op::Sync { ino });
                }
            }
            "close" => {
                if let Some(fd) = descriptor(args[0]).0 {
                    self.handles.remove(&fd);
                }
            }
            "dup" | "dup2" | "dup3" | "fcntl" => {
                if name == "fcntl" && !args[1].starts_with("F_DUPFD") {
                    return;
                }
                let copy = leading_number(result).and_then(|fd| i64::try_from(fd).ok());
                if let (Some(fd), Some(copy)) = (descriptor(args[0]).0, copy)
                    && let Some(handle) = self.handles.get(&fd).copied()
                {
                    self.handles.insert(copy, handle);
                }
            }
            "mkdirat" => self.mkdir(&at(0, 1), mode(2)),
            "mkdir" => self.mkdir(&whole(0), mode(1)),
            "renameat" | "renameat2" => {
                let exchanged = args.get(4).is_some_and(|flags| flags.contains("EXCHANGE"));
                assert!(
                    !exchanged,
                    "trace line {}: an exchange of two names",
                    self.line
                );
                self.rename(&at(0, 1), &at(2, 3));
            }
            "rename" => self.rename(&whole(0), &whole(1)),
            "linkat" => {
                let old = text(args[1]);
                let ino = if let Some(fd) = old.strip_prefix("/proc/self/fd/") {
                    match fd.parse().ok().and_then(|fd: i64| self.handles.get(&fd)) {
                        Some(Handle::File { ino, .. }) => Some(*ino),
                        _ => None,
                    }
                } else if old.is_empty() {
                    self.file(args[0])
                } else {
                    self.live.get(&at(0, 1)).copied()
                };
                self.link(ino, &at(2, 3));
            }
            "link" => {
                let ino = self.live.get(&whole(0)).copied();
                self.link(ino, &whole(1));
            }
            "unlinkat" => self.unlink(&at(0, 1)),
            "unlink" | "rmdir" => self.unlink(&whole(0)),
            "fchmod" => {
                if let Some(ino) = self.file(args[0]) {
                    self.push(Op::Mode { ino, mode: mode(1) });
                }
            }
            "chmod" | "fchmodat" => {
                let (path, mode) = if name == "chmod" {
                    (whole(0), mode(1))
                } else {
                    (at(0, 1), mode(2))
                };
                if let Some(&ino) = self.live.get(&path) {
                    self.push(Op::Mode { ino, mode });
                }
            }
            other => self.skip(other),
        }
    }
}

/// The calls the trace keeps: every one that makes, moves, removes, fills, cuts or syncs a file, and every one
/// that starts a process or a thread.
const TRACED: &str = "trace=open,openat,openat2,creat,write,pwrite64,writev,pwritev,pwritev2,lseek,ftruncate,\
    truncate,fallocate,fsync,fdatasync,sync,syncfs,sync_file_range,msync,close,dup,dup2,dup3,fcntl,mkdir,mkdirat,\
    rename,renameat,renameat2,link,linkat,symlink,symlinkat,unlink,unlinkat,rmdir,chmod,fchmod,fchmodat,\
    copy_file_range,sendfile,clone,clone3,fork,vfork";

/// Runs the first child role under `strace` with its root at `scratch/store`, and reads the trace.
fn record_a_run(run_role: &str, scratch: &Path, outside: &Path) -> Record {
    let (trace, acks) = (outside.join("trace"), outside.join("acks"));
    let status = Command::new("strace")
        .args([
            "-f",
            "-y",
            "-xx",
            "-qq",
            "-s",
            "33554432",
            "-e",
            "signal=none",
            "-e",
            TRACED,
        ])
        .arg("-o")
        .arg(&trace)
        .arg(std::env::current_exe().expect("this binary"))
        .args(["--ignored", "--exact", run_role])
        .env(ROOT_ENV, scratch.join("store"))
        .env(ACKS_ENV, &acks)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .expect("the test needs `strace` on the PATH");
    assert!(status.success(), "the run under `strace`: {status:?}");
    let status = std::fs::read_to_string("/proc/self/status").expect("this process's status");
    let umask = status
        .lines()
        .find_map(|line| line.strip_prefix("Umask:"))
        .map_or(0o022, |mask| octal(mask.trim()));
    let scratch = scratch.to_str().expect("a path of text");
    let mut reader = Reader {
        scratch,
        acks: acks.to_str().expect("a path of text"),
        umask,
        live: HashMap::from([(scratch.to_owned(), 0)]),
        sizes: vec![0],
        handles: HashMap::new(),
        positions: Vec::new(),
        parked: vec![HashMap::new()],
        current: 0,
        table_of: HashMap::new(),
        line: 0,
        record: Record {
            ops: Vec::new(),
            is_dir: vec![true],
            seen_at: vec!["(the root's parent)".to_owned()],
            unread: BTreeMap::new(),
        },
    };
    let trace = std::fs::read_to_string(&trace).expect("the trace");
    let mut unfinished: HashMap<&str, String> = HashMap::new();
    // The process that made each child, from the line that ends in the child's number.
    let makers: HashMap<&str, &str> = trace
        .lines()
        .filter(|line| line.contains("clone") || line.contains("fork"))
        .filter_map(|line| Some((line.rsplit_once(" = ")?.1, line.split_once(' ')?.0)))
        .collect();
    for (index, line) in trace.lines().enumerate() {
        let (pid, rest) = match line.split_once(char::is_whitespace) {
            Some((pid, rest)) if pid.bytes().all(|byte| byte.is_ascii_digit()) => {
                (pid, rest.trim_start())
            }
            _ => ("", line),
        };
        if rest.starts_with("+++") || rest.starts_with("---") {
            continue;
        }
        if let Some(head) = rest.strip_suffix("<unfinished ...>") {
            unfinished.insert(pid, head.to_owned());
            continue;
        }
        let whole = match rest
            .strip_prefix("<... ")
            .and_then(|rest| rest.split_once("resumed>"))
        {
            // The number is free ahead of the call's return, and another thread can hold it by then.
            Some(("close ", _)) => continue,
            Some((_, tail)) => unfinished.remove(pid).unwrap_or_default() + tail,
            None => rest.to_owned(),
        };
        let Some((name, args, result)) = call(&whole) else {
            panic!("trace line {}: no call in {:.200}", index + 1, whole);
        };
        reader.line = index + 1;
        // A child's first calls can stand in the trace ahead of the return of the call that made it.
        if !reader.table_of.contains_key(pid)
            && let Some(parent) = makers.get(pid)
            && let Some(head) = unfinished.get(parent)
        {
            reader.adopt(pid, parent, head.contains("CLONE_FILES"));
        }
        reader.enter(pid);
        if matches!(name, "clone" | "clone3" | "fork" | "vfork") {
            if let Some(child) = leading_number(result).filter(|child| *child > 0) {
                let child = child.to_string();
                if !reader.table_of.contains_key(&child) {
                    reader.adopt(&child, pid, whole.contains("CLONE_FILES"));
                }
            }
            continue;
        }
        if !result.starts_with('-') && !result.starts_with('?') {
            reader.read(name, &args, result);
        }
    }
    if let Ok(keep) = std::env::var(KEEP_ENV) {
        std::fs::create_dir_all(&keep).expect("the kept directory");
        std::fs::write(Path::new(&keep).join("trace"), &trace).expect("the kept trace");
    }
    reader.record
}

/// The files a state holds: names by directory, and each file's bytes and mode.
#[derive(Default)]
struct Tree {
    names: BTreeMap<(Ino, String), Ino>,
    bytes: HashMap<Ino, Vec<u8>>,
    modes: HashMap<Ino, u32>,
}

impl Tree {
    fn apply(&mut self, op: &Op) {
        match op {
            Op::Mkdir {
                dir,
                name,
                ino,
                mode,
            }
            | Op::Create {
                dir,
                name,
                ino,
                mode,
            } => {
                self.names.insert((*dir, name.clone()), *ino);
                self.modes.insert(*ino, *mode);
            }
            Op::Link { dir, name, ino } => {
                self.names.insert((*dir, name.clone()), *ino);
            }
            Op::Rename {
                from_dir,
                from,
                to_dir,
                to,
                ino,
            } => {
                self.names.remove(&(*from_dir, from.clone()));
                self.names.insert((*to_dir, to.clone()), *ino);
            }
            Op::Unlink { dir, name } => {
                self.names.remove(&(*dir, name.clone()));
            }
            Op::Write { ino, offset, data } => {
                let file = self.bytes.entry(*ino).or_default();
                let start = usize::try_from(*offset).expect("an offset");
                if file.len() < start + data.len() {
                    file.resize(start + data.len(), 0);
                }
                file[start..start + data.len()].copy_from_slice(data);
            }
            Op::Truncate { ino, size } => {
                let size = usize::try_from(*size).expect("a size");
                self.bytes.entry(*ino).or_default().resize(size, 0);
            }
            Op::Mode { ino, mode } => {
                self.modes.insert(*ino, *mode);
            }
            Op::Sync { .. } | Op::Ack(_) => {}
        }
    }

    fn entries(&self, dir: Ino) -> impl Iterator<Item = (&String, Ino)> {
        self.names
            .range((dir, String::new())..(dir + 1, String::new()))
            .map(|((_, name), ino)| (name, *ino))
    }

    /// One number for the tree below `dir` as a reader of it would see it.
    fn mark(&self, is_dir: &[bool], dir: Ino, hasher: &mut std::hash::DefaultHasher) {
        for (name, ino) in self.entries(dir) {
            (dir, name, ino, self.modes.get(&ino)).hash(hasher);
            if is_dir[ino] {
                self.mark(is_dir, ino, hasher);
            } else {
                self.bytes
                    .get(&ino)
                    .map_or(&[][..], Vec::as_slice)
                    .hash(hasher);
            }
        }
    }

    /// Writes the tree below `dir` to the directory `at`; a file under two names is one file there too.
    fn plant(&self, is_dir: &[bool], dir: Ino, at: &Path, planted: &mut HashMap<Ino, PathBuf>) {
        for (name, ino) in self.entries(dir) {
            let path = at.join(name);
            let mode = self.modes.get(&ino).copied().unwrap_or(0o600);
            if is_dir[ino] {
                std::fs::create_dir(&path).expect("a directory of the state");
                self.plant(is_dir, ino, &path, planted);
            } else if let Some(first) = planted.get(&ino) {
                std::fs::hard_link(first, &path).expect("a second name of the state");
                continue;
            } else {
                let bytes = self.bytes.get(&ino).map_or(&[][..], Vec::as_slice);
                std::fs::write(&path, bytes).expect("a file of the state");
                planted.insert(ino, path.clone());
            }
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode))
                .expect("a mode of the state");
        }
    }
}

/// One state: a cut behind the operation `behind`, with the operations `lost` taken out of what stands.
struct Cut {
    behind: usize,
    kind: &'static str,
    /// The file or the directory that loses, where the kind names one.
    of: Option<Ino>,
    lost: Vec<usize>,
    /// How many lines the run had been answered before the cut.
    acknowledged: usize,
}

const KINDS: [&str; 5] = ["kill", "bytes", "names", "dir", "unsynced"];

/// The states of the module's five kinds behind each operation of the record.
fn cuts(record: &Record) -> Vec<Cut> {
    let mut cuts = Vec::new();
    let mut bytes: BTreeMap<Ino, Vec<usize>> = BTreeMap::new();
    let mut names: BTreeMap<Ino, Vec<usize>> = BTreeMap::new();
    let mut since_any_sync: Vec<usize> = Vec::new();
    let mut acknowledged = 0;
    for (behind, (op, _)) in record.ops.iter().enumerate() {
        match op {
            Op::Write { ino, .. } | Op::Truncate { ino, .. } => {
                bytes.entry(*ino).or_default().push(behind);
            }
            Op::Mkdir { dir, .. }
            | Op::Create { dir, .. }
            | Op::Link { dir, .. }
            | Op::Unlink { dir, .. } => {
                names.entry(*dir).or_default().push(behind);
                since_any_sync.push(behind);
            }
            Op::Rename {
                from_dir, to_dir, ..
            } => {
                names.entry(*to_dir).or_default().push(behind);
                if from_dir != to_dir {
                    names.entry(*from_dir).or_default().push(behind);
                }
                since_any_sync.push(behind);
            }
            Op::Sync { ino } => {
                if record.is_dir[*ino] {
                    names.remove(ino);
                } else {
                    bytes.remove(ino);
                }
                since_any_sync.clear();
            }
            Op::Ack(_) => acknowledged += 1,
            Op::Mode { .. } => {}
        }
        let mut cut = |kind, of, lost: Vec<usize>| {
            cuts.push(Cut {
                behind,
                kind,
                of,
                lost,
                acknowledged,
            });
        };
        cut("kill", None, Vec::new());
        for (ino, lost) in &bytes {
            cut("bytes", Some(*ino), lost.clone());
        }
        if !since_any_sync.is_empty() {
            cut("names", None, since_any_sync.clone());
        }
        for (dir, lost) in &names {
            if *lost != since_any_sync {
                cut("dir", Some(*dir), lost.clone());
            }
        }
        if bytes.len() + names.len() > 1 {
            let mut lost: Vec<usize> = bytes
                .values()
                .chain(names.values())
                .flatten()
                .copied()
                .collect();
            lost.sort_unstable();
            lost.dedup();
            cut("unsynced", None, lost);
        }
    }
    cuts
}

fn tree_of(record: &Record, cut: &Cut) -> Tree {
    let mut tree = Tree::default();
    let mut lost = cut.lost.iter().peekable();
    for (index, (op, _)) in record.ops[..=cut.behind].iter().enumerate() {
        if lost.next_if_eq(&&index).is_none() {
            tree.apply(op);
        }
    }
    tree
}

/// One operation in the report's words.
fn told(record: &Record, op: &Op) -> String {
    let at = |ino: &Ino| record.seen_at[*ino].as_str();
    match op {
        Op::Mkdir { name, .. } => format!("mkdir {name}"),
        Op::Create { name, .. } => format!("create {name}"),
        Op::Link { name, ino, .. } => format!("link {name} to {}", at(ino)),
        Op::Rename { from, to, .. } => format!("rename {from} to {to}"),
        Op::Unlink { name, .. } => format!("unlink {name}"),
        Op::Write { ino, offset, data } => {
            format!("write {} bytes at {offset} of {}", data.len(), at(ino))
        }
        Op::Truncate { ino, size } => format!("cut {} to {size} bytes", at(ino)),
        Op::Mode { ino, mode } => format!("mode {mode:o} on {}", at(ino)),
        Op::Sync { ino } => format!("sync of {}", at(ino)),
        Op::Ack(line) => format!("answered: {:.24}", line),
    }
}

/// Plants the state under `work`, runs the second child role on it, and gives its answer.
fn answer_behind(
    check_role: &str,
    record: &Record,
    tree: &Tree,
    acknowledged: &str,
    work: &Path,
    label: &str,
) -> String {
    let state = work.join(label);
    std::fs::create_dir(&state).expect("the state's directory");
    tree.plant(&record.is_dir, 0, &state, &mut HashMap::new());
    let acks = work.join(format!("{label}.acks"));
    let verdict = work.join(format!("{label}.verdict"));
    std::fs::write(&acks, acknowledged).expect("the acknowledged lines");
    let mut child = Command::new(std::env::current_exe().expect("this binary"))
        .args(["--ignored", "--exact", check_role])
        .env(ROOT_ENV, state.join("store"))
        .env(ACKS_ENV, &acks)
        .env(VERDICT_ENV, &verdict)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("the check's process");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(300);
    let ended = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status.success()),
            Ok(None) if std::time::Instant::now() < deadline => {
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
        }
    };
    let said = std::fs::read_to_string(&verdict).unwrap_or_default();
    let said = said.replace(state.to_str().expect("a path of text"), "<state>");
    let answer = match ended {
        Some(true) if !said.is_empty() => said,
        Some(_) => format!("DIED: the check failed, or gave no answer\n{said}"),
        None => format!("HUNG: the check did not end in 300 s\n{said}"),
    };
    let _ = std::fs::remove_dir_all(&state);
    let _ = std::fs::remove_file(&acks);
    let _ = std::fs::remove_file(&verdict);
    if answer != "OK"
        && let Ok(keep) = std::env::var(KEEP_ENV)
    {
        let kept = Path::new(&keep).join(label);
        std::fs::create_dir_all(kept.join("state")).expect("the kept state");
        tree.plant(&record.is_dir, 0, &kept.join("state"), &mut HashMap::new());
        std::fs::write(kept.join("acknowledged"), acknowledged).expect("the kept lines");
        std::fs::write(kept.join("answer"), &answer).expect("the kept answer");
    }
    answer
}

/// The answer's lines without what differs from state to state: which commit, which artifact.
fn summary(answer: &str) -> String {
    let mut lines: Vec<String> = answer
        .lines()
        .map(|line| match line.split_once(' ') {
            Some((head @ ("LOST" | "NAMED"), rest)) => {
                format!("{head} {}", rest.split(' ').next().unwrap_or(""))
            }
            Some(("KEPT", _)) => line.split(", in ").next().unwrap_or(line).to_owned(),
            _ => line.to_owned(),
        })
        .collect();
    lines.dedup();
    lines.join("; ")
}

/// The faulty states of one kind, one loser and one answer: how many, their distinct trees, and the first of them.
type Group = (usize, BTreeSet<u64>, usize);

/// Records one run of the role `run_role`, checks each state a cut may leave with the role `check_role`, and fails
/// with the table where the store fails behind a state. The states are those behind every `every`-th operation, each
/// answer and the last, unless `EIDNARA_TEST_POWER_CUT_EVERY` names another number.
pub fn check_the_states(run_role: &str, check_role: &str, every: usize) {
    // The tests of one process share the names of the directories below, and each takes every CPU.
    static ALONE: Mutex<()> = Mutex::new(());
    let _alone = ALONE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let (scratch, outside) = (Scratch::new("store"), Scratch::new("harness"));
    let record = record_a_run(run_role, &scratch.0, &outside.0);
    assert!(
        record.unread.is_empty(),
        "the record lacks these calls, so its states tell nothing of them: {:?}",
        record.unread
    );
    // The report's counts say what was built.
    let every = std::env::var(EVERY_ENV).map_or(every.max(1), |set| {
        let set = set.parse().ok().filter(|every| *every > 0);
        set.unwrap_or_else(|| panic!("{EVERY_ENV} names no number of operations"))
    });
    let mut cuts = cuts(&record);
    let whole_run = record.ops.len() - 1;
    cuts.retain(|cut| {
        let answered = matches!(record.ops[cut.behind].0, Op::Ack(_));
        answered || cut.behind % every == 0 || cut.behind == whole_run
    });
    let acks: Vec<&str> = record
        .ops
        .iter()
        .filter_map(|(op, _)| match op {
            Op::Ack(line) => Some(line.as_str()),
            _ => None,
        })
        .collect();
    let written = std::fs::read_to_string(outside.0.join("acks")).expect("the answered lines");
    assert!(
        written.lines().eq(acks.iter().copied()),
        "the record lacks a line the run was answered, or holds one in parts: {acks:?}"
    );

    // Each worker rebuilds a state's tree; one of the states of a tree and of its acknowledged lines is checked.
    let (next, marks, answers) = (
        AtomicUsize::new(0),
        Mutex::new(vec![0_u64; cuts.len()]),
        Mutex::new(HashMap::<u64, (String, String)>::new()),
    );
    let workers = std::thread::available_parallelism().map_or(8, |n| n.get().min(64));
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                while let Some((at, cut)) = Some(next.fetch_add(1, Ordering::Relaxed))
                    .and_then(|at| Some((at, cuts.get(at)?)))
                {
                    let tree = tree_of(&record, cut);
                    let acknowledged = acks[..cut.acknowledged].join("\n");
                    let mut hasher = std::hash::DefaultHasher::new();
                    tree.mark(&record.is_dir, 0, &mut hasher);
                    acknowledged.hash(&mut hasher);
                    let mark = hasher.finish();
                    marks.lock().expect("the marks")[at] = mark;
                    match answers.lock().expect("the answers").entry(mark) {
                        std::collections::hash_map::Entry::Occupied(_) => continue,
                        std::collections::hash_map::Entry::Vacant(slot) => {
                            slot.insert((String::new(), String::new()));
                        }
                    }
                    let label = format!("{at}-{}", cut.kind);
                    let answer = answer_behind(
                        check_role,
                        &record,
                        &tree,
                        &acknowledged,
                        &outside.0,
                        &label,
                    );
                    answers
                        .lock()
                        .expect("the answers")
                        .insert(mark, (label, answer));
                }
            });
        }
    });
    let marks = marks.into_inner().expect("the marks");
    let answers = answers.into_inner().expect("the answers");
    let answer = |at: usize| answers[&marks[at]].1.as_str();

    let mut report = String::new();
    let count = |wanted: fn(&Op) -> bool| record.ops.iter().filter(|(op, _)| wanted(op)).count();
    writeln!(
        report,
        "The record: {} operations: {} writes and cuts of bytes, {} sync calls, {} names made, moved or removed, \
         {} lines answered. The states are those behind every {every}. operation and behind each answer.\n",
        record.ops.len(),
        count(|op| matches!(op, Op::Write { .. } | Op::Truncate { .. })),
        count(|op| matches!(op, Op::Sync { .. })),
        count(|op| matches!(
            op,
            Op::Mkdir { .. } | Op::Create { .. } | Op::Link { .. } | Op::Rename { .. } | Op::Unlink { .. }
        )),
        acks.len(),
    )
    .expect("a line");
    writeln!(
        report,
        "{:<9}{:>8}{:>10}{:>8}{:>10}",
        "kind", "states", "distinct", "faulty", "distinct"
    )
    .expect("a line");
    let mut faulty_states = 0;
    for kind in KINDS {
        let of_kind: Vec<usize> = (0..cuts.len())
            .filter(|at| cuts[*at].kind == kind)
            .collect();
        let distinct: BTreeSet<u64> = of_kind.iter().map(|at| marks[*at]).collect();
        let faulty: Vec<usize> = of_kind
            .iter()
            .copied()
            .filter(|at| answer(*at) != "OK")
            .collect();
        let faulty_distinct: BTreeSet<u64> = faulty.iter().map(|at| marks[*at]).collect();
        faulty_states += faulty.len();
        writeln!(
            report,
            "{kind:<9}{:>8}{:>10}{:>8}{:>10}",
            of_kind.len(),
            distinct.len(),
            faulty.len(),
            faulty_distinct.len()
        )
        .expect("a line");
    }

    // The faulty states by kind, by the file or directory that loses, and by the answer without its numbers.
    let mut groups: BTreeMap<(usize, String, String), Group> = BTreeMap::new();
    for (at, cut) in cuts.iter().enumerate() {
        if answer(at) == "OK" {
            continue;
        }
        let kind = KINDS
            .iter()
            .position(|kind| *kind == cut.kind)
            .expect("a kind");
        let of = cut
            .of
            .map_or("-", |ino| record.seen_at[ino].as_str())
            .to_owned();
        let group = groups
            .entry((kind, of, summary(answer(at))))
            .or_insert_with(|| (0, BTreeSet::new(), at));
        group.0 += 1;
        group.1.insert(marks[at]);
    }
    writeln!(
        report,
        "\nThe faulty states, by kind, by the file or directory that loses, and by the answer:"
    )
    .expect("a line");
    for ((kind, of, answer), (states, distinct, first)) in &groups {
        let cut = &cuts[*first];
        let (op, line) = &record.ops[cut.behind];
        writeln!(
            report,
            "- {} {of}: {states} states, {} distinct. The first is behind operation {} (trace line {line}: {}), \
             with {} operations lost; its tree was checked as state {}.\n    {answer}",
            KINDS[*kind],
            distinct.len(),
            cut.behind,
            told(&record, op),
            cut.lost.len(),
            answers[&marks[*first]].0,
        )
        .expect("a line");
    }
    let mut states = String::new();
    for (at, cut) in cuts.iter().enumerate() {
        writeln!(
            states,
            "{at}\t{}\t{}\t{}\t{}\t{:016x}\t{}",
            cut.kind,
            cut.behind,
            record.ops[cut.behind].1,
            cut.of.map_or("-", |ino| record.seen_at[ino].as_str()),
            marks[at],
            answer(at).replace('\n', " | "),
        )
        .expect("a line");
    }
    match std::env::var(REPORT_ENV) {
        Ok(path) => {
            std::fs::write(&path, &report).expect("the report");
            std::fs::write(format!("{path}.states"), states).expect("the report's states");
        }
        Err(_) if faulty_states == 0 => eprintln!("{report}"),
        Err(_) => {}
    }
    let whole_run = cuts
        .iter()
        .rposition(|cut| cut.kind == "kill")
        .expect("a state");
    assert_eq!(
        answer(whole_run),
        "OK",
        "the store fails behind the whole run, so the states rebuilt from its record tell nothing"
    );
    assert_eq!(
        faulty_states, 0,
        "the store fails behind states a cut may leave:\n{report}"
    );
}
