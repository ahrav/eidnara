import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import {
    existsSync,
    lstatSync,
    mkdirSync,
    mkdtempSync,
    readFileSync,
    realpathSync,
    rmSync,
    writeFileSync,
} from "node:fs";
import { homedir, tmpdir } from "node:os";
import { basename, dirname, join } from "node:path";
import type { Hooks } from "@opencode-ai/plugin";
import type { Session } from "@opencode-ai/sdk";
import { literalChainModel } from "../../config/fold-authority";
import { countsTokens, namesWindow } from "../../features/context/overflow-detection";
import type { AskedModelsConfig } from "../../shared/asked-models";
import { log } from "../../shared/logger";
import { NativeCaptureError, type NativeCaptureExecutor } from "../../shared/memory-capture";
import { resolvedSdkError } from "../../shared/model-suggestion-retry";
import { isTokenCount } from "../../shared/model-usage";
import { normalizeSDKResponse } from "../../shared/normalize-sdk-response";
import { getOpenCodeConfigPaths } from "../../shared/opencode-config-dir";
import { isRecord } from "../../shared/record-type-guard";
import { readRegularFileSync } from "../../shared/regular-file";
import { CHOOSE_MODEL_ANSWER } from "../../shared/setup-answers";
import { withTimeout } from "../../shared/with-timeout";
import { createChildSession, deleteChildSession, isRecordedAbort } from "./child-session-spawn";
import type { EidnaraDeps } from "./hook";
import type { Figure } from "./session-totals";

/** The name of the agent of an extraction, and the title of its session. */
const AGENT = "eidnara-memory-capture";
const DIRECTORY_PREFIX = "eidnara-capture-";
const CLEANUP_MS = 10_000;
/** An extraction's session lives up to about 112 seconds: 90 for the model's call, then an abort, a question for the
 * models and the delete. */
const LEFTOVER_MS = 600_000;
/** How long a failed reading waits for OpenCode's list of models, which the project has made for the prompt. */
const LIST_MS = 2_000;
const MAX_IN_FLIGHT = 16;
/** `other` and `unknown` indicate an omitted `finish_reason`; the part checks determine
 * whether the response text is usable. */
const FAILED_FINISH_REASONS: ReadonlySet<string> = new Set([
    "tool-calls",
    "content-filter",
    "error",
]);
/** Distinct (model, system prompt, output cap) projects kept warm; the least recently used is disposed beyond this. */
const MAX_PROJECTS = 4;

/** One private OpenCode project serves every capture with the same model, system prompt, and output cap. */
interface PrivateProject {
    key: string;
    directory: string;
    /** Settles once the directory is a real root with its authored config; rejects when setup failed. */
    ready: Promise<void>;
    /** Set once OpenCode has started an instance for the directory, so eviction knows to dispose it. */
    started: boolean;
    inFlight: number;
    lastUsed: number;
    /** Set when disposal found the project busy; the last capture to finish evicts it. */
    retired: boolean;
}

interface CaptureState {
    /** The private project directories that this process made and that exist on disk; hooks must not capture from them. */
    projects: Set<string>;
    /** The directories of an earlier process that the sweep found: hooks must not capture from them either, and
     * this process never removes one. */
    found?: Set<string>;
    /** What the process runs at its end; a state that a copy from an earlier release made has none. */
    atExit?: () => void;
    /** The output cap of each of `projects`, for the hooks that OpenCode loads there. */
    outputCaps?: Map<string, number>;
    byKey: Map<string, PrivateProject>;
    inFlight: number;
    /** The one removal of what earlier processes left; there once it has begun. */
    sweep?: Promise<void>;
}

const CAPTURE_STATE = Symbol.for("eidnara.opencode.native-capture-state.v2");
const globals = globalThis as typeof globalThis & { [CAPTURE_STATE]?: CaptureState };
const state = (globals[CAPTURE_STATE] ??= (() => {
    const created: CaptureState = { projects: new Set(), byKey: new Map(), inFlight: 0 };
    // Private directories outlive individual captures; the process end is their last owner.
    created.atExit = () => {
        for (const directory of created.projects) {
            try {
                rmSync(directory, { recursive: true, force: true });
            } catch {
                // A directory the process cannot remove at exit is left for the tmpdir owner.
            }
        }
    };
    process.once("exit", created.atExit);
    return created;
})());
// A copy of this plugin from an earlier release can have made the state, and it knows no caps and no found directory.
state.outputCaps ??= new Map();
const outputCaps = state.outputCaps;
const foundDirectories = (state.found ??= new Set());

/** This process alone registers private projects, its own and those it sweeps; repository configuration
 * cannot grant itself this guard or suppress normal capture. */
