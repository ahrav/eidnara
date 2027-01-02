import { createHash } from "node:crypto";
import { piModelRefToCanonical } from "./harness-provider-map";
import {
    keylessCause,
    keylessRemedy,
    type MovedAddresses,
    movedCause,
    movedRemedy,
    NO_KEY,
    NOT_TOLD,
    OTHER_LIBRARY,
    OTHER_THAN_FIRST,
    TYPE_COMPACT,
    UNKNOWN_ADDRESS,
    UNSTATED_ADDRESS,
    type UnservedAddresses,
} from "./moved-address";
import { isRecord } from "./record-type-guard";
import { CHOOSE_MODEL_ANSWER } from "./setup-answers";

export type SummarizerHost = "OpenCode" | "Pi";

/** Why the summarizer gives a session nothing: one line for a narrow place, and the whole with what the user can do. */
export interface SummarizerNotice {
    /** Absent where nothing failed and the user has nothing to do. */
    readonly short?: string;
    readonly text: string;
    /** `text` for a place that cannot scroll: what to do for the first model alone, and one short phrase for each other. */
    readonly first: string;
    /** Whether the daemon asks no model for the session, whatever the last try gave, if there was one. */
    readonly unasked?: true;
}

/** The configured models that Pi does not have, each with the model Pi would have used in its place. */
export interface RefusedModels {
    readonly models: readonly { readonly named: string; readonly taken: string }[];
    /** Whether the summarizer has no model besides these. */
    readonly summarizerStopped: boolean;
}

interface Failure {
    /** The configured `provider/model`. */
    readonly model: string;
    readonly cause: string;
    /** Whether the provider's content filter ended the answer. */
    readonly content_filter?: boolean;
    /** Whether the request was over the host's bound, so that no model was asked. */
    readonly over_host_bound?: boolean;
    /** The limit in milliseconds that OpenCode sets on a whole request to the provider, where the wait ended at it. */
    readonly harness_limit_ms?: number;
}

/** A run of the model chain with this digest that gave no summary: each model by its place, from 1, and why. */
export interface FailedRun {
    readonly model_chain_digest: string;
    readonly models: readonly { readonly position: number; readonly cause: string }[];
}

/** `summarizer_failures` in `host.status`: the last failed run under each harness that no summary has followed. */
export type FailedRuns = Readonly<Partial<Record<"opencode" | "pi", FailedRun>>>;

/** The environment variables that a provider's credential is read from, by its name in a `provider/model`. */
const KEY_VARIABLES: Readonly<Record<string, string>> = {
    anthropic: "`ANTHROPIC_API_KEY`",
    google: "`GEMINI_API_KEY`",
    "google-antigravity": "`GEMINI_API_KEY`",
    openai: "`OPENAI_API_KEY`",
    "amazon-bedrock":
        "`AWS_PROFILE`, or `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY` and `AWS_REGION`,",
};

const RESTART = ", close every harness, run `eidnara daemon stop`, and start again";
const SETUP = "`eidnara setup`";
/** The providers whose models the daemon itself calls. */
export const CALLED_PROVIDERS = "Anthropic, OpenAI, Google and Amazon Bedrock";
const OTHER_MODEL = `Or choose another model with ${SETUP}.`;
const FIRST_MODEL =
    "Or put a model first whose provider the daemon has a key for, which then gets the session's text. A later one " +
    "does not step in.";
const TRIES_AGAIN = "Eidnara tries again by itself";
const TRIES_SHORTER = `${TRIES_AGAIN}, with a shorter part where it can`;
const GAVE_WAY =
    "The last try to summarize this session gave way to a newer request before it asked a model, so nothing failed. " +
    "The next request can start it again, and after three such tries in a row one goes on.";

/** What the daemon runs for its calls and how a user brings it. OpenCode's terminal has no lock, so a test holds them to it. */
export const RUNS: Readonly<Record<SummarizerHost, { release: string; install: string }>> = {
    OpenCode: {
        release: "OpenCode 1.19.6",
        install: "install it with `npm install -g opencode-ai@1.19.6`",
    },
    Pi: {
        release: "Pi 1.10.0, 1.11.0 or 1.12.0 under Node.js 24.24.0",
        install: "run `eidnara setup --harness pi`, which can fetch both",
    },
};

