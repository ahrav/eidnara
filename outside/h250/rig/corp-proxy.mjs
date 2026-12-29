// Seat h250: the company's network, as two listeners of one Node.js program. Test scaffolding, no part of the product.
//   node corp-proxy.mjs <dir> <proxyPort> <mirrorPort> [peerReadyFile]
// 1. A forward proxy on 127.0.0.1:<proxyPort>. A CONNECT is answered, the TLS inside it is opened with a certificate
//    that the company's own authority (<dir>/ca.pem, made here) issues for the asked host, and each request is sent on
//    to the real host. The host of Amazon Bedrock's runtime goes to the scripted model of the seat (peerReadyFile).
// 2. A registry mirror on 127.0.0.1:<mirrorPort>: what registry.npmjs.org serves, with the archive addresses in the
//    metadata rewritten to the mirror's own address, as a company's mirror serves it.
// Every CONNECT, request and failed handshake goes to <dir>/proxy.jsonl and <dir>/mirror.jsonl.
import { spawnSync } from "node:child_process";
import { appendFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import http from "node:http";
import https from "node:https";
import net from "node:net";
import tls from "node:tls";

const [DIR, PROXY_PORT, MIRROR_PORT, PEER_READY] = process.argv.slice(2);
const BEDROCK = "bedrock-runtime.us-east-1.amazonaws.com";
mkdirSync(`${DIR}/leaf`, { recursive: true });
const sh = (args, input) => {
    const r = spawnSync("openssl", args, { encoding: "utf8", input });
    if (r.status !== 0) throw new Error(`openssl ${args.join(" ")}: ${r.stderr}`);
    return r.stdout;
};
if (!existsSync(`${DIR}/ca.pem`)) {
    sh(["req", "-x509", "-newkey", "rsa:2048", "-nodes", "-days", "5", "-keyout", `${DIR}/ca.key`, "-out", `${DIR}/ca.pem`, "-subj", "/O=Acme Corp/CN=Acme Corp Inspection Root CA", "-addext", "basicConstraints=critical,CA:TRUE", "-addext", "keyUsage=critical,keyCertSign,cRLSign"]);
    sh(["genrsa", "-out", `${DIR}/leaf.key`, "2048"]);
    // The bundle that stands in for the system's store with the company's root in it.
    writeFileSync(`${DIR}/bundle.pem`, `${readFileSync("/etc/pki/tls/certs/ca-bundle.crt", "utf8")}\n${readFileSync(`${DIR}/ca.pem`, "utf8")}`);
}
const leafKey = readFileSync(`${DIR}/leaf.key`);
const contexts = new Map();
function contextFor(host) {
    let ctx = contexts.get(host);
    if (ctx) return ctx;
    const safe = host.replace(/[^A-Za-z0-9.-]/g, "_");
    const crt = `${DIR}/leaf/${safe}.pem`;
    if (!existsSync(crt)) {
        const isIp = net.isIP(host) !== 0;
        writeFileSync(`${DIR}/leaf/${safe}.ext`, `subjectAltName=${isIp ? "IP" : "DNS"}:${host}\nbasicConstraints=CA:FALSE\nextendedKeyUsage=serverAuth\n`);
        sh(["req", "-new", "-key", `${DIR}/leaf.key`, "-subj", `/O=Acme Corp/CN=${safe.slice(0, 60)}`, "-out", `${DIR}/leaf/${safe}.csr`]);
        sh(["x509", "-req", "-in", `${DIR}/leaf/${safe}.csr`, "-CA", `${DIR}/ca.pem`, "-CAkey", `${DIR}/ca.key`, "-CAcreateserial", "-days", "3", "-extfile", `${DIR}/leaf/${safe}.ext`, "-out", crt]);
    }
    ctx = tls.createSecureContext({ key: leafKey, cert: readFileSync(crt) });
    contexts.set(host, ctx);
    return ctx;
}
const log = (file, record) => appendFileSync(`${DIR}/${file}`, `${JSON.stringify({ at: new Date().toISOString(), ...record })}\n`);
const HOP = new Set(["connection", "keep-alive", "proxy-connection", "proxy-authorization", "transfer-encoding", "upgrade", "te", "trailer"]);
const clean = (headers) => Object.fromEntries(Object.entries(headers).filter(([k]) => !HOP.has(k.toLowerCase())));
const peerPort = () => Number(/tls (\d+)/.exec(readFileSync(PEER_READY, "utf8"))?.[1]);

// The requests inside an opened CONNECT.
const inner = http.createServer((req, res) => {
    const target = req.socket.h250 ?? { host: String(req.headers.host ?? "").split(":")[0], port: 443 };
    if (req.socket.h250) req.socket.h250.requests += 1;
    const toPeer = target.host === BEDROCK && PEER_READY;
    const started = Date.now();
    let sent = 0;
    const upstream = https.request(
        toPeer
            ? { host: "127.0.0.1", port: peerPort(), method: req.method, path: req.url, headers: clean(req.headers), rejectUnauthorized: false, servername: BEDROCK }
            : { host: target.host, port: target.port, method: req.method, path: req.url, headers: clean(req.headers), servername: target.host },
        (up) => {
            res.writeHead(up.statusCode ?? 502, clean(up.headers));
            up.on("data", (c) => { sent += c.length; });
            up.pipe(res);
            up.on("end", () => log("proxy.jsonl", { kind: "request", host: target.host, method: req.method, path: String(req.url).slice(0, 200), status: up.statusCode, bytes: sent, ms: Date.now() - started, agent: req.headers["user-agent"], to: toPeer ? "scripted-model" : "upstream" }));
        },
    );
    upstream.on("error", (error) => {
        log("proxy.jsonl", { kind: "upstream-error", host: target.host, path: String(req.url).slice(0, 200), error: String(error).slice(0, 200), agent: req.headers["user-agent"] });
        if (!res.headersSent) res.writeHead(502, { "content-type": "text/plain" });
        res.end("Acme Corp proxy: the upstream did not answer\n");
    });
    req.pipe(upstream);
});
inner.on("clientError", (_e, socket) => socket.destroy());

const proxy = http.createServer((req, res) => {
    // A plain request through the proxy (http://...).
    let url;
    try { url = new URL(req.url); } catch { res.writeHead(400); res.end("Acme Corp proxy: not a proxy request\n"); return; }
    log("proxy.jsonl", { kind: "plain", host: url.host, method: req.method, path: url.pathname.slice(0, 200), agent: req.headers["user-agent"] });
    const upstream = http.request({ host: url.hostname, port: url.port || 80, method: req.method, path: `${url.pathname}${url.search}`, headers: clean(req.headers) }, (up) => { res.writeHead(up.statusCode ?? 502, clean(up.headers)); up.pipe(res); });
    upstream.on("error", () => { if (!res.headersSent) res.writeHead(502); res.end("Acme Corp proxy: the upstream did not answer\n"); });
    req.pipe(upstream);
});
proxy.on("connect", (req, socket, head) => {
    socket.on("error", () => {});
    const [host = "", port = "443"] = String(req.url).split(":");
    log("proxy.jsonl", { kind: "connect", host, port: Number(port), agent: req.headers["user-agent"] });
    // A company policy of the seat: a login for the proxy (H250_PROXY_AUTH=user:password) and hosts it refuses (H250_PROXY_DENY=suffix,suffix).
    const login = process.env.H250_PROXY_AUTH;
    if (login && req.headers["proxy-authorization"] !== "Basic " + Buffer.from(login).toString("base64")) {
        log("proxy.jsonl", { kind: "407", host, sent_login: req.headers["proxy-authorization"] !== undefined, agent: req.headers["user-agent"] });
        socket.end("HTTP/1.1 407 Proxy Authentication Required\r\nProxy-Authenticate: Basic realm=\"Acme Corp\"\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
        return;
    }
    const denied = (process.env.H250_PROXY_DENY ?? "").split(",").filter(Boolean).find((suffix) => host === suffix || host.endsWith("." + suffix));
    if (denied) {
        const body = "Acme Corp web policy: access to " + host + " is not permitted (category: file sharing and storage). Ask the service desk for an exception.\n";
        log("proxy.jsonl", { kind: "403-policy", host, agent: req.headers["user-agent"] });
        socket.end("HTTP/1.1 403 Forbidden\r\nContent-Type: text/plain\r\nContent-Length: " + Buffer.byteLength(body) + "\r\nConnection: close\r\n\r\n" + body);
        return;
    }
    socket.write("HTTP/1.1 200 Connection Established\r\n\r\n");
    if (head?.length) socket.unshift(head);
    const secure = new tls.TLSSocket(socket, { isServer: true, ALPNProtocols: ["http/1.1"], SNICallback: (name, done) => done(null, contextFor(name || host)), secureContext: contextFor(host) });
    secure.h250 = { host, port: Number(port), requests: 0 };
    secure.on("close", () => { if (secure.h250.requests === 0) log("proxy.jsonl", { kind: "closed-without-request", host, authorized_by_client: secure.alpnProtocol !== undefined && secure.getProtocol() !== null && secure.h250.handshake === true, agent: req.headers["user-agent"] }); });
    secure.on("secure", () => { secure.h250.handshake = true; });
    secure.on("error", (error) => { log("proxy.jsonl", { kind: "handshake-failed", host, error: String(error.message ?? error).slice(0, 200), agent: req.headers["user-agent"] }); socket.destroy(); });
    socket.on("error", () => secure.destroy());
    inner.emit("connection", secure);
});
proxy.on("clientError", (_e, socket) => socket.destroy());
process.on("uncaughtException", (error) => log("proxy.jsonl", { kind: "proxy-fault", error: String(error).slice(0, 200) }));
await new Promise((r) => proxy.listen(Number(PROXY_PORT), "127.0.0.1", r));

// The mirror.
const MIRROR = `http://127.0.0.1:${MIRROR_PORT}/`;
const mirror = http.createServer((req, res) => {
    const tarball = /\.tgz$/.test(String(req.url).split("?")[0]);
    const headers = { ...clean(req.headers), host: "registry.npmjs.org" };
    if (!tarball) headers["accept-encoding"] = "identity";
    const upstream = https.request({ host: "registry.npmjs.org", port: 443, method: req.method, path: req.url, headers }, (up) => {
        const type = String(up.headers["content-type"] ?? "");
        if (tarball || !type.includes("json")) {
            res.writeHead(up.statusCode ?? 502, clean(up.headers));
            up.pipe(res);
            up.on("end", () => log("mirror.jsonl", { path: String(req.url).slice(0, 160), status: up.statusCode, agent: req.headers["user-agent"] }));
            return;
        }
        const chunks = [];
        up.on("data", (c) => chunks.push(c));
        up.on("end", () => {
            const body = Buffer.from(Buffer.concat(chunks).toString("utf8").replaceAll("https://registry.npmjs.org/", MIRROR));
            const out = clean(up.headers);
            delete out["content-length"];
            delete out.etag;
            res.writeHead(up.statusCode ?? 502, { ...out, "content-length": String(body.length) });
            res.end(body);
            log("mirror.jsonl", { path: String(req.url).slice(0, 160), status: up.statusCode, agent: req.headers["user-agent"], rewritten: true });
        });
    });
    upstream.on("error", (error) => { log("mirror.jsonl", { path: req.url, error: String(error).slice(0, 200) }); if (!res.headersSent) res.writeHead(502); res.end(); });
    req.pipe(upstream);
});
await new Promise((r) => mirror.listen(Number(MIRROR_PORT), "127.0.0.1", r));
writeFileSync(`${DIR}/ready`, `proxy http://127.0.0.1:${PROXY_PORT} mirror ${MIRROR} pid ${process.pid}\n`);
console.log(`corp ready: proxy ${PROXY_PORT}, mirror ${MIRROR_PORT}`);
