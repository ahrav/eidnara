import { isCompactionEnabled } from "../config/agent-disable";
import { normalizeSummarizerChain } from "../config/fold-authority";
import { getHarness, type HarnessId } from "./harness";
import { piModelRefToCanonical } from "./harness-provider-map";
import { MODEL_EXECUTION_PROVIDERS } from "./host-client/credential-fingerprint";
import type { RouteAnswer } from "./host-client/route-answer";
import type { CredentialDifference, ModelExecutionProvider } from "./host-client/types";
import { type ConnectionOrigin, resolveConnectionOrigin } from "./host-lifecycle/ownership";
import { memoryAutoCaptureEnabled } from "./memory-capture";
import { FOLD_HISTORY, runnerNotice, type Withheld } from "./runner-notice";

type NoticeConfig = Parameters<typeof isCompactionEnabled>[0] &
    Parameters<typeof memoryAutoCaptureEnabled>[0] & { host?: { connection_file?: string } };

const CREDENTIALS: Readonly<Record<ModelExecutionProvider, { name: string; other: string }>> = {
    anthropic: { name: "ANTHROPIC_API_KEY", other: "another ANTHROPIC_API_KEY" },
    google: { name: "GEMINI_API_KEY", other: "another GEMINI_API_KEY" },
    openai: { name: "OPENAI_API_KEY", other: "another OPENAI_API_KEY" },
    "amazon-bedrock": { name: "AWS credentials", other: "other AWS credentials" },
};

const STOP_DAEMON = "Close every harness, run `eidnara daemon stop`, and start again.";
/** `eidnara daemon stop` ends the managed daemon and not the daemon that the user's `host.connection_file` names. */
const RESTART_NAMED_DAEMON =
    "Your host.connection_file names that daemon: restart it where it was started, with this " +
    "session's credentials, and start again.";

function cause(provider: ModelExecutionProvider, difference: CredentialDifference): string {
    const { name, other } = CREDENTIALS[provider];
    switch (difference) {
        case "differs":
            return `Eidnara's daemon was started with ${other} than this session has`;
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
        return `Start again from an environment that sets the same ${CREDENTIALS[provider].name}.`;
    return origin === "managed-default" ? STOP_DAEMON : RESTART_NAMED_DAEMON;
}

/** `provider/model` references, by the provider that the daemon knows. Pi's own provider names are the daemon's in Pi alone. */
function providersOf(models: readonly string[]): string[] {
    const canonical = getHarness() === "pi" ? piModelRefToCanonical : (model: string) => model;
    return models.map((model) => canonical(model).split("/", 1)[0] as string);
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
 * What the models of `provider` do not do for a session whose credentials are not the daemon's; `undefined` where that is
 * nothing. Every model of the summarizer chain folds, and the first one sorts. The memory reviewer's models are not
 * among them, since the daemon calls those for no session. A daemon that has no runner (`runs` is false) makes no call of
 * its own, whatever its credentials are.
 */
function loss(
    config: NoticeConfig,
    provider: ModelExecutionProvider,
    runs: boolean,
): string | undefined {
    const chain = providersOf(normalizeSummarizerChain(config.history_summarizer));
    const jobs = [
        ...(isCompactionEnabled(config) && chain.includes(provider) ? [FOLD_HISTORY] : []),
        ...(memoryAutoCaptureEnabled(config) && chain[0] === provider ? ["sort memories"] : []),
    ];
    return runs && jobs.length > 0
        ? `${provider} models cannot ${jobs.join(" or ")} for it`
        : undefined;
}

type Subject = ModelExecutionProvider | "runner";

interface Notice {
    readonly cause: string;
    readonly remedy: string;
}

function noticeText(notices: Iterable<Notice>): string {
    const all = [...notices];
    const remedies = new Set(all.map(({ remedy }) => remedy));
    return [...all.map(({ cause }) => cause), ...remedies].join(" ");
}

/**
 * Notices about what a session goes without at the daemon that this process is connected to: one for each provider whose
 * credentials differ, and one where the daemon has no runner for this harness. Each is given once for a daemon. A notice
 * waits until it has been shown to the user. Until then each answer to a route updates it. An answer of another daemon
 * removes it, and so does one that has no such reason, or by which the session loses nothing. `withheldRunner` says why
 * this process has no runner to offer, where it has none, and `runnerLeftOut` why the daemon took none from its start.
 */
export function createRouteNotices(
    withheldRunner: (harness: HarnessId) => Withheld | undefined,
    runnerLeftOut: () => string | undefined = () => undefined,
) {
    const shown = new Set<string>();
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
        ): string | undefined {
            const answering = Buffer.from(daemonId ?? []).toString("hex");
            if (answering !== daemon) waiting.clear();
            daemon = answering;
            const origin = resolveConnectionOrigin({
                connectionFile: config.host?.connection_file,
            });
            const added: Notice[] = [];
            const wait = (subject: Subject, notice: Notice): void => {
                if (shown.has(key(subject))) return;
                if (waiting.get(subject)?.cause !== notice.cause) added.push(notice);
                waiting.set(subject, notice);
            };
            const told = () => (added.length === 0 ? undefined : noticeText(added));
            const jobs = daemonJobs(config);
            if (harnessUnavailable === undefined || jobs.length === 0) waiting.delete("runner");
            else if (!shown.has(key("runner"))) {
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
                const lost = loss(config, provider, harnessUnavailable === undefined);
                if (lost === undefined) {
                    waiting.delete(provider);
                    continue;
                }
                wait(provider, {
                    cause: `${cause(provider, difference)}, so ${lost}.`,
                    remedy: remedy(provider, difference, origin),
                });
            }
            return told();
        },
        /** Hands the waiting notices to `show` as one text. They keep waiting if `show` answers false or throws. */
        deliver(show: (notice: string) => boolean): void {
            if (waiting.size === 0 || !show(noticeText(waiting.values()))) return;
            for (const subject of waiting.keys()) shown.add(key(subject));
            waiting.clear();
        },
    };
}