interface Words {
    readonly short: (model: string) => string;
    readonly fact: (model: string, host: SummarizerHost) => string;
    /** What the user can do, without the last period. */
    readonly step: (host: SummarizerHost, variable: string) => string;
    /** Whether the daemon has to start anew behind the step. */
    readonly restart?: true;
    /** Whether another model is a way out, and one that stands behind this one in the chain only once it is `first`. */
    readonly otherModel: boolean | "first";
}

const UNKNOWN_CAUSE: Words = {
    short: (model) => `the call to ${model} failed`,
    fact: (model) => `The call to ${model} failed.`,
    step: () => "The daemon log has the reason",
    otherModel: false,
};

/** By the causes that the daemon names in `model_failures` of `session.status`. */
const WORDS: Readonly<Record<string, Words>> = {
    credential_missing: {
        short: (model) => `no credential for ${model}`,
        fact: (model, host) =>
            `The daemon could not call ${model}: it has no credential for the provider, or another one than this session, or this session did not call the provider at its own address. A login of ${host} does not serve for summaries.`,
        step: (host, variable) => `Set ${variable} in the environment that ${host} starts from`,
        restart: true,
        otherModel: "first",
    },
    credential_refused: {
        short: (model) => `the call to ${model} was not authorized`,
        fact: (model) =>
            `The call to ${model} was not authorized: the provider does not accept the credential, or gives it no access to this model.`,
        step: (_host, variable) =>
            `Give the credential access to the model, or put ${variable} right`,
        restart: true,
        otherModel: true,
    },
    aws_login: {
        short: (model) => `the AWS login for ${model} has ended`,
        fact: (model) => `The AWS login that ${model} is called with has ended.`,
        step: () => "Run `aws sso login`; the daemon reads the new credentials by itself",
        otherModel: true,
    },
    aws_credentials: {
        short: (model) => `no AWS credentials for ${model}`,
        fact: (model) => `The daemon got no AWS credentials for ${model} from your profile.`,
        step: () => `${TRIES_AGAIN}. If this stays, correct the profile or the proxy setting`,
        restart: true,
        otherModel: true,
    },
    provider_unsupported: {
        short: (model) => `the provider of ${model} is not supported`,
        fact: (model) =>
            `Eidnara cannot call the provider of ${model}. It calls ${CALLED_PROVIDERS}.`,
        // Setup writes the first model alone.
        step: () =>
            `Choose a model of one of these with ${SETUP}. If history_summarizer.fallback_models names this one, take it out of there by hand`,
        otherModel: false,
    },
    unavailable: {
        short: (model) => `${model} does not answer`,
        fact: (model) =>
            `The provider of ${model} could not be reached, gave no answer in time, was busy, or is over a limit of your account.`,
        step: () => TRIES_AGAIN,
        otherModel: true,
    },
    refused: {
        short: (model) => `the call to ${model} was refused`,
        fact: (model) =>
            `The call to ${model} was refused, and so is each further one until the cause is gone.`,
        step: () =>
            "Check the model's name in eidnara.jsonc, which is written `provider/model`, that your account has access to it, and that it has credit left and is under its spending limit",
        otherModel: true,
    },
    harness_unavailable: {
        short: (model) => `the daemon could not call ${model}`,
        fact: (model, host) =>
            `The daemon could not call ${model}. It runs ${RUNS[host].release} alone for that, and can lack a verified copy, or a slow disk kept it from verifying one in time.`,
        step: (host) =>
            `${TRIES_AGAIN}. If this stays, ${RUNS[host].install}, and open ${host} again`,
        otherModel: false,
    },
    too_long: {
        short: (model) => `the request was too long for ${model}`,
        fact: (model) =>
            `The part of the history to summarize was longer than ${model} takes, or than the 512 KiB that Eidnara sends in one request.`,
        step: () => `${TRIES_SHORTER}. If this stays, choose a model that takes more with ${SETUP}`,
        otherModel: false,
    },
    unusable_answer: {
        short: (model) => `${model} gives no usable summary`,
        fact: (model) =>
            `${model} gave no summary that Eidnara could use: its answer did not pass the check, or the provider ended it, as a content filter does.`,
        step: () => TRIES_AGAIN,
        otherModel: true,
    },
    unknown: UNKNOWN_CAUSE,
};

