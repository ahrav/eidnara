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
 * a call that a Pi script makes (#2391), a list that changes between two starts (#2423) and a fork (#2424).
 */

import { Database } from "bun:sqlite";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, relative } from "node:path";
import { UNSEARCHED } from "@eidnara/opencode/tools/eidnara-search/session-summaries";
import { CAPTURED_FACT } from "./bedrock-peer/answers";
import { opencodeTalk, spawnFoldingOpencode } from "./bedrock-peer/opencode-talk";
import { piTalk } from "./bedrock-peer/pi-talk";
import { type BedrockProduct, startBedrockProduct } from "./bedrock-peer/product";
import { MODEL, MODEL_REF } from "./bedrock-peer/scenario";
import type { ToolCall } from "./bedrock-peer/server";
import { canonicalJson } from "./canonical-json";
import { type Disposable, disposeAll, waitFor } from "./harness-primitives";
import { createIsolatedEnv, type IsolatedEnv } from "./opencode-runner/spawn";
import type { PiState } from "./pi-runner/rpc-client";
import { awaitStore } from "./pi-runner/rust-fixture";
import { createPiIsolatedEnv } from "./pi-runner/spawn";
import { byOwner, type Harness, type Places, type Shown } from "./retention-report";
import { scan } from "./retention-scan";
import { captureJobs } from "./rust-runner/capture-jobs";
import { requireShortRoot } from "./rust-runner/data-root";
import { noteFixtureRoot, removeFixtureRoot } from "./rust-runner/fixture-root";
import type { HermeticHostStack } from "./rust-runner/hermetic-host";
import { waitForSearchAdmitted, waitForSearchCaughtUp } from "./rust-runner/payload-host";
import type { ExpectedRecord } from "./source-corpus/expected";
import { readOpenCodeSession } from "./source-corpus/opencode-db-reader";
import { readPiSession } from "./source-corpus/pi-jsonl-reader";
import { laterSession, type Talk } from "./standing-rules";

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
    /** The result of the listed tool as the daemon's block holds it, of whose JSON the daemon takes a digest. */
    readonly output: object;
    /** Links that the fixture made, to directories in which no session writes. */
    readonly links: readonly string[];
    end(): Promise<void>;
}

interface Start {
    readonly product: BedrockProduct;
    readonly env: IsolatedEnv;
    readonly host: HermeticHostStack;
    /** What the user's own file says to the daemon and the plugin alike. */
    readonly userFile: Record<string, unknown>;
    /** The file that the tools read their results from. It lies outside what is searched. */
    readonly given: string;
}

/** The text of a file of the test's own from which a tool reads what it returns. */
const reads = (given: string): string =>
    `import { readFileSync } from "node:fs";
const given = () => JSON.parse(readFileSync(${JSON.stringify(given)}, "utf8"));
`;

