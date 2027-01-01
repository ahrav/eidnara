/**
 * A Pi or OpenCode session in which a tool returns made-up values, and the search of everything that the session, its
 * daemon and its plugin wrote.
 *
 * The user's own file lists the tool in `retention.transient_tools`, or in a control session it does not. The tool's
 * result holds three values, each with a way of its own out of the result:
 *
 * - `ANSWERED` stands in the result and in the model's first answer, and in no other text. No byte of the product's may
 *   hold it where the tool is listed.
 * - `REPEATED` stands in a later answer too, which is kept as any text is.
 * - `SUMMARIZED` stands in the result and in a summary that the harness makes itself, which is kept as well (#2361).
 *
 * A second tool, which no session lists, returns `LOGGED`, which is kept.
 *
 * The result stays under the length at which a harness cuts one and saves the whole to a file (#2396). Not walked here:
 * a call that a Pi script makes (#2391), a list that changes between two starts (#2423), a fork (#2424), and a subagent
 * that is handed the harness's saved copy of a result, whose own session keeps what it reads there (#2627).
 */

import { Database } from "bun:sqlite";
import { existsSync, mkdirSync, readFileSync, readlinkSync, writeFileSync } from "node:fs";
import { dirname, join, relative } from "node:path";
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
import { byOwner, type Harness, type Places, type Searched, type Shown } from "./retention-report";
import { scan } from "./retention-scan";
import { captureJobs } from "./rust-runner/capture-jobs";
import { requireShortRoot } from "./rust-runner/data-root";
import { noteFixtureRoot, removeFixtureRoot } from "./rust-runner/fixture-root";
import type { HermeticHostStack } from "./rust-runner/hermetic-host";
import { waitForSearchAdmitted, waitForSearchCaughtUp } from "./rust-runner/payload-host";
import type { ExpectedRecord } from "./source-corpus/expected";
import { readOpenCodeSession } from "./source-corpus/opencode-db-reader";
import { readPiSession } from "./source-corpus/pi-jsonl-reader";
import { foldSession, type Talk } from "./standing-rules";

/** The two tools, by the names that their results have in both harnesses. */
const LISTED_TOOL = "harbor_ledger";
const UNLISTED_TOOL = "harbor_log";
const CALL_ID = "tooluse_harbor_ledger";

const ANSWERED = "a made up vermilion lantern by the quay";
const REPEATED = "a made up cobalt kettle on the pier";
const SUMMARIZED = "a made up saffron anchor in the shed";
const LOGGED = "a made up copper whistle at the lock";
/** Words of `ANSWERED` and of `REPEATED`. No text of a session holds one but those that hold the value. */
const FIRST_WORDS = "vermilion lantern quay";
const LATER_WORDS = "cobalt kettle pier";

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
const FIRST_ANSWER = `${ANSWERED} heads the ledger, and row four is ${REPEATED}.`;
const ANSWER_AGAIN = new RegExp(`§\\d+§ ${FIRST_ANSWER}`, "g");
const LOG = `The harbor log, made up as well, names ${LOGGED}.`;
const LATER_ANSWER = `Row four of the ledger was ${REPEATED}.`;
const OWN_SUMMARY = `The session read a ledger, and its row five was ${SUMMARIZED}.`;

/** What the daemon and the plugin's search say in the place of what they left out (#2491). */
const WITHHELD_FROM_HISTORY = /TC: harbor_ledger; completed; bytes=\d+; output withheld/;
const WITHHELD_FROM_SEARCH =
    "What Eidnara withheld by `retention.transient_tools` is in no memory and no summary";

const WAIT_MS = 300_000;

/** A harness in which one session is open. */
interface Opened {
    readonly talk: Talk;
    readonly sessionId: string;
    /** Asks for the harness's own summary of the session, as `/compact` does, and says whether it made one. */
    compact(): Promise<boolean>;
    /** The session as the harness stored it. */
    records(): ExpectedRecord[];
    /** What the plugin wrote into the harness's own store, where it stands beside what the harness wrote. */
    pluginRecords(): string;
    /** The result of the listed tool as the daemon's block holds it, of whose JSON the daemon takes a digest. */
    readonly output: object;
    /** Links that the fixture made, each with what it leads to. They are not followed. */
    readonly links: ReadonlyMap<string, string>;
    /** The file of the session, where the harness keeps one. */
    readonly transcript?: string;
    /** The plugin's own log. */
    readonly log: string;
    end(): Promise<void>;
}

