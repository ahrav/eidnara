//! The host-executable helper tests redirect admitted destinations to a loopback fake
//! through a debug-only seam, so they compile only with debug assertions.
#![cfg(debug_assertions)]

use std::io::Write;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use host_runtime::model_execution::aws_helper::{
    HELPER_ARG, HelperFailure, HelperReport, HelperRequest, MAX_REQUEST_BYTES, Renewal,
};
use host_runtime::model_execution::aws_profile::{CapturedProfileInput, admit};
use host_runtime::model_execution::network::HelperNetwork;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio_rustls::TlsAcceptor;

const BIN: &str = env!("CARGO_BIN_EXE_eidnara-host");
const TOKEN_FILE: &str = ".aws/sso/cache/ee0bfd2552fbd840c02cc48b6e823320543c450f.json";

const SSO_CONFIG: &str = "\
[profile dev]
sso_session = corp
sso_account_id = 111122223333
sso_role_name = Dev
[sso-session corp]
sso_region = us-east-1
sso_start_url = https://d-1234567890.awsapps.com/start
";

fn canonical_request() -> Vec<u8> {
    let graph = admit(CapturedProfileInput {
        profile: "dev",
        region: "us-west-2",
        config: SSO_CONFIG.as_bytes(),
        credentials: b"",
    })
    .expect("fixture admits");
    serde_json::to_vec(&HelperRequest::from_graph(&graph)).unwrap()
}

fn write_token(home: &std::path::Path) {
    let expires = SystemTime::now() + Duration::from_secs(3600);
    let secs = expires.duration_since(UNIX_EPOCH).unwrap().as_secs();
    let at = chrono::DateTime::from_timestamp(i64::try_from(secs).unwrap(), 0)
        .unwrap()
        .format("%Y-%m-%dT%H:%M:%SZ");
    let path = home.join(TOKEN_FILE);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(
        path,
        format!(
            r#"{{"accessToken":"access-canary","expiresAt":"{at}","region":"us-east-1","startUrl":"https://d-1234567890.awsapps.com/start"}}"#
        ),
    )
    .unwrap();
}

/// One-request-per-connection HTTP/1.1 fake that answers the SSO portal and records
/// each request line.
async fn fake_portal(listener: TcpListener, seen: Arc<Mutex<Vec<String>>>) {
    loop {
        let Ok((mut stream, _)) = listener.accept().await else {
            return;
        };
        let head = read_head(&mut stream).await;
        let line = head.lines().next().unwrap_or_default().to_owned();
        let bearer = head
            .lines()
            .any(|l| l.eq_ignore_ascii_case("x-amz-sso_bearer_token: access-canary"));
        seen.lock().unwrap().push(format!("{line} bearer={bearer}"));
        stream.write_all(portal_answer().as_bytes()).await.ok();
    }
}

async fn read_head(stream: &mut (impl AsyncRead + Unpin)) -> String {
    let mut buffer = Vec::new();
    let mut chunk = [0u8; 4096];
    while !buffer.windows(4).any(|w| w == b"\r\n\r\n") {
        match stream.read(&mut chunk).await {
            Ok(0) | Err(_) => break,
            Ok(n) => buffer.extend_from_slice(&chunk[..n]),
        }
    }
    String::from_utf8_lossy(&buffer).to_string()
}

fn portal_answer() -> String {
    let expiration = (SystemTime::now() + Duration::from_secs(3600))
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis();
    let (id, secret, token) = ("ASIAFAKEPORTAL", "portal-secret", "portal-token");
    let body = format!(
        r#"{{"roleCredentials":{{"accessKeyId":"{id}","secretAccessKey":"{secret}","sessionToken":"{token}","expiration":{expiration}}}}}"#
    );
    format!(
        "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
        body.len()
    )
}

const PORTAL_HOST: &str = "portal.sso.us-east-1.amazonaws.com";
/// The header with which a client sends the login of [`Proxy::address`].
fn proxy_login() -> String {
    let login = STANDARD.encode("user:hunter-two");
    format!("proxy-authorization: Basic {login}")
}

/// A company's proxy on loopback: it asks for a password, and it ends the encrypted connection
/// itself under an authority of its own.
struct Proxy {
    portal: Portal,
    /// The authority's certificate as PEM.
    authority: String,
}

impl Proxy {
    fn start() -> Self {
        let mut params = rcgen::CertificateParams::new(Vec::<String>::new()).unwrap();
        params.is_ca = rcgen::IsCa::Ca(rcgen::BasicConstraints::Unconstrained);
        let key = rcgen::KeyPair::generate().unwrap();
        let authority = rcgen::CertifiedIssuer::self_signed(params, key).unwrap();
        let leaf_key = rcgen::KeyPair::generate().unwrap();
        let leaf = rcgen::CertificateParams::new(vec![PORTAL_HOST.to_owned()])
            .unwrap()
            .signed_by(&leaf_key, &authority)
            .unwrap();
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let config = rustls::ServerConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(
                vec![leaf.der().clone()],
                rustls::pki_types::PrivateKeyDer::try_from(leaf_key.serialize_der()).unwrap(),
            )
            .unwrap();
        let acceptor = TlsAcceptor::from(Arc::new(config));
        let portal = Portal::serve(|listener, seen| proxy(listener, acceptor, seen));
        Self {
            portal,
            authority: AsRef::<rcgen::Certificate>::as_ref(&authority).pem(),
        }
    }

