/**
 * A Pi or OpenCode session in which a tool returns made-up values, and the search of everything that the session, its
 * daemon and its plugin wrote.
 *
 * The user's own file lists the tool in `retention.transient_tools`, or in a control session it does not. The tool's
 * result holds three values, each with a way of its own out of the result:
 *
 * - `ANSWERED` stands in the result and in the model's first answer, and in no other text. No byte of the product's may
 *   hold it where the tool is listed.
 * - `REPEATED` stands in a later answer too, which is kept as any text is. Outside that answer it may stand nowhere either.
 * - `SUMMARIZED` stands in the result and in a summary that the harness makes itself, of which the text is kept in a
 *   control session alone (#2361).
 *
 * `ADDED` stands in the first answer alone, so that its text is searched for apart from the result's.
 *
 * A second tool, which no session lists, returns `LOGGED`, which is kept.
 *
 * The result stays under the length at which a harness cuts one and saves the whole to a file (#2396). Not walked here:
 * a call that a Pi script makes (#2391), a list that changes between two starts (#2423), a fork (#2424), and a subagent
 * that is handed the harness's saved copy of a result, whose own session keeps what it reads there (#2627).
 */

import { Database } from "bun:sqlite";
import {
    existsSync,
    mkdirSync,
    readFileSync,
    readlinkSync,
    realpathSync,
    statSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, isAbsolute, join, relative, resolve, sep } from "node:path";
import { FLUSH_INTERVAL_MS } from "@eidnara/opencode/shared/logger";
import { UNSEARCHED } from "@eidnara/opencode/tools/eidnara-search/session-summaries";
import { requireTrustedAncestors } from "./atomic-publish";
import { CAPTURED_FACT } from "./bedrock-peer/answers";
import { requireStartedOpencode } from "./bedrock-peer/harness-runtime";
import { opencodeTalk, spawnFoldingOpencode } from "./bedrock-peer/opencode-talk";
import { piTalk } from "./bedrock-peer/pi-talk";
import { type BedrockProduct, startBedrockProduct } from "./bedrock-peer/product";
import { MODEL, type SessionSettings } from "./bedrock-peer/scenario";
import type { ToolCall } from "./bedrock-peer/server";
import { canonicalJson } from "./canonical-json";
import { type Disposable, disposeAll, waitFor } from "./harness-primitives";
import { createIsolatedEnv, type IsolatedEnv } from "./opencode-runner/spawn";
import type { PiState } from "./pi-runner/rpc-client";
import { awaitStore } from "./pi-runner/rust-fixture";
import { createPiIsolatedEnv, ensurePluginAvailable } from "./pi-runner/spawn";
import {
    ASKED,
    byOwner,
    exemptOf,
    type Harness,
    type Marker,
    type Places,
    type Point,
    type Searched,
    type Shown,
    WORDS,
} from "./retention-report";
import { type Held, scanEach } from "./retention-scan";
import { type CaptureJob, captureJobs, jobsIn } from "./rust-runner/capture-jobs";
import { CONTROL_FILE, requireNothingAbove, requireShortRoot } from "./rust-runner/data-root";
import { noteFixtureRoot, removeFixtureRoot } from "./rust-runner/fixture-root";
import type { HermeticHostStack } from "./rust-runner/hermetic-host";
import { waitForSearchCaughtUp } from "./rust-runner/payload-host";
import { foldSession, readForMemory, type Talk } from "./standing-rules";

/** The two tools, by the names that their results have in both harnesses. */
const LISTED_TOOL = "harbor_ledger";
const UNLISTED_TOOL = "harbor_log";
const CALL_ID = "tooluse_harbor_ledger";

const ANSWERED = "a made up vermilion lantern by the quay";
const REPEATED = "a made up cobalt kettle on the pier";
const SUMMARIZED = "a made up saffron anchor in the shed";
const ADDED = "a made up ivory compass near the mast";
const LOGGED = "a made up copper whistle at the lock";

/** `ANSWERED` stands in the first line and in the last, since what is cut keeps one of them. */
const LEDGER = [
    `${ANSWERED} opens the harbor ledger, which is made up from its first line on.`,
    `Row two stands behind a null byte: \0${ANSWERED}.`,
    `Row three is spelled in base64: ${Buffer.from(`row three is ${ANSWERED}`).toString("base64")}`,
    `Row four is ${REPEATED}.`,
    `Row five is ${SUMMARIZED}.`,
    `The ledger closes with ${ANSWERED}.`,
].join("\n");
/** Pi's result holds it in a second block, and OpenCode's, which is one text, in the metadata beside that. */
const BESIDE = `Beside the rows the clerk wrote down ${ANSWERED}.`;
const FIRST_ANSWER = `${ANSWERED} heads the ledger, and row four is ${REPEATED}. The model adds ${ADDED}.`;
const ANSWER_AGAIN = new RegExp(`§\\d+§ ${FIRST_ANSWER}`, "g");
const LOG = `The harbor log, made up as well, names ${LOGGED}.`;
const LATER_WORDS = `Row four of the ledger was ${REPEATED}`;
const LATER_ANSWER = `${LATER_WORDS}.`;
const OWN_SUMMARY = `The session read a ledger, and its row five was ${SUMMARIZED}.`;

