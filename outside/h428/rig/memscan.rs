// Seat h428 (explore, system): memscan, a read-only scan of one process's memory for marker words.
//
// memscan <pid> <label> <word> [<word> ...]
//
// Reads /proc/<pid>/smaps (the mappings and their VmFlags), /proc/<pid>/pagemap (so that the pages that are present
// or swapped are read alone, and the scan allocates nothing in the target), /proc/<pid>/mem, and the memfd files that
// the process holds open, through /proc/<pid>/fd and data segment by data segment (SEEK_DATA), since a shared ring's
// pages can stand in the file without standing in this process's page table, and a core record takes them all the
// same. It writes nothing into the target and sends it no signal. For each mapping it says whether a core record of
// the process would hold it, by the process's own /proc/<pid>/coredump_filter and the mapping's `dd` flag (core(5)).
//
// Lines, tab separated:
//   PROC  label pid comm coredump_filter max_core_soft max_core_hard
//   HIT   label word address kind in_core perms path context
//   SUM   label word kind in_core copies
//   TOTAL label word copies copies_in_core
//   STAT  label mappings scanned_bytes_of_mappings scanned_bytes_of_memfd_files unreadable_bytes read_errors
//   REFUSED path error   (and status 3) where the kernel refuses the scanner a file of the process
use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::os::unix::fs::{FileExt, MetadataExt};
use std::os::unix::io::AsRawFd;

const PAGE: u64 = 4096;
const CHUNK: usize = 4 << 20;
const SEEK_DATA: i32 = 3;
const SEEK_HOLE: i32 = 4;

extern "C" {
    fn lseek(fd: i32, offset: i64, whence: i32) -> i64;
}

struct Mapping {
    start: u64,
    end: u64,
    perms: String,
    inode: u64,
    path: String,
    dont_dump: bool,
    hugetlb: bool,
}

/// Where the kernel refuses the scanner a file of the process (as it does for a process that is not dumpable), the
/// scan says so in one line, `REFUSED path error`, and ends with status 3.
fn refused(path: &str, error: &str) -> ! {
    println!("REFUSED\t{path}\t{error}");
    std::process::exit(3);
}

fn open_or_refused(path: &str) -> File {
    match File::open(path) {
        Ok(file) => file,
        Err(error) => refused(path, &error.to_string()),
    }
}

fn read_mappings(pid: &str) -> Vec<Mapping> {
    let mut out: Vec<Mapping> = Vec::new();
    let file = open_or_refused(&format!("/proc/{pid}/smaps"));
    for line in BufReader::new(file).lines() {
        let Ok(line) = line else { refused(&format!("/proc/{pid}/smaps"), "a read failed") };
        let mut fields = line.splitn(6, ' ');
        let first = fields.next().unwrap_or("");
        if let Some((a, b)) = first.split_once('-') {
            if let (Ok(start), Ok(end)) = (u64::from_str_radix(a, 16), u64::from_str_radix(b, 16)) {
                let perms = fields.next().unwrap_or("").to_owned();
                let _offset = fields.next();
                let _dev = fields.next();
                let inode = fields.next().unwrap_or("0").parse().unwrap_or(0);
                let path = fields.next().unwrap_or("").trim().to_owned();
                out.push(Mapping { start, end, perms, inode, path, dont_dump: false, hugetlb: false });
                continue;
            }
        }
        if let Some(flags) = line.strip_prefix("VmFlags:") {
            if let Some(last) = out.last_mut() {
                last.dont_dump |= flags.split_whitespace().any(|flag| flag == "dd");
                last.hugetlb |= flags.split_whitespace().any(|flag| flag == "ht");
            }
        }
    }
    out
}

/// The kind of a mapping, as a reader would name the place.
fn kind(m: &Mapping) -> &'static str {
    let shared = m.perms.as_bytes().get(3) == Some(&b's');
    if m.path == "[heap]" {
        "heap"
    } else if m.path.starts_with("[stack") {
        "stack"
    } else if m.path.starts_with("/memfd:") {
        if shared { "memfd-shared" } else { "memfd-private" }
    } else if m.path.starts_with("/dev/shm/") {
        "dev-shm"
    } else if m.path.is_empty() {
        if shared { "anon-shared" } else { "anon-private" }
    } else if m.path.starts_with('[') {
        "kernel"
    } else if shared {
        "file-shared"
    } else {
        "file-private"
    }
}