interface Start {
    readonly product: BedrockProduct;
    readonly env: IsolatedEnv;
    readonly host: HermeticHostStack;
    /** What the user's own file says to the daemon and the plugin alike. */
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
        const sessionFile = data?.sessionFile;
        if (!sessionFile) throw new Error(`Pi names no session file\n${talk.diagnostics()}`);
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
            records: () => readPiSession(readFileSync(sessionFile, "utf8")),
            pluginRecords: () => piPluginRecords(readFileSync(sessionFile, "utf8")),
            output: { kind: { type: "content", blocks: [block(LEDGER), block(BESIDE)] } },
            links,
            transcript: sessionFile,
            log: join(pi.baseDir, "eidnara.log"),
            end: talk.close,
        };
    } catch (error) {
        await talk.close();
        throw error;
    }
}

/** The lines of a Pi session that Eidnara's plugin wrote: its own entries, and the summaries that it gave Pi. */
export function piPluginRecords(transcript: string): string {
    const isPlugins = (line: string): boolean => {
        const { customType, details } = JSON.parse(line);
        return customType?.startsWith("eidnara-") || details?.eidnaraSummarySha256 !== undefined;
    };
    return transcript
        .split("\n")
        .filter((line) => line !== "" && isPlugins(line))
        .join("\n");
}

/**
 * The messages and parts in OpenCode's store that Eidnara's plugin wrote: its summaries and markers, the notices that it puts
 * into the session, which no model reads, and the sessions that it opens for work of its own.
 */
export function openCodePluginRecords(store: Database, sessionId: string): string {
    const query = `SELECT message.data, part.data FROM message LEFT JOIN part ON part.message_id = message.id
        WHERE message.session_id <> ?1 OR message.data ->> '$.providerID' = 'eidnara'
            OR part.data ->> '$.ignored' OR part.data ->> '$.eidnara'`;
    return store.query<never, [string]>(query).values(sessionId).flat().join("\n");
}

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
            records: () => ofStore((store) => readOpenCodeSession(store, sessionId)),
            pluginRecords: () => ofStore((store) => openCodePluginRecords(store, sessionId)),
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

