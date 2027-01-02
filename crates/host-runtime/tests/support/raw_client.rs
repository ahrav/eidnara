//! This module implements an independent raw protocol client for host conformance tests.
//!
//! The oracle reimplements framing, header layout, and proof computation from the protocol's literal values.
//! The oracle derives proof computation from literal values in `docs/host-wire-protocol.md`.
//! The oracle must never call `host-runtime`'s encoders or proof helpers.
//! Proofs produced by the code under test prove only self-consistency.
//! (protocol §14.1).

#![allow(dead_code)]

use std::io::{Read, Write};
use std::os::unix::net::UnixStream as StdUnixStream;
use std::path::Path;
use std::time::Duration;

use hmac::{Hmac, Mac};
use sha2::Sha256;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::UnixStream;

pub const HEADER_LEN: usize = 20;
pub const MAX_AUTH_MESSAGE_LEN: u32 = 4096;
pub const SERVER_DOMAIN: &[u8] = b"eidnara-server";
pub const CLIENT_DOMAIN: &[u8] = b"eidnara-client";

pub const TY_REQUEST: u8 = 0;
pub const TY_RESPONSE: u8 = 1;
pub const TY_PUSH: u8 = 2;
pub const TY_STREAM_DATA: u8 = 3;
pub const TY_STREAM_END: u8 = 4;
pub const TY_ERROR: u8 = 5;
pub const TY_CANCEL: u8 = 6;
pub const TY_PING: u8 = 7;
pub const TY_PONG: u8 = 8;
pub const TY_HELLO: u8 = 9;
pub const TY_HELLO_ACK: u8 = 10;
pub const TY_GOODBYE: u8 = 11;

/// The flags encode interactive priority, normal admission, binary 0, and last 0.
pub const FLAGS_INTERACTIVE: u8 = 0b0000_0010;
/// Host pure-header frames use passive priority and normal admission.
pub const FLAGS_PURE_HEADER: u8 = 0b0000_0000;
/// A terminal non-binary response uses interactive priority, normal admission, binary 0, and last 1.
/// The protocol assigns BINARY to bit 0, PRIORITY to bits 1-2, LAST to bit 3, ADMISSION to bits 4-5, and reserved bits to bits 6-7.
pub const FLAGS_RESPONSE_TEXT_LAST: u8 = 0b0000_1010;

/// Pure-header frames must clear binary, last, admission, and reserved bits.
/// Pure-header frames may use any valid priority.
pub const FLAGS_PURE_HEADER_FORBIDDEN: u8 = 0b1111_1001;

/// `connection_frame_violation` validates host-originated ping, push, and goodbye frames before a receiver skips them.
/// A receiver validates skipped connection frames against the wire contract's structural rules.
/// Ping frames require pure-header flags and channel/epoch/correlation values of `0/0/nonzero`.
/// Goodbye frames require pure-header flags, zero correlation, and a route-shaped or connection-shaped identity.
/// Push frames require a route-shaped identity, zero correlation, and clear reserved bits.
/// Type-only acceptance can hide wire regressions when the test run otherwise succeeds.
/// A terminal channel-0 `Response` must carry identity `0/0` and the canonical
/// text-terminal flags; anything else is a host envelope regression.
pub fn control_response_violation(frame: &RawFrame) -> Option<String> {
    if frame.channel != 0 || frame.epoch != 0 {
        return Some(format!(
            "control response on identity {}/{} instead of 0/0",
            frame.channel, frame.epoch
        ));
    }
    if frame.flags != FLAGS_RESPONSE_TEXT_LAST {
        return Some(format!(
            "control response flags {:#04x} are not the terminal text response flags {:#04x}",
            frame.flags, FLAGS_RESPONSE_TEXT_LAST
        ));
    }
    None
}

