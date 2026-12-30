/**
 * A real Pi or OpenCode session whose tool returns a planted value, on a daemon of its own, and where that value stands
 * below the run's directory behind each of its steps. The scripted model calls the tool, repeats the value in its first
 * answer, and repeats it once more in a later turn. The user's file lists the tool as transient, or holds a list that
 * nobody can read, or lists nothing: then the same steps are the control, which shows that the scan sees.
 *
 * The planted value is made up. It enters the session by the tool's result alone: the call holds each text read from its
 * end, and the tool turns it round.
 */

import { Database } from "bun:sqlite";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { openCodeMcpConfig } from "../src/corpus-sessions/opencode-mix";
import { type Disposable, disposeAll } from "../src/harness-primitives";
import type { MockProvider, MockResponse } from "../src/mock-provider/server";
import { createIsolatedEnv, type IsolatedEnv, MOCK_MODEL_ID } from "../src/opencode-runner/spawn";
import { PiTestHarness } from "../src/pi-harness";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, PI_CLI, type PiIsolatedEnv } from "../src/pi-runner/spawn";
import { lineOf, type Place, type Planted, scan } from "../src/retention-scan";
import { parseRustPassLine, RustTestHarness } from "../src/rust-harness";
import { captureJobs } from "../src/rust-runner/capture-jobs";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import { HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { waitForSearchAdmitted, waitForSearchCaughtUp } from "../src/rust-runner/payload-host";
import { findToolResultText, publishedToolName } from "../src/scripted-tool-call";
import { isolate, requireShortRoot } from "./pair-memory";

export const HARNESSES = ["pi", "opencode"] as const;
export type HarnessName = (typeof HARNESSES)[number];

/** What the user's file says of the tool: it is listed, or the list cannot be read, or there is none. */
export const LISTS = ["listed", "unreadable", "unlisted"] as const;
export type List = (typeof LISTS)[number];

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
/**
 * The texts that carried the value in the result: its blocks, also as OpenCode joins them, and the block that the daemon
 * makes of them for each harness. It keeps each part that Pi reports beside its text.
 */
const RESULT_TEXTS = [
    ...RESULT,
    RESULT.join("\n\n"),
    resultBlock(textBlock(RESULT.join("\n\n"))),
    resultBlock({
        blocks: RESULT.map((text) => ({
            kind: textBlock(text),
            provider_extras: { pi: { rawResultPart: textBlock(text) } },
        })),
        type: "content",
    }),
];
const ANSWER_TEXTS = [FIRST_ANSWER, blockOf(textBlock(FIRST_ANSWER))];

/** The places of a harness, which writes its own transcript, by the path below the run's directory. */
const HARNESS_OWN: Record<HarnessName, RegExp> = {
    pi: /^(?:\.pi\/agent\/sessions\/|tmp\/pi-bash-[^/]*\.log$)/,
    opencode: /^data\/opencode\/(?:opencode\.db(?:-wal|-shm)?$|tool-output\/|log\/)/,
};
/** Where the transcript holds the value itself, whatever the list says. */
const TRANSCRIPT: Record<HarnessName, readonly RegExp[]> = {
    pi: [/^\.pi\/agent\/sessions\/.*\.jsonl: bytes: value$/],
    opencode: [/opencode\.db: cell event\.data: value$/, /opencode\.db: cell part\.data: value$/],
};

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
    /** The ids of the model's messages, as the harness keeps them. */
    answers(): Promise<string[]>;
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

async function openPi(ground: Ground, env: PiIsolatedEnv): Promise<World> {
    const probe = join(import.meta.dir, "../src/corpus-sessions/pi-probe-extension.ts");
    writeFileSync(
        join(env.agentDir, "extensions", "corpus-probe.ts"),
        `export { corpusProbeExtension as default } from ${JSON.stringify(probe)};\n`,
    );
    const pi = await PiTestHarness.create({
        env,
        command: PI_CLI as string,
        extraEnv: { ANTHROPIC_API_KEY: "test-key-not-real" },
        modelContextLimit: WINDOW,
        eidnaraConfig: {
            ...configOf(ground.list),
            host: { connection_file: ground.host.connectionFile },
        },
    });
    ground.opened.push(pi);
    const { sessionId = "", sessionFile = "" } = await pi.getState();
    return {
        ...ground,
        links: [env.pluginDir],
        log: join(ground.root, "eidnara.log"),
        mock: pi.mock,
        sessionId,
        prompt: async (text) => void (await pi.sendPrompt(text)),
        answers: async () =>
            readFileSync(sessionFile, "utf8")
                .split("\n")
                .filter((line) => line !== "")
                .map((line) => JSON.parse(line))
                .filter((entry) => entry.message?.role === "assistant")
                .map((entry) => entry.id),
    };
}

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
            if (!answer.ok) throw new Error(`OpenCode made no summary: ${await answer.text()}`);
        },
        answers: async () =>
            (await oc.listMessages(sessionId)).flatMap(({ info }) =>
                info?.role === "assistant" && info.id ? [info.id] : [],
            ),
    };
}

