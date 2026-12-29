//! One `eidnara-host gateway` process of the host. Bind, Find and Read go through the contract crate's reference
//! client. `reach` and `end`, which that client does not send, are written as lines of the crate's request types and
//! their answers are read by the crate's decoder; a forwarder hands each answer line to the one that waits for it.

use std::io::{BufRead as _, BufReader, Write};
use std::process::{Child, ChildStdin, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use portable_contract::{
    Client, EndAnswer, EndBody, EndRequest, ReachAnswer, ReachBody, ReachRequest, ReachSource,
    Request, decode_answer,
};

use crate::site::Site;

type Input = Arc<Mutex<Option<ChildStdin>>>;

/// The gateway's input as the reference client's writer; its drop, at the client's end, closes the input.
struct Shared(Input);

impl Write for Shared {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        match self.0.lock().expect("the input's lock").as_mut() {
            Some(input) => input.write(bytes),
            None => Err(std::io::ErrorKind::BrokenPipe.into()),
        }
    }
    fn flush(&mut self) -> std::io::Result<()> {
        match self.0.lock().expect("the input's lock").as_mut() {
            Some(input) => input.flush(),
            None => Ok(()),
        }
    }
}

impl Drop for Shared {
    fn drop(&mut self) {
        *self.0.lock().expect("the input's lock") = None;
    }
}

pub struct Gw {
    child: Child,
    pub client: Client,
    input: Input,
    own: Receiver<String>,
    own_pending: Arc<AtomicBool>,
    /// Whether answer lines are kept back from the client, and the lines kept back so far.
    holding: Arc<AtomicBool>,
    late: Arc<Mutex<Vec<String>>>,
    /// The client's end of the gateway's output; `None` once that output has ended.
    output: Arc<Mutex<Option<std::io::PipeWriter>>>,
    sent: u32,
}