/// Whether a core record would hold the mapping, after `vma_dump_size` of fs/coredump.c as core(5) words it:
/// bit 0 anonymous private, bit 1 anonymous shared (a shared mapping of a file with no link, as a memfd, counts
/// here), bit 2 file-backed private, bit 3 file-backed shared, bits 5 and 6 huge pages. A file-backed private
/// mapping is dumped under bit 0 where the process has written it (its pages are then anonymous); the scan
/// cannot tell a written page from a clean one, so it reports a writable one as `maybe`.
fn in_core(m: &Mapping, filter: u64) -> &'static str {
    if m.dont_dump || m.path == "[vvar]" || m.path == "[vsyscall]" {
        return "no";
    }
    let shared = m.perms.as_bytes().get(3) == Some(&b's');
    let bit = |n: u64| filter & (1 << n) != 0;
    if m.hugetlb {
        return if (shared && bit(6)) || (!shared && bit(5)) { "yes" } else { "no" };
    }
    let no_link = m.inode == 0 || m.path.starts_with("/memfd:") || m.path.ends_with("(deleted)");
    if shared {
        let dumped = if no_link { bit(1) } else { bit(3) };
        return if dumped { "yes" } else { "no" };
    }
    if m.inode == 0 {
        return if bit(0) { "yes" } else { "no" };
    }
    if bit(2) {
        "yes"
    } else if bit(0) && m.perms.as_bytes().get(1) == Some(&b'w') {
        "maybe"
    } else {
        "no"
    }
}

fn printable(bytes: &[u8]) -> String {
    bytes.iter().map(|&b| if (0x20..0x7f).contains(&b) { b as char } else { '.' }).collect()
}