pub fn connection_frame_violation(frame: &RawFrame) -> Option<String> {
    // Bits 6-7 must be zero, and `0b11` is reserved for both priority and admission.
    if frame.flags & 0b1100_0000 != 0 {
        return Some(format!(
            "connection frame type {} with reserved flag bits {:#04x}",
            frame.ty, frame.flags
        ));
    }
    if frame.flags & 0b0000_0110 == 0b0000_0110 {
        return Some(format!(
            "connection frame type {} with reserved priority encoding {:#04x}",
            frame.ty, frame.flags
        ));
    }
    if frame.flags & 0b0011_0000 == 0b0011_0000 {
        return Some(format!(
            "connection frame type {} with reserved admission encoding {:#04x}",
            frame.ty, frame.flags
        ));
    }
    match frame.ty {
        TY_PING => {
            if frame.len != 0 {
                return Some(format!("ping carries body length {}", frame.len));
            }
            if frame.flags & FLAGS_PURE_HEADER_FORBIDDEN != 0 {
                return Some(format!(
                    "ping with non-pure-header flags {:#04x}",
                    frame.flags
                ));
            }
            if frame.channel != 0 || frame.epoch != 0 || frame.corr == 0 {
                return Some(format!(
                    "ping with illegal identity {}/{}/{}",
                    frame.channel, frame.epoch, frame.corr
                ));
            }
        }
        TY_GOODBYE => {
            if frame.len != 0 {
                return Some(format!("goodbye carries body length {}", frame.len));
            }
            if frame.flags & FLAGS_PURE_HEADER_FORBIDDEN != 0 {
                return Some(format!(
                    "goodbye with non-pure-header flags {:#04x}",
                    frame.flags
                ));
            }
            if frame.corr != 0 {
                return Some(format!("goodbye with nonzero correlation {}", frame.corr));
            }
            let route_shaped = frame.channel != 0 && frame.epoch != 0;
            let connection_shaped = frame.channel == 0 && frame.epoch == 0;
            if !route_shaped && !connection_shaped {
                return Some(format!(
                    "goodbye with mixed identity {}/{}",
                    frame.channel, frame.epoch
                ));
            }
        }
        TY_PUSH if frame.channel == 0 || frame.epoch == 0 || frame.corr != 0 => {
            return Some(format!(
                "push with illegal identity {}/{}/{}",
                frame.channel, frame.epoch, frame.corr
            ));
        }
        _ => {}
    }
    None
}

/// `RawFrame` stores a manually decoded wire frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawFrame {
    pub len: u32,
    pub ty: u8,
    pub flags: u8,
    pub channel: u16,
    pub epoch: u32,
    pub corr: u64,
    pub body: Vec<u8>,
}

impl RawFrame {
    pub fn json(&self) -> serde_json::Value {
        serde_json::from_slice(&self.body).expect("frame body is JSON")
    }

    pub fn error_code(&self) -> String {
        self.json()["code"]
            .as_str()
            .expect("error body has a code")
            .to_owned()
    }
}

/// Contents of a published connection file.
pub type Discovered = host_runtime::ConnectionInfo;

/// Reads a publication through the crate's descriptor-anchored client reader (protocol
/// §4.1): the bytes that supply the key and setup socket come from the same validated
/// inode, never from a pathname reopened after the check. Framing and proofs stay
/// independent; the reader's own adversarial coverage is `instance_security.rs`.
pub fn discover(path: &Path) -> Result<Discovered, String> {
    host_runtime::read_connection_file(path).map_err(|err| err.to_string())
}

fn byte_array(value: &serde_json::Value) -> Option<Vec<u8>> {
    value
        .as_array()?
        .iter()
        .map(|entry| u8::try_from(entry.as_u64()?).ok())
        .collect()
}

/// The proof is `HMAC-SHA256(key, domain || client_nonce || server_nonce || u32be(len(daemon_ver)) || UTF8(daemon_ver) || daemon_id)`.
pub fn proof(
    key: &[u8],
    domain: &[u8],
    client_nonce: &[u8],
    server_nonce: &[u8],
    daemon_ver: &str,
    daemon_id: &[u8],
) -> Vec<u8> {
    let daemon_ver = daemon_ver.as_bytes();
    let daemon_ver_len = u32::try_from(daemon_ver.len()).expect("bounded auth daemon version");
    let mut mac = <Hmac<Sha256>>::new_from_slice(key).expect("HMAC accepts any key length");
    mac.update(domain);
    mac.update(client_nonce);
    mac.update(server_nonce);
    mac.update(&daemon_ver_len.to_be_bytes());
    mac.update(daemon_ver);
    mac.update(daemon_id);
    mac.finalize().into_bytes().to_vec()
}

pub fn header(len: u32, ty: u8, flags: u8, channel: u16, epoch: u32, corr: u64) -> Vec<u8> {
    let mut out = Vec::with_capacity(HEADER_LEN);
    out.extend_from_slice(&len.to_le_bytes());
    out.push(ty);
    out.push(flags);
    out.extend_from_slice(&channel.to_le_bytes());
    out.extend_from_slice(&epoch.to_le_bytes());
    out.extend_from_slice(&corr.to_le_bytes());
    out
}

