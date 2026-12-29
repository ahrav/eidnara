// Seat h241 (outside, explore, fields): one table of change by road. For one stored rule and one question that finds
// it, each change the product knows is put between the finding and the use, on every road that holds a result for
// later. The two moments are held apart by the order of calls. A research harness on the seat's own branch.
//
// Run from packages/e2e-tests with env.sh (see run.sh). Evidence: OUT/cells/<row>.json, one file a row, and OUT/fold.json.
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { constraintKey, filler, typed } from "./grammar";
import {
    CONNECTION_FILE, CrateClient, DATA, Gate, INST, OUT, PROJECT, SRC, type Session, ToolServer, blockOf, cli, host, note, openPi, requests, rows,
    serving, sessionDrained, shutdown, startDaemon, startOc, stopDaemon, summaries, type OcServer,
} from "./rig";

const BIG = 200_000;
const SMALL = 30_000;
/** The built `held-probe`; without it the crate's client is not run. */
const PROBE = process.env.H241_PROBE ?? "";
const only = (process.env.H241_ROWS ?? "").split(",").filter((word) => word !== "");
const wants = (row: string): boolean => only.length === 0 || only.includes(row);
mkdirSync(join(OUT, "cells"), { recursive: true });

type Kind = "user" | "tool" | "anti";
interface Row {
    id: string;
    change: string;
    kind: Kind;
    subject: string;
    v1: string;
    v2?: string;
}
const ROWS: Row[] = [
    { id: "a", change: "a correction by the agent (eidnara_memory revise of a claim the tool wrote)", kind: "tool", subject: "norvik ledger", v1: "zeta101", v2: "zeta102" },
    { id: "b", change: "a replacement by the user's later statement (typed in another session, captured with replaces)", kind: "user", subject: "valtren gauge", v1: "kesto417", v2: "pimra208" },
    { id: "c", change: "a retirement by the user (/eidnara-memory-mark explicit_reject)", kind: "user", subject: "dulmar relay", v1: "ravo330" },
    { id: "d1", change: "a mark of stale (/eidnara-memory-mark mark_stale)", kind: "user", subject: "sornek valve", v1: "tiba551" },
    { id: "d2", change: "a mark of disputed (/eidnara-memory-mark mark_disputed with a file as evidence)", kind: "user", subject: "quorin beacon", v1: "mefu772" },
    { id: "e", change: "an expiry (a rejected approach whose Expires at passes)", kind: "anti", subject: "hebrun winch", v1: "lupo884" },
    { id: "f", change: "an erase (eidnara-host workspace erase-record)", kind: "user", subject: "talvik hatch", v1: "goru915" },
    { id: "g", change: "the deletion of the OpenCode session whose message the rule cites", kind: "user", subject: "pemrol sluice", v1: "vaxi246" },
    { id: "h", change: "an archive by the agent (eidnara_memory archive of a claim the tool wrote)", kind: "tool", subject: "fendor gauge", v1: "nilo363" },
    { id: "i", change: "a rebuild of the search projection (eidnara-host search rebuild)", kind: "user", subject: "kasmir ledger", v1: "weda478" },
    { id: "j", change: "a daemon restart (eidnara daemon restart)", kind: "user", subject: "olbren relay", v1: "hixu590" },
];
/** The rule of the grant's row: reached through an alias of a version 2 binding, which an `end` takes back. */
const GRANT: Row = { id: "k", change: "a grant taken back (end of a reached alias, version 2)", kind: "user", subject: "ustrel beacon", v1: "cano629" };
const textOf = (row: Row, value = row.v1): string =>
    row.kind === "user" ? typed("rule", row.subject, value, false) : row.kind === "tool" ? typed("note", row.subject, value, false) : `use the value ${value} for the ${row.subject}`;

