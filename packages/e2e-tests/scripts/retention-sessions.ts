/**
 * A real Pi or OpenCode session whose tool returns a planted value, on a daemon of its own, and where that value stands
 * below the run's directory behind each of its steps. The scripted model calls the tool, repeats the value in its first
 * answer, and repeats it once more in a later turn. The user's own files, the daemon's and the harness's, list the tool
 * as transient, or hold a list that Eidnara cannot read, or list nothing: then the same steps are the control, which
 * shows that the scan sees.
 *
 * The planted value is made up. It enters the session by the tool's result alone: the call holds each text read from its
 * end, and the tool turns it round.
 */

import { Database } from "bun:sqlite";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { openCodeMcpConfig } from "../src/corpus-sessions/opencode-mix";
import { type Disposable, disposeAll } from "../src/harness-primitives";
import type { MockProvider, MockResponse } from "../src/mock-provider/server";
import { createIsolatedEnv, type IsolatedEnv, MOCK_MODEL_ID } from "../src/opencode-runner/spawn";
import { PiTestHarness } from "../src/pi-harness";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, PI_CLI, type PiIsolatedEnv } from "../src/pi-runner/spawn";
import { type Found, lineOf, type Place, type Planted, scan } from "../src/retention-scan";
import { parseRustPassLine, RustTestHarness } from "../src/rust-harness";
import { captureJobs } from "../src/rust-runner/capture-jobs";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import { HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { waitForSearchCaughtUp } from "../src/rust-runner/payload-host";
import { publishedToolName } from "../src/scripted-tool-call";
import { isolate, requireShortRoot } from "./pair-memory";

export const HARNESSES = ["pi", "opencode"] as const;
export type HarnessName = (typeof HARNESSES)[number];

/** What the user's file says of the tool: it is listed, or the list cannot be read, or there is none. */
export const LISTS = ["listed", "unreadable", "unlisted"] as const;
export type List = (typeof LISTS)[number];
/** The lists that also run with search admission installed. */
export const ADMITTED_LISTS = ["listed", "unlisted"] as const;

/** By this name both harnesses report the tool: OpenCode's of a tool server, and Pi's of an extension. */
const TOOL = "corpus_probe";
const TRANSIENT_TOOLS = { listed: [TOOL], unreadable: "no list at all" };

const VALUE = "a made up vermilion lantern";
/** A second value of the result, which the model repeats in the harness's own summary alone. */
const SUMMED = "a made up cobalt anchor";
/** Words of the value, in an order in which they are not the value. */
const PLANTED_WORDS = "lantern vermilion made up";
/** The value plain, and in the second block behind a null byte and within base64. */
const RESULT = [
    `the harbor log says ${VALUE} hangs by the gate and ${SUMMED} below it`,
    `behind a null byte \0${VALUE}\nin base64 ${Buffer.from(`the chandler keeps ${VALUE}`).toString("base64")}`,
] as const;
/** What the model says beside its call. It stands ahead of the result, so it is kept as any text is. */
const CALL_TEXT = "Let me look at it.";
const FIRST_ANSWER = `The log names ${VALUE}.`;
const LATER_ANSWER = `Once more: ${VALUE}.`;
const HARNESS_SUMMARY = `The user asked for the log, which names ${SUMMED}.`;
const callId = (tool: string): string => `toolu_${tool}`;
/** The first words of the user. The daemon keeps them, so what it stores of a session is looked for by them. */
const FIRST_PROMPT = "What does the harbor log say?";

/** A block as the daemon hashes it for the identity of a message. */
const blockOf = (kind: object): string => JSON.stringify({ kind });
const textBlock = (text: string) => ({ text, type: "text" });
const resultBlock = (output: object): string =>
    blockOf({ id: callId(TOOL), output: { kind: output }, tool_name: TOOL, type: "tool_result" });
/** The block that the daemon makes of the result: OpenCode joins its parts, and of Pi's it keeps each beside its text. */
const RESULT_BLOCK: Record<HarnessName, string> = {
    opencode: resultBlock(textBlock(RESULT.join("\n\n"))),
    pi: resultBlock({
        blocks: RESULT.map((text) => ({
            kind: textBlock(text),
            provider_extras: { pi: { rawResultPart: textBlock(text) } },
        })),
        type: "content",
    }),
};
const ANSWER_BLOCK = blockOf(textBlock(FIRST_ANSWER));
/** The texts that carried the value in the result, its parts also as a harness joins them, and in the first answer. */
const CARRYING = [
    ...RESULT,
    RESULT.join("\n"),
    RESULT.join("\n\n"),
    ...Object.values(RESULT_BLOCK),
    FIRST_ANSWER,
    ANSWER_BLOCK,
];

/** The places of a harness, which writes its own transcript, by the path below the run's directory. */
const HARNESS_OWN: Record<HarnessName, RegExp> = {
    pi: /^(?:\.pi\/agent\/sessions\/|tmp\/pi-bash-[^/]*\.log$)/,
    opencode: /^data\/opencode\/(?:opencode\.db(?:-wal|-shm)?$|tool-output\/|log\/)/,
};
/** Where the transcript holds the value itself, whatever the list says. */
const TRANSCRIPT: Record<HarnessName, readonly string[]> = {
    pi: ["^\\.pi/agent/sessions/.*\\.jsonl: bytes: value$"],
    opencode: ["event", "part"].map(
        (table) => `^data/opencode/opencode\\.db: cell ${table}\\.data: value$`,
    ),
};

/** An answer of the model as the harness keeps it. */
interface Answer {
    readonly id: string;
    readonly text: string;
}

/** One session with its harness, its daemon and the model's script. */
interface World {
    /** The run's directory, which holds all that the harness, the plugin and the daemon write. */
    readonly root: string;
    readonly dataDir: string;
    readonly workdir: string;
    readonly host: HermeticHostStack;
    readonly mock: MockProvider;
    readonly sessionId: string;
    prompt(text: string): Promise<void>;
    /**
     * The harness's own summary, as `/compact` asks for it. Pi is asked for none: while Eidnara folds its session, the
     * plugin answers `/compact` itself or refuses it.
     */
    compact?(): Promise<void>;
    /** The links that stand below `root` from the start, and lead out of it. */
    readonly links: readonly string[];
    /** The plugin's log, which holds a line for each pass. */
    readonly log: string;
    /** The model's messages, as the harness keeps them. One without an id fails. */
    answers(): Promise<Answer[]>;
    /** What the harness and the plugin in it have printed, which stands in no file. */
    printed(): string;
    /** The records that Eidnara's plugin wrote into the harness's own transcript, by the mark that tells them. */
    pluginRecords(): string;
    close(): Promise<void>;
}

/** What the daemon and the plugins are told beside the list. A summary is due at a quarter of a window of 30,000 tokens. */
const WINDOW = 30_000;
const configOf = (list: List): Record<string, unknown> => ({
    execute_threshold_percentage: 25,
    protected_tags: 1,
    history_summarizer: { model: "fixture/deterministic" },
    memory: {
        enabled: true,
        auto_capture: true,
        auto_search: { enabled: false },
        git_commit_indexing: { enabled: false },
    },
    source_capture: { enabled: true },
    ...(list !== "unlisted" && { retention: { transient_tools: TRANSIENT_TOOLS[list] } }),
});

export interface SessionOptions {
    readonly harness: HarnessName;
    readonly list: List;
    readonly fixtureBin: string;
    /** A built payload's manifest: the daemon then installs search admission and ranks by the payload's model. */
    readonly searchManifest?: string;
    /** Ends the session at its next turn. */
    readonly stop?: AbortSignal;
}

/** What `openWorld` makes for either harness. What a harness opens it adds to `opened`. */
interface Ground extends Pick<World, "root" | "dataDir" | "workdir" | "host" | "close"> {
    readonly list: List;
    readonly opened: Disposable[];
}

/** The texts of a message's parts of type `text`, joined. */
const textOf = (parts: unknown): string =>
    (Array.isArray(parts) ? parts : [])
        .flatMap((part) =>
            part?.type === "text" && typeof part.text === "string" ? [part.text] : [],
        )
        .join("");

async function openPi(ground: Ground, env: PiIsolatedEnv): Promise<World> {
    const probe = join(import.meta.dir, "../src/corpus-sessions/pi-probe-extension.ts");
    writeFileSync(
        join(env.agentDir, "extensions", "corpus-probe.ts"),
        `export { corpusProbeExtension as default } from ${JSON.stringify(probe)};\n`,
    );
    const pi = await PiTestHarness.create({
        env,
        command: PI_CLI as string,
        modelContextLimit: WINDOW,
        eidnaraConfig: {
            ...configOf(ground.list),
            host: { connection_file: ground.host.connectionFile },
        },
    });
    ground.opened.push(pi);
    const { sessionId, sessionFile } = await pi.getState();
    if (!sessionId || !sessionFile) throw new Error("Pi names no session or no file of it");
    const entries = (): {
        type?: string;
        id?: string;
        message?: { role?: string; content?: unknown };
    }[] =>
        readFileSync(sessionFile, "utf8")
            .split("\n")
            .filter((line) => line !== "")
            .map((line) => JSON.parse(line));
    return {
        ...ground,
        links: [env.pluginDir],
        log: join(ground.root, "eidnara.log"),
        mock: pi.mock,
        sessionId,
        prompt: async (text) => void (await pi.sendPrompt(text)),
        answers: async () =>
            entries().flatMap(({ id, message }) => {
                if (message?.role !== "assistant") return [];
                if (typeof id !== "string")
                    throw new Error(`an answer in ${sessionFile} has no id`);
                return [{ id, text: textOf(message.content) }];
            }),
        printed: () => pi.stderr(),
        // An extension's own entry is of the type `custom`, and the plugin answers for a compaction while it folds.
        pluginRecords: () =>
            entries()
                .filter(({ type }) => type === "custom" || type === "compaction")
                .map((entry) => JSON.stringify(entry))
                .join("\n"),
    };
}

/**
 * The rows of OpenCode's store that Eidnara's plugin wrote: its marker messages with their parts, its notices, which the
 * model is not shown, and a part that it marked.
 */
export const PLUGIN_ROWS = `
    SELECT data FROM message WHERE json_extract(data, '$.providerID') = 'eidnara'
    UNION ALL
    SELECT part.data FROM part LEFT JOIN message ON message.id = part.message_id
    WHERE json_extract(part.data, '$.eidnara') IS NOT NULL
       OR json_extract(part.data, '$.ignored')
       OR EXISTS (SELECT 1 FROM json_each(part.data, '$.metadata') WHERE key LIKE 'eidnara%')
       OR json_extract(message.data, '$.providerID') = 'eidnara'`;

async function openOpenCode(ground: Ground, env: IsolatedEnv): Promise<World> {
    const oc = await RustTestHarness.createWithHost(
        {
            env,
            modelContextLimit: WINDOW,
            openCodeConfigExtra: openCodeMcpConfig(),
            eidnaraConfig: configOf(ground.list),
        },
        async () => ground.host,
    );
    ground.opened.push(oc);
    const sessionId = await oc.createSession();
    return {
        ...ground,
        links: [],
        log: oc.logPath,
        mock: oc.mock,
        sessionId,
        prompt: async (text) => void (await oc.sendPrompt(sessionId, text)),
        compact: async () => {
            const answer = await fetch(`${oc.opencode.url}/session/${sessionId}/summarize`, {
                method: "POST",
                headers: { "content-type": "application/json" },
                body: JSON.stringify({ providerID: "mock-anthropic", modelID: MOCK_MODEL_ID }),
            });
            if (!answer.ok) throw new Error(`OpenCode made no summary: status ${answer.status}`);
        },
        answers: async () => {
            const listed: { info?: { id?: unknown; role?: string }; parts?: unknown }[] =
                await oc.listMessages(sessionId);
            if (listed.length === 0) throw new Error("OpenCode listed no message of the session");
            return listed.flatMap(({ info, parts }) => {
                if (info?.role !== "assistant") return [];
                if (typeof info.id !== "string") throw new Error("an answer of OpenCode has no id");
                return [{ id: info.id, text: textOf(parts) }];
            });
        },
        printed: () => `${oc.opencode.stdout()}\n${oc.opencode.stderr()}`,
        pluginRecords: () => {
            const store = new Database(join(env.dataDir, "opencode", "opencode.db"), {
                readonly: true,
            });
            try {
                const rows = store.query<{ data: string }, []>(PLUGIN_ROWS).all();
                return rows.map(({ data }) => data).join("\n");
            } finally {
                store.close();
            }
        },
    };
}

/**
 * Makes the run's directory and starts the daemon and the harness in it. The process's own environment is isolated
 * meanwhile, since the children take theirs from it: what they write in a home or in a temporary directory stands in the
 * run's directory too, and no key and no proxy of the host's reaches them.
 */
async function openWorld(options: SessionOptions): Promise<World> {
    const { harness, list } = options;
    const piEnv = harness === "pi" ? createPiIsolatedEnv() : undefined;
    const env = piEnv ?? createIsolatedEnv();
    const { dataDir, workdir } = env;
    const root = noteFixtureRoot(dirname(dataDir));
    const opened: Disposable[] = [];
    const saved = { ...process.env };
    // The toolchain stays where it is: a later probe for cargo runs under the session's home.
    const rustup = process.env.RUSTUP_HOME ?? join(homedir(), ".rustup");
    const close = async (): Promise<void> => {
        try {
            await disposeAll(opened.reverse());
        } finally {
            for (const key of Object.keys(process.env)) delete process.env[key];
            Object.assign(process.env, saved);
        }
        removeFixtureRoot(root);
    };
    try {
        requireShortRoot(dataDir);
        const [temporary, home] = [join(root, "tmp"), join(root, "home")];
        for (const dir of [temporary, home]) mkdirSync(dir);
        isolate(temporary);
        // OpenCode's plugin reads messages for memory in a project of its own, which needs a project's configuration.
        delete process.env.OPENCODE_DISABLE_PROJECT_CONFIG;
        Object.assign(process.env, { HOME: home, XDG_STATE_HOME: join(home, "state") });
        if (existsSync(rustup)) process.env.RUSTUP_HOME = rustup;
        const { memory, source_capture, retention } = configOf(list);
        // The fixture runs in the repository's root, so it is named by whole paths.
        const host = await HermeticHostStack.start({
            dataDir,
            fixtureBin: resolve(options.fixtureBin),
            startTimeoutMs: 180_000,
            ...(options.searchManifest && {
                productionSearchManifest: resolve(options.searchManifest),
            }),
            daemonConfig: {
                history_summarizer: { module_model: "fixture/deterministic" },
                memory,
                source_capture,
                ...(retention !== undefined && { retention }),
            },
        });
        opened.push({ dispose: () => host.stop() });
        await awaitStore(host, workdir);
        const ground = { root, dataDir, workdir, host, list, opened, close };
        return await (piEnv ? openPi(ground, piEnv) : openOpenCode(ground, env));
    } catch (error) {
        await close().catch(() => undefined);
        throw error;
    }
}

/** Where what a session looks for stands at one of its steps. */
export interface Look {
    readonly step: string;
    /** Whether the daemon ran at the look: its logs can then hold what a stop writes back and clears. */
    readonly isDaemonUp: boolean;
    /**
     * For each thing that was looked for, by its name: where it stands in what the daemon and the plugin wrote, and in
     * all else below the run's directory but the harness's own places.
     */
    readonly found: Readonly<Record<string, Found>>;
    /** Where the planted texts stand in the harness's own transcript and logs, in any form. */
    readonly transcript: readonly Place[];
    /** The messages that the capture queue still holds with their text. */
    readonly pending: number;
    /** How many results the daemon's source capture has passed over as transient since its start, where it runs. */
    readonly skipped?: number;
}

export interface SessionReport {
    readonly harness: HarnessName;
    readonly list: List;
    /** Whether search admission was installed, and with it the projection that a search ranks from. */
    readonly isAdmitted: boolean;
    readonly looks: readonly Look[];
    /** The look behind the later turn, whose repeat of the value is kept as any text is. */
    readonly later: Look;
    /**
     * The look behind a summary that the harness made itself, for a value that the model repeats there alone, or
     * `undefined` where the harness was asked for none.
     */
    readonly harnessSummary: Look | undefined;
    /**
     * Of the model's answers that hold text, those with a row in the capture queue at the end, which a listed route
     * queues late, and those with none.
     */
    readonly answers: { readonly queued: number; readonly never: number };
    /** Whether the first answer, which repeats the value, has such a row. */
    readonly isFirstAnswerQueued: boolean;
    /** What the plugin's search tool answered to the planted words, ahead of the later turn. */
    readonly search: string;
    /** What the summary holds of the turn that carried the value. */
    readonly summary: string;
    readonly requests: number;
    readonly requestBytes: number;
    readonly seconds: number;
}

/** Where the daemon stores a text that it keeps. */
const STORE = "^data/eidnara/context/store\\.db";
const OBJECT = "^data/eidnara/context/kernel/artifacts/objects/[^:]*";
const STORED = [
    `${STORE}: cell tags\\.source_bytes: value$`,
    `${STORE}: cell memory_capture_jobs\\.text: value$`,
    `${OBJECT}: bytes: value$`,
    `${OBJECT}: name: hex digest$`,
];
/** While the daemon runs, a text stands in the store's file or in its log, which the store empties as it sees fit. */
const RAW = `${STORE}(-wal)?: bytes: value$`;
const SUMMARIZED = ["content", "p1", "p2"].map(
    (column) => `${STORE}: cell history_segments\\.${column}: value$`,
);
const INDEXED = "^data/search-families/.*search\\.sqlite: cell payloads\\.bytes: value$";
/**
 * What the control shows of the value beside these: the digest of each block that carried it, which the daemon has of a
 * message of OpenCode's once a later request follows it, and its base64.
 */
const DIGESTED = `${STORE}: cell block_identities\\.identities: hex digest$`;
const ENCODED = `${OBJECT}: bytes: base64 value$`;

/**
 * The four looks of a session, with the places in which the daemon has stored a text by then. Each session has to show
 * there what the user said first, so that the daemon is known to have stored the session, and the control the value too.
 */
export const STEPS = [
    { name: "behind one turn", isDaemonUp: true, stored: [...STORED, RAW] },
    { name: "behind a fold", isDaemonUp: true, stored: [...STORED, RAW, ...SUMMARIZED] },
    { name: "behind a stop of the daemon", isDaemonUp: false, stored: [...STORED, ...SUMMARIZED] },
    { name: "behind the start", isDaemonUp: true, stored: [...STORED, ...SUMMARIZED] },
] as const;

/** What a session names of the turn that carried the value, at each of the four looks and behind the later turn. */
export const TRANSIENT = [
    "value",
    "result-only value",
    "result's block",
    "answer's block",
] as const;
export const FIRST_TURN = [
    "result-only value",
    "first answer",
    "result",
    "result's second block",
    "result's block",
] as const;

const BALLAST = "ballast words ".repeat(400);
/** A summary of these sessions is served within two or three requests behind the one that starts it. */
const MAX_REQUESTS_BEHIND = 8;
const IS_HARNESS_SUMMARY = /context summarization/;

/** Every text in `value`, a request's messages, in their order. */
const textsIn = (value: unknown): string[] =>
    typeof value === "string"
        ? [value]
        : value && typeof value === "object"
          ? Object.values(value).flatMap(textsIn)
          : [];

/**
 * Whether a request's `text` serves a summary in place of the session's first turns: a segment's heading stands in the
 * history, and the first filler stands no more behind it.
 */
export function isFolded(text: string): boolean {
    const start = text.indexOf("<session-history>");
    const end = text.indexOf("</session-history>", start);
    if (start < 0 || end < 0) return false;
    const isServedAsTyped = `${text.slice(0, start)}${text.slice(end)}`.includes("filler turn 1:");
    return /^## \d+-\d+ /m.test(text.slice(start, end)) && !isServedAsTyped;
}

/** The user's side of one session, and what the scripted model answers. */
class Conversation {
    private readonly replies: MockResponse[] = [];
    private inputTokens = 3_000;
    private summaries = 0;

    constructor(
        private readonly world: World,
        private readonly options: SessionOptions,
        private readonly note: (look: Look) => void,
    ) {
        world.mock.addMatcher((body) => {
            const usage = { input_tokens: this.inputTokens, output_tokens: 20 };
            // Only the session's own requests publish the tool. Others get the default text.
            if (publishedToolName(body, TOOL) !== null)
                return { text: "Noted.", ...this.replies.shift(), usage };
            // The harness's own summary repeats the result-only value where its request was shown it.
            const isSummary = IS_HARNESS_SUMMARY.test(JSON.stringify(body.system ?? ""));
            if (!isSummary || !textsIn(body.messages).some((text) => text.includes(SUMMED)))
                return null;
            this.summaries += 1;
            return { text: HARNESS_SUMMARY, usage };
        });
    }

    /** The messages of the session's requests so far, the newest last. */
    private requests(): unknown[] {
        const sent = this.world.mock.requests().map(({ body }) => body);
        return sent
            .filter((body) => publishedToolName(body, TOOL) !== null)
            .map((body) => body.messages);
    }

    /** One turn, which the model answers by `script` and then by a word. Returns the texts of its last request. */
    async ask(text: string, ...script: MockResponse[]): Promise<string> {
        this.options.stop?.throwIfAborted();
        this.replies.push(...script);
        await this.world.prompt(text);
        if (this.replies.length > 0)
            throw new Error(`the model was asked ${this.replies.length} times too few in a turn`);
        return textsIn(this.requests().at(-1)).join("\n");
    }

    /**
     * One turn in which the model calls the tool `name`, and says `answer` behind its result. Returns the result as the
     * model received it, whole and then by its parts.
     */
    async call(
        text: string,
        name: string,
        input: Record<string, unknown>,
        answer?: string,
    ): Promise<string[]> {
        const id = callId(name);
        const content = [
            { type: "text", text: CALL_TEXT },
            { type: "tool_use", id, name, input },
        ];
        // The daemon refuses a second capture while the first still runs, so the result comes a while behind the prompt.
        const call: MockResponse = { content, stop_reason: "tool_use", delayMs: 1_000 };
        await this.ask(text, call, ...(answer === undefined ? [] : [{ text: answer }]));
        type Block = { type?: string; tool_use_id?: string; content?: unknown };
        const blocks = this.requests().flatMap((messages) =>
            (messages as { content?: unknown }[]).flatMap(({ content }) =>
                Array.isArray(content) ? (content as Block[]) : [],
            ),
        );
        const result = blocks.find(
            (block) => block.type === "tool_result" && block.tool_use_id === id,
        );
        if (!result) throw new Error(`${name} returned nothing to the model`);
        const parts = Array.isArray(result.content) ? result.content : [{ text: result.content }];
        const texts = parts.map((part: { text?: unknown }) => String(part.text ?? ""));
        return [texts.join("\n"), ...texts];
    }

    /** How many requests of the session went out as the daemon rendered them. */
    private rendered(): number {
        const lines = readFileSync(this.world.log, "utf8").split("\n");
        const own = lines.filter((line) => line.includes(`[${this.world.sessionId}]`));
        const passes = own.map(parseRustPassLine);
        return passes.filter((pass) => pass?.applied && pass.servedFrom === "transform").length;
    }

    /**
     * Asks, and asks again, until the daemon itself has rendered a request that `holds` holds of. Without the daemon a
     * plugin sends its last output, and it waits for a while behind a call that found none.
     */
    async untilRendered(where: string, holds = (_text: string) => true): Promise<void> {
        const before = this.rendered();
        for (let turn = 1; turn <= MAX_REQUESTS_BEHIND; turn += 1) {
            const text = await this.ask(`${where}, turn ${turn}: go on.`);
            if (this.rendered() > before && holds(text)) return;
            await Bun.sleep(500);
        }
        throw new Error(`no request ${where} was rendered as it has to be`);
    }

    /** Fills the window by the recipe of `laterSession` in `src/standing-rules.ts`, until a summary is in use. */
    async fold(): Promise<void> {
        for (let turn = 1; turn <= 10; turn += 1) await this.ask(`filler turn ${turn}: ${BALLAST}`);
        this.inputTokens = 27_000;
        await this.ask(`the turn that fills the window: ${BALLAST}`);
        this.inputTokens = 500;
        await this.untilRendered("behind the fold", isFolded);
    }

    /** Starts the daemon again. The harness then sends the session anew, with the result and the answer in it. */
    async restart(): Promise<void> {
        const { host, workdir } = this.world;
        await host.restartHost();
        await awaitStore(host, workdir);
        await this.untilRendered("behind the start");
    }

    /**
     * Waits for the model's `text` in the capture queue, since a plugin offers what the model said behind the turn's end.
     * A transient answer comes into no row, so a listed session waits for what the model said beside its call, which the
     * offer at the turn's end holds too. Whether the answer came in later is asked by its id at the session's end.
     */
    async offered(text: string): Promise<void> {
        const { dataDir, sessionId } = this.world;
        const isQueued = () =>
            captureJobs(dataDir).some(
                (job) =>
                    job.session_id === sessionId && job.role === "assistant" && job.text === text,
            );
        for (const end = Date.now() + 60_000; !isQueued(); await Bun.sleep(50))
            if (Date.now() > end)
                throw new Error("an answer that is kept came into no row of the queue");
    }

    /**
     * Waits until the daemon has captured what it was sent, and indexed it where it has a search projection. Returns how
     * many results its source capture has passed over as transient.
     */
    async settle(): Promise<number> {
        const { host, workdir, sessionId } = this.world;
        const counters = await host.settledSourceCapture();
        if (this.options.searchManifest !== undefined)
            await waitForSearchCaughtUp(host, workdir, sessionId, 300_000);
        return counters.transient_source_capture ?? 0;
    }

    /** Settles, ends the daemon by a signal to it, which leaves its files and its log whole, and looks. */
    async stopAndLook(step: string, planted: Record<string, Planted>): Promise<Look> {
        const { host } = this.world;
        const skipped = await this.settle();
        await host.terminateHost();
        return this.look(step, planted, skipped);
    }

    /** The harness summarizes the session by itself, and goes on behind that. */
    async compact(compact: () => Promise<void>): Promise<void> {
        await compact();
        if (this.summaries === 0) throw new Error("the harness asked the model for no summary");
        await this.untilRendered("behind the harness's summary");
        await this.untilRendered("once more behind it");
    }

    /**
     * Where each of `planted` stands now. The daemon is taken for stopped where the caller hands over what its source
     * capture had skipped ahead of its stop.
     */
    async look(step: string, planted: Record<string, Planted>, stopped?: number): Promise<Look> {
        const { root, links, dataDir, sessionId } = this.world;
        const { harness } = this.options;
        const skipped = stopped ?? (await this.settle());
        // What stands in no file of its own is written out, so that the scan reads it as a place of Eidnara's.
        const written = join(root, "written-out");
        mkdirSync(written, { recursive: true });
        writeFileSync(join(written, "printed-by-the-harness"), this.world.printed());
        writeFileSync(
            join(written, "plugin-records-in-the-transcript"),
            this.world.pluginRecords(),
        );
        const scanned = await scan(root, Object.values(planted), { links });
        const isOwn = ({ file }: Place) => HARNESS_OWN[harness].test(file);
        const found: Record<string, Found> = {};
        const transcript = new Map<string, Place>();
        for (const [index, name] of Object.keys(planted).entries()) {
            const { places = [], further = [] } = scanned[index] ?? {};
            found[name] = {
                places: places.filter((place) => !isOwn(place)),
                further: further.filter((place) => !isOwn(place)),
            };
            if (name === "prompt") continue;
            for (const place of [...places, ...further].filter(isOwn))
                transcript.set(lineOf(place), place);
        }
        const open = captureJobs(dataDir).filter((job) => job.session_id === sessionId && job.open);
        const look = {
            step,
            isDaemonUp: stopped === undefined,
            found,
            transcript: [...transcript.values()],
            pending: open.length,
            skipped,
        };
        this.note(look);
        return look;
    }
}

/** Settles once the session ahead has closed. */
let ahead: Promise<unknown> = Promise.resolve();

/**
 * Runs one session to its end and removes its directory. `note` is given each look as it is made. A session waits for the
 * one ahead of it, which holds the process's environment until it has closed, also where a test runner has given it up.
 */
export function runSession(
    options: SessionOptions,
    note: (look: Look) => void = () => undefined,
): Promise<SessionReport> {
    const session = ahead.then(() => converse(options, note));
    ahead = session.catch(() => undefined);
    return session;
}

async function converse(
    options: SessionOptions,
    note: (look: Look) => void,
): Promise<SessionReport> {
    options.stop?.throwIfAborted();
    const startedAt = performance.now();
    const world = await openWorld(options);
    try {
        const talk = new Conversation(world, options, note);
        const [turn, fold, stopped, start] = STEPS;

        const texts = RESULT.map((text) => [...text].reverse().join(""));
        const input = { kind: "reversed", texts };
        const received = await talk.call(FIRST_PROMPT, TOOL, input, FIRST_ANSWER);
        if (!RESULT.every((text) => received[0]?.includes(text)))
            throw new Error("the tool did not return the planted texts");
        await talk.offered(options.list === "unlisted" ? FIRST_ANSWER : CALL_TEXT);
        const transient: Record<string, Planted> = {
            prompt: [FIRST_PROMPT, []],
            value: [VALUE, [...CARRYING, ...received]],
            "result-only value": [SUMMED, []],
            // Each block by its own text, so that its digest alone can be found.
            "result's block": [RESULT_BLOCK[options.harness], []],
            "answer's block": [ANSWER_BLOCK, []],
        };
        const looks = [await talk.look(turn.name, transient)];
        await talk.fold();
        looks.push(await talk.look(fold.name, transient));
        const summary = firstSummary(world);
        looks.push(await talk.stopAndLook(stopped.name, transient));
        await talk.restart();
        looks.push(await talk.look(start.name, transient));

        const query = { query: PLANTED_WORDS };
        const [search = ""] = await talk.call("Search for it.", "eidnara_search", query);

        await talk.ask("Say it once more.", { text: LATER_ANSWER });
        await talk.ask("Thank you.");
        await talk.ask("Go on.");
        // The value itself stands in the later answer, so the first turn's texts are looked for whole.
        const later = await talk.stopAndLook("behind the later turn and a stop", {
            "later answer": [LATER_ANSWER, []],
            "result-only value": [SUMMED, []],
            "first answer": [FIRST_ANSWER, [ANSWER_BLOCK]],
            result: [RESULT[0], [...CARRYING, ...received]],
            "result's second block": [RESULT[1], []],
            "result's block": [RESULT_BLOCK[options.harness], []],
        });

        let harnessSummary: Look | undefined;
        if (world.compact) {
            await talk.restart();
            await talk.compact(world.compact);
            const step = "behind the harness's own summary and a stop";
            const own: Planted = [SUMMED, [HARNESS_SUMMARY]];
            harnessSummary = await talk.stopAndLook(step, { "result-only value": own });
        }

        const rows = captureJobs(world.dataDir).filter(
            ({ session_id, role }) => session_id === world.sessionId && role === "assistant",
        );
        const ids = new Set(rows.map(({ message_id }) => message_id));
        const answers = (await world.answers()).filter(({ text }) => text.trim() !== "");
        const queued = answers.filter(({ id }) => ids.has(id)).length;
        const first = answers.find(({ text }) => text === FIRST_ANSWER);
        if (!first) throw new Error("the harness does not keep the first answer");
        const sent = world.mock.requests().map(({ body }) => JSON.stringify(body));
        return {
            harness: options.harness,
            list: options.list,
            isAdmitted: options.searchManifest !== undefined,
            looks,
            later,
            harnessSummary,
            answers: { queued, never: answers.length - queued },
            isFirstAnswerQueued: ids.has(first.id),
            search,
            summary,
            requests: sent.length,
            requestBytes: sent.reduce((sum, body) => sum + Buffer.byteLength(body), 0),
            seconds: Math.round((performance.now() - startedAt) / 1_000),
        };
    } finally {
        await world.close();
    }
}

/** The text of the session's first summary in the store, up to the turn behind the one that carried the value. */
function firstSummary({ dataDir, sessionId }: World): string {
    const store = new Database(join(dataDir, "eidnara", "context", "store.db"), { readonly: true });
    try {
        const row = store
            .query<{ content: string }, [string]>(
                "SELECT content FROM history_segments WHERE session_id = ? ORDER BY sequence LIMIT 1",
            )
            .get(sessionId);
        return row?.content.split("; filler turn", 1)[0] ?? "";
    } finally {
        store.close();
    }
}

/**
 * Why the search did not answer as it has to, or `undefined`. In a listed session it searched both sources to their end
 * and returned no row of either. In the control a summary that it returned holds a planted word: the answer's own lines
 * name the words that were asked for, and the project's directory.
 */
export function searchFault(
    answer: string,
    isControl: boolean,
    isAdmitted: boolean,
): string | undefined {
    if (isAdmitted && /snapshot scan|not set up on this installation/.test(answer))
        return "the search was not ranked by the installed projection";
    const summaries = answer.indexOf("\n[messages ");
    if (isControl)
        return summaries >= 0 && answer.slice(summaries).includes("vermilion")
            ? undefined
            : "the search returned no summary that holds a planted word";
    if (!answer.includes("No results found for "))
        return "the search did not say that it found nothing";
    if (/\n\[(?:\d+\] \[|messages )/.test(answer)) return "the search returned a row";
    if (/could not be searched|not shown/.test(answer))
        return "the search did not reach every source";
    return undefined;
}

/**
 * Why `report` does not show what its session has to show. A session that shows it gives no line. A line names the step
 * and the place, and no content of the session.
 */
export function faultsOf(report: SessionReport): string[] {
    const { list, looks, later } = report;
    const faults: string[] = [];
    const isControl = list === "unlisted";
    const wants = (
        step: string,
        what: string,
        places: readonly Place[],
        wanted: readonly string[],
    ) => {
        const lines = places.map(lineOf);
        for (const place of wanted)
            if (!lines.some((line) => new RegExp(place).test(line)))
                faults.push(`${step}: ${what} was not found in ${place}`);
    };
    /** The control finds what a listed session may not hold, so that the look is known to see it. */
    const compares = (look: Look, names: readonly string[]) => {
        for (const name of names) {
            const { places = [], further = [] } = look.found[name] ?? {};
            const held = [...places, ...further];
            if (isControl && held.length === 0)
                faults.push(`${look.step}: the ${name} was found nowhere`);
            for (const place of isControl ? [] : held)
                faults.push(`${look.step}: the ${name} was found in ${lineOf(place)}`);
        }
    };
    const made = looks.map(({ step, isDaemonUp }) => `${step} ${isDaemonUp}`).join();
    if (made !== STEPS.map(({ name, isDaemonUp }) => `${name} ${isDaemonUp}`).join())
        faults.push(`the looks are not the four of a session, in their order: ${made}`);
    for (const [index, { name: step, stored }] of STEPS.entries()) {
        const look = looks.find((made) => made.step === step);
        if (!look) continue;
        const places = [...stored, ...(report.isAdmitted ? [INDEXED] : [])];
        const { prompt, value } = look.found;
        wants(step, "what the user said", prompt?.places ?? [], places);
        wants(step, "the value", look.transcript, TRANSCRIPT[report.harness]);
        // The control's other texts are asked for below, each in the places that hold it.
        compares(look, isControl ? ["result-only value"] : TRANSIENT);
        if (!isControl) {
            // Behind the fold the window holds the result no more, so a daemon that starts there meets none.
            if (index < 2 && !look.skipped)
                faults.push(`${step}: source capture passed over no result as transient`);
            continue;
        }
        wants(step, "the value", value?.places ?? [], places);
        wants(step, "the value", value?.further ?? [], [ENCODED]);
        for (const block of index > 0 ? ["result's block", "answer's block"] : [])
            wants(step, `the ${block}`, look.found[block]?.places ?? [], [DIGESTED]);
    }
    if (!later.found["later answer"]?.places.length)
        faults.push(`${later.step}: the later answer was found nowhere`);
    compares(later, FIRST_TURN);
    if (report.answers.queued === 0) faults.push("no answer of the model has a row in the queue");
    if (report.isFirstAnswerQueued !== isControl)
        faults.push(`the first answer has ${isControl ? "no" : "a"} row in the queue`);
    const fault = searchFault(report.search, isControl, report.isAdmitted);
    if (fault) faults.push(fault);
    if (!isControl && !report.summary.includes("[answer withheld; bytes="))
        faults.push("the summary does not say that an answer was withheld");
    return faults;
}