impl Gw {
    /// Starts a gateway under `site`; its log goes to the file `log`.
    pub fn start(site: &Site, log: &std::path::Path) -> Self {
        let log = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(log)
            .expect("the log");
        let mut child = site
            .command(&["gateway"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(log)
            .spawn()
            .expect("the gateway starts");
        let input: Input = Arc::new(Mutex::new(child.stdin.take()));
        let mut output = BufReader::new(child.stdout.take().expect("standard output"));
        let (reader, writer) = std::io::pipe().expect("a pipe");
        let output_end = Arc::new(Mutex::new(Some(writer)));
        let (holding, late) = (
            Arc::new(AtomicBool::new(false)),
            Arc::new(Mutex::new(Vec::new())),
        );
        let (to_client, is_holding, kept_back) = (
            Arc::clone(&output_end),
            Arc::clone(&holding),
            Arc::clone(&late),
        );
        let (sender, own) = mpsc::channel();
        let own_pending = Arc::new(AtomicBool::new(false));
        let pending = Arc::clone(&own_pending);
        std::thread::spawn(move || {
            let mut line = String::new();
            while matches!(output.read_line(&mut line), Ok(read) if read > 0) {
                let handed = if pending.load(Ordering::SeqCst) {
                    sender.send(line.clone()).is_ok()
                } else if is_holding.load(Ordering::SeqCst) {
                    kept_back
                        .lock()
                        .expect("the kept lines' lock")
                        .push(line.clone());
                    true
                } else {
                    let mut end = to_client.lock().expect("the output's lock");
                    end.as_mut()
                        .is_some_and(|end| end.write_all(line.as_bytes()).is_ok())
                };
                if !handed {
                    break;
                }
                line.clear();
            }
            // The gateway's output has ended: the client's reader meets the end.
            *to_client.lock().expect("the output's lock") = None;
        });
        let client =
            Client::new(BufReader::new(reader), Shared(Arc::clone(&input))).expect("the client");
        Self {
            child,
            client,
            input,
            own,
            own_pending,
            holding,
            late,
            output: output_end,
            sent: 0,
        }
    }

    /// Writes one request line of the host's own and waits for its answer line.
    fn own_line(&mut self, request: &Request) -> Option<String> {
        let mut line = serde_json::to_vec(request).expect("a request line");
        line.push(b'\n');
        self.own_pending.store(true, Ordering::SeqCst);
        let written = match self.input.lock().expect("the input's lock").as_mut() {
            Some(input) => input.write_all(&line).and_then(|()| input.flush()).is_ok(),
            None => false,
        };
        let answer = written
            .then(|| self.own.recv_timeout(Duration::from_secs(30)).ok())
            .flatten();
        self.own_pending.store(false, Ordering::SeqCst);
        answer
    }

    fn next_id(&mut self) -> String {
        self.sent += 1;
        format!("h246-{}", self.sent)
    }

    /// A `reach` that maps each alias to its workspace: the answer's word.
    pub fn reach(&mut self, handle: &str, aliases: &[(&str, &str)]) -> String {
        let sources = aliases.iter().map(|(source, workspace)| ReachSource {
            source: (*source).to_owned(),
            workspace: (*workspace).to_owned(),
            directory: None,
            existing_project: false,
        });
        let request = Request::Reach(ReachRequest {
            request_id: self.next_id(),
            handle: handle.to_owned(),
            sources: sources.collect(),
        });
        let Some(line) = self.own_line(&request) else {
            return "no answer".to_owned();
        };
        match decode_answer::<ReachAnswer>(line.as_bytes()).map(|answer| answer.body) {
            Some(ReachBody::Answered { outcome, .. }) => format!("{outcome:?}").to_lowercase(),
            Some(ReachBody::Refused { refusal, .. }) => format!("refused {refusal:?}"),
            None => "undecodable".to_owned(),
        }
    }

    /// An `end` of one source, or of the binding where `source` is `None`: the answer's word.
    pub fn end(&mut self, handle: &str, source: Option<&str>) -> String {
        let request = Request::End(EndRequest {
            request_id: self.next_id(),
            handle: handle.to_owned(),
            source: source.map(str::to_owned),
        });
        let Some(line) = self.own_line(&request) else {
            return "no answer".to_owned();
        };
        match decode_answer::<EndAnswer>(line.as_bytes()).map(|answer| answer.body) {
            Some(EndBody::Answered { outcome, .. }) => format!("{outcome:?}").to_lowercase(),
            Some(EndBody::Refused { refusal, .. }) => format!("refused {refusal:?}"),
            None => "undecodable".to_owned(),
        }
    }

    /// Keeps the gateway's answer lines back from the client from here on, as a slow pipe would.
    pub fn hold(&mut self) {
        self.holding.store(true, Ordering::SeqCst);
    }

    /// Hands the client every line kept back, in their order, and holds no further one: how many lines it handed.
    pub fn release(&mut self) -> usize {
        self.holding.store(false, Ordering::SeqCst);
        let lines = std::mem::take(&mut *self.late.lock().expect("the kept lines' lock"));
        let mut end = self.output.lock().expect("the output's lock");
        let handed = lines.iter().filter(|line| {
            end.as_mut()
                .is_some_and(|end| end.write_all(line.as_bytes()).is_ok())
        });
        handed.count()
    }

    /// Ends the process this host started, with no grace.
    pub fn kill(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }

    /// Closes the gateway's input and waits for its exit: the exit status, or `None` past ten seconds.
    pub fn close(&mut self) -> Option<i32> {
        *self.input.lock().expect("the input's lock") = None;
        for _ in 0..100 {
            if let Ok(Some(status)) = self.child.try_wait() {
                return status.code();
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        self.kill();
        None
    }

    /// The exit status of a gateway that has ended by itself.
    pub fn exited(&mut self) -> Option<i32> {
        self.child
            .try_wait()
            .ok()
            .flatten()
            .and_then(|status| status.code())
    }
}

impl Drop for Gw {
    fn drop(&mut self) {
        self.kill();
    }
}