/// Calls `hit` for each place in `hay` where a word stands, but for one that ends inside the first `carry` bytes:
/// those were the end of the chunk before and were counted with it.
fn search(hay: &[u8], carry: usize, words: &[&[u8]], mut hit: impl FnMut(usize, usize)) {
    for (w, word) in words.iter().enumerate() {
        let mut p = 0usize;
        while p + word.len() <= hay.len() {
            if hay[p] == word[0] && &hay[p..p + word.len()] == *word {
                if p + word.len() > carry {
                    hit(w, p);
                }
                p += word.len();
            } else {
                p += 1;
            }
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 4 {
        eprintln!("memscan <pid> <label> <word> [<word> ...]");
        std::process::exit(2);
    }
    let (pid, label) = (&args[1], &args[2]);
    let words: Vec<&[u8]> = args[3..].iter().map(|w| w.as_bytes()).collect();
    let longest = words.iter().map(|w| w.len()).max().unwrap_or(1);
    let comm = std::fs::read_to_string(format!("/proc/{pid}/comm")).unwrap_or_default();
    let filter_text = std::fs::read_to_string(format!("/proc/{pid}/coredump_filter")).unwrap_or_default();
    let filter = u64::from_str_radix(filter_text.trim(), 16).unwrap_or(0x33);
    let limits = std::fs::read_to_string(format!("/proc/{pid}/limits")).unwrap_or_default();
    let core_line = limits.lines().find(|l| l.starts_with("Max core file size")).unwrap_or("");
    let mut core_fields = core_line["Max core file size".len().min(core_line.len())..].split_whitespace();
    let (soft, hard) = (core_fields.next().unwrap_or("?"), core_fields.next().unwrap_or("?"));
    println!("PROC\t{label}\t{pid}\t{}\t{:#x}\t{soft}\t{hard}", comm.trim(), filter);

    let mappings = read_mappings(pid);
    let mut sums: BTreeMap<(usize, &'static str, &'static str), u64> = BTreeMap::new();
    let (mut scanned, mut scanned_files, mut unreadable, mut errors) = (0u64, 0u64, 0u64, 0u64);
    let mut buffer = vec![0u8; CHUNK + longest];
    let word_of = |w: usize| String::from_utf8_lossy(words[w]).into_owned();

    // The memfd files that the process holds open: every data segment of each, once for each file.
    let mut memfd_inodes: BTreeSet<u64> = BTreeSet::new();
    if let Ok(entries) = std::fs::read_dir(format!("/proc/{pid}/fd")) {
        for entry in entries.flatten() {
            let Ok(target) = std::fs::read_link(entry.path()) else { continue };
            let target = target.to_string_lossy().into_owned();
            if !target.starts_with("/memfd:") {
                continue;
            }
            let Ok(meta) = std::fs::metadata(entry.path()) else { continue };
            if !memfd_inodes.insert(meta.ino()) {
                continue;
            }
            let Ok(file) = File::open(entry.path()) else { errors += 1; continue };
            let mapped = mappings.iter().find(|m| m.inode == meta.ino() && m.path.starts_with("/memfd:"));
            let core = mapped.map_or("no", |m| in_core(m, filter));
            let mut at: i64 = 0;
            loop {
                // SAFETY: `lseek` takes a descriptor that `file` keeps open and two integers.
                let data = unsafe { lseek(file.as_raw_fd(), at, SEEK_DATA) };
                if data < 0 {
                    break;
                }
                let hole = unsafe { lseek(file.as_raw_fd(), data, SEEK_HOLE) };
                let end = if hole < 0 { meta.len() as i64 } else { hole };
                let (mut pos, mut carry) = (data as u64, 0usize);
                while pos < end as u64 {
                    let want = ((end as u64 - pos) as usize).min(CHUNK);
                    let got = match file.read_at(&mut buffer[carry..carry + want], pos) {
                        Ok(n) if n > 0 => n,
                        _ => { errors += 1; break; }
                    };
                    scanned_files += got as u64;
                    let hay = &buffer[..carry + got];
                    let base = pos - carry as u64;
                    search(hay, carry, &words, |w, p| {
                        *sums.entry((w, "memfd-file", core)).or_default() += 1;
                        let (from, to) = (p.saturating_sub(48), (p + words[w].len() + 48).min(hay.len()));
                        println!("HIT\t{label}\t{}\t{:#x}\tmemfd-file\t{core}\t-\t{target}\t{}", word_of(w), base + p as u64, printable(&hay[from..to]));
                    });
                    let hay_len = hay.len();
                    let keep = (longest - 1).min(hay_len);
                    buffer.copy_within(hay_len - keep..hay_len, 0);
                    carry = keep;
                    pos += got as u64;
                }
                at = end;
            }
        }
    }

    let mem = open_or_refused(&format!("/proc/{pid}/mem"));
    let pagemap = open_or_refused(&format!("/proc/{pid}/pagemap"));
    for m in &mappings {
        if m.perms.as_bytes().first() != Some(&b'r') || m.path == "[vvar]" || m.path == "[vsyscall]" {
            unreadable += m.end - m.start;
            continue;
        }
        // A memfd's pages were read through its file above.
        if m.path.starts_with("/memfd:") && memfd_inodes.contains(&m.inode) {
            continue;
        }
        let (k, core) = (kind(m), in_core(m, filter));
        // The present or swapped pages of the mapping, as runs.
        let pages = ((m.end - m.start) / PAGE) as usize;
        let mut entries = vec![0u8; pages * 8];
        let mut filled = 0usize;
        while filled < entries.len() {
            match pagemap.read_at(&mut entries[filled..], (m.start / PAGE) * 8 + filled as u64) {
                Ok(0) | Err(_) => break,
                Ok(n) => filled += n,
            }
        }
        let present = |i: usize| -> bool {
            if (i + 1) * 8 > filled {
                return false;
            }
            let e = u64::from_le_bytes(entries[i * 8..i * 8 + 8].try_into().unwrap());
            e & (1 << 63) != 0 || e & (1 << 62) != 0
        };
        let mut i = 0usize;
        while i < pages {
            if !present(i) {
                i += 1;
                continue;
            }
            let run_start = i;
            while i < pages && present(i) {
                i += 1;
            }
            let (mut at, run_end) = (m.start + run_start as u64 * PAGE, m.start + i as u64 * PAGE);
            let mut carry = 0usize;
            while at < run_end {
                let want = ((run_end - at) as usize).min(CHUNK);
                let got = match mem.read_at(&mut buffer[carry..carry + want], at) {
                    Ok(n) if n > 0 => n,
                    _ => { errors += 1; carry = 0; at += want as u64; continue; }
                };
                scanned += got as u64;
                let hay = &buffer[..carry + got];
                let base = at - carry as u64;
                search(hay, carry, &words, |w, p| {
                    *sums.entry((w, k, core)).or_default() += 1;
                    let (from, to) = (p.saturating_sub(48), (p + words[w].len() + 48).min(hay.len()));
                    println!("HIT\t{label}\t{}\t{:#x}\t{k}\t{core}\t{}\t{}\t{}", word_of(w), base + p as u64, m.perms, if m.path.is_empty() { "-" } else { &m.path }, printable(&hay[from..to]));
                });
                let hay_len = hay.len();
                    let keep = (longest - 1).min(hay_len);
                buffer.copy_within(hay_len - keep..hay_len, 0);
                carry = keep;
                at += got as u64;
            }
        }
    }
    for w in 0..words.len() {
        let (mut all, mut cored) = (0u64, 0u64);
        for ((sw, k, core), n) in &sums {
            if *sw == w {
                println!("SUM\t{label}\t{}\t{k}\t{core}\t{n}", word_of(w));
                all += n;
                if *core != "no" {
                    cored += n;
                }
            }
        }
        println!("TOTAL\t{label}\t{}\t{all}\t{cored}", word_of(w));
    }
    println!("STAT\t{label}\t{}\t{scanned}\t{scanned_files}\t{unreadable}\t{errors}", mappings.len());
}