pub fn decode_header(bytes: &[u8]) -> RawFrame {
    assert_eq!(bytes.len(), HEADER_LEN, "header must be 20 bytes");
    RawFrame {
        len: u32::from_le_bytes(bytes[0..4].try_into().expect("len")),
        ty: bytes[4],
        flags: bytes[5],
        channel: u16::from_le_bytes(bytes[6..8].try_into().expect("channel")),
        epoch: u32::from_le_bytes(bytes[8..12].try_into().expect("epoch")),
        corr: u64::from_le_bytes(bytes[12..20].try_into().expect("corr")),
        body: Vec::new(),
    }
}

/// An authenticated raw connection.
type RawWriteSender =
    std::sync::mpsc::SyncSender<(Vec<u8>, tokio::sync::oneshot::Sender<Result<(), String>>)>;

pub struct RawClient {
    stream: UnixStream,
    raw_tx: Option<RawWriteSender>,
    pub daemon_ver: String,
    pub server_nonce: Vec<u8>,
    pub client_nonce: Vec<u8>,
    next_corr: u64,
}

impl RawClient {
    pub async fn connect(info: &Discovered) -> Result<Self, String> {
        Self::connect_with_role(info, "client").await
    }

    pub async fn connect_with_role(info: &Discovered, role: &str) -> Result<Self, String> {
        Self::connect_saying(info, serde_json::json!({"role": role})).await
    }

    /// A connection behind a hello with the members of `said` beside its nonce.
    pub async fn connect_saying(
        info: &Discovered,
        said: serde_json::Value,
    ) -> Result<Self, String> {
        let client = Self::connect_setup_only_saying(info, said).await?;
        let Self {
            mut stream,
            raw_tx: _,
            daemon_ver,
            server_nonce,
            client_nonce,
            next_corr,
        } = client;
        // One absolute deadline spans grant, attach, and commit (protocol §11).
        let deadline = tokio::time::Instant::now() + Duration::from_secs(2);
        let (descriptor, descriptors) =
            host_runtime::setup_socket::activate_client(&mut stream, deadline)
                .await
                .map_err(|err| err.to_string())?;
        // Attach before committing so a grant the client cannot map never becomes an activated connection on the host (protocol §6).
        let (stream_rx, raw_tx, setup_tx) = start_ring_stream_bridge(descriptor, descriptors)?;
        host_runtime::setup_socket::commit_activation(&mut stream, deadline)
            .await
            .map_err(|err| err.to_string())?;
        let setup = stream.into_std().map_err(|err| err.to_string())?;
        setup.set_nonblocking(true).map_err(|err| err.to_string())?;
        setup_tx.send(setup).map_err(|_| {
            "ring bridge stopped before the setup socket was handed over".to_owned()
        })?;
        let stream = UnixStream::from_std(stream_rx).map_err(|err| err.to_string())?;
        Ok(Self {
            stream,
            raw_tx: Some(raw_tx),
            daemon_ver,
            server_nonce,
            client_nonce,
            next_corr,
        })
    }

    pub async fn connect_setup_only(info: &Discovered) -> Result<Self, String> {
        Self::connect_setup_only_with_role(info, "client").await
    }

    pub async fn connect_setup_only_with_role(
        info: &Discovered,
        role: &str,
    ) -> Result<Self, String> {
        Self::connect_setup_only_saying(info, serde_json::json!({"role": role})).await
    }

