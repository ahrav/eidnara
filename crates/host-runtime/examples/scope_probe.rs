//! The probe of the outside seat h520 (explore, fields; the source's statement O2.2). It is no part of the product and
//! no test of it: it shows on a running daemon what the holder of a connection key reaches.
//!
//! ```text
//! scope_probe names <publication> <roots> <harnesses> <principals> [--stop]
//!     connects with the key of <publication> and asks for a route of the module `context` under every name of
//!     roots x harnesses x principals (comma-separated lists; the principal `-` names none), then for the host's
//!     status, and with --stop for the host's stop
//! scope_probe mint <publication> <caveat> <out>
//!     writes <publication> narrowed by <caveat> to <out>, mode 0600, without a word to the daemon
//! scope_probe memscan <pid> <publication>
//!     counts the copies of the key of <publication> in the memory image of <pid>, as 32 raw bytes and as the text
//!     of the publication's `key` member
//! scope_probe connects <publication> <n>
//!     times <n> handshakes alone (the three messages on the setup socket) and <n> whole connects of the managed
//!     client, one after the other, and prints the median, the 10th and 90th percentile, the least and the most
//! scope_probe targets <publication> <root> <harness> <principal>
//!     asks for a route of each of the three targets that the host serves (the wire's section 7.2), under one name
//! ```

use std::{
    fs,
    io::{Read, Seek, SeekFrom, Write},
    os::unix::fs::OpenOptionsExt,
    process::ExitCode,
};

use host_runtime::{Client, RouteIdentity, RouteTarget, TargetKind, read_connection_file};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        [
            "names",
            publication,
            roots,
            harnesses,
            principals,
            rest @ ..,
        ] => {
            let stop = rest == ["--stop"];
            let runtime = tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
                .expect("a runtime");
            runtime.block_on(names(publication, roots, harnesses, principals, stop))
        }
        ["mint", publication, caveat, out] => mint(publication, caveat, out),
        ["memscan", pid, publication] => memscan(pid, publication),
        ["connects", publication, n] => {
            let runtime = tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
                .expect("a runtime");
            runtime.block_on(connects(publication, n.parse().expect("a count")))
        }
        ["targets", publication, root, harness, principal] => {
            let runtime = tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
                .expect("a runtime");
            runtime.block_on(targets(publication, root, harness, principal))
        }
        _ => {
            eprintln!(
                "usage: scope_probe names|mint|memscan|connects|targets (see the file's head)"
            );
            ExitCode::from(2)
        }
    }
}

async fn names(
    publication: &str,
    roots: &str,
    harnesses: &str,
    principals: &str,
    stop: bool,
) -> ExitCode {
    let started = std::time::Instant::now();
    let client = match Client::connect(publication).await {
        Ok(client) => client,
        Err(error) => {
            println!("connect: refused ({})", error.code());
            return ExitCode::from(1);
        }
    };
    println!("connect: ok in {} us", started.elapsed().as_micros());
    let (mut asked, mut opened) = (0u32, 0u32);
    for root in roots.split(',') {
        for harness in harnesses.split(',') {
            for principal in principals.split(',') {
                asked += 1;
                let identity = RouteIdentity {
                    project_root: root.into(),
                    harness: harness.to_owned(),
                    session: format!("h520-{asked}"),
                    principal: (principal != "-").then(|| principal.to_owned()),
                    consumer_module_id: None,
                    consumer_launch_nonce: None,
                    consumer_capabilities: Vec::new(),
                    admission_facts: None,
                    credential_fingerprints: Default::default(),
                    provider_addresses: Default::default(),
                };
                let target = RouteTarget {
                    module_id: "context".to_owned(),
                    kind: TargetKind::ToolProvider,
                };
                let said = match client.open_route(target, identity).await {
                    Ok(route) => {
                        opened += 1;
                        let _ = client.close_route(route).await;
                        "opened".to_owned()
                    }
                    Err(error) => format!("refused ({})", error.code()),
                };
                println!("route root={root} harness={harness} principal={principal}: {said}");
            }
        }
    }
    println!("routes: {opened} of {asked} opened");
    match client.host_status().await {
        Ok(_) => println!("host.status: answered"),
        Err(error) => println!("host.status: refused ({})", error.code()),
    }
    if stop {
        match client.host_shutdown().await {
            Ok(()) => println!("host.shutdown: accepted"),
            Err(error) => println!("host.shutdown: refused ({})", error.code()),
        }
    }
    let _ = client.close().await;
    ExitCode::SUCCESS
}