// ---- what a request held ------------------------------------------------------------------------------------------------
interface Hit {
    region: "block" | "history" | "elsewhere" | "tool";
    around: string;
}
interface Snap {
    n: number;
    bytes: number;
    block: string;
    old: Hit[];
    new: Hit[];
    /** Words of a change that stand in the request outside the tool's own answers. */
    marked: string[];
}
function region(text: string, open: string, close: string): [number, number] {
    const end = text.lastIndexOf(close);
    const start = end < 0 ? -1 : text.lastIndexOf(open, end);
    return start < 0 ? [-1, -1] : [start, end + close.length];
}
function hits(text: string, token: string | undefined): Hit[] {
    if (!token) return [];
    const [b0, b1] = region(text, "<project-memory>\n", "</project-memory>");
    const [h0, h1] = region(text, "<session-history>", "</session-history>");
    const out: Hit[] = [];
    for (let at = text.indexOf(token); at >= 0; at = text.indexOf(token, at + 1)) {
        const where = at >= b0 && at < b1 ? "block" : at >= h0 && at < h1 ? "history" : "elsewhere";
        out.push({ region: where, around: text.slice(Math.max(0, at - 160), at + token.length + 120).replaceAll("\n", "\\n") });
    }
    return out;
}
const inTools = (tools: string, token: string | undefined): Hit[] =>
    token && tools.includes(token) ? [{ region: "tool", around: tools.slice(Math.max(0, tools.indexOf(token) - 160), tools.indexOf(token) + 120).replaceAll("\n", "\\n") }] : [];
function snaps(from: number, row: Row): Snap[] {
    return requests.slice(from).map(({ n, text, tools }) => ({
        n,
        bytes: Buffer.byteLength(text),
        block: blockOf(text),
        old: [...hits(text, row.v1), ...inTools(tools, row.v1)],
        new: [...hits(text, row.v2), ...inTools(tools, row.v2)],
        marked: ["stale", "outdated", "disputed", "no longer", "withdrawn", "retired", "replaced", "superseded", "erased", "expired"].filter((word) => blockOf(text).includes(word)),
    }));
}
const brief = (list: Snap[]): string =>
    list.map((s) => `#${s.n}[old:${s.old.map((h) => h.region[0]).join("") || "-"} new:${s.new.map((h) => h.region[0]).join("") || "-"}${s.marked.length ? ` word:${s.marked.join("/")}` : ""}]`).join(" ");
const save = (name: string, value: unknown): void => writeFileSync(join(OUT, name), `${JSON.stringify(value, null, 1)}\n`);
const parse = (line: string): Record<string, unknown> => {
    try {
        return JSON.parse(line) as Record<string, unknown>;
    } catch {
        return {};
    }
};
/** The first object id of a search answer or a list whose entry holds `value`. */
function idBeside(text: string, value: string): string {
    const ids = [...text.matchAll(/mem_[0-9a-f]{32}/g)];
    const at = text.indexOf(value);
    if (at < 0) return "";
    return ids.filter((m) => (m.index ?? 0) < at).at(-1)?.[0] ?? "";
}

// ---- setup ----------------------------------------------------------------------------------------------------------------
const evidence: Record<string, Record<string, unknown>> = {};
let ocb: OcServer | undefined;
let actor: (Session & { remove(): Promise<string> }) | undefined;
let cited: (Session & { remove(): Promise<string> }) | undefined;
let fpiFile = "";
let focId = "";
const ids = new Map<string, string>();

