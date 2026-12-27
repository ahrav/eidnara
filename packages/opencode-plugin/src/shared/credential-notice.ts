import { isCompactionEnabled } from "../config/agent-disable";
import { normalizeSummarizerChain } from "../config/fold-authority";
import { getHarness, type HarnessId } from "./harness";
import { piModelRefToCanonical } from "./harness-provider-map";
import { MODEL_EXECUTION_PROVIDERS } from "./host-client/credential-fingerprint";
import type { RouteAnswer } from "./host-client/route-answer";
import type { CredentialDifference, ModelExecutionProvider } from "./host-client/types";
import { type ConnectionOrigin, resolveConnectionOrigin } from "./host-lifecycle/ownership";
import { memoryAutoCaptureEnabled } from "./memory-capture";
import { type MovedAddresses, movedCause, movedRemedy, TYPE_COMPACT } from "./moved-address";
import { FOLD_HISTORY, runnerNotice, type Withheld } from "./runner-notice";

type NoticeConfig = Parameters<typeof isCompactionEnabled>[0] &
    Parameters<typeof memoryAutoCaptureEnabled>[0] & {
        host?: { connection_file?: string };
        memory?: { statement_reading?: { enabled?: boolean; model?: string } };
        memory_reviewer?: {
            enabled?: boolean;
            model?: string;
            stage1_model?: string;
            classifier?: string;
        };
    };

const CREDENTIALS: Readonly<Record<ModelExecutionProvider, string>> = {
    anthropic: "ANTHROPIC_API_KEY",
    google: "GEMINI_API_KEY",
    openai: "OPENAI_API_KEY",
    "amazon-bedrock": "AWS credentials",
};

const STOP_DAEMON = "Close every harness, run `eidnara daemon stop`, and start again.";
/** `eidnara daemon stop` ends the managed daemon and not the daemon that the user's `host.connection_file` names. */
const RESTART_NAMED_DAEMON =
    "Your host.connection_file names that daemon: restart it where it was started, with this " +
    "session's credentials, and start again.";