const FILTERED: Words = {
    short: (model) => `the content filter of ${model} stopped it`,
    fact: (model) =>
        `The content filter of the provider of ${model} ended the summary of one part of this session.`,
    step: () => TRIES_SHORTER,
    otherModel: true,
};
const OVER_HOST_BOUND: Words = {
    short: () => "one part of the session is over 512 KiB",
    fact: (model) =>
        `One part of this session is over the 512 KiB that Eidnara sends in one request, so ${model} was not asked.`,
    step: () => TRIES_SHORTER,
    otherModel: false,
};
/** The wait for a model ended at `ms`, which OpenCode's configuration gives a whole request to the model's provider. */
const limited = (ms: number): Words => ({
    short: (model) => `${model} gave no answer within OpenCode's limit of ${ms} ms`,
    fact: (model) =>
        `${model} gave no answer within the ${ms} ms that \`options.timeout\` of its provider in OpenCode's configuration gives a whole request, so Eidnara stopped waiting and asked for the call to be cancelled. The provider can bill such a call, and its summary is lost.`,
    step: () =>
        `${TRIES_SHORTER}. To give a summary more time, raise that limit or take it out, and start OpenCode again; it holds for every model of that provider`,
    otherModel: true,
});
/** `ms` where it is a limit as the daemon reports one, whole milliseconds under its own ten minutes, and else nothing. */
const limitOf = (ms: unknown): number | undefined =>
    Number.isSafeInteger(ms) && 0 < Number(ms) && Number(ms) < 600_000 ? Number(ms) : undefined;

/**
 * Shown once in a session of which eight runs of the summarizer in a row gave no summary, whatever the cause was. The
 * status names it.
 */
export const KEEPS_FAILING_NOTICE =
    "Eidnara got no summary of this session in its last eight tries. It tries again by itself. Without a summary the " +
    "conversation grows up to the model's limit. /eidnara-status says why the last try failed and what helps.";

/** The same in a terminal of OpenCode that can show another session. */
export const KEEPS_FAILING_ELSEWHERE_NOTICE =
    "Eidnara got no summary of one of your sessions in its last eight tries. It tries again by itself. Without a summary " +
    "the conversation grows up to the model's limit. /eidnara-status in that session says why the last try failed and what helps.";

/** A model that Pi calls on a ChatGPT login. The daemon's calls run apart from the user's logins, so no key and no login helps it under this name. */
const CODEX: Pick<Words, "short" | "fact" | "otherModel"> = {
    short: (model) => `no ChatGPT login for ${model}`,
    fact: (model) =>
        `Pi calls ${model} on a ChatGPT login, and the daemon's calls have no login of yours.`,
    otherModel: true,
};
const CODEX_WORDS: Readonly<Record<string, Words>> = {
    credential_missing: {
        ...CODEX,
        step: (host) =>
            `Write the model as \`openai/...\` in eidnara.jsonc, set \`OPENAI_API_KEY\` in the environment that ${host} starts from`,
        restart: true,
    },
    credential_refused: {
        ...CODEX,
        step: () =>
            "Write the model as `openai/...` in eidnara.jsonc to have it called with `OPENAI_API_KEY`",
    },
};

/** Every cause that the daemon names. */
export const FAILURE_CAUSES: readonly string[] = Object.keys(WORDS);

/** The value of `table` under `key`, where `key` is one of its own and not of every object. */
function own<T>(table: Readonly<Partial<Record<string, T>>>, key: string): T | undefined {
    return Object.hasOwn(table, key) ? table[key] : undefined;
}

