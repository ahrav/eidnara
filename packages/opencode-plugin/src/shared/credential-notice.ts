import { isCompactionEnabled } from "../config/agent-disable";
import { normalizeSummarizerChain } from "../config/fold-authority";
import { type AskedModelsConfig, activeReviewer, askedModels } from "./asked-models";
import { getHarness, type HarnessId } from "./harness";
import { piModelRefToCanonical } from "./harness-provider-map";
import { MODEL_EXECUTION_PROVIDERS } from "./host-client/credential-fingerprint";
import type { RouteAnswer } from "./host-client/route-answer";
import type { CredentialDifference, ModelExecutionProvider } from "./host-client/types";
import { type ConnectionOrigin, resolveConnectionOrigin } from "./host-lifecycle/ownership";
import { memoryAutoCaptureEnabled } from "./memory-capture";
import {
    credentialName,
    keylessCause,
    keylessRemedy,
    type MovedAddresses,
    movedCause,
    movedRemedy,
    NO_KEY,
    NOT_TOLD,
    TYPE_COMPACT,
    UNKNOWN_ADDRESS,
    type UnservedAddresses,
    unservedAddresses,
} from "./moved-address";
import { FOLD_HISTORY, runnerNotice, type Withheld } from "./runner-notice";

type NoticeConfig = Parameters<typeof isCompactionEnabled>[0] &
    Parameters<typeof memoryAutoCaptureEnabled>[0] &
    AskedModelsConfig;

const STOP_DAEMON = "Close every harness, run `eidnara daemon stop`, and start again.";
/** `eidnara daemon stop` ends the managed daemon and not the daemon that the user's `host.connection_file` names. */
const RESTART_NAMED_DAEMON =
    "Your host.connection_file names that daemon: restart it where it was started, with this " +
    "session's credentials, and start again.";

/** How a session stands to the daemon for a provider, with the case that neither has a credential for it. */
type Difference = CredentialDifference | "absent_on_both";

const hostName = (): string => (getHarness() === "pi" ? "Pi" : "OpenCode");

function cause(provider: ModelExecutionProvider, difference: Difference): string {
    const name = credentialName(provider);
    switch (difference) {
        case "absent_on_both":
            return keylessCause(provider, hostName());
        case "differs":
            // Those it was started with, or the first that a session of this harness showed it.
            return `Eidnara's daemon works with other credentials than the ${name} of this session`;
        case "absent_on_host":
            return `Eidnara's daemon was started without the ${name} that this session has`;
        case "absent_on_route":
            return `This session shows no ${name}, which Eidnara's daemon was started with`;
    }
}

function remedy(
    provider: ModelExecutionProvider,
    difference: Difference,
    origin: ConnectionOrigin,
): string {
    if (difference === "absent_on_both")
        return keylessRemedy(provider, hostName(), origin !== "managed-default");
    if (difference === "absent_on_route")
        return `Start again from an environment that sets the same ${credentialName(provider)}.`;
    return origin === "managed-default" ? STOP_DAEMON : RESTART_NAMED_DAEMON;
}

/** What a session goes without where its harness sends the calls of `provider` to `address`, and what helps. */
function movedNotice(
    provider: ModelExecutionProvider,
    address: string,
    lost: string,
    unfolded: boolean,
    origin: ConnectionOrigin,
): Notice {
    const isPi = getHarness() === "pi";
    const why = movedCause(provider, address);
    return {
        cause:
            unfolded && !isPi
                ? `This session is not compacted where setup turned OpenCode's own compaction off: ${why}, so ${lost}.`
                : `${why.replace(/^y/, "Y")}, so ${lost}.`,
        remedy: `${movedRemedy(provider, address, isPi, origin !== "managed-default")}.`,
        unfolded,
        isOfInstance: true,
    };
}

/**
 * `provider/model` references, by the provider that the daemon knows. Pi's own provider names are the daemon's in Pi
 * alone.
 */
function providersOf(models: readonly string[]): string[] {
    const canonical = getHarness() === "pi" ? piModelRefToCanonical : (model: string) => model;
    return models.map((model) => canonical(model).split("/", 1)[0] as string);
}

/** What the daemon's own model calls do for a session. */
export function daemonJobs(config: NoticeConfig): string[] {
    const sorts = normalizeSummarizerChain(config.history_summarizer).length > 0;
    return [
        ...(isCompactionEnabled(config) ? [FOLD_HISTORY] : []),
        ...(memoryAutoCaptureEnabled(config) && sorts ? ["sort memories"] : []),
    ];
}