export function isNativeCaptureProject(directory: string): boolean {
    try {
        const real = realpathSync(directory);
        return state.projects.has(real) || foundDirectories.has(real);
    } catch {
        return false;
    }
}

/** What opens a block of the user's standing instructions in a system prompt of OpenCode's. */
const INSTRUCTIONS_MARK = "Instructions from: ";
const INSTRUCTIONS_MAX_BYTES = 1024 * 1024;

/**
 * The hooks of this plugin in a private project, `undefined` in any other. A user whose global config
 * names the plugin in another form has it loaded there twice, so each hook gives the same result when it
 * runs again.
 *
 * - `config` gets the config with every layer merged, before OpenCode starts anything of the project.
 *   A layer behind the project's own file could turn sharing on, and the prompts here hold the user's
 *   messages and memories. The user's MCP servers would each run once more, for a session that may call
 *   no tool; their entries stay, turned off, for a plugin that comes later and heeds what the user has
 *   turned off. OpenCode would read each file of `instructions`, and fetch each address, for every request.
 * - `chat.params` lowers the output that OpenCode asks for to what the work asks for, and to a quarter of the
 *   window that OpenCode names for the model in this project. The configuration that applies here is the user's own
 *   and not that of the directory whose messages are read, so no other place knows these limits. A provider for
 *   which OpenCode asks for no number takes none, and gets none here.
 * - The system prompt loses the user's global `AGENTS.md`, which OpenCode adds without the config. It is
 *   written for their conversations: one line on the form of an answer breaks the JSON that the daemon
 *   reads, and each call would pay for the whole file.
 */
export function nativeCaptureHooks(directory: string): Hooks | undefined {
    if (!isNativeCaptureProject(directory)) return undefined;
    const askedOutput = outputCaps.get(realpathSync(directory)) ?? Infinity;
    let reported = false;
    return {
        config: async (config) => {
            config.share = "disabled";
            config.mcp = Object.fromEntries(
                Object.entries(config.mcp ?? {}).map(([name, server]) => [
                    name,
                    { ...server, enabled: false },
                ]),
            );
            config.instructions = [];
        },
        "chat.params": async (input, output) => {
            if (typeof output.maxOutputTokens !== "number") return;
            // A window of 0 is one that OpenCode does not know.
            const window = input.model.limit?.context;
            const quarter = window > 0 ? Math.max(1, Math.floor(window / 4)) : Infinity;
            output.maxOutputTokens = Math.min(output.maxOutputTokens, askedOutput, quarter);
        },
        "experimental.chat.system.transform": async (_input, output) => {
            const own = authoredPrompt(directory);
            const kept = output.system
                .map((text) => withoutInstructions(text, own))
                .filter((text) => text !== "");
            output.system.splice(0, output.system.length, ...kept);
            if (reported || !holdsGlobalInstructions(kept)) return;
            reported = true;
            log.warn(
                "[eidnara] the user's global instructions stay in the memory extraction's prompt: this OpenCode does not frame them as expected",
            );
        },
    };
}

/** The work's prompt as the private project's config holds it. */
function authoredPrompt(directory: string): string | undefined {
    try {
        const config = JSON.parse(readFileSync(join(directory, "opencode.json"), "utf8"));
        return config.agent[AGENT].prompt;
    } catch {
        return undefined;
    }
}

/**
 * `text` up to the user's instructions. They begin behind the work's own prompt and OpenCode's block on
 * the environment, which can both hold the mark themselves. The text does not show where a block ends, and
 * behind it stands nothing that an extraction needs, so the cut goes to the end.
 */
function withoutInstructions(text: string, own: string | undefined): string {
    const ownAt = own ? text.indexOf(own) : -1;
    const from = own && ownAt >= 0 ? ownAt + own.length : 0;
    let end = cutAt(text, from);
    const environment = text.indexOf("\n<env>\n", from);
    if (environment >= 0 && environment < end) {
        const close = text.indexOf("\n</env>", environment);
        if (close >= 0) end = cutAt(text, close + "\n</env>".length);
    }
    return end < 0 ? text : text.slice(0, end);
}

/** Where `text` has to end so that no block of instructions begins at `from` or behind it, or -1. */
function cutAt(text: string, from: number): number {
    if (from === 0 && text.startsWith(INSTRUCTIONS_MARK)) return 0;
    return text.indexOf(`\n${INSTRUCTIONS_MARK}`, from);
}

function readInstructions(path: string): string | undefined {
    try {
        return readRegularFileSync(path, INSTRUCTIONS_MAX_BYTES);
    } catch {
        return undefined;
    }
}

