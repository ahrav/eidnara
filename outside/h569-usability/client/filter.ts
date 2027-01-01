// A client of the portable contract that is a program: it stands between a caller that writes request lines on
// its standard input and a gateway that it starts from its own arguments. Written from docs/portable-contract.md
// alone (seat h569). It names no harness. Mistakes are planted by the environment variable H569_MISTAKE.
const MISTAKE = process.env.H569_MISTAKE ?? "";
const planted = (name: string) => MISTAKE === name;
const MAX_LINE = 16 * 1024 * 1024;
const GRACE_MS = 250;
const OWN_WAIT_MS = 60_000; // Bind, reach and end carry no deadline: the client chooses its own wait.
const MAX_INT = 2 ** 53 - 1;
type Obj = Record<string, unknown>;
const isObj = (v: unknown): v is Obj => typeof v === "object" && v !== null && !Array.isArray(v);
const bytes = (s: string) => Buffer.byteLength(s, "utf8");
const str = (v: unknown, min: number, max: number): v is string =>
    typeof v === "string" && bytes(v) >= min && bytes(v) <= max;
const int = (v: unknown, min: number, max: number): v is number =>
    typeof v === "number" && Number.isInteger(v) && v >= min && v <= max;

const OPERATION_WORDS = new Set(["find", "read", "write", "capture", "select", "summarize", "edit"]);
const BIND_REFUSALS = new Set([
    "malformed_request", "already_bound", "unsupported_version", "directory_unresolved", "reserved_path_present",
    "daemon_unreachable", "daemon_busy",
]);

interface Pending {
    op: string;
    id: string;
    body: Obj;
    version: number;
}

/** The refusal of an answer line that holds a string `refusal`, read from its three defined members alone. */
function refusal(answer: Obj, pending: Pending): Obj {
    const out: Obj = {};
    if (typeof answer.request_id === "string") out.request_id = answer.request_id;
    out.refusal = answer.refusal;
    const versions = answer.versions;
    if (pending.op === "bind" && answer.refusal === "unsupported_version" && Array.isArray(versions) &&
        versions.length >= 1 && versions.length <= 16 && versions.every((v) => int(v, 0, 2 ** 32 - 1))) {
        out.versions = versions;
    }
    return out;
}

function capability(entry: unknown, version: number): Obj | undefined {
    if (!isObj(entry) || typeof entry.source !== "string" || !Array.isArray(entry.operations)) return undefined;
    if (!/^[a-z0-9_]{1,64}$/.test(entry.source)) return undefined;
    const out: Obj = { source: entry.source };
    out.operations = entry.operations.filter((w) => typeof w === "string" && OPERATION_WORDS.has(w));
    if ("candidates" in entry) {
        if (typeof entry.candidates !== "boolean") return undefined;
        out.candidates = entry.candidates;
    }
    if (version >= 2 && "retention" in entry) {
        if (typeof entry.retention !== "string") return undefined;
        out.retention = entry.retention;
    }
    return out;
}

function bound(answer: Obj, pending: Pending): Obj | undefined {
    const offered = Array.isArray(pending.body.versions) ? pending.body.versions : [];
    if (!int(answer.version, 1, 2 ** 32 - 1)) return undefined;
    if (!offered.includes(answer.version) && !planted("takes_a_version_it_did_not_offer")) return undefined;
    const version = answer.version as number;
    const scope = answer.scope;
    if (!str(answer.handle, 1, 128) || !Array.isArray(answer.capabilities) || !isObj(scope)) return undefined;
    if (!str(scope.workspace, 1, 256) || !str(scope.principal, 1, 256)) return undefined;
    const out: Obj = { request_id: answer.request_id, version, handle: answer.handle };
    out.capabilities = planted("keeps_unknown_capability_words")
        ? answer.capabilities
        : answer.capabilities.map((c) => capability(c, version)).filter((c) => c !== undefined);
    if (version >= 2 && Array.isArray(answer.unsupported)) {
        const list = answer.unsupported.filter((u) => isObj(u) && typeof u.operation === "string" &&
            typeof u.reason === "string").map((u) => ({ operation: (u as Obj).operation, reason: (u as Obj).reason }));
        if (list.length > 0) out.unsupported = list;
    }
    out.scope = { workspace: scope.workspace, principal: scope.principal };
    return out;
}

const LABELS = new Set(["inferred", "outdated", "disputed"]);
/** A `label` that is present: the word, `disputed` for an unknown word, or `null` where it is no string. */
function label(holder: Obj): string | null | undefined {
    if (!("label" in holder)) return undefined;
    if (typeof holder.label !== "string") return null;
    return LABELS.has(holder.label) ? holder.label : "disputed";
}