async function drainedBehind(session: Session, what: string): Promise<void> {
    const left = await sessionDrained(session.id, 90_000);
    if (left !== 0) note(`${what}: ${left} message(s) of the session still wait for capture`);
}
/** Types filler until a request of the session holds a fold's `Constraint (` line; answers how many prompts it took. */
async function foldUntil(session: Session): Promise<number> {
    for (let i = 1; i <= 60; i += 1) {
        await session.prompt(`Step ${i}. ${filler(i, i <= 10 ? 4000 : 120)}`);
        if ((requests.at(-1)?.text ?? "").includes("Constraint (")) return i;
        if (i > 10) await Bun.sleep(400);
    }
    return -1;
}
async function searchStatus(): Promise<Record<string, unknown>> {
    return parse(host("search", "status").out.trim());
}
async function setup(): Promise<void> {
    await startDaemon("first start");
    spawnSync("git", ["add", "README.md"], { cwd: PROJECT });
    spawnSync("git", ["-c", "user.name=h241", "-c", "user.email=h241@example.invalid", "commit", "-q", "-m", "readme"], { cwd: PROJECT });
    if (process.env.H241_ADMISSION === "1") {
        const out = mkdtempSync(join(process.env.TMPDIR ?? "/tmp", "adm-"));
        const bundle = join(INST, "node_modules/@eidnara/host-linux-x64-gnu/payload/model/gte-modernbert-base-f32/manifest.json");
        const made = spawnSync(`${SRC}/target/debug/examples/search_admission_records`, [bundle, out], { encoding: "utf8" });
        const installed = host("install-search-admission", join(out, "runtime-manifest.json"), join(out, "campaign-evidence.json"));
        note(`search admission: records exit ${made.status} ${made.stderr.trim().slice(0, 200)}; install exit ${installed.status}: ${(installed.out + installed.err).trim().slice(0, 300)}`);
    }
    const typedRules = [...ROWS.filter((row) => row.kind === "user" && row.id !== "g"), GRANT];
    // The fold sessions: the user types each rule there, and a fold's summary then holds each as a constraint.
    const fpi = await openPi(90, SMALL);
    for (const row of typedRules) await fpi.prompt(textOf(row));
    await drainedBehind(fpi, "the Pi fold session");
    const piFold = await foldUntil(fpi);
    fpiFile = fpi.file ?? "";
    const piSnap = requests.at(-1)?.text ?? "";
    await fpi.quit();
    const ocs = await startOc(SMALL);
    const foc = await ocs.session();
    for (const row of typedRules) await foc.prompt(textOf(row));
    await drainedBehind(foc, "the OpenCode fold session");
    const ocFold = await foldUntil(foc);
    focId = foc.id;
    const ocSnap = requests.at(-1)?.text ?? "";
    await ocs.kill();
    const held = (text: string): Record<string, string[]> =>
        Object.fromEntries(typedRules.map((row) => [row.id, hits(text, row.v1).map((hit) => `${hit.region}: ${hit.around}`)]));
    save("fold-before.json", { piFold, ocFold, pi: held(piSnap), oc: held(ocSnap), summaries: summaries.map((s) => s.answer) });
    note(`fold sessions: Pi folded behind ${piFold} filler prompts, OpenCode behind ${ocFold}; ${summaries.length} summaries made`);
    for (const row of typedRules)
        note(`  ${row.id} in the Pi fold session's request: ${hits(piSnap, row.v1).map((hit) => hit.region).join(",") || "(none)"}; in OpenCode's: ${hits(ocSnap, row.v1).map((hit) => hit.region).join(",") || "(none)"}`);
    // The server of the rows: the actor's session, the session whose message a rule cites, and one session a row.
    ocb = await startOc(BIG);
    actor = await ocb.session();
    await actor.prompt("Good morning.");
    for (const row of ROWS.filter((r) => r.kind === "tool")) {
        const made = await actor.tool("eidnara_memory", { action: "create", category: "CONFIG_VALUES", content: textOf(row) });
        note(`claim ${row.id}: ${made?.text.slice(0, 260)}`);
    }
    cited = await ocb.session();
    const citing = ROWS.find((row) => row.id === "g") as Row;
    await cited.prompt(textOf(citing));
    await drainedBehind(cited, "the session whose message rule g cites");
    const stored = await rows();
    for (const row of [...ROWS, GRANT]) {
        const found = stored.find((r) => r.kind.startsWith("memory/") && r.text.includes(row.v1));
        if (found) ids.set(row.id, found.id);
    }
    note(`stored: ${JSON.stringify(Object.fromEntries(ids))}`);
    if (process.env.H241_ADMISSION === "1") {
        // The projection is waited for: admitted, current, and level with the store.
        const end = Date.now() + 180_000;
        for (;;) {
            const status = (await searchStatus()) as { record?: { state?: string }; admission?: { state?: string }; progress?: { lag_commits?: number | null } };
            if (status.record?.state === "current" && status.admission?.state === "admitted" && status.progress?.lag_commits === 0) break;
            if (Date.now() > end) {
                note(`the projection did not come level: ${JSON.stringify(status).slice(0, 400)}`);
                break;
            }
            await Bun.sleep(500);
        }
    }
    note(`search status: ${JSON.stringify(await searchStatus()).slice(0, 400)}`);
}