/** Whether the text of a global instruction file that OpenCode reads stands in the prompt. */
function holdsGlobalInstructions(system: readonly string[]): boolean {
    const { configDir } = getOpenCodeConfigPaths({ binary: "opencode" });
    return [join(configDir, "AGENTS.md"), join(homedir(), ".claude", "CLAUDE.md")].some((path) => {
        const instructions = readInstructions(path)?.trim();
        return instructions ? system.some((text) => text.includes(instructions)) : false;
    });
}

function describeFailure(error: unknown): string {
    return error instanceof Error ? error.message : String(error);
}

/** The codes of an account's fault that OpenCode records without a status. It records `invalid_prompt` so as well. */
const ACCOUNT_FAULTS: ReadonlySet<unknown> = new Set(["insufficient_quota", "usage_not_included"]);

/**
 * Whether an error that OpenCode recorded on the answer says nothing about the model's output, so that it must not
 * spend the daemon's model-failure allowance. A `ProviderAuthError` always does. An `APIError` does where it has a
 * status, is marked retryable or names one of `ACCOUNT_FAULTS` in its body. A 400 or 413 whose text or body names the
 * window is the model's all the same: OpenCode's own list of such texts lacks some.
 *
 * A `ContextOverflowError` keeps no status. It is the model's, since `model_failed` counts toward the nine that give up
 * a message that stays too large. OpenCode gives the name for a window's text or code, for a 413 and for
 * words that count tokens, by which a throttle and a used-up quota are told as well. Such words are the provider's,
 * unless the text or the body names the window. No code of a fault is read there: `rate_limit_exceeded` also stands on
 * one request that is larger than a quota.
 *
 * An `UnknownError` is the provider's where its text is an error event that the provider sent inside a stream, whatever
 * that says, and where the answer has no content, a window's text too. OpenCode gives the name where it has none: for a
 * page in the place of Amazon Bedrock, a host with no route, a name that does not resolve and a fault of its own.
 *
 * An error of any other name is the model's. The executor judges a `MessageAbortedError` before it asks here.
 */
function isProviderUnavailable(error: unknown, parts: unknown): boolean {
    const failure = error as {
        name?: unknown;
        data?: Record<string, unknown>;
    } | null;
    if (!failure || typeof failure !== "object") return false;
    if (failure.name === "ProviderAuthError") return true;
    if (failure.name === "UnknownError")
        return !hasContent(parts) || isStreamEvent(failure.data?.message);
    const text = String(failure.data?.message);
    const body = String(failure.data?.responseBody);
    const isWindow = namesWindow(text) || namesWindow(body);
    if (failure.name === "ContextOverflowError") return countsTokens(text) && !isWindow;
    if (failure.name !== "APIError") return false;
    const status = failure.data?.statusCode;
    if (isWindow && (status === 400 || status === 413)) return false;
    return failure.data?.isRetryable === true || typeof status === "number" || isAccountFault(body);
}

/** Whether the answer holds a text, a reasoning or a call of a tool. An empty one is none, nor is a mark of OpenCode's own. */
function hasContent(parts: unknown): boolean {
    return (Array.isArray(parts) ? parts : []).filter(isRecord).some(({ type, text }) => {
        const isWritten = type === "text" || type === "reasoning";
        return type === "tool" || (isWritten && typeof text === "string" && text !== "");
    });
}

/** Whether `text` is the JSON of an error event, as in `{"type":"overloaded_error","message":"Overloaded"}`. */
function isStreamEvent(text: unknown): boolean {
    if (typeof text !== "string") return false;
    try {
        const event = JSON.parse(text);
        return typeof event?.type === "string" && typeof event.message === "string";
    } catch {
        return false;
    }
}

/** Whether an error of the provider's says that it refused the key, or that OpenCode has none to send. */
function isKeyRefused(error: unknown): boolean {
    const { name, data } = error as { name?: unknown; data?: { statusCode?: unknown } };
    const status = data?.statusCode;
    return name === "ProviderAuthError" || status === 401 || status === 403;
}

function isAccountFault(responseBody: string): boolean {
    try {
        return ACCOUNT_FAULTS.has(JSON.parse(responseBody).error.code);
    } catch {
        // No body, or one in another form: it names nothing.
        return false;
    }
}

/** Removes the directory; the guard outlives a directory that cannot be removed, and
 * `isNativeCaptureProject` resolves through `realpathSync`, so a removed one needs no entry. */
function removeDirectory(directory: string, failures: string[]): void {
    try {
        rmSync(directory, { recursive: true, force: true });
        state.projects.delete(directory);
        outputCaps.delete(directory);
    } catch (error) {
        failures.push(`remove: ${describeFailure(error)}`);
    }
}

const OPENCODE_CONFIG_NAMES = ["opencode.json", "opencode.jsonc", ".opencode"];

/** Makes the private directory a project root. With `git` on PATH that is a fresh repository,
 * which stops OpenCode's config discovery at the directory. Without `git`, OpenCode files the
 * directory under its global project and walks discovery up to `/`, so the fallback only
 * accepts a root with no OpenCode config anywhere above it. */
