/**
 * The step that a release's page gives to a user of whose text nothing may go to a summarizer's provider: to name no
 * model. It is taken as the page words it, with the installed packages of a release, from a file that names more than one
 * model. Behind it a session runs at length and states a rule, and the list of the providers that anybody asked is empty.
 *
 * - OpenCode: `eidnara setup --harness opencode` at a terminal, with the answer "No summarizer". OpenCode compacts by
 *   itself behind it.
 * - Pi: the four fields taken out of the file by hand.
 *
 * Each harness has its controls, which take `model` out alone: the model that stands behind it is asked then, once for a
 * summary and once for what the user typed. They show that this file would see a call of either kind. Every process runs
 * behind a proxy that lets nobody through to a provider, so no call leaves this machine. The conversation runs at a mock
 * and is not on the list.
 *
 * `EIDNARA_E2E_UPDATE_TO` names the install of the release: the directory in which `npm install` of its tarballs ran.
 * `EIDNARA_E2E_READS_DISABLE=1` says that the release reads `history_summarizer.disable`. The releases up to
 * `eidnara-2026.12.27.2` do not, and their page says that the model is asked all the same.
 */
import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { readFileSync, rmSync } from "node:fs";
import { join } from "node:path";
import { ballastProse } from "../src/ballast";
import {
    ensurePiInstall,
    piClosureEntrypoint,
    pinnedNodeOnPath,
    pinnedOpencodeOnPath,
} from "../src/bedrock-peer/harness-runtime";
import { AWS_ENV, CREDENTIALS, isolateProviderEnv, MODEL_REF } from "../src/bedrock-peer/scenario";
import { waitFor } from "../src/harness-primitives";
import {
    answerBySize,
    InstalledRoot,
    installAt,
    logEnd,
    ProviderWatch,
    proxied,
    type ReleasePackages,
    withVariables,
} from "../src/installed-release";
import { MockProvider } from "../src/mock-provider/server";
import {
    MOCK_MODEL_ID,
    openCodeChildEnv,
    type SpawnedOpencode,
    spawnOpencode,
    userEidnaraConfigPath,
    writeConfigs,
} from "../src/opencode-runner/spawn";
import { PiTestHarness } from "../src/pi-harness";
import { createPiIsolatedEnv, type PiIsolatedEnv } from "../src/pi-runner/spawn";
import { answerAtTerminal } from "../src/terminal-answers";

const RELEASE = process.env.EIDNARA_E2E_UPDATE_TO;
const READS_DISABLE = process.env.EIDNARA_E2E_READS_DISABLE === "1";

const CONVERSATION = `mock-anthropic/${MOCK_MODEL_ID}`;
const WINDOW = 32_000;
/** As many tokens of text as the window holds, near enough. A control has to see its call within as many turns. */
const TURNS = 30;
const CASE_MS = 900_000;
const RULE = "Use port 4321 for the staging deploys of this project.";

// Three providers, so that the list tells which of the models was asked. Pi's own conversation runs at Anthropic's name.
const FIRST = "anthropic/claude-haiku-4-5";
const SECOND = MODEL_REF;
const THIRD = "google/gemini-2.5-flash";
const HOST_OF_SECOND = `bedrock-runtime.${CREDENTIALS.region}.amazonaws.com:443`;
const KEYS = { ...AWS_ENV, GEMINI_API_KEY: "test-key-not-real" };

const CHAIN_FIELDS = ["model", "fallback_models", "module_model", "module_fallback_models"];
type Summarizer = Record<string, unknown>;
const FILES: readonly (readonly [string, Summarizer])[] = [
    ["a second model behind the first", { model: FIRST, fallback_models: [SECOND] }],
    [
        "a chain of the module's beside the model",
        { model: FIRST, module_model: SECOND, module_fallback_models: [THIRD] },
    ],
];

function without(block: Summarizer, fields: readonly string[]): Summarizer {
    return Object.fromEntries(Object.entries(block).filter(([field]) => !fields.includes(field)));
}

/**
 * The user's file. For a release that reads `history_summarizer.disable`, the reading of statements and the memory
 * reviewer are on beside that key, each with a model of its own: the key ends these two as well.
 */
const configOf = (history_summarizer: Summarizer, auto_capture: boolean) => {
    const isEnded = READS_DISABLE && Boolean(history_summarizer.disable);
    const own = isEnded && { enabled: true, model: THIRD };
    return {
        execute_threshold_percentage: 65,
        history_summarizer,
        memory: {
            enabled: true,
            auto_capture,
            auto_search: { enabled: false },
            git_commit_indexing: { enabled: false },
            ...(own && { statement_reading: own }),
        },
        ...(own && { memory_reviewer: own }),
    };
};