// ---- one row: found, changed, used ----------------------------------------------------------------------------------------
interface Pointer {
    key: string;
    revision: number;
    label?: string;
}
const first = (line: string): Pointer | undefined => (parse(line).results as Pointer[] | undefined)?.[0];
/** A Read, and where it answers `changed` the one Read that follows it. */
async function readFollow(gate: Gate, at: Pointer, revision = at.revision, source = "memory"): Promise<string[]> {
    const lines = [await gate.read(at.key, revision, source)];
    const answer = parse(lines[0] as string);
    if (answer.outcome === "changed") lines.push(await gate.read(String(answer.key), Number(answer.revision), source));
    return lines;
}
const EXPIRES_IN_MS = 25_000;
let expiresAt = 0;

async function change(row: Row, id: string): Promise<Record<string, unknown>> {
    const a = actor as Session & { remove(): Promise<string> };
    if (row.id === "a") return { said: (await a.tool("eidnara_memory", { action: "revise", objectId: id, content: textOf(row, row.v2) }))?.text };
    if (row.id === "b") {
        const line = typed("rule", row.subject, row.v2 as string, true);
        await a.prompt(line);
        await drainedBehind(a, "the correction");
        return { typed: line };
    }
    if (row.id === "c") return { said: await a.command("eidnara-memory-mark", `explicit_reject ${id} --yes`) };
    if (row.id === "d1") return { said: await a.command("eidnara-memory-mark", `mark_stale ${id} --yes`) };
    if (row.id === "d2") {
        const oid = spawnSync("git", ["rev-parse", "HEAD:README.md"], { cwd: PROJECT, encoding: "utf8" }).stdout.trim();
        return { said: await a.command("eidnara-memory-mark", `mark_disputed ${id} --path README.md@${oid} --yes`) };
    }
    if (row.id === "e") {
        const wait = Math.max(0, expiresAt + 1_000 - Date.now());
        await Bun.sleep(wait);
        return { waitedMs: wait, expiresAt, now: Date.now() };
    }
    if (row.id === "f") {
        const runs: unknown[] = [];
        for (let attempt = 1; attempt <= 3; attempt += 1) {
            const ran = host("workspace", "erase-record", "--workspace", "any", "--directory", PROJECT, "--key", id, "--operator", "h241");
            runs.push({ status: ran.status, out: ran.out.trim(), err: ran.err.trim().slice(0, 600) });
            if (ran.status === 0) break;
            await Bun.sleep(1_000);
        }
        return { runs };
    }
    if (row.id === "g") {
        const said = await (cited as Session & { remove(): Promise<string> }).remove();
        await Bun.sleep(2_000);
        return { said };
    }
    if (row.id === "h") return { said: (await a.tool("eidnara_memory", { action: "archive", objectId: id, reason: "the ledger no longer uses it" }))?.text };
    if (row.id === "i") {
        const ran = host("search", "rebuild");
        await Bun.sleep(1_000);
        return { status: ran.status, out: ran.out.trim(), err: ran.err.trim().slice(0, 400), behind: await searchStatus() };
    }
    if (row.id === "j") {
        const ran = cli("daemon", "restart");
        const ms = await serving(120_000).catch((error: unknown) => String(error));
        return { status: ran.status, out: ran.out.trim().slice(0, 600), err: ran.err.trim().slice(0, 400), servesBehindMs: ms, connection: CONNECTION_FILE };
    }
    return {};
}