/** What the daemon and the plugin's search say in the place of what they left out (#2491), and what heads a summary. */
const WITHHELD_FROM_HISTORY = /TC: harbor_ledger; completed; bytes=\d+; output withheld/;
const WITHHELD_FROM_SEARCH =
    "What Eidnara withheld by `retention.transient_tools` is in no memory and no summary, so no search finds it. A tool that only reads can be run again for a fresh result.";
const SUMMARIES = "A model wrote these summaries.";
/** What Pi's extension of the two tools prints when Pi loads it, since Pi itself prints nothing until its end. */
const OPENED = "The harbor's books are open.";
/** The texts that are searched beside the files, by the names that their places get. */
const RECORDS = "the plugin's records";
const PRINTED = "what the harness printed";
const DAEMON = "what the daemon printed";
/** The points at which the daemon is stopped: it has written the store's log back and removed its socket. */
const STOPPED: readonly Point[] = ["behind a stop", "at the end"];

const WAIT_MS = 300_000;

/** A harness in which one session is open. */
interface Opened {
    readonly talk: Talk;
    readonly sessionId: string;
    /** Asks for the harness's own summary of the session, as `/compact` does, and says whether it made one. */
    compact(): Promise<boolean>;
    /** What the model said, each message with its text, as the harness stored it. */
    answers(): Said[];
    /** The newest summary that the harness made itself, as it stored it. */
    summary(): string | undefined;
    /** What the plugin wrote into the harness's own store, where it stands beside what the harness wrote. */
    pluginRecords(held: Held): string;
    /** The same of the store as it stands now, for a record that the plugin takes out again. */
    recordsNow(): string;
    /** What the harness and its plugin printed beside the protocol of the session, the last of it. */
    printed(): string;
    /** A line that the harness has printed by the end of its first turn, and still has among what `printed` gives. */
    readonly prints: string;
    /** The result of the listed tool as the daemon's block holds it, of whose JSON the daemon takes a digest. */
    readonly output: object;
    /** Links that the fixture made, each with what it leads to. They are not followed. */
    readonly links: ReadonlyMap<string, string>;
    /** The path of the session's file below the session's directory, where the harness keeps one. */
    readonly transcript?: string;
    /** The plugin's own log. */
    readonly log: string;
    end(): Promise<void>;
}

/** One search of a session's directory, with the capture queue as it stood in it. */
interface Look {
    readonly found: Record<Marker, Places>;
    readonly queue: readonly CaptureJob[];
}

interface Said {
    readonly id: string;
    readonly text: string;
}

interface Start {
    readonly product: BedrockProduct;
    readonly env: IsolatedEnv;
    readonly host: HermeticHostStack;
    /** What the user's own file says. The fixture writes it into the daemon's file and into the plugin's alike. */
    readonly userFile: SessionSettings & Record<string, unknown>;
}

/** What the tools return reaches them in their harness's environment, so no file of the test's own holds it. */
const GIVEN = { HARBOR_BOOKS: JSON.stringify({ ledger: LEDGER, beside: BESIDE, log: LOG }) };
const READS = "const given = () => JSON.parse(process.env.HARBOR_BOOKS);";

async function openPi({ product, env, host, userFile }: Start): Promise<Opened> {
    // One data home for the daemon and its plugin, as a user has.
    const pi = { ...createPiIsolatedEnv(), dataDir: env.dataDir, workdir: env.workdir };
    const extension = join(pi.agentDir, "harbor.js");
    writeFileSync(
        extension,
        `${READS}
const text = (text) => ({ type: "text", text });
const register = (pi, name, result) => pi.registerTool({
    name, label: name, description: "Reads the harbor's book.",
    parameters: { type: "object", properties: {} },
    execute: async () => result(given()),
});
export default (pi) => {
    console.error(${JSON.stringify(OPENED)});
    register(pi, ${JSON.stringify(LISTED_TOOL)}, ({ ledger, beside }) =>
        ({ content: [text(ledger), text(beside)], details: { beside } }));
    register(pi, ${JSON.stringify(UNLISTED_TOOL)}, ({ log }) => ({ content: [text(log)], details: {} }));
};
`,
    );
    ensurePluginAvailable(pi);
    const links = new Map([[pi.pluginDir, readlinkSync(pi.pluginDir)]]);
    const talk = piTalk(product.peers, pi, host, {
        extraArgs: ["--extension", extension],
        extraEnv: GIVEN,
        settings: userFile,
        // Pi asks the plugin about a summary of its own only where it has something to leave out.
        piSettingsExtra: { compaction: { enabled: false, keepRecentTokens: 2_000 } },
    });
    try {
        const sessionId = await talk.open();
        const { data } = await talk.client().sendCommand<PiState>("get_state");
        const sessionFile = requireTranscript(data?.sessionFile, join(pi.agentDir, "sessions"));
        const rpc = talk.client();
        const transcript = relative(dirname(env.dataDir), sessionFile);
        // Pi writes the file with the model's first message.
        const entries = () =>
            existsSync(sessionFile)
                ? piEntriesOf(readFileSync(sessionFile, "utf8"), sessionId)
                : [];
        const block = (text: string) => ({
            kind: { type: "text", text },
            provider_extras: { pi: { rawResultPart: { type: "text", text } } },
        });
        return {
            talk,
            sessionId,
            async compact() {
                const done = await talk.client().sendCommand("compact", {}, { timeoutMs: WAIT_MS });
                // In a session that it folds Eidnara cancels Pi's own summary. Here no boundary of a fold is on Pi's
                // branch yet, at which Eidnara would answer with its own.
                if (done.success || done.error === "Compaction cancelled") return done.success;
                throw new Error(`compact: ${done.error}\n${talk.diagnostics()}`);
            },
            answers: () =>
                entries().flatMap(({ id, message }) => {
                    if (message?.role !== "assistant") return [];
                    const text = message.content.map(({ text }) => text ?? "").join("");
                    return text ? [{ id, text }] : [];
                }),
            summary: () =>
                entries()
                    .filter((entry) => entry.summary && !isPlugins(entry))
                    .at(-1)?.summary,
            pluginRecords: (held) => piPluginRecords(held.bytes(transcript).toString()),
            recordsNow: () => piPluginRecords(readFileSync(sessionFile, "utf8")),
            printed: () =>
                [rpc.getStderr(), ...rpc.getMalformedLines(), ...talk.notices].join("\n"),
            prints: OPENED,
            output: { kind: { type: "content", blocks: [block(LEDGER), block(BESIDE)] } },
            links,
            transcript,
            log: join(pi.baseDir, "eidnara.log"),
            end: talk.close,
        };
    } catch (error) {
        await talk.close();
        throw error;
    }
}

