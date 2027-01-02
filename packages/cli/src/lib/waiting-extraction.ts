import type { ConfigAdmission, EidnaraPluginConfig, UserTierLoad } from "@eidnara/opencode/config";
import {
    emptyChainCause,
    namesModel,
    normalizeSummarizerChain,
    SUMMARIZER_DISABLED,
    summarizerChainByKey,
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
    memoryAutoCaptureEnabled,
    memoryExtractionNotice,
    messagesWaitWhileOff,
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
    harness?: ListedModels["harness"],
): string | undefined {
    if (document.enabled === false) return undefined;
    if (document.host?.connection_file !== undefined) return undefined;
    const model = normalizeSummarizerChain(document.history_summarizer)[0];
    if (model === undefined) return undefined;
    const jobs = daemonJobs(document);
    if (jobs.length === 0) return undefined;
    // In OpenCode a name of Pi's is none that the daemon can call, and {@link uncallableModelWarning} says so.
    const canonical = harness === "OpenCode" ? model : piModelRefToCanonical(model);
    const named = canonical.split("/", 1)[0];
    const provider = MODEL_EXECUTION_PROVIDERS.find((known) => known === named);
    if (provider === undefined || providerRowEntries(provider, env) !== undefined) return undefined;
    if (provider === "amazon-bedrock" && env.AWS_PROFILE) return undefined;
    const spelling = canonical === model ? "" : ` With that key the model is written ${canonical}.`;
    return (
        `This shell has no ${credentialName(provider)}. The daemon asks ${model} to ${jobs.join(" and ")}, with the one ` +
        "from the environment that OpenCode or Pi starts in, and a sign-in inside OpenCode or Pi does not serve for that. " +
        `Set it there before you start, or name a model first whose key you have. A charge goes to that key or account.${spelling}`
    );
}

/**
 * What a doctor warns of where the summarizer chain of `document` names a model that the daemon cannot call for a session of
 * `harness`, written by hand or by an earlier setup. The daemon itself says so only behind a session that it was to fold.
 * Pi's own names for a provider are the daemon's in Pi alone.
 */
export function uncallableModelWarning(
    document: Partial<Settings> & Parameters<typeof daemonJobs>[0],
    harness: ListedModels["harness"],
): string | undefined {
    if (document.enabled === false || daemonJobs(document).length === 0) return undefined;
    const block: Record<string, unknown> = document.history_summarizer ?? {};
    const isUncallable = (model: string): boolean => {
        const called = harness === "Pi" ? piModelRefToCanonical(model) : model;
        return !MODEL_EXECUTION_PROVIDERS.some((known) => called.startsWith(`${known}/`));
    };
    const uncallable = [...summarizerChainByKey(block)].filter(([model]) => isUncallable(model));
    if (uncallable.length === 0) return undefined;
    const byKey = new Map<string, string[]>();
    for (const [model, key] of uncallable) byKey.set(key, [...(byKey.get(key) ?? []), model]);
    const named = [...byKey].map(
        ([key, models]) => `${models.join(" or ")}, which history_summarizer.${key} names`,
    );
    const isPisName = (model: string): boolean => piModelRefToCanonical(model) !== model;
    const others = uncallable.filter(([model]) => !isPisName(model));
    const isForSetup = others.some(([, key]) => key !== "fallback_models");
    // Setup's answer on the model takes the two keys of the module out, and then this one counts again.
    const kept = summarizerChainByKey({ fallback_models: block.fallback_models }).keys();
    const byHand =
        isForSetup || byKey.has("fallback_models")
            ? [...kept].filter((model) => isUncallable(model) && !isPisName(model))
            : [];
    const ways = [
        ...uncallable
            .filter(([model]) => isPisName(model))
            .map(
                ([model]) =>
                    `Write ${piModelRefToCanonical(model)} for ${model}, a name that Pi alone has.`,
            ),
        isForSetup && `Run \`eidnara setup\` and answer \`${CHOOSE_MODEL_ANSWER}\`.`,
        byHand.length > 0 &&
            `Take ${byHand.join(" and ")} out of history_summarizer.fallback_models by hand: setup leaves that key as it is.`,
    ];
    return (
        `The daemon cannot call ${named.join(", or ")}, so it does not use ${uncallable.length === 1 ? "it" : "them"} to ` +
        `${daemonJobs(document).join(" and ")}. It calls ${CALLED_PROVIDERS}. ${ways.filter(Boolean).join(" ")}`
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
 * Ends setup with `line`, behind what {@link keylessModelNotice}, {@link uncallableModelWarning} and {@link unlistedModelNotice} say. Where `document`, the user's file as setup leaves
 * it, has no model that Eidnara asks, that is what is still missing, and it is the last line. What is said waits where
 * `loaded`, the load of that file, has capture on. A file that no harness starts with has no `principal` there, and an
 * `enabled` that is no boolean is on in the load and off to the daemon.
 */
export function endSetup(
    prompts: PromptIO,
    document: Record<string, unknown>,
    line: string,
    listed: ListedModels,
    loaded: Pick<UserTierLoad, "config" | "principal">,
): void {
    const cause =
        document.enabled === false ? undefined : emptyChainCause(document.history_summarizer);
    if (cause === undefined) {
        // The text as it stands: each switch counts as off for `false` alone, whatever else is written there. But for the
        // daemon that it names, which a blank name does not.
        const written = { ...document, host: loaded.config.host } as Parameters<
            typeof keylessModelNotice
        >[0];
        for (const missing of [
            keylessModelNotice(written, process.env, listed.harness),
            uncallableModelWarning(written, listed.harness),
        ])
            if (missing !== undefined) prompts.log.warn(missing);
        const unlisted = unlistedModelNotice(document as Partial<Settings>, listed);
        if (unlisted !== undefined) prompts.log.warn(unlisted);
        prompts.outro(line);
        return;
    }
    prompts.log.message(line);
    const again = `run this again and choose "${CHOOSE_MODEL_ANSWER}"`;
    // Without a model beside it nothing comes of taking the key out alone.
    const orAlone = namesModel(document.history_summarizer)
        ? "take that key out of the file, or "
        : "";
    const [why, way] =
        cause === SUMMARIZER_DISABLED
            ? [cause, `To have them, ${orAlone}${again}.`]
            : ["No summarizer model is named", `To name one, ${again}.`];
    const isOn = document.enabled === undefined || document.enabled === true;
    const waits =
        isOn && loaded.principal !== undefined && memoryAutoCaptureEnabled(loaded.config)
            ? " What is said until then waits in Eidnara's store, except in a project whose own file turns memory capture off. With memory.auto_capture set to false, no new message waits."
            : "";
    prompts.outro(
        `${why}: Eidnara makes no summaries, and memory capture makes no memories.${waits} ${way}`,
    );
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
    const [does, until] = !isSummarizerTurnedOff(proposed)
        ? ["names no summarizer model", "it names one"]
        : namesModel(proposed.history_summarizer)
          ? ["turns the summarizer off (history_summarizer.disable)", "it is on again"]
          : [
                "turns the summarizer off (history_summarizer.disable) and names no model for it",
                "it is on again and has one",
            ];
    const why = `The proposed user configuration ${does}. Until ${until}, memory extraction waits.`;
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
    return isSummarizerTurnedOff(loaded.config)
        ? `${lead}${messagesWaitWhileOff(loaded.config.history_summarizer)}`
        : undefined;
}
