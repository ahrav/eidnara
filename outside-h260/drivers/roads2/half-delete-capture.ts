// half-delete-capture.ts (seat h260): is a waiting capture job of a half-deleted session stored as a memory behind the next start?
// Root: helper W's killed week root (w/b/d): Pi and OpenCode sessions with waiting capture jobs, written by the tip's
// daemon with the repository's scripted Bedrock peer as its model.
// Phase A: the daemon runs with a proxy address where nothing listens (no capture is stored). For one session after
// another that has a waiting user job: the wire's `session.delete`, then SIGKILL of the daemon a few milliseconds
// later, then the checker's U01 on the stopped root. It ends at the first session that U01 names (the kernel step
// committed, the Memory Store step did not).
// Phase B: the daemon is started with the scripted peer alive; the peer answers every capture request with one memory
// for each user message. Behind 60 s the daemon is stopped and the stores are read: the victim's jobs, and the
// memories whose provenance names the victim's session. No text of a message is printed.
import { Database } from "bun:sqlite";
import { spawnSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";

const SRC = "/data/tsw/checkout";
const E2E = `${SRC}/packages/e2e-tests/src`;
const { BedrockPeer } = await import(`${E2E}/bedrock-peer/server.ts`);
const { startTlsFront } = await import(`${E2E}/bedrock-peer/tls-front.ts`);
const { AWS_ENV, CREDENTIALS } = await import(`${E2E}/bedrock-peer/scenario.ts`);
const { dialDaemon } = await import(`${E2E}/rust-runner/dial.ts`);

const W = "/data/tsw/tmp/h260.FVfAD5/w";
const ROOT = join(W, "b");
const DATA = join(ROOT, "d");
const LAUNCHER = join(W, "inst/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host");
const CHECKER = "/home/tsw/research/outside/h260/rootcheck/rootcheck.ts";
const connectionFile = join(DATA, "eidnara/run/connection.json");
const log = (name: string, value: unknown): void => console.log(`${new Date().toISOString()} ${name}: ${typeof value === "string" ? value : JSON.stringify(value)}`);

const peer = new BedrockPeer(CREDENTIALS);
await peer.start();
const front = await startTlsFront(peer);
let captureCalls = 0;
let memoriesOffered = 0;
peer.says = (caller: string, request: { lastUser: string }) => {
    if (caller !== "memory_capture") return caller === "conversation" ? "Noted." : undefined;
    captureCalls += 1;
    let messages: { id: string; role: string; text: string }[] = [];
    try {
        const parsed = JSON.parse(request.lastUser.slice(request.lastUser.indexOf("{")));
        if (Array.isArray(parsed.messages)) messages = parsed.messages;
    } catch {
        messages = [];
    }
    return JSON.stringify({
        version: 1,
        decisions: messages.map((source) => {
            const quote = source.text.split("\n")[0]?.slice(0, 120) ?? "";
            const memories = source.role === "user" && quote.length > 8 ? [{ category: "PROJECT_RULES", content: quote, quote, speaker: "user" }] : [];
            memoriesOffered += memories.length;
            return { message_id: source.id, memories };
        }),
    });
};
peer.holds = () => {
    if (peer.requests.length > 64) peer.requests.length = 0;
    return undefined;
};

const base: Record<string, string> = {
    PATH: "/opt/node/line-24/bin:/usr/local/bin:/usr/bin:/bin",
    HOME: join(W, "h"),
    XDG_CACHE_HOME: join(W, "cache"),
    TMPDIR: join(W, "t"),
    XDG_DATA_HOME: DATA,
    XDG_CONFIG_HOME: join(ROOT, "oc/config"),
    USER: "tsw",
    LOGNAME: "tsw",
    LANG: "C.UTF-8",
    ...AWS_ENV,
    AWS_EC2_METADATA_DISABLED: "true",
    AWS_BEDROCK_FORCE_HTTP1: "1",
    NO_PROXY: "127.0.0.1,localhost,::1",
    no_proxy: "127.0.0.1,localhost,::1",
};
const dead = { ...base, HTTPS_PROXY: "http://127.0.0.1:9", https_proxy: "http://127.0.0.1:9" };
const live = { ...base, HTTPS_PROXY: front.env.HTTPS_PROXY as string, https_proxy: front.env.HTTPS_PROXY as string, NODE_EXTRA_CA_CERTS: front.env.NODE_EXTRA_CA_CERTS as string };
const launch = (args: string[], env: Record<string, string>) => {
    const ran = spawnSync(LAUNCHER, args, { encoding: "utf8", env, timeout: 300_000, input: "" });
    return `${ran.status} ${(ran.stdout ?? "").slice(0, 110)}`;
};
const daemonPid = (): number | undefined => {
    try {
        const record = JSON.parse(readFileSync(join(DATA, "eidnara/run/host-lifecycle.json"), "utf8"));
        return typeof record.pid === "number" && record.phase === "running" ? record.pid : undefined;
    } catch {
        return undefined;
    }
};
const storeRows = <T>(sql: string, ...params: unknown[]): T[] => {
    const db = new Database(join(DATA, "eidnara/context/store.db"), { readonly: true });
    try {
        return db.query(sql).all(...(params as never[])) as T[];
    } finally {
        db.close();
    }
};
const check = (): { rule: string; bad: number; examples: string[] }[] => {
    const ran = spawnSync("bun", [CHECKER, DATA, "--json", "--only=U01,Q03"], { encoding: "utf8", env: { ...process.env, TMPDIR: join(W, "t") } });
    return JSON.parse(ran.stdout.trim().split("\n").pop() ?? "{}").results ?? [];
};
const open = async (identity: { project_root: string; harness: string; session: string }) => {
    const client = await dialDaemon({ connectionFile, identity, targetKind: "tool_provider" } as never);
    const route = await client.routeOpen({ kind: "tool_provider", module_id: "context" } as never, identity as never);
    return { client, route };
};
const served = async (identity: { project_root: string; harness: string; session: string }): Promise<void> => {
    for (let i = 0; i < 120; i += 1) {
        try {
            const { client, route } = await open(identity);
            const answer = await client.request(route, { method: "memory.capture.status", session_id: identity.session }, { timeoutMs: 5_000 } as never).catch((error: unknown) => String(error));
            await client.closeAsync().catch(() => undefined);
            if (typeof answer === "object") return;
        } catch {
            // the daemon is still starting
        }
        await Bun.sleep(500);
    }
};

// ---- phase A: a session whose delete a kill cuts between its two steps ----------------------------------------------
interface Candidate {
    session: string;
    harness: string;
    project_root: string;
    waiting_user_jobs: number;
}
const candidates = storeRows<Candidate>(
    `SELECT j.session_id session, j.harness harness, r.project_root project_root, SUM(j.role='user') waiting_user_jobs
       FROM memory_capture_jobs j JOIN transform_session_roots r ON r.session_id=j.session_id
      WHERE j.commit_seq IS NULL AND j.abandoned_at_ms IS NULL GROUP BY 1,2,3 HAVING waiting_user_jobs>0 ORDER BY waiting_user_jobs DESC`,
);
log("candidates", candidates.map((candidate) => `${candidate.harness} ${candidate.session} waiting user jobs ${candidate.waiting_user_jobs}`));
const delays = [2, 4, 6, 9, 12, 16, 20, 26, 32, 40, 50];
let victim: Candidate | undefined;
let attempt = 0;
for (const candidate of candidates) {
    const identity = { project_root: candidate.project_root, harness: candidate.harness, session: candidate.session };
    log("start (dead proxy)", launch(["start"], dead));
    await served(identity);
    const pid = daemonPid();
    if (pid === undefined) throw new Error("no running daemon in the root's own lifecycle record");
    const { client, route } = await open(identity);
    const delay = delays[attempt % delays.length] as number;
    attempt += 1;
    const sent = Date.now();
    const pending = client.request(route, { method: "session.delete", session_id: candidate.session }, { timeoutMs: 15_000 } as never).then(
        (answer: unknown) => JSON.stringify(answer).slice(0, 80),
        (error: unknown) => `no answer: ${String(error).slice(0, 70)}`,
    );
    await Bun.sleep(delay);
    process.kill(pid, "SIGKILL");
    const killedAt = Date.now() - sent;
    for (let i = 0; i < 200 && existsSync(`/proc/${pid}`); i += 1) await Bun.sleep(25);
    const answer = await pending;
    await client.closeAsync().catch(() => undefined);
    const results = check();
    const u01 = results.find((result) => result.rule === "U01");
    const left = storeRows<{ n: number }>("SELECT COUNT(*) n FROM memory_capture_jobs WHERE session_id=? AND commit_seq IS NULL AND abandoned_at_ms IS NULL", candidate.session)[0]?.n ?? 0;
    log("attempt", { session: candidate.session, harness: candidate.harness, delay, killedAt, answer, u01: u01?.bad, waiting_jobs_left: left });
    if ((u01?.examples ?? []).some((example) => example.startsWith(candidate.session))) {
        victim = candidate;
        break;
    }
}
if (!victim) {
    log("result", "no kill fell between the two steps; nothing established");
    await front.stop?.();
    await peer.stop?.();
    process.exit(3);
}
const jobsBefore = storeRows<{ job_id: string; role: string; bytes: number; commit_seq: number | null }>(
    "SELECT job_id, role, length(text) bytes, commit_seq FROM memory_capture_jobs WHERE session_id=?",
    victim.session,
);
log("half-deleted", { session: victim.session, harness: victim.harness, jobs: jobsBefore.map((job) => `${job.role} ${job.bytes} bytes ${job.commit_seq === null ? "waiting" : `stored@${job.commit_seq}`}`) });
spawnSync("cp", ["-a", `${DATA}/.`, "/data/tsw/tmp/h260.FVfAD5/x/hc-half-deleted/"]);

// ---- phase B: the next start, with a model that answers -------------------------------------------------------------
log("start (live scripted model)", launch(["start"], live));
const identity = { project_root: victim.project_root, harness: victim.harness, session: victim.session };
await served(identity);
for (let waited = 0; waited < 90; waited += 5) {
    await Bun.sleep(5_000);
    const { client, route } = await open(identity);
    const status = await client.request(route, { method: "memory.capture.status", session_id: victim.session }, { timeoutMs: 5_000 } as never).catch((error: unknown) => String(error).slice(0, 80));
    await client.closeAsync().catch(() => undefined);
    const left = storeRows<{ n: number }>("SELECT COUNT(*) n FROM memory_capture_jobs WHERE session_id=? AND commit_seq IS NULL AND abandoned_at_ms IS NULL", victim.session)[0]?.n ?? 0;
    log(`behind ${waited + 5} s`, { status, victim_jobs_waiting: left, capture_calls: captureCalls, memories_offered: memoriesOffered });
    if (left === 0) break;
}
log("stop", launch(["stop"], live));
await Bun.sleep(1_000);
log("status", launch(["status"], live));
spawnSync("cp", ["-a", `${DATA}/.`, "/data/tsw/tmp/h260.FVfAD5/x/hc-after-capture/"]);
const jobsAfter = storeRows<{ job_id: string; role: string; bytes: number; commit_seq: number | null; abandoned: number | null; last_error: string | null }>(
    "SELECT job_id, role, length(text) bytes, commit_seq, abandoned_at_ms abandoned, last_error FROM memory_capture_jobs WHERE session_id=?",
    victim.session,
);
log("the victim's jobs behind the start", jobsAfter.map((job) => `${job.role} ${job.commit_seq === null ? (job.abandoned === null ? "waiting" : "given up") : `stored@${job.commit_seq}`}${job.last_error ? ` error ${job.last_error.slice(0, 60)}` : ""}`));
const kernel = new Database(join(DATA, "eidnara/context/kernel/kernel.sqlite"), { readonly: true });
const memories: string[] = [];
for (const row of kernel.query("SELECT object_id, created_commit_seq created, invalidated_commit_seq ended, CAST(decision_payload AS TEXT) payload FROM decisions").all() as { object_id: string; created: number; ended: number | null; payload: string }[]) {
    try {
        const rationale = JSON.parse(JSON.parse(row.payload).rationale);
        if (rationale.session === victim.session) memories.push(`${row.object_id} born@${row.created} ${row.ended === null ? "live" : `ended@${row.ended}`} from message ${rationale.message}`);
    } catch {
        // a memory with a plain rationale
    }
}
const deleted = kernel.query("SELECT COUNT(*) n, SUM(deleted_at IS NOT NULL) deleted, MAX(created_commit_seq) last_record FROM use_outcomes WHERE session_id=?").get(victim.session);
const tip = kernel.query("SELECT MAX(commit_seq) tip FROM commit_log").get();
kernel.close();
log("the victim's use records", deleted);
log("kernel tip", tip);
log("memories whose provenance names the victim's session", memories);
await front.stop?.();
await peer.stop?.();
process.exit(0);