function isolateRoot(directory: string): void {
    try {
        execFileSync("git", ["init", "--quiet", "--template=", directory], {
            env: {
                PATH: process.env.PATH,
                HOME: directory,
                GIT_CONFIG_NOSYSTEM: "1",
                GIT_CONFIG_GLOBAL: "/dev/null",
            },
            stdio: "ignore",
        });
        return;
    } catch (error) {
        if ((error as NodeJS.ErrnoException).code !== "ENOENT") throw error;
    }
    for (let parent = dirname(directory); ; parent = dirname(parent)) {
        for (const name of OPENCODE_CONFIG_NAMES)
            if (existsSync(join(parent, name)))
                throw new Error(
                    `git is unavailable and ${join(parent, name)} would apply to the private project`,
                );
        if (parent === dirname(parent)) return;
    }
}

/** A private project inherits native user-level providers/auth, never the source
 * repository's provider overrides. The only project config is authored here. */
async function prepareProject(
    directory: string,
    work: { system: string },
    pluginUrl: string,
): Promise<void> {
    // A real root prevents native config discovery from walking into an outer checkout.
    isolateRoot(directory);
    // The authored config lives at the root; a `.opencode` directory would make OpenCode's
    // config loader install `@opencode-ai/plugin` into it from the npm registry.
    writeFileSync(
        join(directory, "opencode.json"),
        JSON.stringify({
            compaction: { auto: false, prune: false },
            // OpenCode releases before 1.19.1 can publish a new session at once where the user config
            // says `share: "auto"`. The prompts here hold the user's messages and memories.
            share: "disabled",
            // The hooks of `nativeCaptureHooks` run where this plugin is loaded, and the user's own entry can
            // stand in a repository's config alone.
            plugin: [pluginUrl],
            agent: {
                [AGENT]: {
                    mode: "subagent",
                    hidden: true,
                    steps: 2,
                    prompt: work.system,
                    tools: { "*": false },
                    permission: { "*": "deny" },
                },
            },
        })
            .replaceAll("{env:", "\\u007benv:")
            .replaceAll("{file:", "\\u007bfile:"),
        { mode: 0o600 },
    );
}

/** Disposes the project's instance before its directory goes away; failures are reported, not fatal.
 * An instance that could not be disposed keeps its directory and recursion guard until process exit. */
async function evictProject(client: EidnaraDeps["client"], project: PrivateProject): Promise<void> {
    if (state.byKey.get(project.key) === project) state.byKey.delete(project.key);
    const failures: string[] = [];
    if (project.started) await disposeInstance(client, project.directory, failures);
    if (failures.length === 0) removeDirectory(project.directory, failures);
    if (failures.length > 0)
        log.warn("[eidnara] native memory capture cleanup incomplete", failures);
}

/** Whether a step of a cleanup went well; else `failures` has it. The SDK gives an error of OpenCode's server as an
 * answer and throws nothing. */
async function cleanUp(step: string, run: () => Promise<unknown>, failures: string[]) {
    try {
        if (resolvedSdkError(await run()) !== undefined) throw new Error("OpenCode refused it");
        return true;
    } catch (error) {
        failures.push(`${step}: ${describeFailure(error)}`);
        return false;
    }
}

function disposeInstance(client: EidnaraDeps["client"], directory: string, failures: string[]) {
    const run = async () => {
        const disposing = client.instance.dispose({ query: { directory } } as never);
        return withTimeout(disposing, CLEANUP_MS, "capture instance cleanup timed out");
    };
    return cleanUp("dispose", run, failures);
}

/**
 * Deletes the sessions that an earlier process left in OpenCode's store when it ended during an extraction. Each holds
 * the extraction's prompt, and so the user's messages. A list of OpenCode's ends at 100 rows, and the rest waits for the
 * next process.
 *
 * OpenCode deletes a session in an instance of the session's own directory, which it starts. The directory stands under
 * the guard for that time, so that this plugin stays inert there, and beyond it where its instance does not end. One that
 * is gone is made again and then removed. One that is there can be another OpenCode's: it stays, also where this process
 * ends during the sweep.
 */