interface Session {
    readonly proxy: ProviderWatch;
    prompt(text: string): Promise<void>;
    /** The tokens of the longest request of the conversation. */
    longest(): number;
    /** Whether Eidnara serves the session: its tools are in the newest request. */
    hasEidnara(): boolean;
    /** Whether OpenCode has made a summary of its own. */
    hasCompacted(): Promise<boolean>;
    diagnostics(): string;
}

/** The turns of the user until `isDone` holds, as many as `TURNS` at most. */
async function talk(session: Session, isDone: () => boolean | Promise<boolean>): Promise<void> {
    for (let turn = 1; turn <= TURNS; turn += 1) {
        await session.prompt(`Fact ${turn}: ${ballastProse(1_000)}`);
        // The daemon's runs go on beside the turns, and the mock answers at once.
        await Bun.sleep(500);
        if (await isDone()) return;
    }
}

/** What the mock has seen of the conversation. A request without tools is a title or a summary of the harness's own. */
function seenBy(mock: MockProvider): Pick<Session, "longest" | "hasEidnara"> {
    const requests = () =>
        mock.requests().filter(({ body }) => Array.isArray(body.tools) && body.tools.length > 0);
    return {
        longest: () =>
            Math.max(
                0,
                ...requests().map(({ body: { system, tools, messages } }) =>
                    Math.ceil(Buffer.byteLength(JSON.stringify({ system, tools, messages })) / 4),
                ),
            ),
        hasEidnara: () => JSON.stringify(requests().at(-1)?.body.tools).includes("eidnara_memory"),
    };
}

interface OpenCodeCase {
    readonly file: Summarizer;
    readonly capture?: boolean;
    /** The fields that the user takes out of the file ahead of the rest. */
    readonly takesOut?: readonly string[];
    /** What the user answers to setup by its words, and Enter to each other question. Without it setup is not run. */
    readonly setup?: Record<string, string>;
}

/** Where the user's file stands behind the step. */
interface Files {
    summarizer(): Summarizer;
    ownCompaction(): unknown;
}

/** A session of the real OpenCode, opened behind the step. The file that stood before it had OpenCode's compaction off. */
async function withOpenCode(
    release: ReleasePackages,
    { file, capture = true, takesOut = [], setup }: OpenCodeCase,
    body: (session: Session, files: Files) => Promise<void>,
): Promise<void> {
    const proxy = new ProviderWatch();
    const mock = new MockProvider();
    const root = new InstalledRoot(release);
    const log = join(root.env.cacheDir, "eidnara-e2e.log");
    const userFile = userEidnaraConfigPath(root.env);
    const hostFile = join(root.env.configDir, "opencode.json");
    let opencode: SpawnedOpencode | undefined;
    let screen = "setup was not run";
    const files: Files = {
        summarizer: () =>
            JSON.parse(readFileSync(userFile, "utf8")).history_summarizer as Summarizer,
        ownCompaction: () => JSON.parse(readFileSync(hostFile, "utf8")).compaction?.auto,
    };
    const diagnostics = (): string =>
        `${proxied(proxy)}\nthe user's file: ${readFileSync(userFile, "utf8")}\nsetup:\n${screen}\nopencode stderr:\n${opencode?.stderr().slice(-3_000)}\nthe plugin's log:\n${logEnd(log)}\n${root.log()}`;
    try {
        await proxy.start();
        const { baseURL } = await mock.start();
        mock.addMatcher(answerBySize);
        const extraEnv = { ...KEYS, ...proxy.env, EIDNARA_LOG_PATH: log };
        writeConfigs(root.env, baseURL, {
            mockProviderURL: baseURL,
            pluginEntry: release.openCodeDir,
            modelContextLimit: WINDOW,
            openCodeConfigExtra: { small_model: CONVERSATION },
            eidnaraConfig: configOf(without(file, takesOut), capture),
        });
        expect(files.ownCompaction()).toBe(false);
        if (setup) {
            const said = await answerAtTerminal(
                ["node", release.cli, "setup", "--harness", "opencode"],
                {
                    cwd: root.env.workdir,
                    env: openCodeChildEnv(root.env, { fixtureKey: true, extraEnv }),
                    answers: setup,
                },
            );
            screen = said.screen;
            console.log(`[no-model] setup asked: ${JSON.stringify(said.asked)}`);
            expect(said.exitCode, screen).toBe(0);
        }
        opencode = await spawnOpencode({
            mockProviderURL: baseURL,
            existingEnv: root.env,
            keepsConfigs: true,
            provisionHost: false,
            extraEnv,
        });
        const sdk = await import("@opencode-ai/sdk");
        const client = sdk.createOpencodeClient({ baseUrl: opencode.url });
        const created = await client.session.create({ query: { directory: root.env.workdir } });
        if (!created.data) throw new Error(`session.create failed\n${diagnostics()}`);
        const path = { id: created.data.id };
        const prompt = async (text: string): Promise<void> => {
            const { error } = await client.session.prompt({
                path,
                body: {
                    model: { providerID: "mock-anthropic", modelID: MOCK_MODEL_ID },
                    parts: [{ type: "text", text }],
                },
            });
            if (error) throw new Error(`prompt failed: ${JSON.stringify(error)}\n${diagnostics()}`);
        };
        await root.startWith(prompt, diagnostics);
        const session: Session = {
            proxy,
            prompt,
            ...seenBy(mock),
            async hasCompacted() {
                const { data = [] } = await client.session.messages({ path });
                return data.some(({ info }) => info.role === "assistant" && info.summary === true);
            },
            diagnostics,
        };
        await body(session, files);
    } finally {
        await opencode?.kill().catch(() => undefined);
        await mock.stop().catch(() => undefined);
        await root.end().finally(() => proxy.stop());
    }
}