    /// The proof exchange behind a hello with the members of `said` beside its nonce, or with its values behind the nonce
    /// where it is an array.
    pub async fn connect_setup_only_saying(
        info: &Discovered,
        mut said: serde_json::Value,
    ) -> Result<Self, String> {
        // One absolute deadline spans connect and both authentication messages (protocol §11).
        let deadline = tokio::time::Instant::now() + Duration::from_secs(2);
        let mut stream = tokio::time::timeout_at(deadline, UnixStream::connect(&info.setup_socket))
            .await
            .map_err(|_| "setup socket connect timed out".to_owned())?
            .map_err(|err| err.to_string())?;

        let client_nonce: Vec<u8> = (0u8..32)
            .map(|i| i.wrapping_mul(7).wrapping_add(3))
            .collect();
        let nonce = serde_json::json!(client_nonce);
        match said.as_array_mut() {
            Some(values) => values.insert(0, nonce),
            None => said["client_nonce"] = nonce,
        }
        tokio::time::timeout_at(deadline, write_auth(&mut stream, &said))
            .await
            .map_err(|_| "client nonce write timed out".to_owned())??;

        let server_message = tokio::time::timeout_at(deadline, read_auth(&mut stream))
            .await
            .map_err(|_| "server proof read timed out".to_owned())??;
        let server_nonce =
            byte_array(&server_message["server_nonce"]).ok_or("missing server_nonce")?;
        let daemon_id = byte_array(&server_message["daemon_id"]).ok_or("missing daemon_id")?;
        let server_proof =
            byte_array(&server_message["server_proof"]).ok_or("missing server_proof")?;
        let daemon_ver = server_message["daemon_ver"]
            .as_str()
            .ok_or("missing daemon_ver")?
            .to_owned();

        let expected = proof(
            &info.key,
            SERVER_DOMAIN,
            &client_nonce,
            &server_nonce,
            &daemon_ver,
            &daemon_id,
        );
        if expected != server_proof {
            return Err("server proof mismatch".to_owned());
        }
        if daemon_id.as_slice() != info.daemon_id {
            return Err("daemon id mismatch".to_owned());
        }
        if daemon_ver != info.daemon_ver {
            return Err("daemon version mismatch".to_owned());
        }

        let client_auth = proof(
            &info.key,
            CLIENT_DOMAIN,
            &client_nonce,
            &server_nonce,
            &daemon_ver,
            &daemon_id,
        );
        tokio::time::timeout_at(
            deadline,
            write_auth(
                &mut stream,
                &serde_json::json!({"client_auth": client_auth}),
            ),
        )
        .await
        .map_err(|_| "client auth write timed out".to_owned())??;

        Ok(Self {
            stream,
            raw_tx: None,
            daemon_ver,
            server_nonce,
            client_nonce,
            next_corr: 0,
        })
    }

    /// Allocates the next monotonic consumer correlation.
    pub fn next_corr(&mut self) -> u64 {
        self.next_corr += 1;
        self.next_corr
    }

    pub fn into_stream(self) -> UnixStream {
        self.stream
    }

    pub async fn send_raw(&mut self, bytes: &[u8]) -> std::io::Result<()> {
        let Some(raw_tx) = &self.raw_tx else {
            return self.stream.write_all(bytes).await;
        };
        let (completed, result) = tokio::sync::oneshot::channel();
        raw_tx.send((bytes.to_vec(), completed)).map_err(|_| {
            std::io::Error::new(std::io::ErrorKind::BrokenPipe, "ring bridge closed")
        })?;
        result
            .await
            .map_err(|_| std::io::Error::new(std::io::ErrorKind::BrokenPipe, "ring bridge closed"))?
            .map_err(std::io::Error::other)
    }

    pub async fn send_frame(
        &mut self,
        ty: u8,
        flags: u8,
        channel: u16,
        epoch: u32,
        corr: u64,
        body: &[u8],
    ) -> std::io::Result<()> {
        let mut wire = header(body.len() as u32, ty, flags, channel, epoch, corr);
        wire.extend_from_slice(body);
        self.send_raw(&wire).await
    }

    pub async fn control(&mut self, body: &serde_json::Value) -> std::io::Result<u64> {
        let corr = self.next_corr();
        let encoded = serde_json::to_vec(body).expect("control body serializes");
        self.send_frame(TY_REQUEST, FLAGS_INTERACTIVE, 0, 0, corr, &encoded)
            .await?;
        Ok(corr)
    }

    pub async fn route_open(
        &mut self,
        module_id: &str,
        project_root: &str,
        harness: &str,
        session: &str,
    ) -> Result<(u16, u32), String> {
        self.route_open_target("tool_provider", module_id, project_root, harness, session)
            .await
    }

    pub async fn route_open_target(
        &mut self,
        kind: &str,
        module_id: &str,
        project_root: &str,
        harness: &str,
        session: &str,
    ) -> Result<(u16, u32), String> {
        self.route_open_target_with_fingerprints(
            kind,
            module_id,
            project_root,
            harness,
            session,
            serde_json::Map::new(),
        )
        .await
    }