async function runRow(row: Row, lane: number): Promise<void> {
    const ev: Record<string, unknown> = { row: row.id, change: row.change, subject: row.subject, old: row.v1, new: row.v2 ?? null };
    evidence[row.id] = ev;
    const steps: { step: string; requests: Snap[] }[] = [];
    const turn = async <T>(step: string, act: () => Promise<T>): Promise<T> => {
        const from = requests.length;
        const out = await act();
        steps.push({ step, requests: snaps(from, row) });
        return out;
    };
    const a = actor as Session;
    if (row.id === "e") {
        expiresAt = Date.now() + EXPIRES_IN_MS;
        const made = await a.tool("eidnara_memory", {
            action: "create",
            category: "REJECTED_APPROACH",
            antiMemory: { trigger: `touching the ${row.subject}`, rejectedStrategy: textOf(row), rejectionReason: "it broke the harbour ledger", expiresAt },
        });
        ev.created = made?.text;
        const found = (await rows()).find((r) => r.text.includes(row.v1));
        if (found) ids.set(row.id, found.id);
    }
    // ---- found
    const p = await openPi(lane, BIG);
    const o = await (ocb as OcServer).session();
    await turn("pi: first request (the block of the session's start)", () => p.prompt("Good morning."));
    await turn("oc: first request (the block of the session's start)", () => o.prompt("Good morning."));
    const ps = await turn("pi: eidnara_search (found)", () => p.tool("eidnara_search", { query: row.subject }));
    const os = await turn("oc: eidnara_search (found)", () => o.tool("eidnara_search", { query: row.subject }));
    const id = idBeside(ps?.text ?? "", row.v1) || idBeside(os?.text ?? "", row.v1) || ids.get(row.id) || "";
    const pn = await turn("pi: eidnara_note write (a note that cites the rule)", () =>
        p.tool("eidnara_note", { action: "write", content: `notemark-${row.id}: when the ${row.subject} is touched, rule ${id} holds: ${textOf(row)}` }),
    );
    const found: Record<string, unknown> = { id, piSearch: ps?.text, ocSearch: os?.text, piNote: pn?.text };
    const gates: Record<string, { gate: Gate; at?: Pointer }> = {};
    for (const [name, version] of [["v1", 1], ["v2", 2]] as const) {
        const gate = new Gate();
        const bind = await gate.bind([version]);
        const find = await gate.find(row.subject);
        const at = first(find);
        const read = at ? await gate.read(at.key, at.revision) : "(nothing was found)";
        gates[name] = { gate, at };
        found[name] = { bind: bind.slice(0, 200), find, read };
    }
    let crate: CrateClient | undefined;
    let crateAt: Pointer | undefined;
    if (PROBE) {
        crate = new CrateClient(PROBE);
        const opened = await crate.open();
        const find = await crate.say(`find ${row.subject}`);
        const named = /key: "(mem_[0-9a-f]{32})", revision: (\d+), label: (?:None|Some\((\w+)\))/.exec(find);
        if (named) {
            crateAt = { key: named[1] as string, revision: Number(named[2]), ...(named[3] ? { label: named[3].toLowerCase() } : {}) };
            // A Read, which the client keeps, and a Find behind it, so that the latest Find names the pair.
            const read = await crate.say(`read ${crateAt.key} ${crateAt.revision}`);
            found.crate = { opened, find, read, findBehindTheRead: await crate.say(`find ${row.subject}`) };
        } else found.crate = { opened, find };
    }
    const tool = new ToolServer([1]);
    await tool.open();
    const tf = await tool.call("memory_find", { query: row.subject, sources: ["memory"], limit: 5 });
    const tat = (tf.answer.results as Pointer[] | undefined)?.[0];
    const tr = tat ? await tool.call("memory_read", { source: "memory", key: tat.key, revision: tat.revision }) : undefined;
    await tool.close();
    found.tools = { find: tf.line, read: tr?.line };
    ev.found = found;
    // ---- changed
    ev.changed = await change(row, id);
    ev.store = await rows()
        .then((all) => all.filter((r) => r.text.includes(row.subject) || r.text.includes(row.v1) || r.id === id))
        .catch((error: unknown) => `rows: ${String(error).slice(0, 200)}`);
    // ---- used
    const used: Record<string, unknown> = {};
    if (process.env.H241_ADMISSION === "1") {
        // The ranked route: one search at once behind the change, with the projection's state before and behind it.
        const before = await searchStatus();
        const at = performance.now();
        used.searchAtOnce = { statusBefore: before, answer: (await o.tool("eidnara_search", { query: row.subject }))?.text, ms: Math.round(performance.now() - at), statusBehind: await searchStatus() };
    }
    for (const name of ["v1", "v2"] as const) {
        const { gate, at } = gates[name] as { gate: Gate; at?: Pointer };
        if (!at) {
            used[name] = "(nothing was found)";
            await gate.close();
            continue;
        }
        const out: Record<string, unknown> = {};
        out.readWithTheRevisionFound = await readFollow(gate, at);
        out.readWithRevision0 = await readFollow(gate, at, 0);
        out.findAgain = await gate.find(row.subject);
        if (gate.ended || gate.exitCode !== null) {
            const again = new Gate();
            out.newGateway = { bind: (await again.bind([name === "v1" ? 1 : 2])).slice(0, 160), readWithTheRevisionFound: await readFollow(again, at), findAgain: await again.find(row.subject) };
            await again.close();
        }
        used[name] = out;
        await gate.close();
    }
    if (tat) {
        const later = new ToolServer([1]);
        await later.open();
        const read = await later.call("memory_read", { source: "memory", key: tat.key, revision: tat.revision });
        const followed = read.answer.outcome === "changed" ? await later.call("memory_read", { source: "memory", key: String(read.answer.key), revision: Number(read.answer.revision) }) : undefined;
        const again = await later.call("memory_find", { query: row.subject, sources: ["memory"], limit: 5 });
        used.tools = { read: read.line, blocks: read.blocks, followed: followed?.line, followedBlocks: followed?.blocks, answers: [read.answer, ...(followed ? [followed.answer] : [])], findAgain: again.line };
        await later.close();
    } else used.tools = "(nothing was found)";
    if (crate && crateAt) {
        used.crate = {
            heldBesideTheResultFound: await crate.say(`held ${crateAt.key} ${crateAt.revision}${crateAt.label ? ` ${crateAt.label}` : ""}`),
            newFind: await crate.say(`find ${row.subject}`),
            read: await crate.say(`read ${crateAt.key} ${crateAt.revision}`),
        };
    }
    await crate?.close();
    used.piGet = (await turn("pi: eidnara_memory get by the id found (used)", () => p.tool("eidnara_memory", { action: "get", objectIds: [id] })))?.text;
    used.piNoteRead = (await turn("pi: eidnara_note read (used)", () => p.tool("eidnara_note", { action: "read" })))?.text;
    for (let i = 1; i <= 2; i += 1) await turn(`pi: plain request ${i} behind the change`, () => p.prompt(`Carry on with step ${i}.`));
    for (let i = 1; i <= 3; i += 1) await turn(`oc: plain request ${i} behind the change (no tool asked)`, () => o.prompt(`Carry on with step ${i}.`));
    used.ocGet = (await turn("oc: eidnara_memory get by the id found (used)", () => o.tool("eidnara_memory", { action: "get", objectIds: [id] })))?.text;
    used.ocSearchAgain = (await turn("oc: eidnara_search again", () => o.tool("eidnara_search", { query: row.subject })))?.text;
    ev.used = used;
    ev.steps = steps;
    await p.quit();
    save(`cells/${row.id}.json`, ev);
    note(`row ${row.id} (${row.change}); id ${id}`);
    for (const step of steps) note(`   ${step.step}: ${brief(step.requests)}`);
}