/** A session of the real Pi with `file` as the user left it. Its conversation goes to the mock by a `baseUrl`. */
async function withPi(
    release: ReleasePackages,
    command: string,
    { file, capture = true }: { file: Summarizer; capture?: boolean },
    body: (session: Session) => Promise<void>,
): Promise<void> {
    const proxy = new ProviderWatch();
    const root = new InstalledRoot(release);
    const own = createPiIsolatedEnv();
    const { dataDir, workdir } = root.env;
    const env: PiIsolatedEnv = { ...own, dataDir, workdir, pluginDir: release.piDir };
    const log = join(env.baseDir, "eidnara.log");
    let pi: PiTestHarness | undefined;
    const diagnostics = (): string =>
        `${proxied(proxy)}\nthe user's file: ${JSON.stringify(file)}\nthe plugin's log:\n${logEnd(log)}\n${root.log()}`;
    try {
        await proxy.start();
        const harness = await withVariables(proxy.env, () =>
            PiTestHarness.create({
                env,
                command,
                extraEnv: KEYS,
                modelContextLimit: WINDOW,
                eidnaraConfig: configOf(file, capture),
            }),
        );
        pi = harness;
        harness.mock.addMatcher(answerBySize);
        const prompt = async (text: string): Promise<void> => {
            const { assistantText } = await harness.sendPrompt(text);
            if (assistantText !== "ok")
                throw new Error(`Pi answered ${JSON.stringify(assistantText)}\n${diagnostics()}`);
        };
        await root.startWith(prompt, diagnostics);
        await body({
            proxy,
            prompt,
            ...seenBy(harness.mock),
            hasCompacted: async () => false,
            diagnostics,
        });
    } finally {
        await pi?.dispose().catch(() => undefined);
        await root.end().finally(() => proxy.stop());
        rmSync(own.baseDir, { recursive: true, force: true });
    }
}

/** A rule and a session as long as a summary needs one, and nobody has asked a provider for anything. */
async function expectNobodyAsked(session: Session): Promise<void> {
    await session.prompt(RULE);
    await talk(
        session,
        async () => session.longest() > 0.9 * WINDOW || (await session.hasCompacted()),
    );
    await session.prompt(`Once more: ${RULE}`);
    // Capture offers a message once the turn is over, and a run that began with it asks behind that.
    await Bun.sleep(10_000);
    expect(session.hasEidnara(), session.diagnostics()).toBe(true);
    expect(session.proxy.providers, session.diagnostics()).toEqual([]);
    console.log(`[no-model] nobody asked, the longest request at ${session.longest()} tokens`);
}

const isAsked = ({ proxy }: Session) => proxy.providers.length > 0;

/** The daemon asks the model that is left for a summary. No message is captured in this session. */
async function expectSummaryAsked(session: Session, host: string | undefined): Promise<void> {
    await talk(session, () => isAsked(session));
    await waitFor(
        "a call for a summary",
        () => isAsked(session) || undefined,
        120_000,
        session.diagnostics,
    );
    if (host) expect(session.proxy.providers[0], session.diagnostics()).toBe(host);
}

/** The model that is left is asked what the rule says. The session is too short for a summary. */
async function expectMemoryAsked(session: Session, host: string): Promise<void> {
    await session.prompt(RULE);
    await waitFor(
        "a call for a memory",
        () => isAsked(session) || undefined,
        120_000,
        session.diagnostics,
    );
    expect(session.proxy.providers[0], session.diagnostics()).toBe(host);
}