    pub async fn route_open_target_with_fingerprints(
        &mut self,
        kind: &str,
        module_id: &str,
        project_root: &str,
        harness: &str,
        session: &str,
        credential_fingerprints: serde_json::Map<String, serde_json::Value>,
    ) -> Result<(u16, u32), String> {
        let json = self
            .route_open_answer(
                kind,
                module_id,
                project_root,
                harness,
                session,
                credential_fingerprints,
            )
            .await?;
        Ok((
            u16::try_from(json["route_channel"].as_u64().ok_or("no channel")?)
                .map_err(|_| "channel out of range")?,
            u32::try_from(json["route_epoch"].as_u64().ok_or("no epoch")?)
                .map_err(|_| "epoch out of range")?,
        ))
    }

    /// The answer to a `route.open` that says that the host has no runner for `harness`. A host leaves that out where it
    /// cannot tell within 250 ms, as on a loaded machine, so this asks again for five seconds.
    pub async fn route_open_without_runner(
        &mut self,
        kind: &str,
        module_id: &str,
        project_root: &str,
        harness: &str,
    ) -> Result<serde_json::Value, String> {
        let told = async {
            loop {
                let none = serde_json::Map::new();
                let answer = self
                    .route_open_answer(kind, module_id, project_root, harness, "first", none)
                    .await?;
                if answer.get("harness_unavailable").is_some() {
                    return Ok(answer);
                }
            }
        };
        tokio::time::timeout(Duration::from_secs(5), told)
            .await
            .map_err(|_| format!("no answer says that {harness} has no runner"))?
    }

    /// The whole answer to a `route.open` that the host accepts.
    pub async fn route_open_answer(
        &mut self,
        kind: &str,
        module_id: &str,
        project_root: &str,
        harness: &str,
        session: &str,
        credential_fingerprints: serde_json::Map<String, serde_json::Value>,
    ) -> Result<serde_json::Value, String> {
        let mut identity = serde_json::json!({
            "project_root": project_root,
            "harness": harness,
            "session": session,
        });
        // As the plugins do it: a harness that calls a provider elsewhere claims it by zeros and states nothing of it.
        let not_moved = credential_fingerprints
            .iter()
            .filter(|(_, claim)| **claim != "0".repeat(64))
            .map(|(provider, _)| (provider.clone(), "not_moved".into()));
        identity["provider_addresses"] = not_moved.collect::<serde_json::Map<_, _>>().into();
        identity["credential_fingerprints"] = credential_fingerprints.into();
        self.route_open_identity(kind, module_id, &identity).await
    }

    /// [`Self::route_open_answer`] for an `identity` that the caller has built whole.
    pub async fn route_open_identity(
        &mut self,
        kind: &str,
        module_id: &str,
        identity: &serde_json::Value,
    ) -> Result<serde_json::Value, String> {
        let corr = self
            .control(&serde_json::json!({
                "op": "route.open",
                "target": {"kind": kind, "module_id": module_id},
                "identity": identity,
            }))
            .await
            .map_err(|err| err.to_string())?;
        let (skipped, frame) = self.frames_until_corr(corr, Duration::from_secs(5)).await?;
        for ping in skipped {
            if ping.ty != TY_PING {
                return Err(format!(
                    "unexpected frame type {} before route response",
                    ping.ty
                ));
            }
            if let Some(violation) = connection_frame_violation(&ping) {
                return Err(violation);
            }
            self.send_frame(TY_PONG, ping.flags, 0, 0, ping.corr, &[])
                .await
                .map_err(|err| err.to_string())?;
        }
        if frame.ty == TY_ERROR {
            return Err(frame.error_code());
        }
        if frame.ty != TY_RESPONSE {
            return Err(format!("unexpected route response type {}", frame.ty));
        }
        if let Some(violation) = control_response_violation(&frame) {
            return Err(violation);
        }
        let json = frame.json();
        if json["op"] != "route.open" {
            return Err(format!("response lost its tag: {json}"));
        }
        Ok(json)
    }

    pub async fn expect_frame(&mut self) -> std::io::Result<RawFrame> {
        let mut header_bytes = [0u8; HEADER_LEN];
        self.stream.read_exact(&mut header_bytes).await?;
        let mut frame = decode_header(&header_bytes);
        if frame.len > 0 {
            let mut body = vec![0u8; frame.len as usize];
            self.stream.read_exact(&mut body).await?;
            frame.body = body;
        }
        Ok(frame)
    }