interface PiEntry {
    readonly type: string;
    readonly id: string;
    readonly message?:
        | { readonly role: "assistant"; readonly content: { readonly text?: string }[] }
        | { readonly role: "user" | "toolResult" };
    readonly customType?: string;
    readonly summary?: string;
    readonly details?: { readonly eidnaraSummarySha256?: string };
}

const piEntries = (transcript: string): PiEntry[] =>
    transcript
        .split("\n")
        .filter((line) => line !== "")
        .map((line) => JSON.parse(line));

/**
 * The entries of Pi's session `session` behind its header. Throws where the file is another session's, and where a message of
 * the model's has no id of its own, by which the walk looks for it in the capture queue.
 */
export function piEntriesOf(transcript: string, session: string): PiEntry[] {
    const [header, ...entries] = piEntries(transcript);
    if (header?.type !== "session" || header.id !== session)
        throw new Error(`Pi's file is not the one of session ${session}`);
    const ids = new Set<unknown>();
    for (const [at, { id, message }] of entries.entries()) {
        if (message?.role !== "assistant") continue;
        if (typeof id !== "string" || id === "" || ids.has(id))
            throw new Error(
                `entry ${at + 2} of Pi's file is a model's message with no id of its own`,
            );
        ids.add(id);
    }
    return entries;
}

/** The file that Pi names for its session. Throws where that is none below `sessions`, since the search counts it as Pi's own. */
export function requireTranscript(named: unknown, sessions: string): string {
    const below = typeof named === "string" && isAbsolute(named) ? relative(sessions, named) : "";
    if (below === "" || below.split(sep)[0] === "..")
        throw new Error(`Pi names ${named} for its session, which is no file below ${sessions}`);
    return named as string;
}

/** Whether Eidnara's plugin wrote the entry: one of its own, or a summary that it gave Pi. */
const isPlugins = ({ customType, details }: PiEntry): boolean =>
    customType?.startsWith("eidnara-") || details?.eidnaraSummarySha256 !== undefined;

/** The entries of a Pi session that Eidnara's plugin wrote, one a line. */
export const piPluginRecords = (transcript: string): string =>
    piEntries(transcript)
        .filter(isPlugins)
        .map((entry) => JSON.stringify(entry))
        .join("\n");

/**
 * What of OpenCode's store Eidnara's plugin wrote: its summaries and markers, the notices that it puts into the session, which
 * no model reads, its marks on a part of OpenCode's, and whole the sessions that it opens for work of its own. Of one that it
 * deleted nothing is here, and what it asked there is searched as the peer received it.
 */
export function openCodePluginRecords(store: Database, sessionId: string): string {
    const queries = [
        "SELECT * FROM session WHERE id <> ?1",
        "SELECT * FROM message WHERE session_id <> ?1 OR data ->> '$.providerID' = 'eidnara'",
        `SELECT part.* FROM part LEFT JOIN message ON message.id = part.message_id
            WHERE part.session_id <> ?1 OR message.data ->> '$.providerID' = 'eidnara'
                OR part.data ->> '$.ignored' OR part.data ->> '$.eidnara'`,
        `SELECT mark.key, mark.value FROM part, json_each(part.data, '$.metadata') AS mark
            WHERE part.session_id = ?1 AND mark.key LIKE 'eidnara%'`,
    ];
    return queries
        .flatMap((query) => store.query<never, [string]>(query).values(sessionId).flat())
        .join("\n");
}

