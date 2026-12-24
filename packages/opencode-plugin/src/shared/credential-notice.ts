import { isCompactionEnabled } from "../config/agent-disable";
import { normalizeSummarizerChain } from "../config/fold-authority";
import { piModelRefToCanonical } from "./harness-provider-map";
import { MODEL_EXECUTION_PROVIDERS } from "./host-client/credential-fingerprint";
import type {
    CredentialDifference,
    CredentialDifferences,
    ModelExecutionProvider,
} from "./host-client/types";
import { type ConnectionOrigin, resolveConnectionOrigin } from "./host-lifecycle/ownership";
import { memoryAutoCaptureEnabled } from "./memory-capture";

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

/**
 * The work that each provider's models do for a session, and only with that session's own credentials:
 * every model of the summarizer chain folds, and the first one sorts. The memory reviewer's models are
 * not among them, since the daemon calls those for no session.
 */
function sessionWork(config: NoticeConfig): Map<string, string> {
    const folds = isCompactionEnabled(config);
    const sorts = memoryAutoCaptureEnabled(config);
    const work = new Map<string, string>();
    normalizeSummarizerChain(config.history_summarizer).forEach((model, index) => {
        // The daemon reads Pi's own provider names as these too.
        const provider = piModelRefToCanonical(model).split("/", 1)[0] as string;
        const jobs = [
            ...(folds ? ["fold history"] : []),
            ...(sorts && index === 0 ? ["sort memories"] : []),
        ];
        if (jobs.length > 0 && !work.has(provider)) work.set(provider, jobs.join(" or "));
    });
    return work;
}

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
 * Notices about the credentials of the daemon that this process is connected to, one for each provider
 * and daemon. A notice waits until it has been shown to the user. Until then each answer to a route
 * updates the notice, and an answer of another daemon, or one in which the provider's credentials
 * are the same, removes it.
 */
export function createCredentialNotices() {
    const shown = new Set<string>();
    const waiting = new Map<ModelExecutionProvider, Notice>();
    let daemon = "";
    const key = (provider: ModelExecutionProvider): string => `${daemon}:${provider}`;
    return {
        /**
         * Takes the answer to a route and returns the text of the notices that are new, for the log. An
         * answer without a comparison leaves the waiting notices about that daemon as they are.
         */
        answered(
            config: NoticeConfig,
            differences: CredentialDifferences | undefined,
            daemonId: Uint8Array | undefined,
        ): string | undefined {
            const answering = Buffer.from(daemonId ?? []).toString("hex");
            if (answering !== daemon) waiting.clear();
            daemon = answering;
            if (differences === undefined) return undefined;
            const work = sessionWork(config);
            const origin = resolveConnectionOrigin({
                connectionFile: config.host?.connection_file,
            });
            const added: Notice[] = [];
            for (const provider of MODEL_EXECUTION_PROVIDERS) {
                const difference = differences[provider];
                const jobs = work.get(provider);
                if (difference === undefined) waiting.delete(provider);
                if (difference === undefined || jobs === undefined || shown.has(key(provider)))
                    continue;
                const notice = {
                    cause: `${cause(provider, difference)}, so ${provider} models cannot ${jobs} for it.`,
                    remedy: remedy(provider, difference, origin),
                };
                if (waiting.get(provider)?.cause !== notice.cause) added.push(notice);
                waiting.set(provider, notice);
            }
            return added.length === 0 ? undefined : noticeText(added);
        },
        /** Hands the waiting notices to `show` as one text. They keep waiting if `show` answers false or throws. */
        deliver(show: (notice: string) => boolean): void {
            if (waiting.size === 0 || !show(noticeText(waiting.values()))) return;
            for (const provider of waiting.keys()) shown.add(key(provider));
            waiting.clear();
        },
    };
}