/**
 * What a session goes without where its credentials for `provider` are not the daemon's; `undefined` where that is
 * nothing. Every model of the summarizer chain folds, and the first one sorts. Where neither side has a credential for
 * the first one's provider, the chain ends there, and the session has nothing of either. A session whose credential differs
 * leaves no message to be learned from, since another session's harness could take it: that holds for each provider
 * that the daemon's configuration asks, as `DaemonConfig::asks_under_other_keys` lists them, and for each one while the
 * chain names no model. Where the daemon has none at all, its own calls fail and the session keeps its capture. The
 * memory reviewer gets nothing new of such a session either. The text says so only for a user who has capture off. A
 * daemon that has no runner (`runs` is false) makes no call of its own, whatever its credentials are.
 */
function loss(
    config: NoticeConfig,
    provider: ModelExecutionProvider,
    difference: Difference,
    runs: boolean,
): string | undefined {
    const captures = memoryAutoCaptureEnabled(config);
    if (difference === "absent_on_both") {
        const lacks = [
            ...(runs && isCompactionEnabled(config) ? ["gets no summaries"] : []),
            ...(runs && captures ? ["has no memories sorted"] : []),
        ];
        return lacks.length > 0 ? `this session ${lacks.join(" and ")}` : undefined;
    }
    const chain = providersOf(normalizeSummarizerChain(config.history_summarizer));
    const asked = new Set(providersOf(askedModels(config)));
    const kept = difference === "differs" && (chain.length === 0 || asked.has(provider));
    const reviews = activeReviewer(config) !== undefined && config.memory?.enabled !== false;
    const jobs = [
        ...(runs && isCompactionEnabled(config) && chain.includes(provider) ? [FOLD_HISTORY] : []),
        ...(runs && captures && difference !== "differs" && chain[0] === provider
            ? ["sort memories"]
            : []),
    ];
    const losses = [
        ...(jobs.length > 0 ? [`${provider} models cannot ${jobs.join(" or ")} for it`] : []),
        ...(kept && captures ? ["this session saves no memories by itself"] : []),
        ...(kept && !captures && reviews
            ? ["nothing new of this session is kept for the memory reviewer"]
            : []),
    ];
    return losses.length > 0 ? losses.join(", and ") : undefined;
}

/**
 * How the session whose route got `answer` stands to the daemon for the provider of the chain's first model. A refusal for
 * its credential ends the chain, also where the daemon has none: the text goes to no other provider for it.
 */
function firstDifference(
    chain: readonly string[],
    { credentialDifferences = {}, keyless = [] }: RouteAnswer,
): Difference | undefined {
    const first = MODEL_EXECUTION_PROVIDERS.find((provider) => provider === chain[0]);
    if (first === undefined) return undefined;
    return credentialDifferences[first] ?? (keyless.includes(first) ? "absent_on_both" : undefined);
}

/**
 * Whether no summary can come for a session whose route got `answer`: the daemon has no copy of the harness to run, or
 * refuses the first model of the chain for its credential.
 */
export function foldsNothing(config: NoticeConfig, answer: RouteAnswer): boolean {
    const chain = providersOf(normalizeSummarizerChain(config.history_summarizer));
    if (!isCompactionEnabled(config) || chain.length === 0) return false;
    return answer.harnessUnavailable !== undefined || firstDifference(chain, answer) !== undefined;
}

/**
 * What the daemon does not call for the session whose route got `answer`, for the status. It says of the first model's
 * provider what the notice says of it: that neither side has a key ({@link firstDifference}). So the status has it ahead
 * of the first try to summarize. The daemon goes by the user's file at once, and the route can outlast a change of the
 * list. So each read asks `named` (`namedForDaemon`), and says nothing of a key once the list that the daemon asks is not known.
 */
export function unservedByAnswer(
    config: NoticeConfig,
    answer: RouteAnswer,
    addresses: MovedAddresses | undefined,
    named: () => readonly string[] | undefined,
): () => UnservedAddresses {
    const unserved = unservedAddresses(addresses, answer.credentialDifferences);
    const chain = providersOf(normalizeSummarizerChain(config.history_summarizer));
    const isKeyless =
        isCompactionEnabled(config) &&
        answer.harnessUnavailable === undefined &&
        firstDifference(chain, answer) === "absent_on_both";
    if (unserved === UNKNOWN_ADDRESS || !isKeyless) return () => unserved;
    const keyless = { ...unserved, [chain[0] as string]: NO_KEY };
    return () => (named() === undefined ? unserved : keyless);
}

type Subject = ModelExecutionProvider | "runner";

interface Notice {
    readonly cause: string;
    readonly remedy: string;
    /** Whether nothing folds the session ({@link foldsNothing}), so that it can come to the end of its window. */
    readonly unfolded?: boolean;
    /** Whether it is about an address, which each instance of the plugin has by itself. */
    readonly isOfInstance?: true;
}