async function sweepLeftovers(
    client: EidnaraDeps["client"],
    listedIn: string,
    work: { system: string },
    pluginUrl: string,
): Promise<void> {
    const failures: string[] = [];
    let leftovers: Session[] = [];
    const list = async () => {
        // OpenCode files every directory without a commit under one project, whose sessions this names.
        const query = { directory: listedIn, scope: "project", search: AGENT };
        const listing = client.session.list({ query } as never);
        const answer = await withTimeout(listing, CLEANUP_MS, "capture session list timed out");
        leftovers = normalizeSDKResponse(answer, leftovers).filter(
            ({ title, directory, time }) =>
                title === AGENT &&
                (clock?.() ?? Date.now()) - time.created > LEFTOVER_MS &&
                basename(directory).startsWith(DIRECTORY_PREFIX) &&
                dirname(directory) === dirname(listedIn) &&
                // A copy of this plugin from an earlier release can have left one in a project that is still in use.
                !state.projects.has(directory),
        );
        return answer;
    };
    await cleanUp("list", list, failures);
    for (const directory of new Set(leftovers.map((session) => session.directory))) {
        const deleteAll = async () => {
            const found = lstatSync(directory, { throwIfNoEntry: false });
            // Another user can take the name of a directory that is gone, or reach one that is open to them, and OpenCode
            // would run the plugins named there.
            const isOwn = found?.isDirectory() && found.uid === process.getuid?.();
            if (found && (!isOwn || (found.mode & 0o077) !== 0)) return;
            if (!found) mkdirSync(directory, { mode: 0o700 });
            (found ? foundDirectories : state.projects).add(directory);
            let isDisposed = true;
            try {
                // A cleaner of old files can have taken a part of a directory that is there.
                if (found) isolateRoot(directory);
                else await prepareProject(directory, work, pluginUrl);
                for (const { id } of leftovers.filter((left) => left.directory === directory)) {
                    const run = () => deleteChildSession(client, id, undefined, directory);
                    await cleanUp("delete", run, failures);
                }
                isDisposed = await disposeInstance(client, directory, failures);
            } finally {
                // An instance that does not end keeps the guard of its directory, as in `evictProject`.
                if (found && isDisposed) foundDirectories.delete(directory);
                else if (isDisposed) removeDirectory(directory, failures);
            }
        };
        await cleanUp("delete", deleteAll, failures);
    }
    if (failures.length > 0)
        log.warn("[eidnara] native memory capture cleanup incomplete", failures);
}

function evictIdleProjects(client: EidnaraDeps["client"]): void {
    while (state.byKey.size > MAX_PROJECTS) {
        let victim: PrivateProject | undefined;
        for (const project of state.byKey.values())
            if (project.inFlight === 0 && (!victim || project.lastUsed < victim.lastUsed))
                victim = project;
        if (!victim) return;
        void evictProject(client, victim);
    }
}

function projectFor(
    work: { model: string; system: string; maxOutputTokens: number },
    pluginUrl: string,
): PrivateProject {
    const system = createHash("sha256").update(work.system).digest("hex");
    const key = `${work.model}\0${system}\0${work.maxOutputTokens}`;
    const existing = state.byKey.get(key);
    if (existing) return existing;
    const directory = realpathSync(mkdtempSync(join(privateRootParent(), DIRECTORY_PREFIX)));
    state.projects.add(directory);
    outputCaps.set(directory, work.maxOutputTokens);
    const project: PrivateProject = {
        key,
        directory,
        ready: Promise.resolve(),
        started: false,
        inFlight: 0,
        lastUsed: Date.now(),
        retired: false,
    };
    project.ready = prepareProject(directory, work, pluginUrl).catch((error) => {
        if (state.byKey.get(key) === project) state.byKey.delete(key);
        removeDirectory(directory, []);
        throw error;
    });
    state.byKey.set(key, project);
    return project;
}

/**
 * Refuses an extraction whose session OpenCode could publish. The config hook of another plugin can run
 * behind `nativeCaptureHooks` and set `share` anew, so the config is read once every hook has run.
 */
async function refuseSharing(
    client: EidnaraDeps["client"],
    directory: string,
    timeoutMs: number,
): Promise<void> {
    let share: unknown;
    try {
        const response = await withTimeout(
            Promise.resolve(client.config.get({ query: { directory } })),
            timeoutMs,
            "private project config timed out",
        );
        share = normalizeSDKResponse(response, null as { share?: unknown } | null, {
            preferResponseOnMissingData: true,
        })?.share;
    } catch (error) {
        log.warn("[eidnara] native memory capture config unavailable", describeFailure(error));
        throw new NativeCaptureError("provider_unavailable");
    }
    if (share === "disabled") return;
    log.warn(
        `[eidnara] no memory extraction: its private project's config says share: ${JSON.stringify(share)} where Eidnara set "disabled", so another plugin sets it`,
    );
    throw new NativeCaptureError("provider_unavailable");
}

/**
 * What a user is told where OpenCode's list for the private project lacks `model`, for which OpenCode takes no prompt then.
 * The project has the user's own settings and none of a repository's, and so does this list. One that is empty, late or not
 * to be had says nothing.
 */