    /// The proxy's address with `login` in it.
    fn address(&self, login: &str) -> String {
        self.portal
            .origin
            .replace("http://", &format!("http://{login}@"))
    }
}

async fn proxy(listener: TcpListener, acceptor: TlsAcceptor, seen: Arc<Mutex<Vec<String>>>) {
    loop {
        let Ok((mut stream, _)) = listener.accept().await else {
            return;
        };
        let head = read_head(&mut stream).await;
        let line = head.lines().next().unwrap_or_default().to_owned();
        let known = head.lines().any(|l| {
            let (name, value) = l.split_once(": ").unwrap_or_default();
            format!("{}: {value}", name.to_ascii_lowercase()) == proxy_login()
        });
        seen.lock().unwrap().push(format!("{line} known={known}"));
        if !known {
            let refusal = b"HTTP/1.1 407 Proxy Authentication Required\r\n\r\n";
            stream.write_all(refusal).await.ok();
            continue;
        }
        stream.write_all(b"HTTP/1.1 200 OK\r\n\r\n").await.ok();
        // A client that does not trust the authority ends the handshake.
        let Ok(mut stream) = acceptor.accept(stream).await else {
            continue;
        };
        let head = read_head(&mut stream).await;
        let line = head.lines().next().unwrap_or_default().to_owned();
        seen.lock().unwrap().push(line);
        stream.write_all(portal_answer().as_bytes()).await.ok();
        stream.shutdown().await.ok();
    }
}

struct Portal {
    runtime: tokio::runtime::Runtime,
    origin: String,
    seen: Arc<Mutex<Vec<String>>>,
}

impl Portal {
    fn start() -> Self {
        Self::serve(fake_portal)
    }

    fn serve<F: Future<Output = ()> + Send + 'static>(
        peer: impl FnOnce(TcpListener, Arc<Mutex<Vec<String>>>) -> F,
    ) -> Self {
        let runtime = tokio::runtime::Runtime::new().unwrap();
        let listener = runtime.block_on(TcpListener::bind("127.0.0.1:0")).unwrap();
        let origin = format!("http://{}", listener.local_addr().unwrap());
        let seen = Arc::new(Mutex::new(Vec::new()));
        runtime.spawn(peer(listener, Arc::clone(&seen)));
        Self {
            runtime,
            origin,
            seen,
        }
    }

    fn seen(&self) -> Vec<String> {
        let _ = &self.runtime;
        self.seen.lock().unwrap().clone()
    }
}

fn run_helper(
    home: &std::path::Path,
    origin: &str,
    extra_env: &[(&str, &str)],
    stdin: &[u8],
) -> (HelperReport, String) {
    let mut child = Command::new(BIN)
        .arg(HELPER_ARG)
        .env_clear()
        .env("HOME", home)
        .env("AWS_ACCESS_KEY_ID", "AKIAAMBIENTPOISON")
        .env("AWS_SECRET_ACCESS_KEY", "ambient-poison-secret")
        .env("AWS_PROFILE", "ambient")
        .env("AWS_REGION", "eu-west-1")
        .env("AWS_CONFIG_FILE", "/nonexistent/poison")
        .env("EIDNARA_HOST_TEST_AWS_ORIGIN", origin)
        .envs(extra_env.iter().copied())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("helper spawns");
    child.stdin.take().unwrap().write_all(stdin).ok();
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stderr.is_empty(), "helper wrote to stderr");
    let stdout = String::from_utf8(output.stdout).unwrap();
    (
        serde_json::from_str(&stdout).expect("bounded report"),
        stdout,
    )
}

fn assert_failed(report: &HelperReport, failure: HelperFailure) {
    assert!(matches!(
        report,
        HelperReport::Failed { failure: observed, renewal: Renewal::NotStarted } if *observed == failure
    ));
}

#[test]
fn the_host_executable_acquires_in_helper_mode_before_host_initialization() {
    let home = tempfile::tempdir().unwrap();
    write_token(home.path());
    let portal = Portal::start();

    let (report, stdout) = run_helper(home.path(), &portal.origin, &[], &canonical_request());
    let HelperReport::Credentials {
        access_key_id,
        session_token,
        renewal,
        ..
    } = report
    else {
        panic!("expected credentials");
    };
    assert_eq!(access_key_id, "ASIAFAKEPORTAL");
    assert_eq!(*session_token, "portal-token");
    assert_eq!(renewal, Renewal::NotStarted);
    assert!(!stdout.contains("access-canary") && !stdout.contains("poison"));
    let seen = portal.seen();
    assert_eq!(seen.len(), 1, "{seen:?}");
    assert!(
        seen[0].starts_with("GET /federation/credentials?"),
        "{seen:?}"
    );
    assert!(seen[0].ends_with("bearer=true"), "{seen:?}");
    assert!(!home.path().join(".aws/config").exists());

    let foreign = [("AWS_ENDPOINT_URL_SSO", "https://attacker.example")];
    let (report, _) = run_helper(home.path(), &portal.origin, &foreign, &canonical_request());
    assert_failed(&report, HelperFailure::DestinationRefused);
    assert_eq!(
        portal.seen().len(),
        1,
        "a refused destination sends nothing"
    );
}