/**
 * Makes the run's directory and starts the daemon and the harness in it. The process's own environment is isolated
 * meanwhile, since the children take theirs from it: what they write in a home or in a temporary directory stands in the
 * run's directory too, and no key and no proxy of the host's reaches them.
 */
async function openWorld(options: SessionOptions): Promise<World> {
    const { harness, list, fixtureBin, searchManifest } = options;
    const piEnv = harness === "pi" ? createPiIsolatedEnv() : undefined;
    const env = piEnv ?? createIsolatedEnv();
    const { dataDir, workdir } = env;
    const root = noteFixtureRoot(dirname(dataDir));
    const opened: Disposable[] = [];
    const saved = { ...process.env };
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
        const { memory, source_capture, retention } = configOf(list);
        const host = await HermeticHostStack.start({
            dataDir,
            fixtureBin,
            startTimeoutMs: 180_000,
            ...(searchManifest && { productionSearchManifest: searchManifest }),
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

/** Where the value stands at one step of a session. */
export interface Look {
    readonly step: string;
    /** Whether the daemon ran at the look: its logs can then hold what a stop writes back and clears. */
    readonly isDaemonUp: boolean;
    /** In what the daemon and the plugin wrote, and in all else below the run's directory but `transcript`. */
    readonly eidnara: readonly Place[];
    /** The places of `eidnara` again, for each value that was planted and the texts that carried it. */
    readonly each: readonly (readonly Place[])[];
    /** In another encoding or by another digest, in the same places. */
    readonly further: readonly Place[];
    /** In the harness's own transcript and logs, in any form. */
    readonly transcript: readonly Place[];
    /** Where the user's first words stand in what the daemon and the plugin wrote. */
    readonly kept: readonly Place[];
    /** The messages that the capture queue still holds with their text. */
    readonly pending: number;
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
    /** Of the model's messages, those with a row in the capture queue, which are queued late, and those with none. */
    readonly answers: { readonly queued: number; readonly never: number };
    /** What the plugin's search tool answered to the planted words, ahead of the later turn. */
    readonly search: string;
    /** What the summary holds of the turn that carried the value. */
    readonly summary: string;
    readonly requests: number;
    readonly requestBytes: number;
    readonly seconds: number;
}

const BALLAST = "ballast words ".repeat(400);
/** A summary of these sessions is served within two or three requests behind the one that starts it. */
const MAX_REQUESTS_BEHIND = 8;
const IS_HARNESS_SUMMARY = /context summarization/;
/** The result comes first and the answer second, since the control is asked for the digest of each. */
const TRANSIENT: readonly Planted[] = [
    [VALUE, RESULT_TEXTS],
    [VALUE, ANSWER_TEXTS],
    [SUMMED, []],
];

/** The user's side of one session, and what the scripted model answers. */
class Conversation {
    private readonly replies: MockResponse[] = [];
    private inputTokens = 3_000;
    private summaries = 0;

    constructor(
        private readonly world: World,
        private readonly options: SessionOptions,
        private readonly note: (line: string) => void,
    ) {
        world.mock.addMatcher((body) => {
            const usage = { input_tokens: this.inputTokens, output_tokens: 20 };
            // Only the session's own requests publish the tool. Others get the default text.
            if (publishedToolName(body, TOOL) !== null)
                return { text: "Noted.", ...this.replies.shift(), usage };
            if (!IS_HARNESS_SUMMARY.test(JSON.stringify(body.system ?? ""))) return null;
            this.summaries += 1;
            return { text: HARNESS_SUMMARY, usage };
        });
    }

    /** One turn, which the model answers by `script` and then by a word. Returns the messages of its last request. */
    async ask(text: string, ...script: MockResponse[]): Promise<string> {
        this.options.stop?.throwIfAborted();
        this.replies.push(...script);
        await this.world.prompt(text);
        if (this.replies.length > 0)
            throw new Error(`the model was asked ${this.replies.length} times too few: ${text}`);
        const requests = this.world.mock.requests();
        const own = requests.filter(({ body }) => publishedToolName(body, TOOL) !== null);
        return JSON.stringify(own.at(-1)?.body.messages);
    }

    /** One turn in which the model calls the tool `name` and says `answer`. Returns the result as the model got it. */
    async call(text: string, name: string, input: Record<string, unknown>, answer?: string) {
        const id = callId(name);
        const call: MockResponse = {
            content: [{ type: "tool_use", id, name, input }],
            stop_reason: "tool_use",
        };
        await this.ask(text, call, ...(answer === undefined ? [] : [{ text: answer }]));
        const result = findToolResultText(this.world, id);
        if (result === null) throw new Error(`${name} returned nothing`);
        return result;
    }

    /** How many requests of the session went out as the daemon rendered them. */
    private rendered(): number {
        const lines = readFileSync(this.world.log, "utf8").split("\n");
        const passes = lines.map(parseRustPassLine);
        return passes.filter((pass) => pass?.applied && pass.servedFrom === "transform").length;
    }

    /**
     * Asks, and asks again, until the daemon itself has rendered a request that `holds` holds of. Without the daemon a
     * plugin sends its last output, and it waits for a while behind a call that found none.
     */
    async untilRendered(where: string, holds = (_messages: string) => true): Promise<void> {
        const before = this.rendered();
        for (let turn = 1; turn <= MAX_REQUESTS_BEHIND; turn += 1) {
            const messages = await this.ask(`${where}, turn ${turn}: go on.`);
            if (this.rendered() > before && holds(messages)) return;
            await Bun.sleep(500);
        }
        throw new Error(`no request ${where} was as asked\n${this.world.host.hostLog()}`);
    }

    /** Fills the window by the recipe of `laterSession` in `src/standing-rules.ts`, until a summary is in use. */
    async fold(): Promise<void> {
        for (let turn = 1; turn <= 10; turn += 1) await this.ask(`filler turn ${turn}: ${BALLAST}`);
        this.inputTokens = 27_000;
        await this.ask(`the turn that fills the window: ${BALLAST}`);
        this.inputTokens = 500;
        const isFolded = (messages: string) =>
            messages.includes("<session-history>") && !messages.includes("filler turn 1:");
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
     * Waits for the row of `text` in the capture queue, since a plugin offers an answer behind the end of its turn. Where
     * the tool is transient none may come, and two seconds have to do.
     */
    async offered(text: string): Promise<void> {
        const isQueued = () => captureJobs(this.world.dataDir).some((job) => job.text === text);
        const waitMs = this.options.list === "unlisted" ? 60_000 : 2_000;
        for (const end = Date.now() + waitMs; !isQueued() && Date.now() < end; )
            await Bun.sleep(50);
    }

    /** Waits until the daemon has captured what it was sent, and indexed it where it has a search projection. */
    async settle(): Promise<void> {
        const { host, workdir, sessionId } = this.world;
        await host.settledSourceCapture();
        if (this.options.searchManifest === undefined) return;
        const waits = [host, workdir, sessionId, 300_000] as const;
        await waitForSearchAdmitted(...waits);
        await waitForSearchCaughtUp(...waits);
    }

    /** Settles, ends the daemon by a signal to it, which leaves its files, and looks. */
    async stopAndLook(step: string, planted: readonly Planted[]): Promise<Look> {
        await this.settle();
        await this.world.host.terminateHost();
        return this.look(step, planted, false);
    }

    /** The harness summarizes the session by itself, and goes on behind that. */
    async compact(compact: () => Promise<void>): Promise<void> {
        await compact();
        if (this.summaries === 0) throw new Error("the harness asked the model for no summary");
        await this.untilRendered("behind the harness's summary");
        await this.untilRendered("once more behind it");
    }

    /** Where each of `planted` stands now, and beside it what the user said first. */
    async look(step: string, planted: readonly Planted[], isDaemonUp = true): Promise<Look> {
        const { root, links, dataDir } = this.world;
        const { harness, list } = this.options;
        if (isDaemonUp) await this.settle();
        const [first, ...found] = await scan(root, [[FIRST_PROMPT, []], ...planted], { links });
        const isOwn = ({ file }: Place) => HARNESS_OWN[harness].test(file);
        const isEidnaras = (place: Place) => !isOwn(place);
        // Two of them can stand in one cell.
        const distinct = (places: readonly Place[]): Place[] => [
            ...new Map(places.map((place) => [lineOf(place), place])).values(),
        ];
        const places = distinct(found.flatMap((of) => of.places));
        const further = distinct(found.flatMap((of) => of.further));
        const eidnara = places.filter(isEidnaras);
        this.note(`${harness}, ${list}, ${step}: ${eidnara.length} places`);
        return {
            step,
            isDaemonUp,
            eidnara,
            each: found.map((of) => of.places.filter(isEidnaras)),
            further: further.filter(isEidnaras),
            transcript: [...places, ...further].filter(isOwn),
            kept: (first?.places ?? []).filter(isEidnaras),
            pending: captureJobs(dataDir).filter(({ open }) => open === 1).length,
        };
    }
}

/** Settles once the session ahead has closed. */
let ahead: Promise<unknown> = Promise.resolve();

/**
 * Runs one session to its end and removes its directory. `note` is told of each look. A session waits for the one ahead of
 * it, which holds the process's environment until it has closed, also where a test runner has given it up.
 */
export function runSession(
    options: SessionOptions,
    note: (line: string) => void = () => undefined,
): Promise<SessionReport> {
    const session = ahead.then(() => converse(options, note));
    ahead = session.catch(() => undefined);
    return session;
}

async function converse(
    options: SessionOptions,
    note: (line: string) => void,
): Promise<SessionReport> {
    options.stop?.throwIfAborted();
    const startedAt = performance.now();
    const world = await openWorld(options);
    try {
        const talk = new Conversation(world, options, note);
        const looks: Look[] = [];

        const texts = RESULT.map((text) => [...text].reverse().join(""));
        const input = { kind: "reversed", texts };
        const result = await talk.call(FIRST_PROMPT, TOOL, input, FIRST_ANSWER);
        if (!RESULT.every((text) => result.includes(text)))
            throw new Error(`the tool did not return the planted texts: ${JSON.stringify(result)}`);
        await talk.offered(FIRST_ANSWER);
        looks.push(await talk.look("behind one turn", TRANSIENT));
        await talk.fold();
        looks.push(await talk.look("behind a fold", TRANSIENT));
        const summary = firstSummary(world.dataDir);
        looks.push(await talk.stopAndLook("behind a stop of the daemon", TRANSIENT));
        await talk.restart();
        looks.push(await talk.look("behind the start", TRANSIENT));

        const query = { query: PLANTED_WORDS };
        const search = await talk.call("Search for it.", "eidnara_search", query);

        await talk.ask("Say it once more.", { text: LATER_ANSWER });
        await talk.ask("Thank you.");
        await talk.ask("Go on.");
        const repeated: Planted = [VALUE, [...RESULT_TEXTS, ...ANSWER_TEXTS, LATER_ANSWER]];
        const later = await talk.stopAndLook("behind the later turn and a stop", [repeated]);

        let harnessSummary: Look | undefined;
        if (world.compact) {
            await talk.restart();
            await talk.compact(world.compact);
            const step = "behind the harness's own summary and a stop";
            harnessSummary = await talk.stopAndLook(step, [[SUMMED, [HARNESS_SUMMARY]]]);
        }

        const rows = new Set(captureJobs(world.dataDir).map(({ message_id }) => message_id));
        const answers = await world.answers();
        const queued = answers.filter((id) => rows.has(id)).length;
        const sent = world.mock.requests().map(({ body }) => JSON.stringify(body));
        return {
            harness: options.harness,
            list: options.list,
            isAdmitted: options.searchManifest !== undefined,
            looks,
            later,
            harnessSummary,
            answers: { queued, never: answers.length - queued },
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

/** The text of the first summary that the store holds, up to the turn behind the one that carried the value. */
function firstSummary(dataDir: string): string {
    const store = new Database(join(dataDir, "eidnara", "context", "store.db"), { readonly: true });
    try {
        const row = store
            .query<{ content: string }, []>(
                "SELECT content FROM history_segments ORDER BY start_message LIMIT 1",
            )
            .get();
        return row?.content.split("; filler turn", 1)[0] ?? "";
    } finally {
        store.close();
    }
}

/**
 * Where the daemon stores a text that it keeps, by the look. Each session has to show there what the user said first, so
 * that the daemon is known to have stored the session, and the control the planted value too.
 */
const STORED = [
    /store\.db: cell tags\.source_bytes: value$/,
    /store\.db: cell memory_capture_jobs\.text: value$/,
    /kernel\/artifacts\/objects\/[^:]*: bytes: value$/,
    /kernel\/artifacts\/objects\/[^:]*: name: hex digest$/,
];
const SUMMARIZED = ["content", "p1", "p2"].map(
    (column) => new RegExp(`store\\.db: cell history_segments\\.${column}: value$`),
);
/** Ahead of the first stop the log holds what was written since the last checkpoint. */
const LOGGED = [/context\/store\.db-wal: bytes: value$/];
const STORED_AT = [
    [...STORED, ...LOGGED],
    [...STORED, ...LOGGED, ...SUMMARIZED],
    [...STORED, ...SUMMARIZED],
    [...STORED, ...SUMMARIZED],
];
const INDEXED = [/search-families\/.*search\.sqlite: cell payloads\.bytes: value$/];
/**
 * What the control shows of the value beside these: the digest of each block that carried it, which the daemon has of a
 * message of OpenCode's once a later request follows it, and its base64.
 */
const DIGESTED = [/store\.db: cell block_identities\.identities: hex digest$/];
const ENCODED = [/kernel\/artifacts\/objects\/[^:]*: bytes: base64 value$/];

/** Why `report` does not show what its session has to show. A session that shows it gives no line. */
export function faultsOf(report: SessionReport): string[] {
    const { list, looks, later, search, summary } = report;
    const faults: string[] = [];
    const isControl = list === "unlisted";
    if (looks.length !== STORED_AT.length)
        faults.push(`${looks.length} looks in place of ${STORED_AT.length}`);
    for (const [index, look] of looks.entries()) {
        const { step } = look;
        const wants = (what: string, places: readonly Place[], wanted: readonly RegExp[]): void => {
            const lines = places.map(lineOf);
            for (const place of wanted)
                if (!lines.some((line) => place.test(line)))
                    faults.push(`${step}: ${what} was not found in ${place.source}`);
        };
        const stored = [...(STORED_AT[index] ?? []), ...(report.isAdmitted ? INDEXED : [])];
        wants("what the user said", look.kept, stored);
        wants("the value", look.transcript, TRANSCRIPT[report.harness]);
        if (look.pending === 0) faults.push(`${step}: no message waits in the capture queue`);
        if (isControl) {
            wants("the value", look.eidnara, stored);
            for (const [at, block] of ["the result's block", "the answer's block"].entries())
                if (index > 0) wants(block, look.each[at] ?? [], DIGESTED);
            wants("the value", look.further, ENCODED);
        } else
            for (const place of [...look.eidnara, ...look.further])
                faults.push(`${step}: the value was found in ${lineOf(place)}`);
    }
    if (later.eidnara.length === 0) faults.push(`${later.step}: the repeat was found nowhere`);
    if (report.answers.queued === 0) faults.push("no answer of the model has a row in the queue");
    // The answer names the words that were searched for.
    const isHit = search.replaceAll(PLANTED_WORDS, "").includes("vermilion");
    const isAnswer = isHit || search.includes("No results found");
    if (isHit !== isControl || !isAnswer)
        faults.push(`the search ${isHit ? "found" : "did not find"} the planted words: ${search}`);
    if (!isControl && !summary.includes("[answer withheld; bytes="))
        faults.push(`the summary does not say that an answer was withheld: ${summary}`);
    return faults;
}