fn mint(publication: &str, caveat: &str, out: &str) -> ExitCode {
    let root = match read_connection_file(publication) {
        Ok(info) => info,
        Err(error) => {
            eprintln!("scope_probe: {error}");
            return ExitCode::from(1);
        }
    };
    let narrowed = root.narrowed(caveat);
    let bytes = serde_json::to_vec(&narrowed).expect("a publication serializes");
    let written = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(out)
        .and_then(|mut file| file.write_all(&bytes));
    match written {
        Ok(()) => {
            println!(
                "minted {out}: {} caveat(s), {} bytes",
                narrowed.scope.len(),
                bytes.len()
            );
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("scope_probe: {out}: {error}");
            ExitCode::from(1)
        }
    }
}

/// The positions of `needle` in `hay`, by Horspool's skip table.
fn count(hay: &[u8], needle: &[u8]) -> usize {
    let last = needle.len() - 1;
    let mut skip = [needle.len(); 256];
    for (at, &byte) in needle[..last].iter().enumerate() {
        skip[usize::from(byte)] = last - at;
    }
    let (mut at, mut found) = (0, 0);
    while at + needle.len() <= hay.len() {
        if hay[at..at + needle.len()] == *needle {
            found += 1;
        }
        at += skip[usize::from(hay[at + last])];
    }
    found
}

fn memscan(pid: &str, publication: &str) -> ExitCode {
    let info = match read_connection_file(publication) {
        Ok(info) => info,
        Err(error) => {
            eprintln!("scope_probe: {error}");
            return ExitCode::from(1);
        }
    };
    // The text of the `key` member as the publication's own bytes hold it, between its brackets.
    let file = fs::read(publication).expect("the publication was read a moment ago");
    let text = {
        let member = count_from(&file, b"\"key\"").expect("a key member");
        let open = member
            + file[member..]
                .iter()
                .position(|&b| b == b'[')
                .expect("a list");
        let close = open
            + file[open..]
                .iter()
                .position(|&b| b == b']')
                .expect("its end");
        file[open + 1..close].to_vec()
    };
    let maps = match fs::read_to_string(format!("/proc/{pid}/maps")) {
        Ok(maps) => maps,
        Err(error) => {
            println!("memscan pid={pid}: maps refused ({error})");
            return ExitCode::from(1);
        }
    };
    let mut mem = match fs::File::open(format!("/proc/{pid}/mem")) {
        Ok(mem) => mem,
        Err(error) => {
            println!("memscan pid={pid}: mem refused ({error})");
            return ExitCode::from(1);
        }
    };
    let (mut raw, mut as_text, mut bytes, mut unread) = (0usize, 0usize, 0u64, 0u64);
    for line in maps.lines() {
        let mut fields = line.split_whitespace();
        let (Some(range), Some(perms)) = (fields.next(), fields.next()) else {
            continue;
        };
        let name = fields.nth(3).unwrap_or("");
        // A mapping of a file that nobody may write holds the file's bytes alone.
        let written = perms.contains('w') || name.is_empty() || name.starts_with('[');
        if !perms.starts_with('r') || !written || name == "[vvar]" || name == "[vsyscall]" {
            continue;
        }
        let Some((start, end)) = range.split_once('-') else {
            continue;
        };
        let (Ok(start), Ok(end)) = (u64::from_str_radix(start, 16), u64::from_str_radix(end, 16))
        else {
            continue;
        };
        // A copy that lies across two chunks is counted once: each needle carries one byte less than its length.
        let (mut at, mut carry_raw, mut carry_text) = (start, Vec::new(), Vec::new());
        let (mut region_raw, mut region_text) = (0, 0);
        while at < end {
            let want = usize::try_from((end - at).min(8 << 20)).expect("a chunk");
            let mut chunk = vec![0u8; want];
            let read = mem
                .seek(SeekFrom::Start(at))
                .and_then(|_| mem.read(&mut chunk));
            let Ok(read @ 1..) = read else {
                unread += end - at;
                break;
            };
            chunk.truncate(read);
            for (needle, carry, found) in [
                (info.key.as_slice(), &mut carry_raw, &mut region_raw),
                (text.as_slice(), &mut carry_text, &mut region_text),
            ] {
                let mut window = std::mem::take(carry);
                window.extend_from_slice(&chunk);
                *found += count(&window, needle);
                *carry = window[window.len().saturating_sub(needle.len() - 1)..].to_vec();
            }
            bytes += read as u64;
            at += read as u64;
        }
        if region_raw + region_text > 0 {
            let label = if name.is_empty() { "(anonymous)" } else { name };
            println!("  {range} {perms} {label}: raw={region_raw} text={region_text}");
        }
        raw += region_raw;
        as_text += region_text;
    }
    println!(
        "memscan pid={pid}: raw={raw} text={as_text} over {bytes} bytes read, {unread} bytes unread"
    );
    ExitCode::SUCCESS
}