/// The user's proxy carries the helper's requests, with the password of its address, and the
/// user's certificates stand beside the usual roots. No report quotes the address.
#[test]
fn the_helper_goes_through_the_users_proxy_under_the_users_certificates() {
    let home = tempfile::tempdir().unwrap();
    write_token(home.path());
    let proxy = Proxy::start();
    let stranger = rcgen::generate_simple_self_signed(vec!["other.corp".to_owned()]).unwrap();
    let known = proxy.address("user:hunter-two");
    let run = |address: &str, certificates: Option<&str>| {
        let mut request: HelperRequest = serde_json::from_slice(&canonical_request()).unwrap();
        request.network = Some(HelperNetwork {
            proxy: Some(address.to_owned().into()),
            no_proxy: Some("intern.corp".to_owned().into()),
            certificates: certificates.map(str::to_owned),
        });
        // Without a test origin the helper asks for the portal's own address.
        let stdin = serde_json::to_vec(&request).unwrap();
        let (report, stdout) = run_helper(home.path(), "", &[], &stdin);
        assert!(!stdout.contains("hunter"), "{stdout}");
        (
            report,
            std::mem::take(&mut *proxy.portal.seen.lock().unwrap()),
        )
    };
    let connect = format!("CONNECT {PORTAL_HOST}:443 HTTP/1.1");

    let (report, seen) = run(&known, Some(&proxy.authority));
    assert!(
        matches!(&report, HelperReport::Credentials { access_key_id, .. } if access_key_id == "ASIAFAKEPORTAL")
    );
    assert_eq!(seen[0], format!("{connect} known=true"));
    // Inside the tunnel the pinned client names the whole address, a form that every HTTP/1.1 server has to take.
    let target = seen[1].strip_prefix("GET ").unwrap_or_default();
    let origin = format!("https://{PORTAL_HOST}");
    let path = target.strip_prefix(&origin).unwrap_or(target);
    assert!(path.starts_with("/federation/credentials?"), "{seen:?}");

    // An address without a scheme is a plain HTTP proxy's, as for the harnesses. One that holds a
    // login as well is refused, and nothing is sent.
    let bare = |address: &str| address.trim_start_matches("http://").to_owned();
    let (report, seen) = run(&bare(&proxy.portal.origin), Some(&proxy.authority));
    assert_failed(&report, HelperFailure::ProviderError);
    assert_eq!(seen, [format!("{connect} known=false")]);
    let (report, seen) = run(&bare(&known), Some(&proxy.authority));
    assert_failed(&report, HelperFailure::Proxy);
    assert!(seen.is_empty(), "{seen:?}");

    for certificates in [None, Some(stranger.cert.pem())] {
        let (report, seen) = run(&known, certificates.as_deref());
        assert_failed(&report, HelperFailure::ProviderError);
        assert_eq!(
            seen,
            [format!("{connect} known=true")],
            "no request is sent"
        );
    }
    let (report, seen) = run(&proxy.address("user:hunter-three"), Some(&proxy.authority));
    assert_failed(&report, HelperFailure::ProviderError);
    assert_eq!(seen, [format!("{connect} known=false")]);
    for address in [
        "http://user:hunter-two@",
        "socks5://user:hunter-two@proxy.corp",
    ] {
        let (report, seen) = run(address, Some(&proxy.authority));
        assert_failed(&report, HelperFailure::Proxy);
        assert!(seen.is_empty(), "{seen:?}");
    }
}

#[test]
fn the_host_executable_refuses_invalid_input_without_network() {
    let home = tempfile::tempdir().unwrap();
    let portal = Portal::start();
    let mut noncanonical: serde_json::Value = serde_json::from_slice(&canonical_request()).unwrap();
    noncanonical["config"] = SSO_CONFIG
        .replace(
            "[profile dev]\n",
            "[profile dev]\ncredential_process = /bin/true\n",
        )
        .into();
    for stdin in [
        b"not json".to_vec(),
        br#"{"profile":"dev","region":"us-west-2","config":"","extra":1}"#.to_vec(),
        serde_json::to_vec(&noncanonical).unwrap(),
        vec![b' '; MAX_REQUEST_BYTES + 1],
    ] {
        let (report, _) = run_helper(home.path(), &portal.origin, &[], &stdin);
        assert_failed(&report, HelperFailure::InvalidInput);
    }
    let (report, _) = run_helper(home.path(), &portal.origin, &[], &canonical_request());
    assert!(matches!(
        report,
        HelperReport::Failed {
            renewal: Renewal::NotStarted,
            ..
        }
    ));
    assert!(portal.seen().is_empty(), "no request without a login");
}