/** The texts that `query` selects from the daemon's store, one a line. */
function storedTexts(dataDir: string, query: string): string {
    const db = new Database(join(dataDir, "eidnara", "context", "store.db"), { readonly: true });
    try {
        return db.query<never, []>(query).values().flat().join("\n");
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
    /** Ends the session at its next turn. */
    readonly stop?: AbortSignal;
}

let isRunning = false;

/**
 * Calls `run` with a new directory below the temporary one, which holds the process's own temporary directory meanwhile.
 * So one call runs at a time, and another one is refused. Behind it nothing of the directory stands, and what `run` put
 * into `opened` is disposed of, the first entry first.
 */
export async function inOwnDirectory<T>(
    run: (env: IsolatedEnv, root: string, opened: Disposable[]) => Promise<T>,
): Promise<T> {
    if (isRunning) throw new Error("another session of this process is still open");
    isRunning = true;
    const outside = process.env.TMPDIR;
    let root: string | undefined;
    const opened: Disposable[] = [];
    try {
        const env = createIsolatedEnv();
        root = noteFixtureRoot(dirname(env.dataDir));
        process.env.TMPDIR = join(root, "tmp");
        mkdirSync(process.env.TMPDIR);
        return await run(env, root, opened);
    } finally {
        await disposeAll(opened).finally(() => {
            if (outside === undefined) delete process.env.TMPDIR;
            else process.env.TMPDIR = outside;
            isRunning = false;
            // It stays, by name, where a daemon in it did not stop.
            if (root) removeFixtureRoot(root);
        });
    }
}

/** What the plugin's search answered to `words`. Throws where it did not read all that it names. */
export function readSearch(text: string, words: string): Searched {
    const heading = /^.*?(?:(No results found)|Found \d+ results?) for "[^\n]*/m.exec(text);
    const notes = text.slice(0, heading?.index);
    if (!heading || text.includes(UNSEARCHED) || /truncated|lexical|searched \d+ of/.test(notes))
        throw new Error(`the search did not read all that it names: ${notes}`);
    // The heading repeats the words and names the project's path. What is given stands behind it.
    const given = text.slice(heading.index + heading[0].length).trim();
    if (/omitted to fit|(?:is|are) not shown/.test(given))
        throw new Error("the search does not show all that it found");
    const saysWithheld = given.split("\n").at(-1)?.startsWith(WITHHELD_FROM_SEARCH) === true;
    const found = given.toLowerCase();
    return {
        isHit: words.split(" ").some((word) => found.includes(word)),
        isMiss:
            heading[1] !== undefined && (given === "" || (saysWithheld && !given.includes("\n"))),
        saysWithheld,
    };
}

/** Throws where one of the links that are left out of the search is no more the one that the fixture made. */
export function requireLinks(links: ReadonlyMap<string, string>): void {
    for (const [path, target] of links)
        if (readlinkSync(path) !== target) throw new Error(`${path} leads elsewhere`);
}

/** Throws where no file of the harness's own holds the text that `places` were searched for. */
export function requireStored(what: string, { harness }: Places): void {
    if (!harness.some((place) => place.endsWith(": value")))
        throw new Error(`the harness did not store ${what} as it was sent`);
}

/** Runs a session in a directory of its own and searches it at each point. */
export async function runSession(options: SessionOptions): Promise<Shown> {
    options.stop?.throwIfAborted();
    return inOwnDirectory((env, root, opened) => walk(env, root, options, opened));
}

async function walk(
    env: IsolatedEnv,
    root: string,
    { harness, isListed, fixtureBin, payloadManifest, stop }: SessionOptions,
    opened: Disposable[],
): Promise<Shown> {
    requireShortRoot(env.dataDir);
    requireTrustedAncestors(env.dataDir);
    const product = await startBedrockProduct();
    opened.unshift({ dispose: product.stop });
    const userFile = {
        source_capture: { enabled: true },
        ...(isListed && { retention: { transient_tools: [LISTED_TOOL] } }),
    };
    const host = await product.startHost(env.dataDir, fixtureBin, {
        daemonConfig: userFile,
        productionSearchManifest: payloadManifest,
    });
    opened.unshift({ dispose: () => host.stop() });
    await awaitStore(host, env.workdir);

    const { live } = product.peers;
    // A text leaves the capture queue once it is read for memory, and the daemon then writes the store's log back. So the
    // reading waits until both are searched behind the fold.
    const isQueueSearched = Promise.withResolvers<void>();
    live.holds = ({ caller }) =>
        caller === "memory_capture" ? isQueueSearched.promise : undefined;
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
        await talk.prompt(text);
        live.says = undefined;
        const [result] = live.requests.slice(earlier).flatMap(({ toolResults }) => toolResults);
        if (call && result === undefined)
            throw new Error(`the model got no result of ${call.tool}\n${talk.diagnostics()}`);
        return result ?? "";
    };
    /** Waits until the daemon has captured, and indexed where it has an index, what it was handed. Returns the index's state. */
    const settle = async (): Promise<string | undefined> => {
        await host.settledSourceCapture();
        if (payloadManifest === undefined) return undefined;
        await waitForSearchAdmitted(host, env.workdir, sessionId, WAIT_MS);
        const caughtUp = await waitForSearchCaughtUp(host, env.workdir, sessionId, WAIT_MS);
        const { record, progress } = caughtUp;
        return `${record.state}, ${progress.lag_commits} commits behind the store`;
    };
    /** Asks the plugin's search tool for `words`, and again where the index changed under it and a part was not read. */
    const finds = async (words: string, left = 2): Promise<Searched> => {
        const id = `tooluse_${words.replaceAll(" ", "_")}_${left}`;
        const call = { id, tool: "eidnara_search", input: { query: words } };
        const text = await turn("Search what was said so far.", "The search is done.", call);
        try {
            return readSearch(text, words);
        } catch (error) {
            if (left === 0) throw error;
            await settle();
            return finds(words, left - 1);
        }
    };
    const below = (path: string) => relative(root, path);
    const search = async (value: string, ...texts: string[]): Promise<Places> => {
        requireLinks(session.links);
        const records = [["the plugin's records", session.pluginRecords()]] as const;
        const leftOut = [...session.links.keys()].map(below);
        const found = await scan(root, value, texts, { leftOut, records });
        return byOwner(found, session.transcript && below(session.transcript));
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
    const look = () => search(ANSWERED, ...answered, ...again());
    /** The ids of the model's messages that say something. */
    const answerIds = () =>
        session
            .records()
            .filter(({ role, units }) => role === "assistant" && units.some(({ tool }) => !tool))
            .map(({ id }) => id);
    const queued = () => new Set(captureJobs(env.dataDir).map(({ message_id }) => message_id));

    const ledger = { id: CALL_ID, tool: LISTED_TOOL, input: {} };
    const read = await turn(`${CAPTURED_FACT} Read the harbor ledger.`, FIRST_ANSWER, ledger);
    if (!read.includes(ANSWERED)) throw new Error("the tool's result came without its rows");
    // The plugin writes its lines some time behind them.
    const hasLog = () => existsSync(session.log) || undefined;
    await waitFor(`the plugin's log at ${session.log}`, hasLog, 30_000, talk.diagnostics);
    requireStored("the first answer", await search(FIRST_ANSWER));
    // As the model was sent them, with the mark that the daemon sets ahead of a result. Pi's two blocks come as two texts.
    answered.push(read, read.replace(`\n${BESIDE}`, ""));
    const firstAnswer = answerIds().at(-1);
    if (firstAnswer === undefined) throw new Error(`${harness} stored no answer`);
    await waitFor(
        "the reading of the first turn for memory",
        () =>
            (live.requests.some(({ caller }) => caller === "memory_capture") &&
                (isListed || queued().has(firstAnswer))) ||
            undefined,
        WAIT_MS,
        talk.diagnostics,
    );
    await settle();
    const behindOneTurn = await look();
    const early = [await search(REPEATED), await search(SUMMARIZED)];

    const log = { id: "tooluse_harbor_log", tool: UNLISTED_TOOL, input: {} };
    await turn("Read the harbor log, and say what was in row four.", LATER_ANSWER, log);
    requireStored("the later answer", await search(LATER_ANSWER));
    await foldSession(talk, sessionId);
    await settle();
    const behindFold = await look();
    live.holds = undefined;
    isQueueSearched.resolve();
    await turn("What comes next?", "Nothing does.");
    await waitFor(
        "the reading of the queue for memory",
        () => captureJobs(env.dataDir).every(({ text }) => text === "") || undefined,
        WAIT_MS,
        talk.diagnostics,
    );
    await settle();

    // SIGTERM, which the daemon takes for a clean stop. `stop()` of the fixture would remove the data home.
    await host.terminateHost();
    const behindStop = await look();
    const repeated = await search(REPEATED, LATER_ANSWER);
    const unlisted = await search(LOGGED, LOG);
    const isNewestAnswerQueued = queued().has(answerIds().at(-1) ?? "");

    await host.restartHost();
    await awaitStore(host, env.workdir);
    const behindStart = await look();
    const identities = storedTexts(env.dataDir, BLOCK_IDENTITIES);
    const segments = storedTexts(env.dataDir, SEGMENT_TEXTS);
    await turn("Is the ledger closed?", "It is.");
    await settle();

    const first = await finds(FIRST_WORDS);
    const later = await finds(LATER_WORDS);
    await settle();
    early.push(await search(SUMMARIZED));
    live.says = (caller) => (caller === "conversation" ? OWN_SUMMARY : undefined);
    const isSummarized = await session.compact();
    if (isSummarized) requireStored("its own summary", await search(OWN_SUMMARY));
    await turn("Go on behind the summary.", "Going on.");
    const projection = await settle();
    const atEnd = await look();
    const summarized = await search(SUMMARIZED, OWN_SUMMARY);

    const rows = queued();
    const ids = answerIds();
    const withRow = ids.filter((id) => rows.has(id)).length;
    return {
        harness,
        isListed,
        answered: {
            "behind one turn": behindOneTurn,
            "behind a fold": behindFold,
            "behind a stop": behindStop,
            "behind a start": behindStart,
            "at the end": atEnd,
        },
        early,
        repeated,
        unlisted,
        isSummarized,
        summarized,
        answers: { queued: withRow, never: ids.length - withRow },
        isFirstAnswerQueued: rows.has(firstAnswer),
        isNewestAnswerQueued,
        hasDigestOf: {
            result: identities.includes(sha256(resultBlock)),
            answer: identities.includes(sha256(answerBlock)),
        },
        searched: { first, later },
        isHistoryMarked: WITHHELD_FROM_HISTORY.test(segments),
        projection,
    };
}