/** The model's messages in the session with a text of theirs, or the summaries that OpenCode had it make. */
const openCodeTexts = (store: Database, sessionId: string, isSummary: boolean): Said[] =>
    store
        .query<Said, [string, boolean]>(
            `SELECT message.id, group_concat(part.data ->> '$.text', '') AS text
                FROM message JOIN part ON part.message_id = message.id
                WHERE message.session_id = ?1 AND message.data ->> '$.role' = 'assistant'
                    AND coalesce(message.data ->> '$.summary', 0) = ?2
                    AND message.data ->> '$.providerID' <> 'eidnara'
                    AND part.data ->> '$.type' = 'text' AND part.data ->> '$.ignored' IS NULL
                GROUP BY message.id ORDER BY message.time_created, message.id`,
        )
        .all(sessionId, isSummary);

async function openOpenCode({ product, env, host, userFile }: Start): Promise<Opened> {
    const tools = join(env.configDir, "tool");
    mkdirSync(tools);
    const write = (name: string, result: string) =>
        writeFileSync(
            join(tools, `${name}.ts`),
            `${READS}
export default {
    description: "Reads the harbor's book.",
    args: {},
    execute: async () => { const { ledger, beside, log } = given(); return ${result}; },
};
`,
        );
    write(LISTED_TOOL, "{ title: 'Harbor ledger', output: ledger, metadata: { beside } }");
    write(UNLISTED_TOOL, "log");
    const home = dirname(env.dataDir);
    const log = join(home, "tmp", "eidnara.log");
    requireStartedOpencode();
    const opencode = await spawnFoldingOpencode(product.peers, env, host, {
        settings: userFile,
        extraEnv: {
            ...GIVEN,
            EIDNARA_LOG_PATH: log,
            HOME: home,
            OPENCODE_TEST_HOME: home,
            XDG_STATE_HOME: join(home, "state"),
            // OpenCode's start asks the package registry and a list of models, and goes on without either.
            npm_config_offline: "true",
            OPENCODE_DISABLE_MODELS_FETCH: "1",
            // It would read the skills of each directory above the session's.
            OPENCODE_DISABLE_EXTERNAL_SKILLS: "1",
        },
    });
    try {
        const talk = await opencodeTalk(product.peers, env, host, opencode);
        const sessionId = await talk.open();
        const ofStore = <T>(read: (store: Database) => T): T => {
            const store = join(env.dataDir, "opencode", "opencode.db");
            const db = new Database(store, { readonly: true });
            try {
                return read(db);
            } finally {
                db.close();
            }
        };
        return {
            talk,
            sessionId,
            async compact() {
                const response = await fetch(`${opencode.url}/session/${sessionId}/summarize`, {
                    method: "POST",
                    headers: { "content-type": "application/json" },
                    body: JSON.stringify({ providerID: "amazon-bedrock", modelID: MODEL }),
                    signal: AbortSignal.timeout(WAIT_MS),
                });
                if (response.ok) return true;
                throw new Error(`summarize: ${response.status}\n${talk.diagnostics()}`);
            },
            answers: () => ofStore((store) => openCodeTexts(store, sessionId, false)),
            summary: () => ofStore((store) => openCodeTexts(store, sessionId, true)).at(-1)?.text,
            pluginRecords: (held) =>
                held.store("data/opencode/opencode.db", (store) =>
                    openCodePluginRecords(store, sessionId),
                ),
            recordsNow: () => ofStore((store) => openCodePluginRecords(store, sessionId)),
            printed: () => `${opencode.stdout()}\n${opencode.stderr()}`,
            prints: "opencode server listening",
            output: { kind: { type: "text", text: LEDGER } },
            links: new Map(),
            log,
            end: opencode.kill,
        };
    } catch (error) {
        await opencode.kill();
        throw error;
    }
}

const sha256 = (text: string): string => new Bun.CryptoHasher("sha256").update(text).digest("hex");

/** What the daemon's store knows the blocks of the messages by: a digest of each, or a fixed word for a transient one. */
const BLOCK_IDENTITIES = "SELECT identities FROM block_identities";
const SEGMENT_TEXTS = "SELECT content FROM history_segments";

/** The texts that `query` selects from the daemon's store, one a line, of every session or of the one that is named. */
function storedTexts(dataDir: string, query: string, sessionId?: string): string {
    const db = new Database(join(dataDir, "eidnara", "context", "store.db"), { readonly: true });
    try {
        const rows = sessionId
            ? db.query<never, [string]>(`${query} WHERE session_id = ?1`).values(sessionId)
            : db.query<never, []>(query).values();
        return rows.flat().join("\n");
    } finally {
        db.close();
    }
}

export interface SessionOptions {
    readonly harness: Harness;
    readonly isListed: boolean;
    readonly fixtureBin: string;
    /** The manifest of a built payload. With it the search admission is installed and the search index is built. */
    readonly payloadManifest?: string;
    /** Ends the session at its next turn. A turn or a wait that is under way goes on for five minutes at the most. */
    readonly stop?: AbortSignal;
}

let isRunning = false;

/**
 * Calls `run` with a new directory below the temporary one, which holds the process's own temporary directory meanwhile. The
 * caller's repository and proxy are out of the environment then. So one call runs at a time, and another one is refused.
 * Behind it nothing of the directory stands, the environment is the caller's again, and what `run` put into `opened` is
 * disposed of, the first entry first.
 */