function parseFailures(failures: unknown): Failure[] {
    if (!Array.isArray(failures)) return [];
    return failures.flatMap((failure: Partial<Failure> | null) =>
        typeof failure?.model === "string" && typeof failure.cause === "string"
            ? [
                  {
                      model: failure.model,
                      cause: failure.cause,
                      content_filter: failure.content_filter === true,
                      over_host_bound: failure.over_host_bound === true,
                      harness_limit_ms: limitOf(failure.harness_limit_ms),
                  },
              ]
            : [],
    );
}

/**
 * What keeps the session of `status`, a whole `session.status`, without summaries, by the models of its last failed
 * run: a provider that refused the key, else one that gave no answer. `undefined` where neither did.
 */
export function summaryOutage(
    status: Record<string, unknown> | undefined,
): "key_refused" | "no_answer" | undefined {
    const summarizer = status?.history_summarizer;
    const failures = parseFailures(isRecord(summarizer) ? summarizer.model_failures : undefined);
    const has = (cause: string) => failures.some((failure) => failure.cause === cause);
    if (has("credential_refused")) return "key_refused";
    // A wait that the user's own limit ended is no outage of the provider's, and the status names that limit.
    const isOut = (f: Failure) => f.cause === "unavailable" && f.harness_limit_ms === undefined;
    return failures.some(isOut) ? "no_answer" : undefined;
}

/** Whether `value` is an object with the members `keys` and no other. */
function hasExactly<K extends string>(value: unknown, ...keys: K[]): value is Record<K, unknown> {
    return (
        typeof value === "object" &&
        value !== null &&
        !Array.isArray(value) &&
        Object.keys(value).length === keys.length &&
        keys.every((key) => Object.hasOwn(value, key))
    );
}

const isFailedRun = (run: unknown): run is FailedRun =>
    hasExactly(run, "model_chain_digest", "models") &&
    typeof run.model_chain_digest === "string" &&
    /^[0-9a-f]{64}$/.test(run.model_chain_digest) &&
    Array.isArray(run.models) &&
    run.models.length > 0 &&
    run.models.length <= 4 &&
    run.models.every(
        (failure, at, all) =>
            hasExactly(failure, "position", "cause") &&
            Number.isSafeInteger(failure.position) &&
            // The places rise, so the first is 1 or more and none stands twice.
            Number(failure.position) > (at === 0 ? 0 : Number(all[at - 1].position)) &&
            typeof failure.cause === "string" &&
            own(WORDS, failure.cause) !== undefined,
    );

/**
 * The `summarizer_failures` of `host.status`, or `undefined` where it is absent or outside its closed shape: the
 * members, bounds and causes that the host itself lets through.
 */
export function parseFailedRuns(value: unknown): FailedRuns | undefined {
    if (typeof value !== "object" || value === null || Array.isArray(value)) return undefined;
    const runs = Object.entries(value);
    return runs.length > 0 &&
        runs.every(([of, run]) => (of === "opencode" || of === "pi") && isFailedRun(run))
        ? value
        : undefined;
}

/** A model that gave no summary, by the words that a text has for it. */
interface NamedFailure {
    readonly name: string;
    /** `name` inside a sentence. */
    readonly quoted: string;
    /** What holds the provider's credential. */
    readonly variable: string;
    readonly words: Words;
}

const wordsOf = (cause: string) => own(WORDS, cause) ?? UNKNOWN_CAUSE;

/**
 * Whether waiting does not end a failure of the last run in `status`, a whole `session.status`: the words on its cause
 * tell the user what to do, and not that Eidnara tries again by itself. Of a cause that nobody knows nothing is said.
 */
export function waitsForUser(status: unknown): boolean {
    return failuresOf(status).some(isForUser);
}

/** Whether each model that the last run asked failed so: no try gives a summary until the user has done something. */
export function isChainRefused(status: unknown): boolean {
    const failures = failuresOf(status);
    return failures.length > 0 && failures.every(isForUser);
}

const failuresOf = (status: unknown) =>
    parseFailures(Object(Object(status).history_summarizer).model_failures);

function isForUser({ cause }: Failure): boolean {
    const words = wordsOf(cause);
    return words !== UNKNOWN_CAUSE && !words.step("Pi", "").includes(TRIES_AGAIN);
}

