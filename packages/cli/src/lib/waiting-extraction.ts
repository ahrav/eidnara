import type { ConfigAdmission, EidnaraPluginConfig } from "@eidnara/opencode/config";
import {
    emptyChainCause,
    normalizeSummarizerChain,
    SUMMARIZER_DISABLED,
} from "@eidnara/opencode/config/fold-authority";
import { daemonJobs } from "@eidnara/opencode/shared/credential-notice";
import {
    modelRefLookupOrder,
    piModelRefToCanonical,
} from "@eidnara/opencode/shared/harness-provider-map";
import {
    MODEL_EXECUTION_PROVIDERS,
    providerRowEntries,
} from "@eidnara/opencode/shared/host-client/credential-fingerprint";
import {
    isSummarizerTurnedOff,
    MESSAGES_WAIT_WHILE_OFF,
    memoryAutoCaptureEnabled,
    memoryExtractionNotice,
    WAITING_MESSAGES_EXPIRE,
} from "@eidnara/opencode/shared/memory-capture";
import { credentialName } from "@eidnara/opencode/shared/moved-address";
import { CHOOSE_MODEL_ANSWER } from "@eidnara/opencode/shared/setup-answers";
import { CALLED_PROVIDERS } from "@eidnara/opencode/shared/summarizer-failure";
import type { PromptIO } from "./prompts";

type Settings = Pick<EidnaraPluginConfig, "enabled" | "memory" | "history_summarizer" | "host">;

/**
 * What setup and doctor say where this shell has no credential for the first summarizer model of `document`, the user's
 * file. A user who signed in inside the harness has chosen that model from the harness's own list, and that sign-in is
 * nothing to the daemon. The daemon asks no second model where the first has no key, and none at all where the file
 * leaves it nothing to do. A daemon that the file names was started elsewhere, and nobody here knows with what.
 */
export function keylessModelNotice(
    document: Partial<Settings> & Parameters<typeof daemonJobs>[0],
    env: Readonly<Record<string, string | undefined>> = process.env,
): string | undefined {
    if (document.enabled === false) return undefined;
    if (document.host?.connection_file !== undefined) return undefined;
    const model = normalizeSummarizerChain(document.history_summarizer)[0];
    if (model === undefined) return undefined;
    const jobs = daemonJobs(document);
    if (jobs.length === 0) return undefined;
    const canonical = piModelRefToCanonical(model);
    const named = canonical.split("/", 1)[0];
    const provider = MODEL_EXECUTION_PROVIDERS.find((known) => known === named);
    if (provider === undefined || providerRowEntries(provider, env) !== undefined) return undefined;
    if (provider === "amazon-bedrock" && env.AWS_PROFILE) return undefined;
    const spelling = canonical === model ? "" : ` With that key the model is written ${canonical}.`;
    return (
        `This shell has no ${credentialName(provider)}. The daemon asks ${model} to ${jobs.join(" and ")}, with the one ` +
        "from the environment that OpenCode or Pi starts in, and a sign-in inside OpenCode or Pi does not serve for that. " +
        `Set it there before you start, or name a model first whose key you have.${spelling}`
    );
}

/**
 * What a doctor warns of where the summarizer chain of `document` names a model that the daemon cannot call, written by
 * hand or by an earlier setup. The daemon itself says so only behind a session that it was to fold.
 */
export function uncallableModelWarning(
    document: Partial<Settings> & Parameters<typeof daemonJobs>[0],
): string | undefined {
    if (document.enabled === false || daemonJobs(document).length === 0) return undefined;
    const uncallable = normalizeSummarizerChain(document.history_summarizer).filter((model) => {
        const canonical = piModelRefToCanonical(model);
        return !MODEL_EXECUTION_PROVIDERS.some((known) => canonical.startsWith(`${known}/`));
    });
    if (uncallable.length === 0) return undefined;
    return (
        `The daemon cannot call ${uncallable.join(" or ")}, which history_summarizer names, so it does not use it to ` +
        `${daemonJobs(document).join(" and ")}. It calls ${CALLED_PROVIDERS}. Run \`eidnara setup\` and answer ` +
        `\`${CHOOSE_MODEL_ANSWER}\`.`
    );
}

/** The models that a harness lists, as it answered setup. */
export interface ListedModels {
    readonly harness: "OpenCode" | "Pi";
    readonly models: readonly string[];
}

/**
 * What setup says where the harness lists no model of the summarizer chain, as when the other harness was set up with it
 * first. The harness reads the user's messages for memory by its own call of that model, and the daemon folds by its own.
 * A Bedrock id can be written shorter than it is listed. A harness that gave no list says nothing.
 */