async function unlistedReader(
    client: EidnaraDeps["client"],
    directory: string,
    model: string,
    config: Pick<AskedModelsConfig, "memory">,
    signal: AbortSignal,
): Promise<string | undefined> {
    const [provider = "", ...id] = model.split("/");
    let providers: unknown;
    try {
        const asked = Promise.resolve(client.config.providers({ query: { directory }, signal }));
        const answer = await withTimeout(asked, LIST_MS, "private project's models timed out");
        providers = normalizeSDKResponse(answer, null as { providers?: unknown } | null, {
            preferResponseOnMissingData: true,
        })?.providers;
    } catch {
        return undefined;
    }
    if (!Array.isArray(providers) || providers.length === 0) return undefined;
    const entry = providers.find((listed) => isRecord(listed) && listed.id === provider);
    const models = entry === undefined ? {} : entry.models;
    if (!isRecord(models) || Object.hasOwn(models, id.join("/"))) return undefined;
    const reading = config.memory?.statement_reading;
    const isStatementReader = reading?.enabled && literalChainModel(reading.model) === model;
    return (
        `A message of yours was to be read for memory by ${model}. OpenCode does not list that model, so no memory came of the ` +
        "message by it. Look at your sign-in, `disabled_providers` and `enabled_providers` in your own OpenCode settings, not a " +
        `project's: ${provider} then gets these messages. ` +
        (isStatementReader
            ? "Or name another model at `memory.statement_reading.model` in your own eidnara.jsonc."
            : "Or choose another model: outside of a project with OpenCode settings, run `eidnara setup --harness opencode` and " +
              `answer \`${CHOOSE_MODEL_ANSWER}\`.`)
    );
}

/** Where private project roots are allocated; tests point it elsewhere. */
let privateRootParent: () => string = tmpdir;
let clock: (() => number) | undefined;

export const __nativeCaptureTest = {
    isolateRoot,
    /** A test that clears `sweep` has the next extraction begin another. */
    state,
    setPrivateRootParent(parent: (() => string) | undefined, now?: () => number): void {
        privateRootParent = parent ?? tmpdir;
        clock = now;
    },
};

/** Busy projects remain available until their in-flight captures finish. */
export async function disposeNativeCaptureProjects(client: EidnaraDeps["client"]): Promise<void> {
    const projects = [...state.byKey.values()];
    state.byKey.clear();
    await Promise.all(
        projects.map((project) => {
            project.retired = true;
            return project.inFlight === 0 ? evictProject(client, project) : Promise.resolve();
        }),
    );
}

/** The counts that OpenCode keeps with an answer, until its session is deleted. */
interface AnswerTokens {
    input: number;
    output: number;
    reasoning: number;
    cache?: { read: number; write: number };
}

/**
 * What OpenCode says a call took, in the wire's four counts. It states the reasoning beside what was written, the wire's
 * output holds both, and reasoning alone does not tell what was written.
 */
function usageOf(tokens: AnswerTokens | undefined) {
    if (!tokens?.cache) return undefined;
    const { input, output, reasoning, cache } = tokens;
    const counts = [input, output, reasoning, cache.read, cache.write];
    if (!counts.every(isTokenCount) || output === 0) return undefined;
    return {
        input,
        output: output + reasoning,
        cache_read: cache.read,
        cache_write: cache.write,
    };
}

/** What OpenCode says an answer or a session took, as a figure: whole counts, a finite cost of at least zero, and
 * something above zero. An answer without reported tokens adds nothing, and neither does a cost that is no amount. */
function figureOf(held: { cost?: unknown; tokens?: unknown } | undefined): Figure | undefined {
    const { cost = 0, tokens } = held ?? {};
    const { input, output, reasoning, cache } = (tokens ?? {}) as Partial<AnswerTokens>;
    const counts = [input, output, reasoning, cache?.read, cache?.write];
    const isTold = counts.every(isTokenCount) && typeof cost === "number" && cost >= 0;
    return isTold && cost < Infinity && cost + Math.max(...counts) > 0
        ? [cost, ...counts]
        : undefined;
}

/**
 * Captures run in a warm private project; only the session is per capture. `pluginUrl` is the address of
 * this plugin's file as OpenCode runs it, by which a private project loads it. Without a file nothing is
 * extracted, since the project would lack `nativeCaptureHooks`.
 *
 * The daemon counts an extraction's `model_failed` against the turn the user typed. A failed call is the
 * model's where the answer names another provider or model than the lease, however it ended, and where OpenCode
 * finished it with a reason of `FAILED_FINISH_REASONS`, recorded an error that `isProviderUnavailable` does not
 * take, but for a `MessageAbortedError`, or answered without a usable result. Of the leased model's answer an error that
 * it does take is judged ahead of the finish reason and of what the answer lacks. An answer cut at an output limit is
 * `output_limit`, and one that the caller aborted, or OpenCode by its own record, is `cancelled`. Any other status,
 * also one of OpenCode's own server, a thrown error with no word of its own and this executor's own time limit are
 * `provider_unavailable`.
 */
