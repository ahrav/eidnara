//! Cell L2r of outside seat h536: the late retire of cell L2, with the host's side held by the repository's own client.
//!
//! `h536-lateclient <workspace> <pid file> <how> <gateway program>`, where `<how>` is `drop`, which drops the client of
//! gateway A, or `close`, which calls `Client::close` with a wait of 200 ms. The gateway runs in the environment of this
//! process. Each step prints one line.

use std::process::Command;
use std::time::Duration;

use portable_contract::{
    BindBody, BindReply, BindRequest, CONTRACT_VERSION_2, Client, FindRequest, ReferForm, Reply,
    RetireForm, WriteForm, WriteRequest,
};

const KEY: &str = "docs/plan-7";

fn spawn(program: &str, pid_file: &str) -> Client {
    // The shell writes its own pid and becomes the gateway, so the pid is the gateway's.
    let mut command = Command::new("/bin/sh");
    command.args(["-c", "echo $$ > \"$0\"; exec \"$1\" gateway", pid_file, program]);
    Client::spawn(&mut command).expect("the gateway starts")
}

fn bound(client: &mut Client, workspace: &str) -> String {
    let bind = BindRequest {
        request_id: String::new(),
        versions: vec![CONTRACT_VERSION_2],
        workspace: workspace.to_owned(),
        principal: "p-1".to_owned(),
        host_session: "s-1".to_owned(),
        sources: vec!["host_references".to_owned()],
        operations: vec!["find".to_owned(), "write".to_owned()],
        existing_project: false,
        directory: None,
    };
    let BindReply::Answer(answer) = client.bind(bind, Duration::from_secs(60)) else {
        panic!("the Bind got no answer");
    };
    let BindBody::Bound { handle, .. } = &answer.body else {
        panic!("the Bind was refused");
    };
    handle.clone()
}

fn write(client: &mut Client, handle: &str, write_id: &str, deadline_ms: u32, form: WriteForm) -> String {
    let request = WriteRequest {
        request_id: String::new(),
        handle: handle.to_owned(),
        source: "host_references".to_owned(),
        write_id: write_id.to_owned(),
        deadline_ms,
        form,
    };
    match client.write(request) {
        Reply::Answer(answer) => serde_json::to_string(&answer).expect("an answer encodes"),
        Reply::Unavailable => "the client's own unavailable".to_owned(),
    }
}

fn refer(order: u64) -> WriteForm {
    WriteForm::Refer(ReferForm {
        key: KEY.to_owned(),
        revision: 7,
        order,
        fields: vec!["harbor plan".to_owned(), "team north".to_owned()],
    })
}

fn retire() -> WriteForm {
    WriteForm::Retire(RetireForm { key: KEY.to_owned(), revision: 7 })
}

fn find(client: &mut Client, handle: &str) -> String {
    let request = FindRequest {
        request_id: String::new(),
        handle: handle.to_owned(),
        query: "harbor".to_owned(),
        sources: vec!["host_references".to_owned()],
        limit: 32,
        deadline_ms: 5000,
        candidates: None,
    };
    match client.find(request) {
        Reply::Answer(answer) => serde_json::to_string(&answer).expect("an answer encodes"),
        Reply::Unavailable => "the client's own unavailable".to_owned(),
    }
}

fn signal(name: &str, pid: &str) -> bool {
    Command::new("/bin/kill").args([name, pid]).status().is_ok_and(|status| status.success())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [workspace, pid_file, how, program] = args.as_slice() else {
        eprintln!("usage: h536-lateclient <workspace> <pid file> <drop|close> <gateway program>");
        std::process::exit(2);
    };
    let mut a = spawn(program, pid_file);
    let handle_a = bound(&mut a, workspace);
    let pid = std::fs::read_to_string(pid_file).expect("the pid file").trim().to_owned();
    println!("refer order 1 on A -> {}", write(&mut a, &handle_a, "wid-refer-1", 5000, refer(1)));
    println!("SIGSTOP to gateway A (pid {pid}) -> {}", signal("-STOP", &pid));
    println!("retire on A (deadline_ms 1000) -> {}", write(&mut a, &handle_a, "wid-retire-1", 1000, retire()));
    if how == "close" {
        println!("Client::close(200 ms) of A -> {:?}", a.close(Duration::from_millis(200)));
    } else {
        drop(a);
        println!("the client of A is dropped");
    }
    let pid_file_b = format!("{pid_file}.b");
    let mut b = spawn(program, &pid_file_b);
    let handle_b = bound(&mut b, workspace);
    println!("same retire on B -> {}", write(&mut b, &handle_b, "wid-retire-1", 5000, retire()));
    println!("refer order 2 on B -> {}", write(&mut b, &handle_b, "wid-refer-2", 5000, refer(2)));
    println!("SIGCONT to the pid of gateway A -> {} (false: no such process)", signal("-CONT", &pid));
    std::thread::sleep(Duration::from_millis(1500));
    println!("Find on B 1.5 s later -> {}", find(&mut b, &handle_b));
    let _ = b.close(Duration::from_secs(2));
}