/** A model's name for a sentence that holds it between backticks. */
const shownName = (model: string) => model.replace(/[\p{Cc}\p{Cf}`]/gu, " ").trim();

/**
 * The words for a model whose provider the harness calls at `address`. The daemon does not call it for the session, so
 * neither a copy of the harness nor another start helps, whatever cause the last try had.
 */
function movedWords(provider: string, address: string, isNamedDaemon: boolean): Words {
    if (address === NOT_TOLD) {
        const restart = isNamedDaemon
            ? "start the daemon that your host.connection_file names again where it was started"
            : "close every harness, run `eidnara daemon stop`, and start again";
        return {
            short: (model) => `the daemon has not said yet where it calls ${model}`,
            fact: (model) =>
                `Eidnara's daemon has not said yet at which address it calls ${provider}, so it does not call ${model} for this session.`,
            step: () => `Eidnara asks it again with each request. If this stays, ${restart}`,
            otherModel: false,
        };
    }
    const why = movedCause(provider, address);
    return {
        short: (model) =>
            address === OTHER_LIBRARY
                ? `OpenCode calls ${model} through another client library`
                : address === UNSTATED_ADDRESS || address === OTHER_THAN_FIRST
                  ? `the daemon does not call ${model} for this session`
                  : `the daemon does not call ${model} at your address`,
        fact: (model) => `${why}, so it does not call ${model}.`,
        step: (host) =>
            movedRemedy(provider, address, host === "Pi", isNamedDaemon) +
            (host === "Pi" ? "" : `. ${TYPE_COMPACT.slice(0, -1)}`),
        otherModel: false,
    };
}

function byName(
    { model, cause, content_filter, over_host_bound, harness_limit_ms: limit }: Failure,
    moved: MovedAddresses,
    host: SummarizerHost,
    isNamedDaemon = false,
): NamedFailure {
    const name = shownName(model);
    const called = (host === "Pi" ? piModelRefToCanonical(name) : name).split("/", 1)[0] ?? "";
    const address = own(moved, called);
    if (address !== undefined) {
        return {
            name,
            quoted: `\`${name}\``,
            variable: "the key",
            words: movedWords(called, address, isNamedDaemon),
        };
    }
    const provider = name.split("/", 1)[0] ?? "";
    const variable = own(KEY_VARIABLES, provider) ?? "the key";
    const codex = provider === "openai-codex" ? own(CODEX_WORDS, cause) : undefined;
    const told = over_host_bound ? OVER_HOST_BOUND : content_filter ? FILTERED : undefined;
    // The limit stands beside `unavailable` alone.
    const held = cause === "unavailable" && limit !== undefined ? limited(limit) : codex;
    return { name, quoted: `\`${name}\``, variable, words: told ?? held ?? wordsOf(cause) };
}

function byPlace(position: number, cause: string): NamedFailure {
    const model = position === 1 ? "the first model" : `model ${position}`;
    const name = `${model} of your summarizer's chain`;
    return { name, quoted: name, variable: "the key", words: wordsOf(cause) };
}

/**
 * What the user reads of `history_summarizer.model_failures` in `session.status`, or `undefined` where it is absent.
 * The daemon reports the failures of a session's last run until a model gives a usable answer or a pass reads another
 * model chain. The next try can be under way by then, so the text speaks of the last one. It leaves out each model of
 * `refused`, of which {@link refusedModelNotices} says more. A `gave_way` of `true` says that the last try asked no
 * model, so a failure beside it is of one before it. `moved` has the addresses that the harness calls providers at
 * and that the daemon has answered it does not call. While these are not known the daemon asks no model for the
 * session, whatever the last try gave, and neither does it where the first model's provider is there as {@link NO_KEY}.
 * `isNamedDaemon` says that `host.connection_file` names the daemon.
 */