export function openCodeMemoryCaptureExecutor(
    client: EidnaraDeps["client"],
    pluginUrl: string | undefined,
    config: Pick<AskedModelsConfig, "memory"> = {},
    /** Hears what OpenCode says each reading's own session took, for the session whose drain asked for it. */
    onFigure?: (sessionId: string, figure: Figure) => void,
): NativeCaptureExecutor {
    return async (work, signal, reportUsage, sessionId) => {
        /** What OpenCode says the answer took, for its totals, where the reading's own session does not say it. */
        let figure: Figure | undefined;
        /** The answer names another model than the lease: OpenCode's totals get nothing of it. */
        let isOther = false;
        /** The daemon gets its report, and the totals OpenCode's own figure, also where nothing was written but reasoning. */
        const tell = (info: { cost?: number; tokens?: AnswerTokens } | undefined): void => {
            const usage = usageOf(info?.tokens);
            if (usage) reportUsage?.(usage);
            figure = figureOf(info);
        };
        const separator = work.model.indexOf("/");
        const providerID = work.model.slice(0, separator);
        const modelID = work.model.slice(separator + 1);
        if (!pluginUrl?.startsWith("file:")) {
            log.warn("[eidnara] no memory extraction: this plugin was not loaded from a file");
            throw new NativeCaptureError("provider_unavailable");
        }
        if (state.inFlight >= MAX_IN_FLIGHT) throw new NativeCaptureError("provider_unavailable");
        let project: PrivateProject;
        try {
            project = projectFor(work, pluginUrl);
        } catch (error) {
            // Allocating the private root precedes any model call; its failure is not the model's.
            log.warn("[eidnara] native memory capture project unavailable", describeFailure(error));
            throw new NativeCaptureError("provider_unavailable");
        }
        const directory = project.directory;
        state.inFlight += 1;
        project.inFlight += 1;
        project.lastUsed = Date.now();
        // A project in use is never the victim, so the one just claimed survives.
        evictIdleProjects(client);
        let session: string | undefined;
        const cleanupFailures: string[] = [];
        let answer: { model: string; text: string } | undefined;
        let failure: NativeCaptureError | undefined;
        const abortSession = async () => {
            if (session)
                await withTimeout(
                    Promise.resolve(
                        client.session.abort({
                            path: { id: session },
                            query: { directory },
                        } as never),
                    ),
                    CLEANUP_MS,
                    "capture cancellation timed out",
                );
        };
        const abort = () => {
            void abortSession().catch((error) => {
                log.warn("[eidnara] native memory capture abort failed", describeFailure(error));
            });
        };
        signal.addEventListener("abort", abort, { once: true });
        try {
            try {
                await project.ready;
            } catch (error) {
                log.warn(
                    "[eidnara] native memory capture project unavailable",
                    describeFailure(error),
                );
                throw new NativeCaptureError("provider_unavailable");
            }
            if (signal.aborted) throw new NativeCaptureError("cancelled");
            project.started = true;
            await refuseSharing(client, directory, work.maxDurationMs);
            if (signal.aborted) throw new NativeCaptureError("cancelled");
            // Behind that answer the instance is up, and its start takes nothing of the time that the sweep's list has.
            state.sweep ??= sweepLeftovers(client, directory, work, pluginUrl);
            // Session creation precedes any model call; its failure says nothing about the model.
            const created = normalizeSDKResponse(
                await createChildSession({
                    client,
                    title: AGENT,
                    directory,
                    denyTools: true,
                }).catch((error) => {
                    log.warn(
                        "[eidnara] native memory capture session create failed",
                        describeFailure(error),
                    );
                    throw new NativeCaptureError("provider_unavailable");
                }),
                null as { id?: string } | null,
                { preferResponseOnMissingData: true },
            );
            if (typeof created?.id !== "string" || !created.id)
                throw new NativeCaptureError("provider_unavailable");
            session = created.id;
            // A project that has ended meanwhile goes by a sign-in that its user can have left. The next try takes another.
            if (signal.aborted || project.retired) throw new NativeCaptureError("cancelled");
            const response = await withTimeout(
                Promise.resolve(
                    client.session.prompt({
                        path: { id: session },
                        query: { directory },
                        signal,
                        body: {
                            // The agent's configured prompt already carries `work.system`; a body
                            // `system` would append the same instructions a second time.
                            agent: AGENT,
                            model: { providerID, modelID },
                            parts: [{ type: "text", text: work.prompt }],
                        },
                    } as never),
                ),
                work.maxDurationMs,
                "native capture timed out",
            );
            if (resolvedSdkError(response)) throw new NativeCaptureError("provider_unavailable");
            const result = normalizeSDKResponse(
                response,
                null as {
                    info?: {
                        error?: unknown;
                        modelID?: string;
                        providerID?: string;
                        finish?: string;
                        cost?: number;
                        tokens?: AnswerTokens;
                    };
                    parts?: Array<{ type?: string; text?: string }>;
                } | null,
                { preferResponseOnMissingData: true },
            );
            // Another model's or provider's answer is the model's failure, however it ended. One that names none is
            // judged by its error.
            isOther =
                (result?.info?.modelID ?? modelID) !== modelID ||
                (result?.info?.providerID ?? providerID) !== providerID;
            const error = result?.info?.error;
            // OpenCode recorded that the run was aborted, which says nothing of the model, whatever stands on the answer.
            if (!isOther && isRecordedAbort(error)) throw new NativeCaptureError("cancelled");
            if (!isOther && isProviderUnavailable(error, result?.parts)) {
                // The daemon counts a call that ends so by its tally alone.
                const { modelID: model, providerID: provider } = result?.info ?? {};
                if (model && provider) tell(result?.info);
                throw new NativeCaptureError(
                    "provider_unavailable",
                    undefined,
                    isKeyRefused(error),
                );
            }
            // What the leased model's answer took counts whatever became of it: a provider's filter ends one with an error.
            if (result?.info?.modelID === modelID && result.info.providerID === providerID)
                tell(result.info);
            if (
                !result ||
                result.info?.error ||
                result.info?.modelID !== modelID ||
                result.info?.providerID !== providerID ||
                !Array.isArray(result.parts) ||
                result.parts.some((part) => part.type === "tool")
            ) {
                throw new NativeCaptureError("model_failed");
            }
            if (result.info.finish === "length") throw new NativeCaptureError("output_limit");
            if (!result.parts.length || FAILED_FINISH_REASONS.has(result.info.finish ?? ""))
                throw new NativeCaptureError("model_failed");
            const text = result.parts
                .filter((part) => part.type === "text")
                .map((part) => part.text ?? "")
                .join("\n");
            if (Buffer.byteLength(text) > work.maxOutputBytes)
                throw new NativeCaptureError("output_limit");
            answer = { model: work.model, text };
        } catch (error) {
            await abortSession().catch((abortError) => {
                cleanupFailures.push(`abort: ${describeFailure(abortError)}`);
            });
            // A caller's abort outranks whatever OpenCode recorded for the interrupted prompt.
            failure = signal.aborted
                ? new NativeCaptureError("cancelled")
                : error instanceof NativeCaptureError
                  ? error
                  : new NativeCaptureError("provider_unavailable");
            // Without a session no prompt was sent, and the project can be gone: a question would start another instance there.
            if (session && failure.code === "provider_unavailable") {
                const { model } = work;
                const obstacle = await unlistedReader(client, directory, model, config, signal);
                if (obstacle) failure = new NativeCaptureError("provider_unavailable", obstacle);
            }
        } finally {
            signal.removeEventListener("abort", abort);
            let took: Figure | undefined;
            if (session) {
                // What OpenCode counted for the reading's own session, each step of it; else what the answer took.
                const asked = { path: { id: session }, query: { directory } } as never;
                const own = await withTimeout(
                    Promise.resolve().then(() => client.session.get(asked)),
                    CLEANUP_MS,
                    "capture session read timed out",
                ).catch(() => undefined);
                const whole = isOther ? undefined : figureOf(normalizeSDKResponse(own, undefined));
                // A session that stays holds what it took in OpenCode's store by itself, until a later start of
                // OpenCode takes it away: the call counts once at the most.
                took = await deleteChildSession(client, session, undefined, directory).then(
                    () => whole ?? figure,
                    (error) => void cleanupFailures.push(`delete: ${describeFailure(error)}`),
                );
            }
            project.inFlight -= 1;
            state.inFlight -= 1;
            // Projects that were all busy at admission become evictable only now.
            evictIdleProjects(client);
            // The totals hear of it behind the cleanup, and a failure of theirs is none of the reading's.
            try {
                if (took && sessionId !== undefined) onFigure?.(sessionId, took);
            } catch (error) {
                cleanupFailures.push(`totals: ${describeFailure(error)}`);
            }
            // Cleanup failures never change the capture outcome; the answer is already final.
            if (cleanupFailures.length > 0)
                log.warn("[eidnara] native memory capture cleanup incomplete", cleanupFailures);
            // An answer that is there does not wait for it.
            if (project.retired && project.inFlight === 0) void evictProject(client, project);
        }
        if (failure) throw failure;
        if (!answer) throw new NativeCaptureError("model_failed");
        return answer;
    };
}