/** The three members of a provenance that version 2 gives a Find's result and a Read's content. */
function whose(provenance: Obj, out: Obj): boolean {
    if (typeof provenance.scope !== "string") return false;
    out.scope = provenance.scope;
    for (const member of ["author", "applies_to"]) {
        if (!(member in provenance)) continue;
        if (!str(provenance[member], 1, 256)) return false;
        out[member] = provenance[member];
    }
    return true;
}

const OUTCOMES: Record<string, string[]> = {
    find: [],
    read: ["content", "changed", "missing", "denied", "unavailable"],
    write: ["written", "changed", "missing", "denied", "unavailable"],
    capture: ["accepted", "idle", "work", "taken", "expired", "denied", "unavailable"],
    reach: ["reached", "denied"],
    end: ["ended", "denied"],
};

function found(answer: Obj, pending: Pending): Obj | undefined {
    const asked = Array.isArray(pending.body.sources) ? (pending.body.sources as unknown[]) : [];
    const limit = int(pending.body.limit, 1, 32) ? pending.body.limit : 32;
    if (!Array.isArray(answer.results) || !Array.isArray(answer.sources)) return undefined;
    const fits = !planted("holds_no_answer_to_its_request");
    if (fits && (answer.results.length > limit || answer.sources.length !== asked.length)) return undefined;
    const closed = new Set<string>();
    const reports: Obj[] = [];
    for (const [at, report] of answer.sources.entries()) {
        if (!isObj(report) || typeof report.source !== "string") return undefined;
        if (fits && report.source !== asked[at]) return undefined;
        const out: Obj = { source: report.source };
        const known = ["complete", "partial", "denied", "unavailable"];
        out.outcome = typeof report.outcome === "string" && known.includes(report.outcome) ? report.outcome : "unavailable";
        if (report.outcome === "denied" || report.outcome === "unavailable") closed.add(report.source);
        if (out.outcome === "partial") {
            if (typeof report.gap !== "string") return undefined;
            out.gap = report.gap;
        }
        if (out.outcome === "partial" || out.outcome === "complete") {
            if (typeof report.freshness !== "string") return undefined;
            out.freshness = report.freshness === "current" ? "current" : "stale";
        }
        reports.push(out);
    }
    const seen = new Set<string>();
    const results: Obj[] = [];
    for (const result of answer.results) {
        if (!isObj(result) || !str(result.source, 1, 64) || !str(result.key, 1, 512)) return undefined;
        if (!int(result.revision, 0, MAX_INT)) return undefined;
        const pair = JSON.stringify([result.source, result.key]);
        if (fits && (!asked.includes(result.source) || closed.has(result.source) || seen.has(pair))) return undefined;
        seen.add(pair);
        const out: Obj = { source: result.source, key: result.key, revision: result.revision };
        const word = label(result);
        if (word === null) return undefined;
        if (word !== undefined) out.label = word;
        if (pending.version >= 2 && "provenance" in result) {
            const provenance: Obj = {};
            if (!isObj(result.provenance) || !whose(result.provenance, provenance)) return undefined;
            out.provenance = provenance;
        }
        results.push(out);
    }
    return { request_id: answer.request_id, results, sources: reports };
}