function cause(provider: ModelExecutionProvider, difference: CredentialDifference): string {
    const name = CREDENTIALS[provider];
    switch (difference) {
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
    difference: CredentialDifference,
    origin: ConnectionOrigin,
): string {
    if (difference === "absent_on_route")
        return `Start again from an environment that sets the same ${CREDENTIALS[provider]}.`;
    return origin === "managed-default" ? STOP_DAEMON : RESTART_NAMED_DAEMON;
}

/** What a session goes without where its harness sends the calls of `provider` to `address`, and what helps. */
function movedNotice(
    provider: ModelExecutionProvider,
    address: string,
    lost: string,
    folds: boolean,
): Notice {
    const isPi = getHarness() === "pi";
    const why = movedCause(provider, address);
    return {
        cause:
            folds && !isPi
                ? `This session is not compacted where \`eidnara setup\` turned OpenCode's own compaction off: ${why}, so ${lost}.`
                : `${why.replace(/^y/, "Y")}, so ${lost}.`,
        remedy: `${movedRemedy(provider, isPi)}.`,
        folds,
        isOfInstance: true,
    };
}

/**
 * `provider/model` references, by the provider that the daemon knows. It takes the spaces around one off, and an empty
 * one names nothing. Pi's own provider names are the daemon's in Pi alone.
 */
function providersOf(models: readonly (string | undefined)[]): string[] {
    const canonical = getHarness() === "pi" ? piModelRefToCanonical : (model: string) => model;
    return models.flatMap((written) => {
        const model = written?.trim();
        return model ? [canonical(model).split("/", 1)[0] as string] : [];
    });
}

/** What the daemon's own model calls do for a session. */
function daemonJobs(config: NoticeConfig): string[] {
    const sorts = normalizeSummarizerChain(config.history_summarizer).length > 0;
    return [
        ...(isCompactionEnabled(config) ? [FOLD_HISTORY] : []),
        ...(memoryAutoCaptureEnabled(config) && sorts ? ["sort memories"] : []),
    ];
}

/**
 * What a session goes without where its credentials for `provider` are not the daemon's; `undefined` where that is
 * nothing. Every model of the summarizer chain folds, and the first one sorts. A session whose credential differs
 * leaves no message to be learned from, since another session's harness could take it: that holds for each provider
 * that the daemon's configuration asks, as `DaemonConfig::asks_under_other_keys` lists them, and for each one while the
 * chain names no model. Where the daemon has none at all, its own calls fail and the session keeps its capture. The
 * memory reviewer gets nothing new of such a session either. The text says so only for a user who has capture off. A
 * daemon that has no runner (`runs` is false) makes no call of its own, whatever its credentials are.
 */
function loss(
    config: NoticeConfig,
    provider: ModelExecutionProvider,
    difference: CredentialDifference,
    runs: boolean,
): string | undefined {
    const captures = memoryAutoCaptureEnabled(config);
    const chain = providersOf(normalizeSummarizerChain(config.history_summarizer));
    const reading = config.memory?.statement_reading;
    const reviewer = config.memory_reviewer;
    const asked = new Set([
        ...chain,
        ...providersOf([reading?.enabled ? reading.model : undefined]),
        ...providersOf(
            reviewer?.enabled ? [reviewer.model, reviewer.stage1_model, reviewer.classifier] : [],
        ),
    ]);
    const kept = difference === "differs" && (chain.length === 0 || asked.has(provider));
    const reviews = reviewer?.enabled === true && config.memory?.enabled !== false;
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

type Subject = ModelExecutionProvider | "runner";

interface Notice {
    readonly cause: string;
    readonly remedy: string;
    /** Whether the session loses the folds of a provider in its chain, so that it can come to the end of its window. */
    readonly folds?: boolean;
    /** Whether it is about an address, which each instance of the plugin has by itself. */
    readonly isOfInstance?: true;
}

function noticeText(notices: Iterable<Notice>): string {
    const all = [...notices];
    const remedies = new Set(all.map(({ remedy }) => remedy));
    // Pi compacts by itself at the end of the window, unless its user has turned that off.
    const fills = getHarness() !== "pi" && all.some(({ folds }) => folds);
    return [...all.map(({ cause }) => cause), ...(fills ? [TYPE_COMPACT] : []), ...remedies].join(
        " ",
    );
}

/**
 * Notices about what a session goes without at the daemon that this process is connected to: one for each provider whose
 * credentials differ, and one where the daemon has no runner for this harness. Each is given once for a daemon. A notice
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
    const key = (subject: Subject): string => `${daemon}:${subject}`;
    return {
        /**
         * Takes the answer to a route and returns the text of the notices that are new, for the log. An
         * answer without a comparison leaves the waiting notices about that daemon as they are.
         */
        answered(
            config: NoticeConfig,
            { credentialDifferences, harnessUnavailable }: RouteAnswer,
            daemonId: Uint8Array | undefined,
            addresses: MovedAddresses = {},
        ): string | undefined {
            const answering = Buffer.from(daemonId ?? []).toString("hex");
            if (answering !== daemon) waiting.clear();
            daemon = answering;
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
            for (const provider of MODEL_EXECUTION_PROVIDERS) {
                const difference = credentialDifferences[provider];
                if (difference === undefined) {
                    waiting.delete(provider);
                    continue;
                }
                const runs = harnessUnavailable === undefined;
                const lost = loss(config, provider, difference, runs);
                const address = addresses[provider];
                if (lost === undefined) {
                    waiting.delete(provider);
                    continue;
                }
                const chain = normalizeSummarizerChain(config.history_summarizer);
                const folds =
                    runs && isCompactionEnabled(config) && providersOf(chain).includes(provider);
                if (address !== undefined) {
                    // Without a summarizer model nothing is summarized or learned from anyhow.
                    if (chain.length === 0) waiting.delete(provider);
                    else wait(provider, movedNotice(provider, address, lost, folds));
                    continue;
                }
                wait(provider, {
                    cause: `${cause(provider, difference)}, so ${lost}.`,
                    remedy: remedy(provider, difference, origin),
                    folds,
                });
            }
            return told();
        },
        /** Hands the waiting notices to `show` as one text. They keep waiting if `show` answers false or throws. */
        deliver(show: (notice: string) => boolean): void {
            for (const [subject, notice] of waiting)
                if (shownOf(notice).has(key(subject))) waiting.delete(subject);
            if (waiting.size === 0 || !show(noticeText(waiting.values()))) return;
            for (const [subject, notice] of waiting) shownOf(notice).add(key(subject));
            waiting.clear();
        },
    };
}