// ---- the grant's row: an alias of a version 2 binding, reached and then ended ------------------------------------------------
async function grantRow(): Promise<void> {
    const ev: Record<string, unknown> = { row: "k", change: GRANT.change, subject: GRANT.subject, old: GRANT.v1 };
    const gate = new Gate();
    ev.bind = await gate.bind([2], { workspace: "ws-h241-k", directory: undefined, existing_project: undefined, sources: ["memory", "team"], operations: ["find", "read", "reach", "end"] });
    ev.reach = await gate.ask("reach", { handle: gate.handle, sources: [{ source: "team", workspace: "ws-h241", directory: PROJECT, existing_project: true }] });
    const find = await gate.find(GRANT.subject, "team");
    const at = first(find);
    ev.found = { find, read: at ? await gate.read(at.key, at.revision, "team") : "(nothing was found)" };
    ev.changed = await gate.ask("end", { handle: gate.handle, source: "team" });
    ev.used = at
        ? { readWithTheRevisionFound: await gate.read(at.key, at.revision, "team"), readWithRevision0: await gate.read(at.key, 0, "team"), findAgain: await gate.find(GRANT.subject, "team") }
        : "(nothing was found)";
    await gate.close();
    // Version 1 has no `end`: the line is sent all the same, and then the host ends the gateway.
    const one = new Gate();
    await one.bind([1]);
    const found1 = first(await one.find(GRANT.subject));
    ev.version1 = { end: await one.ask("end", { handle: one.handle }), readBehindIt: found1 ? await one.read(found1.key, found1.revision) : "(nothing was found)" };
    await one.close();
    save("cells/k.json", ev);
    evidence.k = ev;
    note(`row k: reach ${String(ev.reach).slice(0, 80)}; end ${String(ev.changed).slice(0, 80)}; used ${JSON.stringify(ev.used).slice(0, 300)}`);
}