describe.skipIf(!RELEASE)("no summarizer model, by the step of the release's page", () => {
    let release: ReleasePackages;
    let piCommand: string;
    let restoreEnv: (() => void) | undefined;
    const NO_SUMMARIZER = { "History summarizer": "No summarizer" };

    beforeAll(() => {
        for (const pinned of [pinnedOpencodeOnPath(), pinnedNodeOnPath()])
            expect(pinned.ok ? "pinned" : pinned.reason).toBe("pinned");
        release = installAt(RELEASE as string);
        piCommand = piClosureEntrypoint(ensurePiInstall());
        restoreEnv = isolateProviderEnv();
    }, CASE_MS);

    afterAll(() => restoreEnv?.());

    describe("in OpenCode", () => {
        const [behind, beside] = FILES as [(typeof FILES)[0], (typeof FILES)[0]];
        for (const [name, file, takesOut] of [
            [`setup alone, from ${behind[0]}`, behind[1], []],
            [`setup alone, from ${beside[0]}`, beside[1], []],
            [`the fields out and then setup, from ${behind[0]}`, behind[1], CHAIN_FIELDS],
        ] as const)
            it(
                `nobody is asked, and OpenCode compacts by itself: ${name}`,
                () =>
                    withOpenCode(
                        release,
                        { file, takesOut, setup: NO_SUMMARIZER },
                        async (session, files) => {
                            expect(files.ownCompaction(), session.diagnostics()).toBe(true);
                            await expectNobodyAsked(session);
                            expect(await session.hasCompacted(), session.diagnostics()).toBe(true);
                        },
                    ),
                CASE_MS,
            );

        // Up to `eidnara-2026.12.27.2` the answer that stands first names a model again, and the page warns of it.
        it(
            "Enter at each question of setup asks whom the file names behind it, and nobody where it names none",
            () =>
                withOpenCode(
                    release,
                    { file: behind[1], takesOut: CHAIN_FIELDS, setup: {}, capture: false },
                    async (session, files) => {
                        const isNamed = files.summarizer()?.model !== undefined;
                        console.log(`[no-model] Enter alone names a model: ${isNamed}`);
                        expect(files.ownCompaction(), session.diagnostics()).toBe(!isNamed);
                        if (isNamed) await expectSummaryAsked(session, undefined);
                        else await expectNobodyAsked(session);
                    },
                ),
            CASE_MS,
        );

        for (const [name, file] of FILES)
            it(
                `control: with \`model\` alone taken out the next one makes the summary, from ${name}`,
                () =>
                    withOpenCode(
                        release,
                        { file, takesOut: ["model"], capture: false },
                        (session) => expectSummaryAsked(session, HOST_OF_SECOND),
                    ),
                CASE_MS,
            );

        it(
            "control: with `model` alone taken out the next one reads what the user types",
            () =>
                withOpenCode(release, { file: behind[1], takesOut: ["model"] }, (session) =>
                    expectMemoryAsked(session, HOST_OF_SECOND),
                ),
            CASE_MS,
        );

        it(
            `\`disable: true\` beside a model ${READS_DISABLE ? "keeps it from being asked" : "changes nothing"}`,
            () =>
                withOpenCode(
                    release,
                    { file: { model: SECOND, disable: true }, capture: READS_DISABLE },
                    (session) =>
                        READS_DISABLE
                            ? expectNobodyAsked(session)
                            : expectSummaryAsked(session, HOST_OF_SECOND),
                ),
            CASE_MS,
        );
    });

    describe("in Pi", () => {
        for (const [name, file] of FILES) {
            it(
                `nobody is asked where all four fields are out, from ${name}`,
                () =>
                    withPi(
                        release,
                        piCommand,
                        { file: without(file, CHAIN_FIELDS) },
                        expectNobodyAsked,
                    ),
                CASE_MS,
            );

            it(
                `control: with \`model\` alone taken out the next one makes the summary, from ${name}`,
                () =>
                    withPi(
                        release,
                        piCommand,
                        { file: without(file, ["model"]), capture: false },
                        (session) => expectSummaryAsked(session, HOST_OF_SECOND),
                    ),
                CASE_MS,
            );
        }

        it(
            "control: with `model` alone taken out the next one reads what the user types",
            () =>
                withPi(release, piCommand, { file: { fallback_models: [SECOND] } }, (session) =>
                    expectMemoryAsked(session, HOST_OF_SECOND),
                ),
            CASE_MS,
        );

        it(
            `\`disable: true\` beside a model ${READS_DISABLE ? "keeps it from being asked" : "changes nothing"}`,
            () =>
                withPi(
                    release,
                    piCommand,
                    { file: { model: SECOND, disable: true }, capture: READS_DISABLE },
                    (session) =>
                        READS_DISABLE
                            ? expectNobodyAsked(session)
                            : expectSummaryAsked(session, HOST_OF_SECOND),
                ),
            CASE_MS,
        );
    });
});

describe.skipIf(Boolean(RELEASE))(
    "no summarizer model at the installed release: skip visibility",
    () => {
        it("prints why it skips", () => {
            console.log("[no-model] SKIPPED: EIDNARA_E2E_UPDATE_TO names no install");
        });
    },
);