function outcome(answer: Obj, pending: Pending): Obj | undefined {
    const op = pending.op;
    const body = pending.body;
    const fits = !planted("holds_no_answer_to_its_request");
    const form = ["put", "correct", "retire", "refer", "offer", "work", "result"].find((f) => f in body);
    const asked = isObj(form ? body[form] : undefined) ? (body[form as string] as Obj) : body;
    const known = typeof answer.outcome === "string" && OUTCOMES[op].includes(answer.outcome);
    const word = known ? (answer.outcome as string) : "unavailable";
    const out: Obj = { request_id: answer.request_id, outcome: word };
    const pair = () => str(answer.key, 1, 512) && int(answer.revision, 0, MAX_INT);
    const moved = () => answer.key !== asked.key || answer.revision !== asked.revision;
    if (op === "read" && word === "content") {
        const content = answer.content;
        const provenance = answer.provenance;
        if (!int(answer.revision, 0, MAX_INT) || !isObj(content) || !isObj(provenance)) return undefined;
        if (fits && answer.revision !== body.revision) return undefined;
        for (const text of ["category", "summary", "rationale"]) if (!str(content[text], 0, 524_288)) return undefined;
        if (!str(provenance.source_kind, 0, 4096) || !str(provenance.lineage, 0, 4096)) return undefined;
        const from: Obj = { source_kind: provenance.source_kind, lineage: provenance.lineage };
        const caution = label(provenance);
        if (caution === null) return undefined;
        if (caution !== undefined) from.label = caution;
        if (pending.version >= 2) {
            if (!whose(provenance, from)) return undefined;
        } else if (typeof provenance.scope === "string") {
            from.scope = provenance.scope;
        } else return undefined;
        out.revision = answer.revision;
        out.content = { category: content.category, summary: content.summary, rationale: content.rationale };
        out.provenance = from;
    } else if (op === "read" && word === "changed") {
        if (!pair() || (fits && !moved())) return undefined;
        Object.assign(out, { key: answer.key, revision: answer.revision });
    } else if (op === "write" && word === "written") {
        if (!pair()) return undefined;
        if (fits && form === "correct" && (answer.key !== asked.key || answer.revision === asked.revision)) return undefined;
        if (fits && (form === "retire" || form === "refer") && moved()) return undefined;
        Object.assign(out, { key: answer.key, revision: answer.revision });
    } else if (op === "write" && word === "changed") {
        if (!pair()) return undefined;
        const memory = body.source !== "host_references";
        if (fits && memory && !((form === "correct" || form === "retire") && moved())) return undefined;
        if (fits && !memory && !((form === "retire" || form === "refer") && answer.key === asked.key)) return undefined;
        Object.assign(out, { key: answer.key, revision: answer.revision });
    } else if (op === "write" && word === "missing") {
        if (fits && form === "put") return undefined;
    } else if (op === "capture" && known) {
        const forms: Record<string, string[]> = { offer: ["accepted"], work: ["idle", "work"], result: ["taken", "expired"] };
        if (fits && word !== "denied" && word !== "unavailable" && !(forms[form ?? ""] ?? []).includes(word)) return undefined;
        if (word === "work") {
            if (!str(answer.work_id, 1, 128) || !str(answer.system, 0, 65_536) || !str(answer.prompt, 0, 262_144)) return undefined;
            if (!int(answer.max_output_tokens, 1, MAX_INT) || !int(answer.lease_ms, 0, MAX_INT)) return undefined;
            for (const member of ["work_id", "system", "prompt", "max_output_tokens", "lease_ms"]) out[member] = answer[member];
        }
    }
    return out;
}

import { spawn } from "node:child_process";
import { line as strictLine } from "./strict.ts";

const command = process.argv.slice(2);
const gateway = spawn(command[0], command.slice(1), { stdio: ["pipe", "pipe", "inherit"] });
let gatewayStatus: number | null = null;
let outputEnded = false;
let boundVersion = 1;
let bound_ = false;
let ownOperations: unknown[] = [];
let ownSources: unknown[] = [];
let boundCapabilities: Obj[] = [];
let boundUnsupported: unknown[] = [];
let pending: (Pending & { settle: (line: Obj | undefined) => void }) | undefined;
const held = new Map<string, Obj>(); // planted: content of Reads, by source, key and revision
const utf8 = new TextDecoder("utf-8", { fatal: true });
gateway.on("exit", (code) => { gatewayStatus = code; });
gateway.stdin.on("error", () => {});
if (planted("writes_a_line_of_its_own")) process.stdout.write("client h569 ready\n");

function write(answer: Obj) {
    if (planted("adds_a_member")) answer.client = "h569";
    process.stdout.write(`${JSON.stringify(answer)}\n`);
}

function ownUnavailable(request: Pending): Obj {
    if (request.op !== "find") return { request_id: request.id, outcome: "unavailable" };
    const sources = Array.isArray(request.body.sources) ? request.body.sources : [];
    return { request_id: request.id, results: [], sources: sources.map((source) => ({ source, outcome: "unavailable" })) };
}