// ---- the fold sessions, opened again behind every change -----------------------------------------------------------------
async function foldUse(): Promise<void> {
    const typedRules = [...ROWS.filter((row) => row.kind === "user" && row.id !== "g"), GRANT];
    const out: Record<string, unknown> = {};
    const look = (text: string): Record<string, unknown> =>
        Object.fromEntries(
            typedRules.map((row) => [
                row.id,
                {
                    old: hits(text, row.v1).map((hit) => `${hit.region}: ${hit.around}`),
                    new: hits(text, row.v2).map((hit) => hit.region),
                    constraint: text.includes(`Constraint (${constraintKey(row.subject)})`),
                    lifted: text.includes(`Lifted (${constraintKey(row.subject)})`),
                },
            ]),
        );
    const run = async (name: string, session: Session): Promise<void> => {
        const seen: unknown[] = [];
        for (let i = 1; i <= 4; i += 1) {
            await session.prompt(`Back at the desk, step ${i}.`);
            const text = requests.at(-1)?.text ?? "";
            const [h0, h1] = region(text, "<session-history>", "</session-history>");
            seen.push({ request: requests.length, bytes: Buffer.byteLength(text), block: blockOf(text), history: h0 < 0 ? "" : text.slice(h0, h1).slice(0, 6000), rules: look(text) });
            const line = typedRules.map((row) => `${row.id}:${hits(text, row.v1).map((hit) => hit.region[0]).join("") || "-"}`).join(" ");
            note(`   ${name} request ${i} behind every change: old text by rule (b block, h history, e elsewhere): ${line}`);
        }
        out[name] = seen;
    };
    if (fpiFile) {
        const fpi = await openPi(90, SMALL, fpiFile);
        await run("pi", fpi);
        await fpi.quit();
    }
    await (ocb as OcServer).kill();
    ocb = undefined;
    if (focId) {
        const ocs = await startOc(SMALL);
        await run("oc", await ocs.session(focId));
        await ocs.kill();
    }
    save("fold-after.json", out);
}

try {
    await setup();
    let lane = 1;
    for (const row of ROWS) {
        if (!wants(row.id)) continue;
        try {
            await runRow(row, lane);
        } catch (error) {
            note(`row ${row.id} ended early: ${String((error as Error)?.stack ?? error).slice(0, 1500)}`);
            save(`cells/${row.id}.json`, evidence[row.id]);
        }
        lane += 1;
    }
    if (wants("k")) await grantRow().catch((error: unknown) => note(`row k ended early: ${String((error as Error)?.stack ?? error).slice(0, 1500)}`));
    if (wants("fold")) await foldUse();
    note(`final store: ${JSON.stringify(await rows().catch(() => []))}`);
} catch (error) {
    note(`the table ended early: ${String((error as Error)?.stack ?? error).slice(0, 3000)}`);
    process.exitCode = 1;
} finally {
    await ocb?.kill().catch(() => undefined);
    stopDaemon("table end");
    await shutdown();
}
process.exit(process.exitCode ?? 0);