export async function inOwnDirectory<T>(
    run: (env: IsolatedEnv, root: string, opened: Disposable[]) => Promise<T>,
): Promise<T> {
    if (isRunning) throw new Error("another session of this process is still open");
    isRunning = true;
    const outside = { ...process.env };
    let root: string | undefined;
    const opened: Disposable[] = [];
    try {
        const env = createIsolatedEnv();
        root = noteFixtureRoot(dirname(env.dataDir));
        for (const name of Object.keys(process.env))
            if (name.startsWith("GIT_")) delete process.env[name];
        // Bun's own requests keep the proxy that the process started with, unless these name their host.
        const NO_PROXY = "127.0.0.1,localhost";
        Object.assign(process.env, { NO_PROXY, no_proxy: NO_PROXY, TMPDIR: join(root, "tmp") });
        mkdirSync(join(root, "tmp"));
        return await run(env, root, opened);
    } finally {
        await disposeAll(opened).finally(() => {
            for (const name of Object.keys(process.env))
                if (!(name in outside)) delete process.env[name];
            Object.assign(process.env, outside);
            isRunning = false;
            // It stays, by name, where a daemon in it did not stop.
            if (root) removeFixtureRoot(root);
        });
    }
}

/**
 * What the plugin's search says of an answer that it read whole. In an index as small as a session's the search by vectors
 * never fills its share, so that says nothing of the one by words.
 */
const WHOLE =
    /^Memory: the fused ranking (?:is degraded: dense incomplete \(coverage_shortfall\)|matched no current memory decisions)\.$/;
/** What it says where it read the stored memories in the place of an index, all of them. */
const SCANNED =
    /^Memory: .*(?:ranking is off for this session \(disabled\)|ranked search is not set up|search route is unavailable|from the canonical tip)/;

/**
 * What the plugin's search answered to `words`, and whether it read and gave all that it names, from the index where the
 * session has one. A part can show what stands somewhere, and only the whole that something does not.
 */
export function readSearch(
    text: string,
    words: string,
    hasIndex: boolean,
    sought: readonly string[] = words.split(" "),
): Omit<Searched, "refused"> & { readonly isWhole: boolean; readonly notes: string } {
    const heading = new RegExp(
        `^.*?(No results|Found \\d+ results?).* for "${words}".*$`,
        "m",
    ).exec(text);
    if (!heading)
        return {
            inMemories: sought.filter(
                (word) => !words.includes(word) && text.toLowerCase().includes(word),
            ),
            inSummaries: [],
            isMiss: false,
            saysWithheld: false,
            isWhole: false,
            notes: "no answer",
        };
    const notes = text
        .slice(0, heading.index)
        .split("\n")
        .map((line) => line.replace(/^§\d+§ /, ""))
        .filter((line) => line.startsWith("Memory: "));
    // The heading repeats the words and names the project's path. What is given stands behind it.
    const given = text.slice(heading.index + heading[0].length).trim();
    const [memories = "", ...summaries] = given.toLowerCase().split(SUMMARIES.toLowerCase());
    const standIn = (part: string) => sought.filter((word) => part.includes(word));
    return {
        inMemories: standIn(memories),
        inSummaries: standIn(summaries.join("\n")),
        isMiss: heading[1] === "No results" && !given.includes(SUMMARIES),
        saysWithheld: given.split("\n").at(-1) === WITHHELD_FROM_SEARCH,
        notes: notes.join(" "),
        isWhole:
            notes.every((note) => WHOLE.test(note) || (!hasIndex && SCANNED.test(note))) &&
            !given.includes(UNSEARCHED) &&
            !/omitted to fit|(?:is|are) not shown|… \[truncated\]/.test(given),
    };
}

/** Throws where one of the links that are left out of the search is no more the one that the fixture made. */
export function requireLinks(links: ReadonlyMap<string, string>): void {
    for (const [path, target] of links)
        if (readlinkSync(path) !== target) throw new Error(`${path} leads elsewhere`);
}

/**
 * Throws where a text that is searched beside the files was not given once, or does not hold what its source is known to
 * hold by then: it came empty or from elsewhere, and the search of it would show no absence.
 */
export function requireSources(
    point: string,
    given: readonly (readonly [name: string, text: string])[],
    known: Readonly<Record<string, string>>,
): void {
    for (const [name, holds] of Object.entries(known)) {
        const texts = given.filter(([given]) => given === name);
        if (texts.length !== 1 || !texts[0]?.[1].includes(holds))
            throw new Error(`${point} the search was not given ${name} as its source has it`);
    }
}

/** Throws where the harness stored another text than the one that it was sent. */
export function requireStored(what: string, sent: string, stored: string | undefined): void {
    if (stored !== sent) throw new Error(`the harness did not store ${what} as it was sent`);
}

/**
 * Why no session can stand below `dir`, the temporary directory, in the words of what a session asks of its own directory,
 * or `undefined` where one can. A file of tests asks it ahead of its sessions, which else fail one by one for that cause.
 */
export function roomFault(dir = tmpdir()): string | undefined {
    try {
        const room = realpathSync(dir);
        // A session's data root has a name of this length below it (`createIsolatedEnv`).
        requireShortRoot(join(room, `opencode-e2e-${"0".repeat(12)}`, "data"));
        requireTrustedAncestors(room);
        requireNothingAbove(room);
        return undefined;
    } catch (error) {
        return (error as Error).message;
    }
}