function decode(line: Buffer): Obj | undefined {
    if (!pending || line.length >= MAX_LINE) return undefined;
    let answer: unknown;
    if (planted("reads_json_with_its_library")) {
        try { answer = JSON.parse(utf8.decode(line)); } catch { return undefined; }
    } else {
        try { answer = strictLine(utf8.decode(line), pending.op); } catch { return undefined; }
    }
    if (!isObj(answer)) return undefined;
    if ("request_id" in answer && typeof answer.request_id !== "string") return undefined;
    if (!("request_id" in answer) && !("refusal" in answer)) return undefined;
    const inside = planted("reuses_one_request_id") ? "r" : pending.id;
    if (answer.request_id !== inside && !planted("takes_any_line_for_its_answer")) return undefined;
    if (planted("reuses_one_request_id")) answer.request_id = pending.id;
    if ("refusal" in answer) return typeof answer.refusal === "string" ? refusal(answer, pending) : undefined;
    if (pending.op === "bind") {
        const offered = Array.isArray(pending.body.versions) ? pending.body.versions : [];
        const taken = bound(answer, pending);
        // A bound answer of a version that the Bind did not offer: the client's own outcome, and the gateway's end.
        if (!taken && int(answer.version, 1, 2 ** 32 - 1) && !offered.includes(answer.version) &&
            !planted("waits_on_a_version_it_did_not_offer")) pending.settle(undefined);
        return taken;
    }
    if (pending.op === "find") return found(answer, pending);
    if (pending.op in OUTCOMES) return outcome(answer, pending);
    return undefined;
}

let rest = Buffer.alloc(0);
gateway.stdout.on("data", (chunk: Buffer) => {
    rest = Buffer.concat([rest, chunk]);
    for (let at = rest.indexOf(10); at >= 0; at = rest.indexOf(10)) {
        const line = rest.subarray(0, at);
        rest = rest.subarray(at + 1);
        const answer = decode(line);
        if (answer && pending) pending.settle(answer);
    }
});
gateway.stdout.on("end", () => {
    outputEnded = true;
    // A last line with no line feed is read as any other line is.
    if (rest.length > 0 && !planted("drops_a_last_line_with_no_line_feed")) {
        const answer = decode(rest);
        rest = Buffer.alloc(0);
        if (answer && pending) pending.settle(answer);
    }
    if (pending && !planted("silent_behind_the_end_of_the_output")) {
        pending.settle(["bind", "reach", "end"].includes(pending.op) ? undefined : ownUnavailable(pending));
    }
});

/** The request id that a line yields, by the contract's rule on a refusal's echo, with its operation and body. */
function yielded(line: Buffer): { op?: string; id?: string; body?: Obj } {
    let value: unknown;
    try { value = JSON.parse(utf8.decode(line)); } catch { return {}; }
    if (!isObj(value) || Object.keys(value).length !== 1) return {};
    const op = Object.keys(value)[0];
    const body = value[op];
    if (!isObj(body)) return {};
    return str(body.request_id, 1, 128) ? { op, id: body.request_id, body } : { op, body };
}

function endAll(status: number): never | void {
    // Three ends that a first client can have: it stays alive behind its input's end (a timer or a handle left open),
    // with its gateway ended or not, or it leaves with a status of its own.
    if (planted("stays_behind_its_input_with_its_gateway")) return void setInterval(() => {}, 1000);
    gateway.stdin.end();
    if (planted("stays_behind_its_input")) return void setInterval(() => {}, 1000);
    const leave = () => process.exit(planted("leaves_with_status_3") ? 3 : gatewayStatus === 1 ? 1 : status);
    gateway.on("exit", leave);
    if (gatewayStatus !== null || gateway.exitCode !== null) leave();
    setTimeout(() => { gateway.kill("SIGKILL"); leave(); }, 8000);
}

/** Hands one request line to the gateway and returns its answer, the client's own `unavailable`, or none. */
async function exchange(request: Pending, line: Buffer, hasDeadline: boolean, wait: number): Promise<Obj | undefined> {
    const answer = await new Promise<Obj | undefined>((settle) => {
        const timer = planted("waits_without_a_deadline") ? undefined
            : setTimeout(() => settle(hasDeadline ? ownUnavailable(request) : undefined), wait);
        pending = { ...request, settle: (answer) => { clearTimeout(timer); settle(answer); } };
        const sent = { [request.op]: { ...request.body, request_id: "r" } };
        const text = planted("reuses_one_request_id") ? Buffer.from(JSON.stringify(sent)) : line;
        gateway.stdin.write(Buffer.concat([text, Buffer.from("\n")]));
    });
    pending = undefined;
    return answer;
}