async function openPi({ product, env, host, userFile, given }: Start): Promise<Opened> {
    // One data home for the daemon and its plugin, as a user has.
    const pi = { ...createPiIsolatedEnv(), dataDir: env.dataDir, workdir: env.workdir };
    const extension = join(pi.agentDir, "harbor.js");
    writeFileSync(
        extension,
        `${reads(given)}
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
    const talk = piTalk(product.peers, pi, host, {
        extraArgs: ["--extension", extension],
        eidnaraConfig: userFile,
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
            output: { kind: { type: "content", blocks: [block(LEDGER), block(BESIDE)] } },
            links: [pi.pluginDir],
            end: talk.close,
        };
    } catch (error) {
        await talk.close();
        throw error;
    }
}

async function openOpenCode({ product, env, host, userFile, given }: Start): Promise<Opened> {
    const tools = join(env.configDir, "tool");
    mkdirSync(tools);
    const write = (name: string, result: string) =>
        writeFileSync(
            join(tools, `${name}.ts`),
            `${reads(given)}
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
    const opencode = await spawnFoldingOpencode(product.peers, env, host, {
        eidnaraConfig: userFile,
        extraEnv: {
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
            records() {
                const store = join(env.dataDir, "opencode", "opencode.db");
                const db = new Database(store, { readonly: true });
                try {
                    return readOpenCodeSession(db, sessionId);
                } finally {
                    db.close();
                }
            },
            output: { kind: { type: "text", text: LEDGER } },
            links: [],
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

/** Runs a session below the temporary directory and searches it at each point. Behind it nothing of it runs or stands. */
export async function runSession(options: SessionOptions): Promise<Shown> {
    options.stop?.throwIfAborted();
    const outside = process.env.TMPDIR;
    const env = createIsolatedEnv();
    const root = noteFixtureRoot(dirname(env.dataDir));
    const beside = mkdtempSync(join(tmpdir(), "harbor-"));
    const given = join(beside, "given.json");
    writeFileSync(given, JSON.stringify({ ledger: LEDGER, beside: BESIDE, log: LOG }));
    process.env.TMPDIR = join(root, "tmp");
    mkdirSync(process.env.TMPDIR);
    const opened: Disposable[] = [];
    try {
        return await walk(env, root, given, options, opened);
    } finally {
        await disposeAll(opened).finally(() => {
            if (outside === undefined) delete process.env.TMPDIR;
            else process.env.TMPDIR = outside;
            rmSync(beside, { recursive: true, force: true });
            // It stays, by name, where a daemon in it did not stop.
            removeFixtureRoot(root);
        });
    }
}

async function walk(
    env: IsolatedEnv,
    root: string,
    given: string,
    { harness, isListed, fixtureBin, payloadManifest, stop }: SessionOptions,
    opened: Disposable[],
): Promise<Shown> {
    requireShortRoot(env.dataDir);
    const product = await startBedrockProduct();
    opened.unshift({ dispose: product.stop });
    const userFile = {
        source_capture: { enabled: true },
        ...(isListed && { retention: { transient_tools: [LISTED_TOOL] } }),
    };
    const host = await product.startHost(env.dataDir, fixtureBin, {
        daemonConfig: { history_summarizer: { module_model: MODEL_REF }, ...userFile },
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
    const session = await open({ product, env, host, userFile, given });
    opened.unshift({ dispose: session.end });
    const { sessionId } = session;
    const talk: Talk = {
        ...session.talk,
        // The turns of the fold's own recipe run in the session that is open.
        open: async () => sessionId,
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
    /** Whether the plugin's search answers `words` with a text that holds one of them, and whether it says that results are withheld. */
    const finds = async (words: string): Promise<{ hit: boolean; saysWithheld: boolean }> => {
        const id = `tooluse_${words.replaceAll(" ", "_")}`;
        const call = { id, tool: "eidnara_search", input: { query: words } };
        const text = await turn("Search what was said so far.", "The search is done.", call);
        if (!/No results found for|Found \d+ results? for/.test(text) || text.includes(UNSEARCHED))
            throw new Error(`the search did not read all that it names\n${talk.diagnostics()}`);
        const found = text.replaceAll(words, "").toLowerCase();
        return {
            hit: words.split(" ").some((word) => found.includes(word)),
            saysWithheld: text.includes(WITHHELD_FROM_SEARCH),
        };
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
    const leftOut = session.links.map((link) => relative(root, link));
    const search = async (value: string, ...texts: string[]): Promise<Places> =>
        byOwner(await scan(root, value, texts, { leftOut }));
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
    const look = () => search(ANSWERED, ...answered);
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

    const log = { id: "tooluse_harbor_log", tool: UNLISTED_TOOL, input: {} };
    await turn("Read the harbor log, and say what was in row four.", LATER_ANSWER, log);
    await laterSession(talk, { waitsForMemory: false });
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

    await host.restartHost();
    await awaitStore(host, env.workdir);
    await turn("Is the ledger closed?", "It is.");
    await settle();
    const behindStart = await look();
    const identities = storedTexts(env.dataDir, BLOCK_IDENTITIES);
    const segments = storedTexts(env.dataDir, SEGMENT_TEXTS);

    const first = await finds(FIRST_WORDS);
    const later = await finds(LATER_WORDS);
    live.says = (caller) => (caller === "conversation" ? OWN_SUMMARY : undefined);
    const isSummarized = await session.compact();
    await turn("Go on behind the summary.", "Going on.");
    const projection = await settle();
    const atEnd = await look();
    const summarized = await search(SUMMARIZED, OWN_SUMMARY);

    const rows = queued();
    const ids = answerIds();
    const late = ids.filter((id) => rows.has(id)).length;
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
        repeated,
        unlisted,
        isSummarized,
        summarized,
        answers: { late, never: ids.length - late },
        isFirstAnswerQueued: rows.has(firstAnswer),
        hasDigestOf: {
            result: identities.includes(sha256(resultBlock)),
            answer: identities.includes(sha256(answerBlock)),
        },
        isFound: { first: first.hit, later: later.hit },
        saysWithheld: {
            history: WITHHELD_FROM_HISTORY.test(segments),
            search: first.saysWithheld,
        },
        projection,
    };
}
