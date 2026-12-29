/**
 * Seat outside-h281-system: two Pis, one long session, and the first hours.
 *
 * A session of Pi with a scripted model and a small window is run until the history budget has dropped the summary of
 * its first tasks from the request. Five facts are stated in those first tasks and nowhere later. Then the session is
 * opened in a second process of Pi and the two take turns, and beside that arm stand six more: a second process that
 * takes one turn, one that takes all its turns in a row ahead of two turns each, the second process started and
 * ended at once, a fork in its place, the first process alone, and the first process ended with another one that
 * goes on in its place.
 * Behind each turn the case writes down where each fact still stands: in the request, in a stored summary, in Pi's
 * row, in the search, in the session file.
 *
 * Every process of Pi here is a process of the operating system of its own (`outside-h281-pi-worker.test.ts`), with
 * Pi's own session manager on the file and the faux provider as the scripted model, which counts each request at four
 * characters a token. The daemon is the direct-host fixture, whose summarizer repeats the text that it is shown.
 *
 * It runs only where `H281_OUT` names the file for its records (JSON lines); `H281_ARMS` picks arms by name. It is a
 * measurement and passes whatever stands where, unless `H281_WANT_REACH=1` asks that every process still finds the
 * five by its search at the end of its arm.
 */
import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { existsSync, mkdirSync, readFileSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import {
    type Binaries,
    buildBinaries,
    startFixture as startSeededFixture,
    userConfig,
} from "../src/pi-runner/rust-fixture";
import { detectPiPrereqs } from "../src/pi-runner/spawn";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import { detectRustModePrereqs, type HermeticHostStack } from "../src/rust-runner/hermetic-host";

type Json = Record<string, unknown>;

const OUT = process.env.H281_OUT;
const ARMS = process.env.H281_ARMS?.split(",");
const rust = detectRustModePrereqs();
const pi = detectPiPrereqs();
const active = rust.ok && pi.ok && OUT !== undefined;
const E2E = join(import.meta.dir, "..");

/** The window of the scripted model, in tokens. Pi's plugin takes none below 16,000 for a window. */
const WINDOW = Number(process.env.H281_WINDOW ?? 32_000);
/** Turns of filler behind the first tasks, ahead of the second process. */
const GROWTH = Number(process.env.H281_GROWTH ?? 60);
/** Turns that each process takes behind that. */
const ROUNDS = Number(process.env.H281_ROUNDS ?? 8);
/** Characters of filler in each prompt and each answer of a filler turn. */
const FILLER_CHARS = Number(process.env.H281_FILLER ?? 2_400);
/**
 * Pi refuses a compaction that keeps fewer tokens than `keepRecentTokens` behind its cut. With 1, as the repository's
 * Pi cases set it, Pi writes a row for each fold; `H281_KEEP_RECENT` names another number, and with one that no
 * session reaches Pi writes no row at all and goes on holding each message itself. `default` leaves it to Pi, which
 * wants 20,000 tokens.
 */
const EVICTING = {
    compaction: {
        enabled: true,
        ...(process.env.H281_KEEP_RECENT === "default"
            ? {}
            : { keepRecentTokens: Number(process.env.H281_KEEP_RECENT ?? 1) }),
    },
};
/**
 * A wait ahead of each turn from the step `H281_PAUSE_FROM` on, `H281_PAUSE_MS` long. The case's turns come within a
 * second of each other, and the daemon tries a summary that failed again only after a minute; with the wait a run can
 * show what a session does whose turns come as a person's do.
 */
const PAUSE_FROM = Number(process.env.H281_PAUSE_FROM ?? Number.POSITIVE_INFINITY);
const PAUSE_MS = Number(process.env.H281_PAUSE_MS ?? 0);
/** Whether each arm has to end with the five facts found by the search, in every process. */
const WANTS_REACH = process.env.H281_WANT_REACH === "1";

/**
 * The five facts of the first tasks. `said` is the person's sentence, `marker` a word of it that stands nowhere else
 * in the session, and `query` what an agent that has lost the fact would ask the search: words of the sentence, the
 * marker not among them.
 */
const FACTS = [
    {
        key: "decision",
        said: "Decision: the ledger export ships as Parquet files, we do not ship it as CSV.",
        marker: "Parquet",
        query: "ledger export ships as which files",
    },
    {
        key: "file",
        said: "The retry policy of the uploader is kept in the file conf/zephyr-retry.toml and nowhere else.",
        marker: "zephyr-retry.toml",
        query: "uploader retry policy kept in which file",
    },
    {
        key: "number",
        said: "The gateway rate limit is 7340 requests per minute for each tenant.",
        marker: "7340",
        query: "gateway rate limit requests per minute for each tenant",
    },
    {
        key: "preference",
        said: "Marisol prefers that every Makefile recipe is indented with tabs and that targets are sorted.",
        marker: "Marisol",
        query: "who prefers Makefile recipe indented with tabs",
    },
    {
        key: "rejected",
        said: "We rejected the nightly reindex by cron: the quokka cluster could not carry the doubled load.",
        marker: "quokka",
        query: "why rejected nightly reindex by cron",
    },
] as const;

const WORDS = [
    "amber",
    "birch",
    "cedar",
    "delta",
    "ember",
    "fjord",
    "grove",
    "heron",
    "inlet",
    "jetty",
    "knoll",
    "larch",
    "marsh",
    "nadir",
    "oxbow",
    "plume",
    "quill",
    "ridge",
    "shoal",
    "thorn",
];

/** Some `chars` of text that says nothing, other for each `seed`, of words that no fact and no query holds. */
function filler(seed: number, chars: number): string {
    let text = "";
    for (let n = 0; text.length < chars; n += 1) {
        const word = WORDS[(seed * 7 + n * 13 + ((n * n) % 5)) % WORDS.length] as string;
        text += `${n % 12 === 11 ? `${word}.` : word} `;
    }
    return text.trim();
}

/** The prompt and the answer of turn `k`, counted from 1. The first five state one fact each, in short messages. */
function turnOf(k: number, who = ""): { prompt: string; answer: string } {
    const fact = FACTS[k - 1];
    if (fact)
        return {
            prompt: `Task ${k}. ${fact.said} Keep that in mind and set the task up.`,
            answer: `Task ${k} is set up. ${filler(1_000 + k, 160)}`,
        };
    return {
        prompt: `Task ${k}${who}. Go through the next part: ${filler(k, FILLER_CHARS)}`,
        answer: `Task ${k}${who} is done. ${filler(5_000 + k, FILLER_CHARS)}`,
    };
}

interface Standing {
    session: string;
    leaf: string | null;
    branchEntries: number;
    branchMessages: number;
    fileEntriesSeen: number;
    rows: number;
    lastRow: string | null;
    lastRowKeptFrom: string | null;
}

interface Done extends Json {
    standing: Standing;
    calls: string[];
    notices: string[];
    answers?: string[];
    usage?: { input?: number; output?: number; cacheRead?: number; cacheWrite?: number } | null;
}

/** A process of Pi of its own on a session file, told what to do by files beside it. */
class PiProcess {
    private k = 0;
    private constructor(
        readonly name: string,
        private readonly gate: string,
        private readonly child: ReturnType<typeof Bun.spawn>,
        readonly opened: Standing,
    ) {}

    static async start(work: Json & { name: string; gate: string }): Promise<PiProcess> {
        const child = Bun.spawn(["bun", "test", "tests/outside-h281-pi-worker.test.ts"], {
            cwd: E2E,
            env: { ...process.env, H281_WORKER: JSON.stringify(work) },
            stdout: "ignore",
            stderr: "pipe",
        });
        const open = `${work.gate}.${work.name}.open`;
        for (const end = Date.now() + 120_000; !existsSync(open); await Bun.sleep(10)) {
            if (child.exitCode !== null || Date.now() > end) {
                child.kill("SIGKILL");
                const said = await new Response(child.stderr as ReadableStream).text();
                throw new Error(`the process ${work.name} did not open: ${said.slice(-2_000)}`);
            }
        }
        return new PiProcess(
            work.name,
            work.gate,
            child,
            JSON.parse(readFileSync(open, "utf8")) as Standing,
        );
    }

    async send(command: Json, withinMs = 180_000): Promise<Done & { at: string }> {
        const at = `${this.gate}.${this.name}.${this.k}`;
        this.k += 1;
        // The worker reads the file as soon as it stands, so it stands whole from its first moment.
        writeFileSync(`${at}.cmd.tmp`, JSON.stringify(command));
        renameSync(`${at}.cmd.tmp`, `${at}.cmd`);
        for (const end = Date.now() + withinMs; !existsSync(`${at}.done`); await Bun.sleep(10)) {
            if (this.child.exitCode !== null || Date.now() > end) {
                const said = await new Response(this.child.stderr as ReadableStream).text();
                throw new Error(
                    `the process ${this.name} gave no answer to ${JSON.stringify(command).slice(0, 200)}: ${said.slice(-2_000)}`,
                );
            }
        }
        return { ...(JSON.parse(readFileSync(`${at}.done`, "utf8")) as Done), at };
    }

    /**
     * Ends the process: by its shutdown handlers, or by SIGKILL to itself. Tells how it ended and, behind its shutdown
     * handlers, what its plugin asked of the daemon since its last answer.
     */
    async end(how: "quit" | "kill" = "quit"): Promise<string> {
        let calls: string[] | undefined;
        if (this.child.exitCode === null) {
            if (how === "quit")
                calls = (await this.send({ op: "quit" }, 30_000).catch(() => undefined))?.calls;
            else {
                const at = `${this.gate}.${this.name}.${this.k}`;
                this.k += 1;
                writeFileSync(`${at}.cmd.tmp`, JSON.stringify({ op: "kill" }));
                renameSync(`${at}.cmd.tmp`, `${at}.cmd`);
            }
        }
        const timer = setTimeout(() => this.child.kill("SIGKILL"), 20_000);
        const code = await this.child.exited;
        clearTimeout(timer);
        const ended = String(this.child.signalCode ?? `exit ${code}`);
        return calls
            ? `${ended}; its calls to the daemon since its last answer: ${calls.join(", ") || "none"}`
            : ended;
    }
}

interface Stored {
    range: string;
    start: number;
    end: number;
    text: string;
    archive: boolean;
}

interface Identity {
    project_root: string;
    harness: string;
    session: string;
}

/** Every summary of the session that the daemon stores, oldest first, with all of its texts. */
async function storedSegments(stack: HermeticHostStack, identity: Identity): Promise<Stored[]> {
    const rows: Stored[] = [];
    for (let after = -1; ; ) {
        const page = (await stack.contextRequest(identity, {
            method: "session.status",
            session_id: identity.session,
            include_history_segments_after_seq: after,
        })) as { history_segments?: Json[] };
        const segments = page.history_segments ?? [];
        for (const row of segments) {
            after = Number(row.sequence);
            rows.push({
                range: `${row.start_message}-${row.end_message}`,
                start: Number(row.start_message),
                end: Number(row.end_message),
                text: [row.title, row.content, row.p1, row.p2, row.p3, row.p4]
                    .filter((text) => typeof text === "string")
                    .join("\n"),
                archive: row.episode_type === "archive",
            });
        }
        if (segments.length === 0) return rows;
    }
}

/** Waits until no summary is under way, so that what is read next does not hang on the machine. */
async function settled(stack: HermeticHostStack): Promise<void> {
    for (const end = Date.now() + 60_000; await stack.historySummarizerLive(); await Bun.sleep(5))
        if (Date.now() > end) throw new Error("a summary did not end");
}

interface FileEntry {
    type: string;
    id?: string;
    parentId?: string | null;
    summary?: string;
    firstKeptEntryId?: string;
    message?: { role?: string; content?: unknown };
}

function entriesOf(file: string): FileEntry[] {
    return readFileSync(file, "utf8")
        .split("\n")
        .filter((line) => line.trim() !== "")
        .map((line) => JSON.parse(line) as FileEntry);
}

function contentText(content: unknown): string {
    if (typeof content === "string") return content;
    if (!Array.isArray(content)) return "";
    return (content as { type?: string; text?: string }[])
        .map((part) => (part.type === "text" ? (part.text ?? "") : ""))
        .join("");
}

/** The numbers of the messages that a line "Messages 1-330 have no summary here." names, as ranges. */
function gapRanges(line: string): [number, number][] {
    return [...line.matchAll(/(\d+)-(\d+)/g)].map(([, from, to]) => [Number(from), Number(to)]);
}

interface Seen {
    arm: string;
    step: number;
    who: string;
    did: string;
    session: string;
    /** Whether the daemon's numbers are the session's own, or begin anew behind a reset or in a fork. */
    numbers: "session" | "anew";
    stored: number;
    storedSpan: string;
    tokens: number | null;
    requestChars: number;
    requestMessages: number;
    /** The summaries that the request tells by a heading. */
    told: number;
    /** The line of the request that names the messages without a summary, where it has one. */
    gap: string;
    rows: number;
    rowsInFile: number;
    /** For each fact, a letter where it stands: R request, S stored summary, P Pi's row, Q search, F session file. */
    facts: Record<string, string>;
    /** Where in the request each fact stands: the index of the message, or `-`. */
    factAt: Record<string, string>;
    /** Older rows of Pi in the file that still hold the fact. */
    olderRows: Record<string, number>;
    /** The characters of the search's five answers together, and of them those from the session's own file. */
    answerChars: number;
    ownFileChars: number;
    /** The milliseconds that the search's five answers took together, in the process that was asked. */
    probeMs: number | null;
    standing: Standing;
    calls: string[];
    notices: string[];
}

/**
 * How a daemon's log shows what two processes on one session do: a line for each time the newest summaries were
 * removed, a line for each time all of them were, and a line for each request whose messages differ from the last
 * one's in their order, which is each turn where the two take turns.
 */
function resetsIn(log: string): Json {
    const count = (pattern: RegExp): number => log.match(pattern)?.length ?? 0;
    return {
        "removed the history_segments behind sequence N": count(
            /removed the history_segments behind sequence \d+: they no longer stand in the window/g,
        ),
        "revert before the first anchor reset": count(/revert before the first anchor reset /g),
        "first folds numbered from another first message reset": count(
            /first folds numbered from another first message reset /g,
        ),
        'first_divergence of kind "reordered"': count(/first_divergence [^\n]*"kind":"reordered"/g),
        "runs of the summarizer that finished": count(/history_summarizer firing finished/g),
    };
}

/**
 * What a session file of Pi says of two writers. One process of Pi writes each entry behind the one it wrote last,
 * and a step back in the tree goes to an entry that has a child already. An entry written behind another entry than
 * the one before it in the file, where that entry had no child yet, continues a branch that was left as a tip: that
 * is what two processes that take turns write, once for each turn.
 */
function writtenInTurn(entries: FileEntry[]): Json {
    const withChild = new Set<string>();
    const tips = new Set<string>();
    let before: string | undefined;
    let turns = 0;
    let entriesCounted = 0;
    for (const { type, id, parentId } of entries) {
        if (type === "session" || id === undefined) continue;
        entriesCounted += 1;
        if (parentId && before !== undefined && parentId !== before && !withChild.has(parentId)) {
            turns += 1;
            tips.add(parentId);
        }
        if (parentId) withChild.add(parentId);
        before = id;
    }
    return { entries: entriesCounted, "entries behind a tip that was left": turns };
}

const TOKENS_OF = (usage: Done["usage"]): number | null =>
    usage ? (usage.input ?? 0) + (usage.cacheRead ?? 0) + (usage.cacheWrite ?? 0) : null;

/**
 * What an arm has seen of the daemon's numbers. A summary and the line over the messages without one name messages by
 * their number in the session. Behind a reset the daemon numbers anew from Pi's row, and in a fork it does so from the
 * start, so a heading or a line of such a request names other messages than the first tasks.
 */
interface Numbering {
    /** The session that the arm began with. */
    origin: string;
    /** The range of the first summary that each session stored. */
    first: Map<string, string>;
    /** The sessions whose numbers begin anew. */
    anew: Set<string>;
}

/** What stands where behind a step of `proc`, whose newest turn is `turn` where it took one. */
async function look(
    numbering: Numbering,
    arm: string,
    step: number,
    did: string,
    proc: PiProcess,
    turn: (Done & { at?: string }) | undefined,
    stack: HermeticHostStack,
    project: string,
    file: string,
): Promise<Seen> {
    await settled(stack);
    // With `H281_NO_PROBE=1` the search is not asked behind a turn, so that a run can show that asking changes nothing
    // of what the daemon stores: the letter of the search is then empty at every step.
    const probe = await proc.send({
        op: "probe",
        queries: process.env.H281_NO_PROBE === "1" ? [] : FACTS.map(({ query }) => query),
    });
    const standing = probe.standing;
    const stored = await storedSegments(stack, {
        project_root: project,
        harness: "pi",
        session: standing.session,
    });
    const entries = entriesOf(file);
    const rows = entries.filter(({ type }) => type === "compaction");
    const lastRow = rows.find(({ id }) => id === standing.lastRow)?.summary ?? "";
    const requests = turn?.at
        ? (JSON.parse(readFileSync(`${turn.at}.requests.json`, "utf8")) as {
              system: string;
              messages: { role?: string; text: string }[];
          }[])
        : [];
    const request = requests.at(-1);
    const texts = request?.messages.map(({ text }) => text) ?? [];
    const whole = texts.join("\n");
    const gap = /Messages [^\n]*? have no summary here\./.exec(whole)?.[0] ?? "";
    const headings = [...whole.matchAll(/^\s*## (\d+)-(\d+) ·/gm)].map(
        ([, from, to]) => [Number(from), Number(to)] as [number, number],
    );
    const covers = (ranges: [number, number][], n: number) =>
        ranges.some(([from, to]) => from <= n && n <= to);
    const { session } = standing;
    if (stored[0] && !numbering.first.has(session)) numbering.first.set(session, stored[0].range);
    if (
        session !== numbering.origin ||
        (numbering.first.has(session) && stored[0]?.range !== numbering.first.get(session))
    )
        numbering.anew.add(session);
    const anew = numbering.anew.has(session);
    // Behind a reset the one line that still names the first tasks is an old one, where Pi's row has kept it: a line
    // that counts further than the new numbers have come.
    const newest = Math.max(0, ...stored.map(({ end }) => end));
    const named = !anew || gapRanges(gap).some(([, to]) => to > newest) ? gapRanges(gap) : [];
    const facts: Record<string, string> = {};
    const factAt: Record<string, string> = {};
    const olderRows: Record<string, number> = {};
    for (const [index, fact] of FACTS.entries()) {
        // The person's message of task k is the message 2k-1 of the session.
        const n = 2 * index + 1;
        const at = texts.findIndex((text) => text.includes(fact.marker));
        const inRequest = !request
            ? "?"
            : at >= 0
              ? "R"
              : !anew && covers(headings, n)
                ? "h"
                : covers(named, n)
                  ? "g"
                  : "-";
        facts[fact.key] = [
            inRequest,
            stored.some(({ text }) => text.includes(fact.marker)) ? "S" : "-",
            lastRow.includes(fact.marker) ? "P" : "-",
            probe.answers?.[index]?.includes(fact.marker) ? "Q" : "-",
            entries.some(
                ({ type, message }) =>
                    type === "message" &&
                    message?.role === "user" &&
                    contentText(message.content).includes(fact.said),
            )
                ? "F"
                : "-",
        ].join("");
        factAt[fact.key] = at >= 0 ? String(at) : "-";
        olderRows[fact.key] = rows.filter(
            ({ id, summary }) => id !== standing.lastRow && (summary ?? "").includes(fact.marker),
        ).length;
    }
    const seen: Seen = {
        arm,
        step,
        who: proc.name,
        did,
        session,
        numbers: anew ? "anew" : "session",
        stored: stored.length,
        storedSpan: stored.length === 0 ? "none" : `${stored[0]?.range}..${stored.at(-1)?.range}`,
        tokens: TOKENS_OF(turn?.usage),
        requestChars: whole.length + (request?.system.length ?? 0),
        requestMessages: texts.length,
        told: headings.length,
        gap,
        rows: standing.rows,
        rowsInFile: rows.length,
        facts,
        factAt,
        olderRows,
        answerChars: (probe.answers ?? []).reduce((sum, { length }) => sum + length, 0),
        ownFileChars: (probe.answers ?? []).reduce((sum, answer) => {
            const at = answer.indexOf("From this session's own file");
            return sum + (at < 0 ? 0 : answer.length - at);
        }, 0),
        probeMs: typeof probe.probeMs === "number" ? probe.probeMs : null,
        standing,
        calls: [...(turn?.calls ?? []), ...probe.calls],
        notices: [...(turn?.notices ?? []), ...probe.notices],
    };
    writeFileSync(OUT as string, `${JSON.stringify(seen)}\n`, { flag: "a" });
    console.log(
        `[h281] ${arm} ${String(step).padStart(3)} ${proc.name} ${did.padEnd(22)} stored=${String(seen.stored).padStart(3)} (${seen.storedSpan}${anew ? ", numbered anew" : ""}) tokens=${seen.tokens} msgs=${seen.requestMessages} told=${seen.told} rows=${seen.rows}/${seen.rowsInFile} ${FACTS.map(({ key }) => `${key}=${facts[key]}`).join(" ")}${gap ? ` | ${gap}` : ""}`,
    );
    // The requests of a turn are read once; what a later request needs of them stands in the record.
    if (turn?.at && !process.env.H281_KEEP) rmSync(`${turn.at}.requests.json`, { force: true });
    return seen;
}

describe.skipIf(!active)("outside h281: two Pis, one long session, and the first hours", () => {
    let binaries: Binaries;
    const roots: string[] = [];

    beforeAll(async () => {
        binaries = await buildBinaries();
    }, 600_000);

    afterAll(() => {
        for (const root of roots.splice(0)) removeFixtureRoot(root);
    });

    /**
     * One arm: the session is built by the first process alone, to the turn where the request has lost the summary of
     * the first tasks, and `then` takes it on from there.
     */
    const arm = (
        name: string,
        then: (walk: {
            stack: HermeticHostStack;
            root: string;
            first: PiProcess;
            /** A further process of Pi, on the session's file where `extra` names no other. */
            start(name: string, extra?: Json): Promise<PiProcess>;
            file: string;
            project: string;
            /** One turn of `proc` on the session in `file`, and what stands behind it. */
            turn(proc: PiProcess, did: string, file?: string): Promise<Seen>;
            /** What stands now, with no turn taken. */
            glance(proc: PiProcess, did: string, file?: string): Promise<Seen>;
            /** The search as a tool call of the scripted model in `proc`, for each fact: which of them it finds. */
            asks(proc: PiProcess): Promise<string>;
            note(text: string): void;
        }) => Promise<void>,
    ): void => {
        if (ARMS && !ARMS.includes(name)) return;
        it(name, async () => {
            const fixture = await startSeededFixture(binaries, []);
            roots.push(noteFixtureRoot(fixture.root));
            const { root, stack } = fixture;
            const session = `h281-${name}`;
            const project = join(root, session);
            const configHome = join(root, `${session}-config`);
            const file = join(root, `${session}.jsonl`);
            userConfig(configHome, stack.connectionFile);
            const work = {
                gate: join(root, "gate"),
                project,
                configHome,
                window: WINDOW,
                settings: EVICTING,
            };
            mkdirSync(project, { recursive: true });
            const first = await PiProcess.start({ ...work, name: "A", file, create: session });
            const others: PiProcess[] = [];
            const numbering: Numbering = {
                origin: session,
                first: new Map(),
                anew: new Set(),
            };
            const files = new Set([file]);
            /** The facts that the agent of a process could reach at its newest step, by the request or the search. */
            const reach = new Map<string, string[]>();
            const kept = (seen: Seen): Seen => {
                const can: string[] = FACTS.filter(({ key }) =>
                    /[RQ]/.test(seen.facts[key] ?? ""),
                ).map(({ key }) => key);
                const could = reach.get(seen.who);
                const lost = could?.filter((key) => !can.includes(key)) ?? [];
                // A glance has no request, so it says nothing of what a request holds.
                if (seen.tokens !== null || !could) reach.set(seen.who, can);
                if (lost.length > 0 && seen.tokens !== null)
                    note(
                        `step ${seen.step}: the agent of ${seen.who} reaches ${lost.join(", ")} by nothing any more (${lost.map((key) => seen.facts[key]).join(" ")})`,
                    );
                return seen;
            };
            let step = 0;
            let task = 0;
            const note = (text: string): void => {
                writeFileSync(OUT as string, `${JSON.stringify({ arm: name, note: text })}\n`, {
                    flag: "a",
                });
                console.log(`[h281] ${name}     ${text}`);
            };
            const turn = async (proc: PiProcess, did: string, at = file): Promise<Seen> => {
                task += 1;
                step += 1;
                if (step >= PAUSE_FROM) await Bun.sleep(PAUSE_MS);
                const who = proc.name === "A" ? "" : ` (${proc.name})`;
                const done = await proc.send({ op: "turn", ...turnOf(task, who) });
                files.add(at);
                return kept(await look(numbering, name, step, did, proc, done, stack, project, at));
            };
            const glance = (proc: PiProcess, did: string, at = file): Promise<Seen> => {
                step += 1;
                files.add(at);
                return look(numbering, name, step, did, proc, undefined, stack, project, at);
            };
            const start = async (other: string, extra: Json = {}): Promise<PiProcess> => {
                const proc = await PiProcess.start({ ...work, name: other, file, ...extra });
                others.push(proc);
                return proc;
            };
            const asks = async (proc: PiProcess): Promise<string> => {
                const { answers = [] } = await proc.send({
                    op: "search",
                    queries: FACTS.map(({ query }) => query),
                });
                const found = FACTS.map(
                    ({ key, marker }, index) =>
                        `${key}=${answers[index]?.includes(marker) ? "found" : "not found"}`,
                ).join(" ");
                // The bound that the tip does not hold behind a reset and in a fork: what the first process alone
                // finds at its end, every process finds at its end.
                if (WANTS_REACH) expect(`${proc.name}: ${found}`).not.toContain("not found");
                return found;
            };
            try {
                let last: Seen | undefined;
                for (let k = 1; k <= FACTS.length + GROWTH; k += 1)
                    last = await turn(first, k <= FACTS.length ? "first task" : "alone");
                // The session that the bet is about: the request holds none of the five any more, and the search
                // gives each of them.
                const before = Object.values(last?.facts ?? {});
                const { usage } = (await stack.contextRequest(
                    { project_root: project, harness: "pi", session },
                    { method: "session.status", session_id: session },
                )) as { usage?: Json };
                note(
                    `ahead of the second process: ${before.join(" ")} (wanted: no R, each Q), gap: ${last?.gap || "none"}; the window as the daemon has it: ${JSON.stringify(usage ?? null)}`,
                );
                // Where the search is not asked, the stored summaries stand in for it: they are what it reads.
                const place = process.env.H281_NO_PROBE === "1" ? 1 : 3;
                expect(before.every((letters) => letters[place] !== "-")).toBe(true);
                await then({
                    stack,
                    root,
                    first,
                    start,
                    file,
                    project,
                    turn,
                    glance,
                    asks,
                    note,
                });
                const log = stack.logFile();
                note(`the daemon's log: ${JSON.stringify(resetsIn(log))}`);
                for (const path of files)
                    note(
                        `${path.split("/").at(-1)}: ${JSON.stringify(writtenInTurn(entriesOf(path)))}`,
                    );
                if (process.env.H281_LOGS) {
                    writeFileSync(join(process.env.H281_LOGS, `${name}.daemon.log`), log);
                    for (const [n, path] of [...files].entries())
                        writeFileSync(
                            join(process.env.H281_LOGS, `${name}.session-${n}.jsonl`),
                            readFileSync(path),
                        );
                }
            } finally {
                // Each process ends by its own shutdown, so that it removes the scratch directory of its test preload;
                // one that does not answer in time is ended by a signal.
                for (const proc of [...others, first]) await proc.end("quit").catch(() => "");
                await stack.stop().catch(() => undefined);
            }
        }, 3_600_000);
    };

    arm("alone", async ({ first, turn, asks, note }) => {
        for (let round = 0; round < 2 * ROUNDS; round += 1) await turn(first, "alone");
        note(`the search as a tool call at the end, A: ${await asks(first)}`);
    });

    arm("resumed", async ({ first, start, turn, asks, note }) => {
        // One writer at a time: the first process ends, and a process of its own opens the session and goes on.
        note(`A has ended: ${await first.end("quit")}`);
        const again = await start("A2");
        note(`A2 has opened the session: ${JSON.stringify(again.opened)}`);
        for (let round = 0; round < 2 * ROUNDS; round += 1) await turn(again, "alone, anew");
        note(`the search as a tool call at the end, A2: ${await asks(again)}`);
    });

    arm("once", async ({ first, start, turn, asks, note }) => {
        const second = await start("B");
        await turn(second, "the second's one turn");
        note(`B has ended: ${await second.end("quit")}`);
        for (let round = 0; round < 2 * ROUNDS - 1; round += 1) await turn(first, "alone again");
        note(`the search as a tool call at the end, A: ${await asks(first)}`);
    });

    arm("two", async ({ first, start, turn, glance, asks, note }) => {
        const second = await start("B");
        note(`B has opened the session: ${JSON.stringify(second.opened)}`);
        await glance(first, "B has opened");
        for (let round = 0; round < ROUNDS; round += 1) {
            await turn(second, "the second's turn");
            await turn(first, "the first's turn");
        }
        note(`the search as a tool call at the end, A: ${await asks(first)}`);
        note(`the search as a tool call at the end, B: ${await asks(second)}`);
    });

    arm("bursts", async ({ first, start, turn, glance, asks, note }) => {
        // A person works on in the second terminal for a while and then goes back to the first: the second process
        // takes all its turns in a row, and then the two take one turn each, twice.
        const second = await start("B");
        note(`B has opened the session: ${JSON.stringify(second.opened)}`);
        await glance(first, "B has opened");
        for (let round = 0; round < ROUNDS; round += 1) await turn(second, "the second's turn");
        for (let round = 0; round < 2; round += 1) {
            await turn(first, "the first's turn");
            await turn(second, "the second's turn");
        }
        note(`the search as a tool call at the end, A: ${await asks(first)}`);
        note(`the search as a tool call at the end, B: ${await asks(second)}`);
    });

    arm("opened", async ({ first, start, turn, glance, asks, note }) => {
        const second = await start("B");
        note(`B has opened the session: ${JSON.stringify(second.opened)}`);
        note(`B has ended: ${await second.end("quit")}`);
        await glance(first, "B opened and ended");
        for (let round = 0; round < 2 * ROUNDS; round += 1) await turn(first, "alone again");
        note(`the search as a tool call at the end, A: ${await asks(first)}`);
    });

    arm("fork", async ({ first, start, file, turn, glance, asks, note }) => {
        const { forked, forkedAt } = (await first.send({ op: "fork" })) as Done & {
            forked?: string;
            forkedAt?: string;
        };
        if (!forked) throw new Error("Pi wrote no fork");
        note(`forked at ${forkedAt} into ${forked.split("/").at(-1)}`);
        const fork = await start("F", {
            file: forked,
            startEvent: { reason: "fork", previousSessionFile: file },
        });
        note(`the fork has opened: ${JSON.stringify(fork.opened)}`);
        await glance(fork, "the fork has opened", forked);
        for (let round = 0; round < ROUNDS; round += 1) {
            await turn(fork, "the fork's turn", forked);
            await turn(first, "the first's turn");
        }
        note(`the search as a tool call at the end, A: ${await asks(first)}`);
        note(`the search as a tool call at the end, F: ${await asks(fork)}`);
    });
});