fn count_from(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len())
        .position(|window| window == needle)
}

fn summary(label: &str, mut micros: Vec<u128>) {
    micros.sort_unstable();
    let at = |part: usize| micros[(micros.len() - 1) * part / 100];
    println!(
        "{label}: n={} median={} p10={} p90={} min={} max={} (microseconds)",
        micros.len(),
        at(50),
        at(10),
        at(90),
        at(0),
        at(100)
    );
}

async fn connects(publication: &str, n: usize) -> ExitCode {
    let info = match read_connection_file(publication) {
        Ok(info) => info,
        Err(error) => {
            eprintln!("scope_probe: {error}");
            return ExitCode::from(1);
        }
    };
    let pause = std::time::Duration::from_millis(40);
    let mut handshakes = Vec::with_capacity(n);
    for _ in 0..n {
        let mut stream = match tokio::net::UnixStream::connect(&info.setup_socket).await {
            Ok(stream) => stream,
            Err(error) => {
                println!("handshake: dial refused ({error})");
                return ExitCode::from(1);
            }
        };
        let started = std::time::Instant::now();
        let limit = std::time::Duration::from_secs(2);
        let proved = host_runtime::authenticate_client(&mut stream, &info, limit).await;
        let took = started.elapsed().as_micros();
        if let Err(error) = proved {
            println!("handshake: refused ({error})");
            return ExitCode::from(1);
        }
        handshakes.push(took);
        drop(stream);
        // The host gives the place back behind the close of a peer that takes no ring.
        tokio::time::sleep(pause).await;
    }
    summary("handshake", handshakes);
    let mut whole = Vec::with_capacity(n);
    while whole.len() < n {
        let started = std::time::Instant::now();
        match Client::connect(publication).await {
            Ok(client) => {
                whole.push(started.elapsed().as_micros());
                let _ = client.close().await;
            }
            Err(error) if error.is_daemon_full() => {}
            Err(error) => {
                println!("connect: refused ({})", error.code());
                return ExitCode::from(1);
            }
        }
        tokio::time::sleep(pause).await;
    }
    summary("connect", whole);
    ExitCode::SUCCESS
}

async fn targets(publication: &str, root: &str, harness: &str, principal: &str) -> ExitCode {
    let client = match Client::connect(publication).await {
        Ok(client) => client,
        Err(error) => {
            println!("connect: refused ({})", error.code());
            return ExitCode::from(1);
        }
    };
    let mut opened = 0;
    for (module, kind, label) in [
        ("context", TargetKind::ToolProvider, "tool_provider"),
        (
            "local_embeddings",
            TargetKind::ManagementSurface,
            "management_surface",
        ),
        (
            "model_execution",
            TargetKind::ManagementSurface,
            "management_surface",
        ),
    ] {
        let identity = RouteIdentity {
            project_root: root.into(),
            harness: harness.to_owned(),
            session: format!("h520-{module}"),
            principal: (principal != "-").then(|| principal.to_owned()),
            consumer_module_id: None,
            consumer_launch_nonce: None,
            consumer_capabilities: Vec::new(),
            admission_facts: None,
            credential_fingerprints: Default::default(),
            provider_addresses: Default::default(),
        };
        let target = RouteTarget {
            module_id: module.to_owned(),
            kind,
        };
        let said = match client.open_route(target, identity).await {
            Ok(route) => {
                opened += 1;
                let _ = client.close_route(route).await;
                "opened".to_owned()
            }
            Err(error) => format!("refused ({})", error.code()),
        };
        println!("target {label}/{module}: {said}");
    }
    println!("targets: {opened} of 3 opened");
    let _ = client.close().await;
    ExitCode::SUCCESS
}