    pub async fn frame_within(&mut self, budget: Duration) -> Result<RawFrame, String> {
        match tokio::time::timeout(budget, self.expect_frame()).await {
            Ok(Ok(frame)) => Ok(frame),
            Ok(Err(err)) => Err(format!("frame read failed: {err}")),
            Err(_) => Err("timed out waiting for a frame".to_owned()),
        }
    }

    pub async fn frames_until_corr(
        &mut self,
        corr: u64,
        budget: Duration,
    ) -> Result<(Vec<RawFrame>, RawFrame), String> {
        let deadline = tokio::time::Instant::now() + budget;
        let mut skipped = Vec::new();
        loop {
            let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
            if remaining.is_zero() {
                return Err(format!("no frame for correlation {corr} within budget"));
            }
            let frame = self.frame_within(remaining).await?;
            if frame.corr == corr && frame.ty != TY_PING {
                return Ok((skipped, frame));
            }
            skipped.push(frame);
        }
    }

    /// Returns true when the host closed the connection without sending more frames.
    pub async fn closed_within(&mut self, budget: Duration) -> bool {
        let mut byte = [0u8; 1];
        match tokio::time::timeout(budget, self.stream.read(&mut byte)).await {
            Ok(Ok(0)) => true,
            Ok(Ok(_)) => false,
            Ok(Err(_)) => true,
            Err(_) => false,
        }
    }

    /// What the host sends until it closes the connection; `None` where it does not close within `budget`.
    pub async fn bytes_until_close(&mut self, budget: Duration) -> Option<Vec<u8>> {
        let mut bytes = Vec::new();
        tokio::time::timeout(budget, self.stream.read_to_end(&mut bytes))
            .await
            .ok()?
            .ok()?;
        Some(bytes)
    }

    pub async fn drain_until_close(&mut self, budget: Duration) -> Vec<RawFrame> {
        let deadline = tokio::time::Instant::now() + budget;
        let mut frames = Vec::new();
        loop {
            let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
            if remaining.is_zero() {
                return frames;
            }
            match self.frame_within(remaining).await {
                Ok(frame) => frames.push(frame),
                Err(_) => return frames,
            }
        }
    }
}

/// Attaches the granted ring on a bridge thread and returns once attachment succeeded. The
/// caller commits activation, then hands the setup socket over through the returned sender;
/// the bridge starts pumping frames only after that handoff.
fn start_ring_stream_bridge(
    descriptor: serde_json::Value,
    descriptors: [rustix::fd::OwnedFd; host_runtime::setup_socket::RING_DESCRIPTOR_COUNT],
) -> Result<
    (
        StdUnixStream,
        RawWriteSender,
        std::sync::mpsc::SyncSender<StdUnixStream>,
    ),
    String,
