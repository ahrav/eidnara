import type { ConfigAdmission, EidnaraPluginConfig } from "@eidnara/opencode/config";
import {
    eidnaraUserConfigBasePath,
    MAX_CONFIG_TIER_BYTES,
} from "@eidnara/opencode/config/config-paths";
import { normalizeSummarizerChain } from "@eidnara/opencode/config/fold-authority";
import {
    StatementReadingModelSchema,
    shownFilePath,
} from "@eidnara/opencode/config/schema/eidnara";
import { detectConfigFile, parseConfigJsonc } from "@eidnara/opencode/shared/jsonc-parser";
import { memoryAutoCaptureEnabled } from "@eidnara/opencode/shared/memory-capture";
import { isRecord } from "@eidnara/opencode/shared/record-type-guard";
import { readRegularFileSync } from "@eidnara/opencode/shared/regular-file";

const KEY = "memory.pasted_text.enabled";
/** Whose word each line is: a daemon that runs can have read other files, and doctor does not ask it. */
const BY_THE_FILES = "Pasted blocks, by the files that doctor reads:";

type Settings = Pick<EidnaraPluginConfig, "enabled" | "memory" | "history_summarizer">;

/**
 * The user's word on the key as the daemon reads it: from the user's own file, which it opens through
 * no link, and as it is written, since it expands no `{env:}` and no `{file:}`. A missing file says no.
 */
function writtenConsent(): { readonly on: boolean } | { readonly unreadable: string } {
    const base = eidnaraUserConfigBasePath();
    const found = base === undefined ? undefined : detectConfigFile(base);
    if (found === undefined || found.format === "none") return { on: false };
    try {
        const written = parseConfigJsonc(
            readRegularFileSync(found.path, MAX_CONFIG_TIER_BYTES, { noFollow: true }),
        );
        const memory = isRecord(written) ? written.memory : undefined;
        const key = isRecord(memory) ? memory.pasted_text : undefined;
        return { on: isRecord(key) && key.enabled === true };
    } catch (error) {
        const link = (error as NodeJS.ErrnoException).code === "ELOOP";
        return { unreadable: `${shownFilePath(found.path)}${link ? ", which is a link" : ""}` };
    }
}

/**
 * Why a new message gives the daemon no pasted block, whatever the key says. It takes one only from a
 * message that capture sends, once a model has read that message; it asks the first model of the chain,
 * and none behind a first one that it cannot use. What was read before can still be kept.
 */
function obstacle(config: Settings): string | undefined {
    if (config.enabled === false) return "enabled is false";
    if (!memoryAutoCaptureEnabled(config)) {
        return "memory.enabled, memory.auto_promote or memory.auto_capture is false";
    }
    const [model] = normalizeSummarizerChain(config.history_summarizer);
    if (model === undefined) return "no summarizer model is configured";
    return StatementReadingModelSchema.safeParse(model).success
        ? undefined
        : "the first summarizer model is no provider/model reference that the daemon can use";
}

/**
 * What `eidnara doctor` says of the key, by the files at its own paths. `inHarness` is what the
 * harness's own settings put in the way, as far as doctor reads them.
 */
export function describePastedText(
    loaded: { config: Settings; admission: ConfigAdmission } | undefined,
    inHarness?: string,
): string {
    if (loaded === undefined || loaded.admission.status === "unresolved") {
        return `${BY_THE_FILES} cannot tell: the Eidnara config does not load.`;
    }
    const consent = writtenConsent();
    if ("unreadable" in consent) {
        return `${BY_THE_FILES} no new one is kept: the daemon does not read ${consent.unreadable}.`;
    }
    const reason = obstacle(loaded.config) ?? inHarness;
    if (consent.on) {
        return reason === undefined
            ? `${BY_THE_FILES} ${KEY} is true, so fenced blocks of new messages can be kept for search.`
            : `${BY_THE_FILES} ${KEY} is true, but new messages give none: ${reason}.`;
    }
    const hint =
        reason === undefined
            ? `With ${KEY}: true in your user configuration, fenced blocks of new messages can be kept for search`
            : `${KEY} is not true in your user configuration, and new messages would give none: ${reason}`;
    return `${BY_THE_FILES} no new one is kept. ${hint}. One that was kept before stays.`;
}