function noticeText(notices: Iterable<Notice>): string {
    const all = [...notices];
    const remedies = new Set(all.map(({ remedy }) => remedy));
    // Pi compacts by itself at the end of the window, unless its user has turned that off.
    const fills = getHarness() !== "pi" && all.some(({ unfolded }) => unfolded);
    return [...all.map(({ cause }) => cause), ...(fills ? [TYPE_COMPACT] : []), ...remedies].join(
        " ",
    );
}

/**
 * Notices about what a session goes without at the daemon that this process is connected to: one for each provider whose
 * credentials differ, and one where the daemon has no runner for this harness. Each is given once for a daemon, and one
 * about a provider once for a daemon and a list of summarizer models, since the list decides what is lost. A notice
 * waits until it has been shown to the user. Until then each answer to a route updates it. An answer of another daemon
 * removes it, and so does one that has no such reason, or by which the session loses nothing. `withheldRunner` says why
 * this process has no runner to offer, where it has none, and `runnerLeftOut` why the daemon took none from its start.
 * Each instance of the plugin has its own notices. The environment is the process's, so what it has to say is given once
 * for all instances that share `shownByProcess`.
 */
export function createRouteNotices(
    withheldRunner: (harness: HarnessId) => Withheld | undefined,
    runnerLeftOut: () => string | undefined = () => undefined,
    shownByProcess = new Set<string>(),
) {
    const shownByInstance = new Set<string>();
    const shownOf = ({ isOfInstance }: Notice) => (isOfInstance ? shownByInstance : shownByProcess);
    const waiting = new Map<Subject, Notice>();
    let daemon = "";
    let list = "";
    const key = (subject: Subject): string =>
        subject === "runner" ? `${daemon}:${subject}` : `${daemon}:${subject}:${list}`;
    return {
        /**
         * Takes the answer to a route and returns the text of the notices that are new, for the log. An
         * answer without a comparison leaves the waiting notices about that daemon as they are.
         */
        answered(
            config: NoticeConfig,
            answer: RouteAnswer,
            daemonId: Uint8Array | undefined,
            addresses: MovedAddresses = {},
        ): string | undefined {
            const { credentialDifferences, harnessUnavailable } = answer;
            const answering = Buffer.from(daemonId ?? []).toString("hex");
            if (answering !== daemon) waiting.clear();
            daemon = answering;
            list = normalizeSummarizerChain(config.history_summarizer).join(" ");
            const origin = resolveConnectionOrigin({
                connectionFile: config.host?.connection_file,
            });
            const added: Notice[] = [];
            const wait = (subject: Subject, notice: Notice): void => {
                if (shownOf(notice).has(key(subject))) return;
                if (waiting.get(subject)?.cause !== notice.cause) added.push(notice);
                waiting.set(subject, notice);
            };
            const told = () => (added.length === 0 ? undefined : noticeText(added));
            const jobs = daemonJobs(config);
            if (harnessUnavailable === undefined || jobs.length === 0) waiting.delete("runner");
            else if (!shownByProcess.has(key("runner"))) {
                const harness = getHarness();
                const why = { withheld: withheldRunner(harness), leftOut: runnerLeftOut() };
                wait("runner", runnerNotice(harness, jobs, why, origin));
            }
            if (credentialDifferences === undefined) return told();
            const chain = providersOf(normalizeSummarizerChain(config.history_summarizer));
            for (const provider of MODEL_EXECUTION_PROVIDERS) {
                const difference =
                    provider === chain[0]
                        ? firstDifference(chain, answer)
                        : credentialDifferences[provider];
                if (difference === undefined) {
                    waiting.delete(provider);
                    continue;
                }
                const runs = harnessUnavailable === undefined;
                const lost = loss(config, provider, difference, runs);
                const address = addresses[provider];
                // The next call asks the daemon again, and only its answer says whether the user has anything to do.
                if (lost === undefined || address === NOT_TOLD) {
                    waiting.delete(provider);
                    continue;
                }
                const unfolded = runs && chain.includes(provider) && foldsNothing(config, answer);
                if (address !== undefined) {
                    // Without a summarizer model nothing is summarized or learned from anyhow.
                    if (chain.length === 0) waiting.delete(provider);
                    else wait(provider, movedNotice(provider, address, lost, unfolded, origin));
                    continue;
                }
                wait(provider, {
                    cause: `${cause(provider, difference)}, so ${lost}.`,
                    remedy: remedy(provider, difference, origin),
                    unfolded,
                });
            }
            return told();
        },
        /** Hands the waiting notices to `show` as one text, and answers whether it was shown. They keep waiting if not. */
        deliver(show: (notice: string) => boolean): boolean {
            for (const [subject, notice] of waiting)
                if (shownOf(notice).has(key(subject))) waiting.delete(subject);
            if (waiting.size === 0 || !show(noticeText(waiting.values()))) return false;
            for (const [subject, notice] of waiting) shownOf(notice).add(key(subject));
            waiting.clear();
            return true;
        },
    };
}