> {
    let (client_stream, mut bridge_stream) =
        StdUnixStream::pair().map_err(|err| err.to_string())?;
    client_stream
        .set_nonblocking(true)
        .map_err(|err| err.to_string())?;
    bridge_stream
        .set_nonblocking(true)
        .map_err(|err| err.to_string())?;
    let (raw_tx, raw_rx) = std::sync::mpsc::sync_channel::<(
        Vec<u8>,
        tokio::sync::oneshot::Sender<Result<(), String>>,
    )>(64);
    let (ready_tx, ready_rx) = std::sync::mpsc::sync_channel(1);
    let (setup_tx, setup_rx) = std::sync::mpsc::sync_channel::<StdUnixStream>(1);
    std::thread::Builder::new()
        .name("host-raw-ring-client".to_owned())
        .spawn(move || {
            let endpoint =
                host_runtime::ring_transport::RingClientEndpoint::attach_with_descriptors(
                    &descriptor,
                    descriptors,
                );
            let Ok(endpoint) = endpoint else {
                let _ = ready_tx.send(Err(()));
                return;
            };
            if ready_tx.send(Ok(())).is_err() {
                return;
            }
            let Ok(mut setup) = setup_rx.recv() else {
                return;
            };

            let mut inbound = Vec::new();
            let mut outbound = Vec::new();
            let mut host_goodbye = false;
            let mut setup_closed_at: Option<std::time::Instant> = None;
            let mut scratch = [0u8; 64 * 1024];
            loop {
                match raw_rx.try_recv() {
                    Ok((bytes, completed)) => {
                        let result = publish_raw(&endpoint, &bytes, || {
                            pump_host_output(
                                &endpoint,
                                &mut bridge_stream,
                                &mut outbound,
                                &mut host_goodbye,
                                &mut setup_closed_at,
                            )
                        });
                        let _ = completed.send(result);
                    }
                    Err(std::sync::mpsc::TryRecvError::Empty) => {}
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {}
                }
                match bridge_stream.read(&mut scratch) {
                    Ok(0) => break,
                    Ok(read) => inbound.extend_from_slice(&scratch[..read]),
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {}
                    Err(_) => break,
                }

                let mut consumed = 0usize;
                while inbound.len().saturating_sub(consumed) >= HEADER_LEN {
                    let header: [u8; HEADER_LEN] = inbound[consumed..consumed + HEADER_LEN]
                        .try_into()
                        .expect("header length checked");
                    let body_len =
                        u32::from_le_bytes(header[0..4].try_into().expect("length field")) as usize;
                    let Some(frame_len) = HEADER_LEN.checked_add(body_len) else {
                        return;
                    };
                    if inbound.len().saturating_sub(consumed) < frame_len {
                        break;
                    }
                    let body = &inbound[consumed + HEADER_LEN..consumed + frame_len];
                    let Ok(mut reservation) = endpoint.to_host.reserve_until(
                        body.len(),
                        header,
                        std::time::Instant::now() + Duration::from_secs(2),
                    ) else {
                        return;
                    };
                    if reservation.write(body).is_err() || reservation.commit(body.len()).is_err() {
                        return;
                    }
                    consumed += frame_len;
                }
                if consumed != 0 {
                    inbound.drain(..consumed);
                }

                if pump_host_output(
                    &endpoint,
                    &mut bridge_stream,
                    &mut outbound,
                    &mut host_goodbye,
                    &mut setup_closed_at,
                )
                .is_err()
                {
                    break;
                }
                if host_goodbye && outbound.is_empty() {
                    break;
                }
                if setup_closed_at.is_none() {
                    match setup.read(&mut scratch[..1]) {
                        Ok(0) => setup_closed_at = Some(std::time::Instant::now()),
                        Ok(_) => setup_closed_at = Some(std::time::Instant::now()),
                        Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {}
                        Err(_) => setup_closed_at = Some(std::time::Instant::now()),
                    }
                }
                if setup_closed_at
                    .is_some_and(|closed| closed.elapsed() >= Duration::from_millis(500))
                    && outbound.is_empty()
                {
                    break;
                }
                std::thread::sleep(Duration::from_micros(50));
            }

            let goodbye = header(0, TY_GOODBYE, FLAGS_PURE_HEADER, 0, 0, 0);
            if let Ok(reservation) = endpoint.to_host.reserve_until(
                0,
                goodbye.try_into().expect("header has fixed length"),
                std::time::Instant::now() + Duration::from_millis(100),
            ) {
                let _ = reservation.commit(0);
            }
            send_setup_goodbye(&mut setup);
            // Joined teardown (protocol §6): the host closes the setup socket only after its
            // endpoint thread has exited, and a doorbell closed while the host still waits on
            // it is a transport fault that quarantines the ring rather than a clean close.
            wait_for_setup_close(&mut setup, &mut scratch, Duration::from_secs(2));
            let _ = setup.shutdown(std::net::Shutdown::Both);
            drop(endpoint);
        })
        .map_err(|err| err.to_string())?;
    ready_rx
        .recv()
        .map_err(|_| "ring bridge stopped before startup".to_owned())?
        .map_err(|_| "ring bridge could not attach".to_owned())?;
    Ok((client_stream, raw_tx, setup_tx))
}