export function unlistedModelNotice(
    document: Partial<Settings>,
    { harness, models }: ListedModels,
): string | undefined {
    if (document.enabled === false || !memoryAutoCaptureEnabled(document)) return undefined;
    const chain = normalizeSummarizerChain(document.history_summarizer);
    const spellings = chain.flatMap(modelRefLookupOrder);
    if (chain.length === 0 || models.length === 0) return undefined;
    if (spellings.some((ref) => ref.startsWith("amazon-bedrock/") || models.includes(ref)))
        return undefined;
    return (
        `${harness} lists no model ${chain.join(" or ")}. What you type in ${harness} is read for memory by ${harness}'s own ` +
        `call of that model, so it becomes no memory until you connect its provider in ${harness}, or name a model here that ` +
        `${harness} lists. Summaries are the daemon's and go by its own key.`
    );
}

/**
 * Ends setup with `line`, behind what {@link keylessModelNotice} and {@link unlistedModelNotice} say. Where `document`, the user's file as setup leaves
 * it, has no model that Eidnara asks, that is what is still missing, and it is the last line.
 */
export function endSetup(
    prompts: PromptIO,
    document: Record<string, unknown>,
    line: string,
    listed: ListedModels,
): void {
    const cause =
        document.enabled === false ? undefined : emptyChainCause(document.history_summarizer);
    if (cause === undefined) {
        // The text as it stands: each switch counts as off for `false` alone, whatever else is written there.
        const keyless = keylessModelNotice(document as Parameters<typeof keylessModelNotice>[0]);
        if (keyless !== undefined) prompts.log.warn(keyless);
        const unlisted = unlistedModelNotice(document as Partial<Settings>, listed);
        if (unlisted !== undefined) prompts.log.warn(unlisted);
        prompts.outro(line);
        return;
    }
    prompts.log.message(line);
    const again = `run this again and choose "${CHOOSE_MODEL_ANSWER}"`;
    const [why, way] =
        cause === SUMMARIZER_DISABLED
            ? [cause, `To have them, take that key out of the file, or ${again}.`]
            : ["No summarizer model is named", `To name one, ${again}.`];
    prompts.outro(`${why}: Eidnara makes no summaries and no memories. ${way}`);
}

/** What setup warns of where the file that it is about to write leaves new messages without a model that reads them. */
export function proposedWithoutModelWarning({
    config: proposed,
    admission,
}: {
    config: Omit<Settings, "host">;
    admission: ConfigAdmission;
}): string | undefined {
    // The loader gives no chain for a file that is refused, also where it names one.
    if (admission.status === "unresolved" || proposed.enabled === false) return undefined;
    if (memoryExtractionNotice(proposed, admission) === undefined) return undefined;
    const why = isSummarizerTurnedOff(proposed)
        ? "The proposed user configuration turns the summarizer off (history_summarizer.disable). Until it is on again, memory extraction waits."
        : "The proposed user configuration names no summarizer model. Until it names one, memory extraction waits.";
    return `${why} ${WAITING_MESSAGES_EXPIRE}`;
}

type Loaded = { config: Settings; admission: ConfigAdmission } | undefined;

/**
 * How a sentence of `eidnara doctor` on what the user types begins, where new messages of it are queued for memory by the
 * files at doctor's own paths. It asks no daemon, and one that the user started elsewhere can go by another file.
 * `inHarness` is what keeps Eidnara from running in the harness, as for `describePastedText`: no new message is queued then.
 */
function whereQueued(loaded: Loaded, inHarness: string | undefined): string | undefined {
    if (loaded === undefined || loaded.admission.status === "unresolved") return undefined;
    if (inHarness !== undefined || loaded.config.enabled === false) return undefined;
    if (!memoryAutoCaptureEnabled(loaded.config)) return undefined;
    const elsewhere =
        loaded.config.host?.connection_file === undefined
            ? ""
            : ", and the daemon of your host.connection_file can go by others";
    return `By the files that doctor reads${elsewhere}: `;
}

/**
 * What `eidnara doctor` warns of where new messages are queued for memory and no model is named that would read them.
 * Where the user's own key turns the summarizer off, {@link waitsWhileOffNotice} says it.
 */
export function waitingExtractionWarning(loaded: Loaded, inHarness?: string): string | undefined {
    const lead = whereQueued(loaded, inHarness);
    if (loaded === undefined || lead === undefined) return undefined;
    if (isSummarizerTurnedOff(loaded.config)) return undefined;
    const notice = memoryExtractionNotice(loaded.config, loaded.admission);
    return notice === undefined ? undefined : `${lead}${notice}`;
}

/**
 * What `eidnara doctor` adds to its line on the key that turns the summarizer off. That line says that no memory is
 * taken from new messages, and a user could read it as if nothing of them were kept.
 */
export function waitsWhileOffNotice(loaded: Loaded, inHarness?: string): string | undefined {
    const lead = whereQueued(loaded, inHarness);
    if (loaded === undefined || lead === undefined) return undefined;
    return isSummarizerTurnedOff(loaded.config) ? `${lead}${MESSAGES_WAIT_WHILE_OFF}` : undefined;
}