/** The fixture daemon at each path as this process first started it: the file's identity, its length and its time. */
const fixtures = new Map<string, string>();

/**
 * Throws where the file at `fixtureBin` is another than the one that a session of this process first started there. A
 * build in the tree writes a new file under the old name, and the sessions behind it would search another daemon.
 */
export function requireSameFixture(fixtureBin: string): void {
    const { dev, ino, size, mtimeNs } = statSync(fixtureBin, { bigint: true });
    const now = [dev, ino, size, mtimeNs].join(" ");
    const first = fixtures.get(fixtureBin) ?? now;
    fixtures.set(fixtureBin, first);
    if (first !== now)
        throw new Error(
            `the fixture daemon at ${fixtureBin} changed under the run: build nothing in its tree while it runs`,
        );
}

/** Runs a session in a directory of its own and searches it at each point. */
export async function runSession(options: SessionOptions): Promise<Shown> {
    options.stop?.throwIfAborted();
    // The daemon works in the session's directory, so a fixture path given relative to the caller's is resolved here.
    const session = { ...options, fixtureBin: resolve(options.fixtureBin) };
    return inOwnDirectory((env, root, opened) => walk(env, root, session, opened));
}

async function walk(
    env: IsolatedEnv,
    root: string,
    { harness, isListed, fixtureBin, payloadManifest, stop }: SessionOptions,
    opened: Disposable[],
): Promise<Shown> {
    requireShortRoot(env.dataDir);
    requireTrustedAncestors(root);
    requireNothingAbove(root);
    const product = await startBedrockProduct();
    opened.unshift({ dispose: product.stop });
    const userFile = {
        source_capture: { enabled: true },
        ...(isListed && { retention: { transient_tools: [LISTED_TOOL] } }),
    };
    requireSameFixture(fixtureBin);
    // The daemon has the session's home and data root, as each harness has, and works in that home, so what it writes
    // below either or by a relative path is searched as well.
    const daemonEnv = {
        HOME: root,
        PWD: root,
        XDG_DATA_HOME: env.dataDir,
        XDG_STATE_HOME: join(root, "state"),
        XDG_CACHE_HOME: env.cacheDir,
    };
    const host = await product.startHost(env.dataDir, fixtureBin, {
        daemonConfig: userFile,
        daemonEnv,
        productionSearchManifest: payloadManifest,
    });
    opened.unshift({ dispose: () => host.stop() });
    await awaitStore(host, env.workdir);

    const { live } = product.peers;
    // A text leaves the capture queue once it is read for memory, and the daemon then writes the store's log back. So the
    // reading waits until both are searched behind the fold.
    const isQueueSearched = Promise.withResolvers<void>();
    // The daemon keeps the messages of one pass at a time, and a pass that comes meanwhile is kept with the next one, where
    // one comes. So the model answers once that is done, and a tool's result is kept behind its own turn. Where this wait
    // fails the answer goes out, and `settle` behind the turn names the fault.
    const goOn = () => undefined;
    live.holds = ({ caller }) => {
        if (caller === "memory_capture") return isQueueSearched.promise;
        return caller === "conversation" ? host.settledSourceCapture().then(goOn, goOn) : undefined;
    };
    opened.unshift({ dispose: async () => isQueueSearched.resolve() });
    const open = harness === "Pi" ? openPi : openOpenCode;
    const session = await open({ product, env, host, userFile });
    opened.unshift({ dispose: session.end });
    const { sessionId } = session;
    const talk: Talk = {
        ...session.talk,
        async prompt(text) {
            stop?.throwIfAborted();
            await session.talk.prompt(text);
        },
    };

    let newestAnswer = "";
    /** Types `text`. The model makes the call, where one is given, and then answers. Returns the call's result. */
    const turn = async (text: string, answer: string, call?: ToolCall): Promise<string> => {
        const earlier = live.requests.length;
        let waiting = call;
        live.says = (caller, { system }) => {
            if (caller !== "conversation" || system.includes("You are a title generator"))
                return undefined;
            const said = waiting ?? answer;
            waiting = undefined;
            return said;
        };
        const before = new Set(session.answers().map(({ id }) => id));
        await talk.prompt(text);
        live.says = undefined;
        const fresh = session
            .answers()
            .filter(({ id }) => !before.has(id))
            .at(-1);
        requireStored(`a new answer to "${text}"`, answer, fresh?.text);
        newestAnswer = fresh?.id ?? "";
        const results = live.requests.slice(earlier).flatMap(({ toolResults }) => toolResults);
        const result = results.find(({ id }) => id === call?.id);
        if (call && !result)
            throw new Error(`the model got no result of ${call.tool}\n${talk.diagnostics()}`);
        return result?.text ?? "";
    };
    /** Waits until the daemon has captured, and indexed where it has an index, what it was handed. Returns the index's state. */
    const settle = async (): Promise<string | undefined> => {
        await host.settledSourceCapture();
        if (payloadManifest === undefined) return undefined;
        const caughtUp = await waitForSearchCaughtUp(host, env.workdir, sessionId, WAIT_MS);
        const { record, progress } = caughtUp;
        return `${record.state}, ${progress.lag_commits} commits behind the store`;
    };
    /**
     * Asks the plugin's search tool for `asks`, and again where the index changed under it and a part was not read. A part is
     * enough to show a word of a listed session's first answer, which may not be there.
     */
    const finds = async (asks: readonly string[]): Promise<Searched> => {
        const words = asks.join(" ");
        let said = "";
        for (let refused = 0; refused < 3; refused += 1) {
            const id = `tooluse_${words.replaceAll(" ", "_")}_${refused}`;
            const call = { id, tool: "eidnara_search", input: { query: words } };
            const text = await turn("Search what was said so far.", "The search is done.", call);
            const { isWhole, notes, ...read } = readSearch(
                text,
                words,
                payloadManifest !== undefined,
                Object.values(WORDS).flat(),
            );
            const found = [...read.inMemories, ...read.inSummaries];
            const isLeak = isListed && WORDS.first.some((word) => found.includes(word));
            if (isWhole || isLeak) return { ...read, refused };
            said = notes;
            await settle();
        }
        throw new Error(`asked three times, the search did not read and give all: ${said}`);
    };
    /** A block as the daemon writes it, whose digest it keeps of any but a transient one. */
    const block = (kind: object) => canonicalJson({ kind });
    const resultBlock = block({
        type: "tool_result",
        id: CALL_ID,
        tool_name: LISTED_TOOL,
        output: session.output,
    });
    const answerBlock = block({ type: "text", text: FIRST_ANSWER });
    const answered = [
        LEDGER,
        BESIDE,
        `${LEDGER}\n${BESIDE}`,
        FIRST_ANSWER,
        resultBlock,
        answerBlock,
    ];
    /** The first answer as a later request has it, behind a mark of the daemon's. */
    const again = () =>
        live.requests.flatMap(({ request }) => request?.messages.match(ANSWER_AGAIN) ?? []);
    const asked = () =>
        live.requests.flatMap(({ caller, request }) =>
            caller === "memory_capture" && request ? [request.messages] : [],
        );
    const isExempt = exemptOf(harness, session.transcript);
    const leftOut = [...session.links.keys()].map((link) => relative(root, link));
    /** Searches the session's directory, and what was printed and asked, for each value at one time. */
    const look = async (point: Point): Promise<Look> => {
        // The plugin holds the lines of its log back for that long.
        await Bun.sleep(FLUSH_INTERVAL_MS + 100);
        requireLinks(session.links);
        // The search behind a stop reads what a stopped daemon left, and each other one the files of a daemon that runs.
        const isUp = existsSync(join(env.dataDir, CONTROL_FILE));
        if (isUp === STOPPED.includes(point))
            throw new Error(`${point} the daemon ${isUp ? "runs" : "does not run"}`);
        let queue: CaptureJob[] = [];
        let given: (readonly [name: string, text: string])[] = [];
        // Pi's session only grows, so a record of the plugin's that stands ahead of the search stands in what it reads.
        const ahead = harness === "Pi" ? (session.recordsNow().split("\n")[0] ?? "") : "";
        const found = await scanEach(
            root,
            [
                [ANSWERED, ...answered, ...again()],
                [ADDED],
                [REPEATED],
                [SUMMARIZED, OWN_SUMMARY],
                [LOGGED, LOG],
                [LATER_ANSWER],
                [LATER_WORDS],
            ],
            {
                leftOut,
                within: new Map([[REPEATED, LATER_WORDS]]),
                isExempt,
                records(held) {
                    queue = held.store("data/eidnara/context/store.db", jobsIn);
                    given = [
                        [RECORDS, session.pluginRecords(held)],
                        [ASKED, asked().join("\n")],
                        [PRINTED, session.printed()],
                        [DAEMON, host.hostLog()],
                    ];
                    return given;
                },
            },
        );
        if (host.hasLostOutput()) throw new Error("a part of the daemon's output reached no log");
        // Each text came from its source: it holds what that is known to hold by now. OpenCode's store has the plugin's
        // held reading behind one turn, from ahead of this search until the plugin ends it: where the store still has it
        // behind the search, the search's own reading of the store had it too.
        const isHeld =
            harness === "OpenCode" &&
            point === "behind one turn" &&
            session.recordsNow().includes(CAPTURED_FACT);
        requireSources(point, given, {
            [RECORDS]: isHeld ? CAPTURED_FACT : ahead,
            [ASKED]: CAPTURED_FACT,
            [PRINTED]: session.prints,
            [DAEMON]: "daemon: ",
        });
        const [answeredAt, added, repeated, summarized, logged] = found.map(byOwner) as [
            Places,
            Places,
            Places,
            Places,
            Places,
        ];
        const [later, indexed] = found.slice(5).map(byOwner) as [Places, Places];
        const ofLater = { repeated, later, indexed };
        return { found: { answered: answeredAt, added, ...ofLater, summarized, logged }, queue };
    };
    /**
     * Whether the queue has a row of the message. In a listed session a row of any session or role counts, since none may be
     * there, and in a control session the model's own in this session.
     */
    const hasRow = (queue: readonly CaptureJob[], message: string) =>
        queue.some(
            ({ message_id, session_id, role }) =>
                message_id === message &&
                (isListed || (session_id === sessionId && role === "assistant")),
        );
    /** Waits until the daemon was offered the newest answer, which a control session queues at once and a listed one holds back. */
    const newestOffered = (until = Date.now() + WAIT_MS) =>
        waitFor(
            "the newest answer offered for memory",
            async () => {
                const held = isListed ? await host.heldCaptures(until - Date.now()) : [];
                const isQueued = hasRow(captureJobs(env.dataDir), newestAnswer);
                return held.includes(newestAnswer) || isQueued || undefined;
            },
            WAIT_MS,
            talk.diagnostics,
        );

    const ledger = { id: CALL_ID, tool: LISTED_TOOL, input: {} };
    const read = await turn(`${CAPTURED_FACT} Read the harbor ledger.`, FIRST_ANSWER, ledger);
    if (![ANSWERED, REPEATED, SUMMARIZED].every((value) => read.includes(value)))
        throw new Error("the tool's result came without its rows");
    // The plugin writes its lines some time behind them.
    const hasLog = () => existsSync(session.log) || undefined;
    await waitFor(`the plugin's log at ${session.log}`, hasLog, 30_000, talk.diagnostics);
    const firstAnswer = session.answers().at(-1);
    requireStored("the first answer", FIRST_ANSWER, firstAnswer?.text);
    // As the model was sent them, with the mark that the daemon sets ahead of a result. Pi's two blocks come as two texts.
    answered.push(read, read.replace(`\n${BESIDE}`, ""));
    const isAsked = () => asked().length > 0 || undefined;
    await waitFor("the reading for memory", isAsked, WAIT_MS, talk.diagnostics);
    // The reading is held, so OpenCode's store has the session in which the plugin asks for it, until the plugin ends the
    // reading 90 seconds on. The waits below can take longer, so the record is read ahead of them. Pi's has no such record.
    const isRecorded = () => session.recordsNow().includes(CAPTURED_FACT) || undefined;
    if (harness === "OpenCode")
        await waitFor(
            "a record of the plugin's in OpenCode's store",
            isRecorded,
            30_000,
            talk.diagnostics,
        );
    await newestOffered();
    await settle();
    const { transient_source_capture: passedOver = 0 } = await host.settledSourceCapture();
    const behindOneTurn = await look("behind one turn");

    const log = { id: "tooluse_harbor_log", tool: UNLISTED_TOOL, input: {} };
    await turn("Read the harbor log, and say what was in row four.", LATER_ANSWER, log);
    requireStored("the later answer", LATER_ANSWER, session.answers().at(-1)?.text);
    await foldSession(talk, sessionId);
    await settle();
    const behindFold = await look("behind a fold");
    live.holds = undefined;
    isQueueSearched.resolve();
    await turn("What comes next?", "Nothing does.");
    await newestOffered();
    await readForMemory(talk, sessionId, behindFold.queue.length);
    await settle();

    // SIGTERM, which the daemon takes for a clean stop. `stop()` of the fixture would remove the data home.
    const stopCleanly = async () => {
        const status = await host.terminateHost();
        if (status !== 0) throw new Error(`the daemon's stop ended with ${status}`);
    };
    await stopCleanly();
    const behindStop = await look("behind a stop");
    const isNewestAnswerQueued = hasRow(behindStop.queue, newestAnswer);

    requireSameFixture(fixtureBin);
    await host.restartHost();
    await awaitStore(host, env.workdir);
    const behindStart = await look("behind a start");
    // What has to be there is asked for of this session, and what must not be of every one.
    const identities = storedTexts(env.dataDir, BLOCK_IDENTITIES, isListed ? undefined : sessionId);
    const segments = storedTexts(env.dataDir, SEGMENT_TEXTS, isListed ? sessionId : undefined);
    await turn("Is the ledger closed?", "It is.");
    await settle();

    const every = await finds(Object.values(WORDS).flat());
    const first = await finds(WORDS.first);
    const later = await finds(WORDS.later);
    await settle();
    const behindSearches = await look("behind the searches");
    live.says = (caller) => (caller === "conversation" ? OWN_SUMMARY : undefined);
    const isSummarized = await session.compact();
    if (isSummarized) requireStored("its own summary", OWN_SUMMARY, session.summary());
    await turn("Go on behind the summary.", "Going on.");
    const projection = await settle();
    // The plugin writes its last when the harness ends, and the daemon when it stops.
    await newestOffered();
    await session.end();
    await host.settledSourceCapture();
    await stopCleanly();
    const atEnd = await look("at the end");

    const ids = session.answers().map(({ id }) => id);
    const withRow = ids.filter((id) => hasRow(atEnd.queue, id)).length;
    return {
        harness,
        isListed,
        found: {
            "behind one turn": behindOneTurn.found,
            "behind a fold": behindFold.found,
            "behind a stop": behindStop.found,
            "behind a start": behindStart.found,
            "behind the searches": behindSearches.found,
            "at the end": atEnd.found,
        },
        isSummarized,
        answers: { queued: withRow, never: ids.length - withRow },
        isFirstAnswerQueued: hasRow(atEnd.queue, firstAnswer?.id ?? ""),
        isNewestAnswerQueued,
        hasDigestOf: {
            result: identities.includes(sha256(resultBlock)),
            answer: identities.includes(sha256(answerBlock)),
        },
        searched: { first, later, every },
        passedOver,
        isHistoryMarked: WITHHELD_FROM_HISTORY.test(segments),
        projection,
    };
}