fn publish_raw(
    endpoint: &host_runtime::ring_transport::RingClientEndpoint,
    bytes: &[u8],
    mut on_backpressure: impl FnMut() -> Result<(), String>,
) -> Result<(), String> {
    let mut offset = 0usize;
    while offset < bytes.len() {
        let header_end = offset
            .checked_add(HEADER_LEN)
            .ok_or_else(|| "frame length overflow".to_owned())?;
        let header: [u8; HEADER_LEN] = bytes
            .get(offset..header_end)
            .ok_or_else(|| "incomplete frame header".to_owned())?
            .try_into()
            .expect("header length checked");
        let body_len = u32::from_le_bytes(header[0..4].try_into().expect("length field")) as usize;
        let body_end = header_end
            .checked_add(body_len)
            .ok_or_else(|| "frame length overflow".to_owned())?;
        let body = bytes
            .get(header_end..body_end)
            .ok_or_else(|| "incomplete frame body".to_owned())?;
        let deadline = std::time::Instant::now() + Duration::from_secs(2);
        let mut reservation = loop {
            match endpoint.to_host.try_reserve(body.len(), header) {
                Ok(reservation) => break reservation,
                Err(shm_transport::backend::ring::ProducerError::Exhausted)
                    if std::time::Instant::now() < deadline =>
                {
                    on_backpressure()?;
                    std::thread::sleep(Duration::from_micros(50));
                }
                Err(error) => {
                    return Err(format!(
                        "{error} at correlation {}",
                        u64::from_le_bytes(header[12..20].try_into().expect("correlation field"))
                    ));
                }
            }
        };
        reservation.write(body).map_err(|error| error.to_string())?;
        reservation
            .commit(body.len())
            .map_err(|error| error.to_string())?;
        offset = body_end;
    }
    Ok(())
}

/// Moves host frames toward the client. The grace behind the setup socket's close, once `setup_closed_at` holds it, is
/// idle time: a pass that held a frame starts it anew, so frames the host published before the close still pass, however
/// long they take.
fn pump_host_output(
    endpoint: &host_runtime::ring_transport::RingClientEndpoint,
    bridge_stream: &mut StdUnixStream,
    outbound: &mut Vec<u8>,
    host_goodbye: &mut bool,
    setup_closed_at: &mut Option<std::time::Instant>,
) -> Result<(), String> {
    // One frame is buffered at a time: a client that stops reading leaves the previous frame
    // unflushed, and the ring stays full so the host's writer sees the stall instead of the bridge absorbing it.
    if outbound.is_empty() {
        match endpoint.try_recv() {
            Ok(Some((header, body))) => {
                *host_goodbye =
                    header.ty as u8 == TY_GOODBYE && header.channel == 0 && header.epoch == 0;
                outbound.extend_from_slice(&header.encode());
                outbound.extend_from_slice(&body);
            }
            Ok(None) => {}
            Err(error) => return Err(error.to_string()),
        }
    }
    if !outbound.is_empty() {
        if let Some(closed) = setup_closed_at {
            *closed = std::time::Instant::now();
        }
        match bridge_stream.write(outbound) {
            Ok(written) => {
                outbound.drain(..written);
            }
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {}
            Err(error) => return Err(error.to_string()),
        }
    }
    Ok(())
}

fn wait_for_setup_close(setup: &mut StdUnixStream, scratch: &mut [u8], budget: Duration) {
    let deadline = std::time::Instant::now() + budget;
    while std::time::Instant::now() < deadline {
        match setup.read(scratch) {
            Ok(0) => return,
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_micros(50));
            }
            Err(_) => return,
        }
    }
}

fn send_setup_goodbye(setup: &mut StdUnixStream) {
    let body = br#"{"type":"goodbye"}"#;
    let _ = setup.write_all(&(body.len() as u32).to_le_bytes());
    let _ = setup.write_all(body);
    let _ = setup.shutdown(std::net::Shutdown::Write);
}

async fn write_auth(stream: &mut UnixStream, value: &serde_json::Value) -> Result<(), String> {
    let body = serde_json::to_vec(value).map_err(|err| err.to_string())?;
    let len = u32::try_from(body.len()).map_err(|_| "auth message too long")?;
    stream
        .write_all(&len.to_le_bytes())
        .await
        .map_err(|err| err.to_string())?;
    stream.write_all(&body).await.map_err(|err| err.to_string())
}

async fn read_auth(stream: &mut UnixStream) -> Result<serde_json::Value, String> {
    let mut len_bytes = [0u8; 4];
    stream
        .read_exact(&mut len_bytes)
        .await
        .map_err(|err| err.to_string())?;
    let len = u32::from_le_bytes(len_bytes);
    if len > MAX_AUTH_MESSAGE_LEN {
        return Err(format!("auth message length {len} over cap"));
    }
    let mut body = vec![0u8; len as usize];
    stream
        .read_exact(&mut body)
        .await
        .map_err(|err| err.to_string())?;
    serde_json::from_slice(&body).map_err(|err| err.to_string())
}

/// Opens a setup-socket connection and returns it without authenticating, for
/// admission and handshake-deadline tests.
pub async fn connect_unauthenticated(info: &Discovered) -> std::io::Result<UnixStream> {
    UnixStream::connect(&info.setup_socket).await
}