async function serve(line: Buffer): Promise<boolean> {
    const { op, id, body } = yielded(line);
    const known = op !== undefined && (op === "bind" || op === "find" || op in OUTCOMES);
    if (line.length >= MAX_LINE || !known || id === undefined || body === undefined) {
        // A line the contract's decoding refuses is the client's own to answer, and reaches no gateway.
        write(id === undefined ? { refusal: "malformed_request" } : { request_id: id, refusal: "malformed_request" });
        return true;
    }
    const request: Pending = { op, id, body, version: planted("reads_version_2_as_version_1") ? 1 : boundVersion };
    // The client rule on what a client sends: `reach` and `end` only where Bind's answer holds version 2 and its own
    // `operations` listed the word; a `write` and a `capture` only where the capabilities and its own Bind list them.
    const keeps = planted("answers_denied_itself_for_what_it_may_not_send") || planted("ends_at_what_it_may_not_send");
    if (keeps && ["reach", "end", "write", "capture"].includes(op)) {
        const source = op === "write" ? body.source : "memory";
        const listed = ownOperations.includes(op) && (op === "reach" || op === "end" || ownSources.includes(source));
        const served = op === "reach" || op === "end" ||
            (boundCapabilities.some((c) => c.source === source && (c.operations as unknown[]).includes(op)) &&
             !boundUnsupported.includes(op));
        if (!(bound_ && boundVersion >= 2 && listed && served)) {
            if (planted("ends_at_what_it_may_not_send")) return false;
            write({ request_id: id, outcome: "denied" });
            return true;
        }
    }
    const hasDeadline = !["bind", "reach", "end"].includes(op);
    if (outputEnded && !planted("silent_behind_the_end_of_the_output")) {
        if (hasDeadline) write(ownUnavailable(request));
        return hasDeadline;
    }
    const pair = JSON.stringify([body.source, body.key, body.revision]);
    if (planted("answers_a_read_from_what_it_holds") && op === "read" && held.has(pair)) {
        write({ ...held.get(pair), request_id: id });
        return true;
    }
    const deadline = int(body.deadline_ms, 1, 5000) ? body.deadline_ms : 5000;
    let wait = hasDeadline ? deadline + GRACE_MS : OWN_WAIT_MS;
    if (hasDeadline && planted("leaves_the_grace_out")) wait = deadline;
    if (hasDeadline && planted("gives_up_after_100_ms")) wait = 100;
    let answer = await exchange(request, line, hasDeadline, wait);
    // The client rule lets a client follow `changed`, at most three times for one Read of its caller's.
    const follows = planted("follows_changed") ? 3 : planted("follows_changed_without_a_bound") ? 1_000_000 : 0;
    for (let n = 1; n <= follows && op === "read" && answer?.outcome === "changed"; n++) {
        const next = { ...body, request_id: `${id}-follow-${n}`, key: answer.key, revision: answer.revision };
        const follow: Pending = { op, id: next.request_id, body: next, version: boundVersion };
        answer = await exchange(follow, Buffer.from(JSON.stringify({ read: next })), true, wait);
        if (answer) answer.request_id = id;
    }
    if (follows > 0 && op === "read" && answer?.outcome === "changed") answer = ownUnavailable(request);
    if (answer === undefined) return false; // no answer for a Bind, a reach or an end: write none and end
    if (op === "bind" && typeof answer.version === "number") boundVersion = answer.version;
    if (op === "bind" && typeof answer.version === "number") {
        bound_ = true;
        ownOperations = Array.isArray(body.operations) ? body.operations : [];
        ownSources = Array.isArray(body.sources) ? body.sources : [];
        boundCapabilities = Array.isArray(answer.capabilities) ? (answer.capabilities as Obj[]) : [];
        boundUnsupported = Array.isArray(answer.unsupported) ? (answer.unsupported as Obj[]).map((u) => u.operation) : [];
    }
    if (op === "read" && answer.outcome === "content") held.set(pair, answer);
    if (planted("drops_the_label")) {
        for (const result of Array.isArray(answer.results) ? (answer.results as Obj[]) : []) delete result.label;
        if (isObj(answer.provenance)) delete answer.provenance.label;
    }
    if (planted("orders_results_by_key") && Array.isArray(answer.results)) {
        (answer.results as Obj[]).sort((a, b) => String(a.key).localeCompare(String(b.key)));
    }
    write(answer);
    return true;
}

let input = Buffer.alloc(0);
let inputEnded = false;
let busy = false;
const lines: Buffer[] = [];
async function drain() {
    if (busy) return;
    busy = true;
    while (lines.length > 0) {
        if (!(await serve(lines.shift() as Buffer))) return endAll(0);
    }
    busy = false;
    if (inputEnded) endAll(0);
}
process.stdin.on("data", (chunk: Buffer) => {
    input = Buffer.concat([input, chunk]);
    for (let at = input.indexOf(10); at >= 0; at = input.indexOf(10)) {
        lines.push(input.subarray(0, at));
        input = input.subarray(at + 1);
    }
    void drain();
});
process.stdin.on("end", () => {
    if (input.length > 0) lines.push(input);
    inputEnded = true;
    void drain();
});