export function summarizerNotice(
    status: unknown,
    host: SummarizerHost,
    refused?: RefusedModels,
    moved: UnservedAddresses = {},
    isNamedDaemon = false,
): SummarizerNotice | undefined {
    if (moved === UNKNOWN_ADDRESS) {
        const text =
            `${host} has not said yet at which address it calls each provider, so Eidnara's daemon calls no model for this ` +
            "session: it gets no summaries, and nothing that you type in it becomes a memory by itself. Eidnara asks again " +
            `with each request. If this stays, start ${host} again.`;
        return {
            short: `No summaries: ${host} has not named its providers yet`,
            text,
            first: text,
            unasked: true,
        };
    }
    const keyless = Object.keys(moved).find((provider) => moved[provider] === NO_KEY);
    if (keyless !== undefined) {
        const text = [
            `${keylessCause(keyless, host)}, so this session gets no summaries.`,
            ...(host === "Pi" ? [] : [TYPE_COMPACT]),
            keylessRemedy(keyless, host, isNamedDaemon),
        ].join(" ");
        const short = `No summaries: the daemon has no key for ${keyless}`;
        return { short, text, first: text, unasked: true };
    }
    const { model_failures, gave_way } =
        typeof status === "object" && status !== null
            ? (status as { model_failures?: unknown; gave_way?: unknown })
            : {};
    const asked = gave_way === true ? " that asked a model" : "";
    const failed = notice(
        parseFailures(model_failures)
            .filter(({ model }) => !refused?.models.some(({ named }) => named === model))
            .map((failure) => byName(failure, moved, host, isNamedDaemon)),
        host,
        `The last try to summarize this session${asked} failed.`,
    );
    if (gave_way !== true) return failed;
    if (failed === undefined) return { text: GAVE_WAY, first: GAVE_WAY };
    return {
        ...failed,
        text: `${failed.text} ${GAVE_WAY}`,
        first: `${failed.first} ${GAVE_WAY}`,
    };
}

export interface LastFailedRun {
    readonly models: FailedRun["models"];
    /** Whether the run was of the chain that the configuration has now, so that a place in it is that of the model. */
    readonly isConfiguredChain: boolean;
}

/** The last run under `host` that gave no summary; `undefined` where there is none, or where `chain` is empty. */
export function lastFailedRun(
    failed: FailedRuns | undefined,
    host: SummarizerHost,
    chain: readonly string[] | undefined,
): LastFailedRun | undefined {
    const run = failed?.[host === "Pi" ? "pi" : "opencode"];
    if (run === undefined || chain?.length === 0) return undefined;
    const digest = chain && createHash("sha256").update(JSON.stringify(chain)).digest("hex");
    return { models: run.models, isConfiguredChain: run.model_chain_digest === digest };
}

/**
 * What the user reads of each configured model that Pi does not have. Pi would take another model for
 * the name, which the daemon refuses, so the text gives that model's whole id: written into the
 * configuration, it is taken.
 */
export function refusedModelNotices(refused: RefusedModels): { named: string; text: string }[] {
    const until = refused.summarizerStopped
        ? " Until then this session gets no new summaries."
        : "";
    return refused.models.map(({ named, taken }) => ({
        named,
        text:
            `Pi has no model \`${shownName(named)}\`. It would use \`${shownName(taken)}\` instead, which is another model, ` +
            "so Eidnara did not send your text to it. To use that one, write the whole name in " +
            `eidnara.jsonc. \`eidnara setup\` shows the models Pi has behind \`${CHOOSE_MODEL_ANSWER}\`.` +
            until,
    }));
}

/**
 * What `eidnara doctor` says for `host` where the last run under it gave no summary. The daemon tells the models by their
 * place, and `chain`, the one that the doctor reads in the configuration, has their names where the run was of the same
 * chain. After an edit it is another, and a name from it could send the user to the wrong key. It is `undefined` where
 * the configuration cannot be read, and empty where it names no model: Eidnara summarizes nothing then, and nothing is
 * said. The doctor runs beside the harness and cannot ask it for its addresses. So it names one that was moved as a
 * possible cause where the daemon refused the credential, and the command that knows.
 */
