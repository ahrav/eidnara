// Seat h330 rig, part 2: the daemon's doors on the wire. bun wire.ts <tag> <outDir> <arm> [fault]; TMPDIR is the cell's own directory.
// A made-up word is handed to each door of the Context route under a source that does not permit it (the arm), every
// write call of the daemon is recorded by strace with its bytes, and every file below the cell's directory is searched:
// at rest, behind a SIGKILL of the daemon, behind its restart and behind its orderly stop.
// Arms: on (all consents given: the control of the search), capoff (the user's file turns memory.auto_capture off),
// memoff (the user's file turns memory off), projoff (the project's own file turns memory off), unread (the user's file
// is no JSON), flip (on, then the user's file turns capture off between the hand-in and the work), flipmem (on, then the
// user's file turns memory off), flipwork (on, then the user's file turns capture off between the work's lease and its hand-back).
// Fault: none, or race:<ms> (the daemon is ended <ms> behind the send of each hand-in, with no wait for its answer), or
// racews:<ms> (the same for the work's hand-back alone), or racejf:<ms> (for the finish of an artifact upload alone), or pause:<ms> (the daemon is held by SIGSTOP that long behind
// the send of each hand-in, searched while it is held, and let go on). The arm slow puts a FIFO where the user's file stood.
// The arms ingest (as on) and ingestoff (as memoff) add the artifact ingest: two pages of an upload that is not finished
// ahead of the kill, its finish behind the restart, and a second upload whose finish follows a search of its staged page.
// After the rig of seat h322 (outside/h322/rig/day-pi.ts).
import type { ChildProcess } from "node:child_process";
import { createHash } from "node:crypto";
import { chmodSync, copyFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { awaitStore } from "../../../packages/e2e-tests/src/pi-runner/rust-fixture";
import { HermeticHostStack } from "../../../packages/e2e-tests/src/rust-runner/hermetic-host";
import { writeUserFile } from "../../../packages/e2e-tests/src/user-file";
import { doorsOf, mark, type Scan, Scanner } from "./lib";
import { straceHits, type WriteHit } from "./strace";

const [tag, outDir, arm = "on", fault = "none"] = process.argv.slice(2) as [string, string, string?, string?];
const REAL = process.env.H330_FIXTURE || `${import.meta.dir}/../../../target/debug/examples/direct_host_fixture`;
const root = process.env.TMPDIR as string;
const records = join(root, "records");
const base = join(root, "c");
const dataDir = join(base, "host");
const hostLogs = join(base, "host-logs");
const work = join(base, "work");
const work2 = join(base, "work2");
for (const dir of [records, base, dataDir, hostLogs, work, work2]) mkdirSync(dir, { recursive: true });
const scanner = new Scanner(tag);
const t0 = Date.now();
const TRACED = "write,pwrite64,writev,pwritev,pwritev2,rename,renameat,renameat2,unlink,unlinkat,ftruncate,fsync,fdatasync";
const wrapper = join(records, "daemon.sh");
writeFileSync(
    wrapper,
    `#!/bin/sh
R=${records}
k=$(cat "$R/starts" 2>/dev/null || echo 0); k=$((k+1)); echo "$k" > "$R/starts"
exec strace -f --kill-on-exit -qq -y -tt -xx -s 300000 -o "$R/strace.$k.txt" -e trace=${TRACED} ${REAL} "$@"
`,
);
chmodSync(wrapper, 0o755);

const consents = (capture: boolean, memory: boolean) => ({
    history_summarizer: { module_model: "fixture/deterministic" },
    memory: { enabled: memory, auto_capture: capture, auto_promote: true },
    source_capture: { enabled: true },
});
const userFile = join(dataDir, "fixture-config", "eidnara", "eidnara.jsonc");
// The arm plan starts as the arm on does.
const startConfig = arm === "capoff" ? consents(false, true) : arm === "memoff" || arm === "ingestoff" ? consents(false, false) : consents(true, true);
if (arm === "projoff") {
    mkdirSync(join(work, ".eidnara"), { recursive: true });
    writeFileSync(join(work, ".eidnara", "eidnara.jsonc"), JSON.stringify({ memory: { enabled: false } }));
}

interface Door { code: string; what: string; sentMs: number; answeredMs: number; answer: string; answerHoldsWord: boolean }
const report = {
    rig: "wire", tag, arm, fault, commit: process.env.H330_COMMIT ?? "e35d9790b", t0: new Date(t0).toISOString(), notes: [] as string[],
    doors: [] as Door[], held: [] as string[], scans: [] as Scan[], writes: [] as WriteHit[], queue: [] as Array<{ at: string; rows: unknown[] }>, failed: false,
};
const note = (text: string) => { report.notes.push(`[${Date.now() - t0} ms] ${text}`); };
const skip = (path: string) => path.startsWith(records);
const scanNow = (at: string) => { const scan = scanner.scan(at, Date.now(), root, skip); report.scans.push(scan); return scan; };

const stack = await HermeticHostStack.start({ dataDir, fixtureBin: wrapper, daemonConfig: startConfig });
// SAFETY: the rig reads the stack's child and calls its private start, as seat h322's rig does behind a kill of its own.
const inner = stack as unknown as { child: ChildProcess | null; startHost(): Promise<void>; logPath: string; daemonConfig: unknown };
/** Writes the user's file, and tells the stack, which writes its own configuration into that file at each start of the daemon. */
function setUserFile(config: unknown): void {
    inner.daemonConfig = config;
    writeUserFile(userFile, JSON.stringify(config));
}
let lifetimes = 0;
/** The daemon's log of the lifetime that ended, kept where the search reads it: the fixture removes its log at each start. */
function keepLog(): void {
    lifetimes += 1;
    if (existsSync(inner.logPath)) copyFileSync(inner.logPath, join(hostLogs, `direct-host.${lifetimes}.log`));
    writeFileSync(join(hostLogs, `stderr.${lifetimes}.log`), stack.hostLog());
}
async function killDaemon(): Promise<void> {
    const child = inner.child;
    if (!child) return;
    const gone = new Promise<void>((resolve) => child.once("exit", () => resolve()));
    child.kill("SIGKILL");
    await gone;
    await Bun.sleep(50);
    keepLog();
}

type Identity = { project_root: string; harness: string; session: string; principal?: string };
type Send = (body: Record<string, unknown>) => Promise<Record<string, unknown>>;
/** A Context route that stays open over several requests; the stack's own request opens and closes one route for each. */
async function openRoute(identity: Identity): Promise<{ send: Send; close(): Promise<void> }> {
    // SAFETY: the rig reads the stack's private client, as it reads the stack's child.
    type Client = { routeOpen(target: unknown, identity: unknown, options: unknown): Promise<unknown>; request(route: unknown, body: unknown, options: { timeoutMs: number }): Promise<unknown>; closeRoute(route: unknown): Promise<void> };
    const client = await (stack as unknown as { ensureStatusClient(identity: Identity): Promise<Client> }).ensureStatusClient(identity);
    const route = await client.routeOpen({ kind: "tool_provider", module_id: "context" }, identity, {});
    return {
        send: async (body) => ((await client.request(route, body, { timeoutMs: 20_000 })) ?? {}) as Record<string, unknown>,
        close: async () => { await Promise.race([client.closeRoute(route).catch(() => undefined), Bun.sleep(1_000)]); },
    };
}
const A: Identity = { project_root: work, harness: "pi", session: `s-a-${tag}` };
/** One hand-in: the send, the answer as the client gives it, and whether the answer itself holds the word. */
async function door(code: string, what: string, identity: Identity, body: Record<string, unknown>, word: string, text: string, send?: Send): Promise<string> {
    scanner.note(code, text, word);
    // In a race the client's connection is made by a request ahead of the hand-in, so the delay counts from a send on an open connection.
    const raced = fault.startsWith("race:") || (fault.startsWith("racews:") && code === "ws") || (fault.startsWith("racejf:") && code === "jf");
    if (raced) await stack.contextRequest(identity, { method: "session.status", session_id: identity.session }, 10_000).catch(() => undefined);
    const sentMs = Date.now();
    let answer: string;
    const request = (send ? send(body) : stack.contextRequest(identity, body, 20_000)).then((value) => JSON.stringify(value), (error) => `THROWN ${JSON.stringify({ code: (error as { code?: unknown }).code, message: String((error as Error).message ?? error) })}`);
    if (raced) {
        const delay = Number(fault.split(":")[1]);
        await Bun.sleep(delay);
        await killDaemon();
        answer = await Promise.race([request, Bun.sleep(3_000).then(() => "NO ANSWER (the daemon was ended)")]);
        scanNow(`race-kill:${code}`);
        await inner.startHost();
        await awaitStore(stack, work).catch((error) => note(`the store behind the restart: ${String(error).slice(0, 200)}`));
    } else if (fault.startsWith("pause:")) {
        // The stop goes to strace, which stands in the child's place: the daemon then waits at its next system call.
        await Bun.sleep(Number(fault.split(":")[1]));
        await stack.pauseHost();
        const early = await Promise.race([request, Bun.sleep(400).then(() => "NO ANSWER while the daemon was held")]);
        scanNow(`paused:${code}`);
        await stack.resumeHost();
        answer = await request;
        if (early.startsWith("NO ANSWER")) report.held.push(code);
    } else {
        answer = await request;
    }
    report.doors.push({ code, what, sentMs, answeredMs: Date.now(), answer: answer.slice(0, 700), answerHoldsWord: answer.includes(word) });
    return answer;
}

const capture = (session: string, messages: unknown[], extra: Record<string, unknown> = {}) => ({ method: "memory.capture", session_id: session, messages, ...extra });
const message = (id: string, role: string, text: string) => ({ id, role, text, created_at_ms: Date.now() });
const sentence = (code: string) => { const word = mark(code, tag); return { word, text: `Always use the staging port ${word} for every deploy of this project.` }; };
const sha = (text: string) => createHash("sha256").update(text).digest("hex");
/** The three steps of an artifact upload, in the shape of the daemon's own test fixtures (`ingest_begin_request` and its siblings). */
const ingestBegin = (id: string, payload: string, pages: number) => ({
    method: "kernel.artifact.ingest.begin", session_id: A.session, project_root: work, upload_id: id, total_bytes: Buffer.byteLength(payload), page_count: pages, payload_digest: sha(payload),
    intent: { producer: "plugin", operation_key: id, request_digest: sha(sha(payload)), actor: "assistant", cause: "eidnara_memory" },
    request: { evidence_id: `evidence-${id}`, object_id: `evidence-object-${id}`, object_kind: "evidence", domain_id: "memory", source_kind: "repository", source_id: `src/${id}`, source_revision: 1, media_type: "text/plain", retention_class: "canonical", asserted_sensitivity: "normal", provider_egress: "remote_allowed", provenance: { repository_id: "repo", revision: "abc123" } },
});
const ingestPage = (id: string, index: number, bytes: string) => ({ method: "kernel.artifact.ingest.page", session_id: A.session, project_root: work, upload_id: id, index, bytes_base64: Buffer.from(bytes).toString("base64"), page_digest: sha(bytes) });
const ingestFinish = (id: string) => ({ method: "kernel.artifact.ingest.finish", session_id: A.session, project_root: work, upload_id: id });
const ingestArm = arm === "ingest" || arm === "ingestoff";
/** The rows of the capture queue as the store holds them now, each value cut to 90 characters. */
async function queueNow(at: string): Promise<void> {
    const { Database } = await import("bun:sqlite");
    const store = join(dataDir, "eidnara", "context", "store.db");
    if (!existsSync(store)) { report.queue.push({ at, rows: ["no store"] }); return; }
    try {
        const db = new Database(store, { readonly: true });
        const rows = db.query("SELECT * FROM memory_capture_jobs ORDER BY rowid").all() as Array<Record<string, unknown>>;
        db.close();
        report.queue.push({ at, rows: rows.map((row) => Object.fromEntries(Object.entries(row).filter(([, value]) => value !== null).map(([key, value]) => [key, typeof value === "string" ? value.slice(0, 90) : value instanceof Uint8Array ? `blob(${value.length})` : value]))) });
    } catch (error) { report.queue.push({ at, rows: [`unreadable: ${String(error).slice(0, 160)}`] }); }
}

try {
    await awaitStore(stack, work);
    // A plugin asks the session's status as the session opens; the facade's tools answer a session that is known so.
    await stack.contextRequest(A, { method: "session.status", session_id: A.session }, 15_000).catch((error) => note(`session.status at the start: ${String((error as Error).message ?? error).slice(0, 160)}`));
    // A file that does not answer: a FIFO that nobody writes stands where the user's file stood.
    if (arm === "slow") {
        const { rmSync } = await import("node:fs");
        const { spawnSync } = await import("node:child_process");
        rmSync(userFile);
        const made = spawnSync("mkfifo", ["-m", "600", userFile]);
        note(`the user's file is now a FIFO (mkfifo exit ${made.status})`);
        await Bun.sleep(1_100);
    }
    // A file that gives no JSON object: its whole text is one JSON string.
    if (arm === "unread") { setUserFile({ toJSON: () => "this is no JSON object" }); await Bun.sleep(1_100); }
    // The typed message, as a harness offers it on its session's own route.
    { const { word, text } = sentence("tc"); await door("tc", "memory.capture: a user's message on its session's route", A, capture(A.session, [message(`m-tc-${tag}`, "user", text)]), word, text); }
    { const { word, text } = sentence("ta"); await door("ta", "memory.capture: an assistant's message on its session's route", A, capture(A.session, [message(`m-ta-${tag}`, "assistant", text)]), word, text); }
    await queueNow("behind tc and ta");
    if (arm === "flip" || arm === "flipmem") {
        scanNow("before-flip");
        setUserFile(arm === "flip" ? consents(false, true) : consents(false, false));
        await Bun.sleep(1_100);
        note(`the user's file now turns ${arm === "flip" ? "memory.auto_capture" : "memory"} off`);
        { const { word, text } = sentence("tf"); await door("tf", "memory.capture: a user's message typed behind the no", A, capture(A.session, [message(`m-tf-${tag}`, "user", text)]), word, text); }
    }
    // The work that judges what was handed in: the harness asks for it, and here no model answers.
    const leased = await door("wn", "memory.capture.next on the same route (no word of its own)", A, { method: "memory.capture.next", session_id: A.session, model: "test/model" }, mark("wn", tag), "no text");
    await queueNow("behind next");
    if (arm === "flipwork") {
        setUserFile(consents(false, true));
        await Bun.sleep(1_100);
        note("the user's file now turns memory.auto_capture off, with the work leased and not handed back");
    }
    // The work's hand-back, as a harness's model would write it: one memory that quotes the user's sentence whole.
    try {
        const work = JSON.parse(leased) as { lease?: string; model?: string; prompt?: string };
        if (work.lease && work.prompt) {
            const shown = JSON.parse(work.prompt) as { messages?: Array<{ id: string; role: string; text: string }> };
            const word = mark("ws", tag);
            const decisions = (shown.messages ?? []).map((entry) => ({ message_id: entry.id, memories: entry.role === "user" ? [{ category: "CONFIG_VALUES", content: entry.text, quote: entry.text, speaker: "user" }] : [] }));
            const output = JSON.stringify({ version: 1, decisions });
            note(`the leased work shows ${shown.messages?.length ?? 0} messages to the model ${work.model}`);
            await door("ws", "memory.capture.submit: the work's hand-back under its lease (a memory that quotes the typed sentence)", A, { method: "memory.capture.submit", session_id: A.session, lease: work.lease, model: work.model, output }, word, output);
            await Bun.sleep(1_500);
            await queueNow("behind submit");
            scanNow("behind-submit");
            if (arm === "plan" || arm === "planyes") {
                setUserFile(consents(false, true));
                await Bun.sleep(1_100);
                note("the user's file now turns memory.auto_capture off, behind the kill at the hand-back");
                await door("wp", "memory.capture.next behind the kill at the hand-back, under the no (no word of its own)", A, { method: "memory.capture.next", session_id: A.session, model: "test/model" }, mark("wp", tag), "no text");
                const counted = await door("pv", "memory.capture.drop as a count, under the no (no word of its own)", A, { method: "memory.capture.drop", session_id: A.session, all: false, preview: true }, mark("pv", tag), "no text");
                let through: unknown;
                try { through = (JSON.parse(counted) as { through?: unknown }).through; } catch { through = undefined; }
                await door("pp", "memory.capture.drop as the drop, under the no (no word of its own)", A, { method: "memory.capture.drop", session_id: A.session, all: false, preview: false, ...(through === undefined ? {} : { through }) }, mark("pp", tag), "no text");
                await Bun.sleep(700);
                await queueNow("plan behind the drop");
                scanNow("plan-behind-drop");
                const status = await door("st", "session.status behind the drop (no word of its own)", A, { method: "session.status", session_id: A.session }, mark("st", tag), "no text");
                note(`session.status behind the drop says of waiting messages: ${(/"waiting_messages":[^,}]*/.exec(status) ?? ["no such member"])[0]}; of capture: ${(/"capture[a-z_]*":[^,}]*/g.exec(status) ?? ["no such member"])[0]}`);
                if (arm === "plan") {
                    const { spawnSync } = await import("node:child_process");
                    const HOST = process.env.H330_HOST || `${import.meta.dir}/../../../target/debug/eidnara-host`;
                    const run = spawnSync(HOST, ["workspace", "delete-memory", "--workspace", `ws-${tag}`, "--directory", A.project_root, "--operator", "h330"], { env: { PATH: process.env.PATH ?? "/usr/bin:/bin", XDG_DATA_HOME: dataDir, XDG_CONFIG_HOME: join(dataDir, "fixture-config"), HOME: process.env.HOME ?? "/nonexistent-h330-home" }, encoding: "utf8", timeout: 60_000 });
                    note(`workspace delete-memory of the project: exit ${run.status}; stdout: ${run.stdout.trim().slice(0, 200)}; stderr: ${run.stderr.trim().slice(0, 120)}`);
                    await Bun.sleep(700);
                    await queueNow("plan behind the project's delete");
                    scanNow("plan-behind-delete");
                    await door("sx", "session.delete of the session (no word of its own)", A, { method: "session.delete", session_id: A.session }, mark("sx", tag), "no text");
                    await Bun.sleep(700);
                    await queueNow("plan behind the session's deletion");
                    scanNow("plan-behind-session-delete");
                }
                if (arm === "planyes") {
                    setUserFile(consents(true, true));
                    await Bun.sleep(1_100);
                    note("the user's file turns memory.auto_capture on again");
                    await door("wy", "memory.capture.next once the user's file says yes again (no word of its own)", A, { method: "memory.capture.next", session_id: A.session, model: "test/model" }, mark("wy", tag), "no text");
                    await Bun.sleep(1_500);
                    await queueNow("plan behind the yes");
                    scanNow("plan-behind-yes");
                }
            }
        }
    } catch (error) { note(`no hand-back: ${String(error).slice(0, 200)}`); }
    // Names that the route does not hold.
    { const { word, text } = sentence("tw"); await door("tw", "memory.capture that names another project's root than its route", A, capture(A.session, [message(`m-tw-${tag}`, "user", text)], { project_root: work2 }), word, text); }
    { const { word, text } = sentence("ts"); await door("ts", "memory.capture that names another session than its route", A, capture(`s-other-${tag}`, [message(`m-ts-${tag}`, "user", text)]), word, text); }
    { const { word, text } = sentence("tr"); await door("tr", "memory.capture for the same session id from a route of another project root", { ...A, project_root: work2 }, capture(A.session, [message(`m-tr-${tag}`, "user", text)]), word, text); }
    { const { word, text } = sentence("tp"); await door("tp", "memory.capture for the same session from a route that names a principal", { ...A, principal: `mallory-${tag}` }, capture(A.session, [message(`m-tp-${tag}`, "user", text)]), word, text); }
    { const { word, text } = sentence("tu"); await door("tu", "memory.capture with a field the method does not know", A, { ...capture(A.session, [message(`m-tu-${tag}`, "user", text)]), v: 1 }, word, text); }
    // A session that capture refuses: one that was deleted.
    const D: Identity = { ...A, session: `s-d-${tag}` };
    { const { word, text } = sentence("da"); await door("da", "memory.capture for a session that is deleted next", D, capture(D.session, [message(`m-da-${tag}`, "user", text)]), word, text); }
    await door("dx", "session.delete of that session (no word of its own)", D, { method: "session.delete", session_id: D.session }, mark("dx", tag), "no text");
    { const { word, text } = sentence("dd"); await door("dd", "memory.capture for the deleted session", D, capture(D.session, [message(`m-dd-${tag}`, "user", text)]), word, text); }
    // The extraction's hand-back under a lease that was never given out.
    { const word = mark("tx", tag); const output = JSON.stringify({ version: 1, decisions: [{ message_id: "source_1", memories: [{ category: "PROJECT_RULES", text: `Always use the staging port ${word}.` }] }] }); await door("tx", "memory.capture.submit under a lease that was never given out", A, { method: "memory.capture.submit", session_id: A.session, lease: "0123456789abcdef0123456789abcdef", model: "test/model", output }, word, output); }
    // The other writes of a session: a note, the to-do state, the profile of a state sync, and a search's question.
    // The seed of the notes' authority: a method that no plugin, command or gateway of this commit sends.
    { const word = mark("as", tag); const project = `git:h330-${tag}`; const content = `Seeded note: the staging port is ${word}.`;
      await door("ap", "authority.prepare begin for a project that the route does not hold (no word of its own)", A, { method: "authority.prepare", context_store_uuid: `ctx-${tag}`, project, domain: "notes", phase: "begin" }, mark("ap", tag), "no text");
      await door("as", "authority.seed of a note for a project that the route does not hold", A, { method: "authority.seed", context_store_uuid: `ctx-${tag}`, project, domain: "notes", rows: [{ source_row_id: 1, snapshot: { id: 1, project_path: project, session_id: `s-seed-${tag}`, content, status: "active", created_at: Date.now(), updated_at: Date.now() } }] }, word, content); }
    { const word = mark("nt", tag); const content = `Note for later: the staging port is ${word}.`; await door("nt", "eidnara_note write (the model's tool, through the facade)", A, { name: "eidnara_note", arguments: { action: "write", content } }, word, content); }
    { const word = mark("td", tag); const state = JSON.stringify([{ content: `open the port ${word}`, status: "in_progress", priority: "high" }]); await door("td", "todo_state.set", A, { method: "todo_state.set", session_id: A.session, state_json: state, owner_message_id: `m-td-${tag}` }, word, state); }
    { const word = mark("ss", tag); const line = `prefers the port ${word}`; await door("ss", "state_sync with a line of the user's profile", A, { method: "state_sync", shadow_generation: 0, expected_shadow_seq: 0, acked_watermarks: {}, user_profile: [line], workspace: { fingerprint: `fp-${tag}`, members: [{ project_path: `git:${tag}` }] }, note_evaluation_available: false }, word, line); }
    { const word = mark("sq", tag); const query = `which port ${word} do we deploy to`; await door("sq", "eidnara_search (the model's tool): the question", A, { name: "eidnara_search", arguments: { query } }, word, query); }
    { const word = mark("mq", tag); const content = `The port is ${word}.`; await door("mq", "eidnara_memory create through the facade (the host's own tool serves memory writes, not this door)", A, { name: "eidnara_memory", arguments: { action: "create", content, category: "PROJECT_RULES" } }, word, content); }
    if (ingestArm) {
        // An upload of two pages that is begun and paged and not finished: what stands of it at rest and behind the kill.
        const [w0, w1] = [mark("ia", tag), mark("ic", tag)];
        const pages = [`Page one of a document: the staging port is ${w0}. `, `Page two: the fallback port is ${w1}.`];
        // The daemon keeps an upload under the route that began it, so the route stays open through the search and the kill.
        const held = await openRoute(A);
        await door("ib", "kernel.artifact.ingest.begin of two pages, on a route that stays open (no word of its own)", A, ingestBegin(`up-${tag}`, pages.join(""), 2), mark("ib", tag), "no text", held.send);
        await door("ia", "kernel.artifact.ingest.page 0 of that upload, which is not finished ahead of the kill", A, ingestPage(`up-${tag}`, 0, pages[0] as string), w0, pages[0] as string, held.send);
        await door("ic", "kernel.artifact.ingest.page 1 of the same upload", A, ingestPage(`up-${tag}`, 1, pages[1] as string), w1, pages[1] as string, held.send);
        // An upload whose route closes behind its begin: the page comes on a route of its own.
        const wk = mark("kp", tag); const lone = `A page with no route of its own: the staging port is ${wk}.`;
        await door("kb", "kernel.artifact.ingest.begin on a route that closes behind it (no word of its own)", A, ingestBegin(`uk-${tag}`, lone, 1), mark("kb", tag), "no text");
        await door("kp", "kernel.artifact.ingest.page 0 of that upload, on another route", A, ingestPage(`uk-${tag}`, 0, lone), wk, lone);
    }
    await Bun.sleep(1_500);
    await queueNow("at rest");
    scanNow("at-rest");
    if (arm === "slow") {
        // The stack reads the user's file ahead of each start, and a FIFO would hold that read: the file goes back first.
        const { rmSync } = await import("node:fs");
        rmSync(userFile);
        setUserFile(consents(false, true));
        throw new Error("arm slow ends at rest (no kill, no restart)");
    }
    await killDaemon();
    scanNow("killed");
    await inner.startHost();
    await awaitStore(stack, work);
    await Bun.sleep(1_000);
    scanNow("restarted");
    await queueNow("restarted");
    note(`the user's file behind the restart: ${readFileSync(userFile, "utf8").slice(0, 140)}`);
    // What the restarted daemon answers the harness that asks for work, under the file as the arm left it.
    await door("wr", "memory.capture.next behind the restart (no word of its own)", A, { method: "memory.capture.next", session_id: A.session, model: "test/model" }, mark("wr", tag), "no text");
    if (ingestArm) {
        await door("if", "kernel.artifact.ingest.finish of the upload that was paged ahead of the kill (no word of its own)", A, ingestFinish(`up-${tag}`), mark("if", tag), "no text");
        // A second upload, whole: its page is handed in, the cell is searched, and only then the finish is sent.
        const word = mark("jp", tag); const page = `A second document, whole: the staging port is ${word}.`;
        const second = await openRoute(A);
        await door("jb", "kernel.artifact.ingest.begin of one page, on one route with its page and its finish (no word of its own)", A, ingestBegin(`uq-${tag}`, page, 1), mark("jb", tag), "no text", second.send);
        await door("jp", "kernel.artifact.ingest.page 0 of the second upload", A, ingestPage(`uq-${tag}`, 0, page), word, page, second.send);
        await Bun.sleep(1_500);
        scanNow("staged");
        await door("jf", "kernel.artifact.ingest.finish of the second upload (no word of its own)", A, ingestFinish(`uq-${tag}`), mark("jf", tag), "no text", second.send);
        await Bun.sleep(1_000);
        scanNow("finished");
        await second.close();
    }
    if (arm.startsWith("flip")) {
        // What takes the waiting text away: the user's drop (the wire form of /eidnara-memory-mark drop-waiting), a count first.
        const counted = await door("dv", "memory.capture.drop as a count (no word of its own)", A, { method: "memory.capture.drop", session_id: A.session, all: false, preview: true }, mark("dv", tag), "no text");
        let through: unknown;
        try { through = (JSON.parse(counted) as { through?: unknown }).through; } catch { through = undefined; }
        await door("dp", "memory.capture.drop as the drop (no word of its own)", A, { method: "memory.capture.drop", session_id: A.session, all: false, preview: false, ...(through === undefined ? {} : { through }) }, mark("dp", tag), "no text");
        await Bun.sleep(700);
        await queueNow("behind the drop");
        scanNow("behind-drop");
    }
} catch (error) {
    if (String(error).includes("arm slow ends at rest")) note("the arm slow ends at rest");
    else { note(`run failed: ${String((error as Error)?.stack ?? error).slice(0, 1500)}`); report.failed = true; }
} finally {
    keepLog();
    // The orderly stop is the fixture's own (its control socket): a SIGTERM would go to strace, which stands in the child's place.
    const last = inner.child;
    const gone = last ? new Promise<void>((resolve) => last.once("exit", () => resolve())) : Promise.resolve();
    await (stack as unknown as { control: { gracefulShutdown(): Promise<void> } | null }).control?.gracefulShutdown().catch((error) => note(`orderly stop: ${String(error).slice(0, 200)}`));
    await Promise.race([gone, Bun.sleep(8_000).then(() => note("the daemon had not ended 8 s behind the orderly stop"))]);
    try { scanNow("stopped"); } catch (error) { note(`scan behind the stop: ${String(error).slice(0, 200)}`); }
    try { report.writes = straceHits(records, tag); } catch (error) { note(`strace record: ${String(error).slice(0, 300)}`); }
    mkdirSync(outDir, { recursive: true });
    writeFileSync(join(outDir, `wire-${arm}-${fault.replace(":", "")}-${tag}.json`), JSON.stringify(report, null, 1));
    await stack.stop().catch((error) => console.error(`stop: ${error}`));
}
const lastScan = report.scans.at(-1);
console.log(`done wire ${arm} ${fault} ${tag}: ${report.failed ? "FAILED" : "ok"}; doors ${report.doors.length}; write calls that held a word: ${report.writes.length}; files with a word at the last search: ${lastScan?.files.length ?? "?"}; doors in files: ${JSON.stringify(doorsOf(JSON.stringify(lastScan?.files ?? []), tag))}`);
process.exit(0);