export function summarizerDoctorText(
    failed: FailedRuns | undefined,
    host: SummarizerHost,
    chain: readonly string[] | undefined,
): string | undefined {
    const run = lastFailedRun(failed, host, chain);
    if (run === undefined) return undefined;
    const names = chain !== undefined && run.isConfiguredChain ? chain : [];
    const lead = `The last try to summarize a session of ${host} failed.`;
    const unnamed =
        chain === undefined
            ? "Your configuration cannot be read, so its models are not named here."
            : "That run had another model chain than your configuration has now, so its models are not named here.";
    const text = notice(
        run.models.map(({ position, cause }) => {
            const model = names[position - 1];
            return model === undefined
                ? byPlace(position, cause)
                : byName({ model, cause }, {}, host);
        }),
        host,
        names === chain ? lead : `${lead} ${unnamed}`,
    )?.text;
    const has = (named: string) => run.models.some(({ cause }) => cause === named);
    // The cause of a session with another credential, or another address, than the daemon's.
    const moved = has("credential_missing")
        ? `${text} Or ${host} calls that provider at an address that you moved, which the daemon does not use: \`/eidnara-status\` in that session names it then.`
        : text;
    // The daemon's report has the cause alone, and a call that a limit of the user's ended gave no answer in time.
    return host === "OpenCode" && has("unavailable")
        ? `${moved} Or Eidnara stopped waiting at a limit of your own, \`options.timeout\` of that provider in OpenCode's configuration: \`/eidnara-status\` in that session names it then.`
        : moved;
}

/** What the user can do about `failures`, each sentence once and the restart behind the last step that needs it. */
function stepsFor(failures: readonly NamedFailure[], host: SummarizerHost): string[] {
    const steps = failures.map(({ variable, words }) => ({
        text: words.step(host, variable),
        restart: words.restart === true,
    }));
    // That Eidnara tries again is said once: by the first step that goes on behind it, and in the longer form if one has it.
    const opening = (text: string) =>
        [TRIES_SHORTER, TRIES_AGAIN].find((words) => text.startsWith(words)) ?? "";
    const openings = steps.map(({ text }) => opening(text));
    const again = openings.includes(TRIES_SHORTER) ? TRIES_SHORTER : TRIES_AGAIN;
    const goesOn = steps.findIndex(({ text }, at) => openings[at] !== "" && text !== openings[at]);
    const teller = goesOn < 0 ? openings.findIndex((words) => words !== "") : goesOn;
    const rests = steps.map(({ text }, at) => text.slice(openings[at]?.length));
    const isFirst = (at: number) => at === teller || rests.indexOf(rests[at] ?? "") === at;
    const said = steps
        .map((step, at) => {
            const rest = rests[at] ?? "";
            if (openings[at] === "") return step;
            return { ...step, text: at === teller ? again + rest : rest.replace(/^\. /, "") };
        })
        .filter(({ text }, at) => text !== "" && isFirst(at));
    const lastRestart = said.filter(({ restart }) => restart).at(-1);
    const sentences = said.map((step) => `${step.text}${step === lastRestart ? RESTART : ""}.`);
    if (failures.some(({ words }) => words.otherModel === "first"))
        return [...sentences, FIRST_MODEL];
    const offers = failures.some(({ words }) => words.otherModel);
    return offers && !sentences.some((sentence) => sentence.includes(SETUP))
        ? [...sentences, OTHER_MODEL]
        : sentences;
}

function notice(
    failures: readonly NamedFailure[],
    host: SummarizerHost,
    lead: string,
): SummarizerNotice | undefined {
    const [first] = failures;
    if (first === undefined) return undefined;
    const others = failures.slice(1).map(({ name, words }) => words.short(name));
    const tell = (told: readonly NamedFailure[]) =>
        [
            lead,
            ...told
                .map(({ quoted, words }) => words.fact(quoted, host))
                .map((fact) => fact.charAt(0).toUpperCase() + fact.slice(1)),
            ...stepsFor(told, host),
        ].join(" ");
    return {
        short: `Last summary failed: ${first.words.short(first.name)}`,
        text: tell(failures),
        first: `${tell([first])}${others.length === 0 ? "" : ` Also: ${others.join("; ")}.`}`,
    };
}
