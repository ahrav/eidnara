import type { ConfigAdmission, EidnaraPluginConfig } from "@eidnara/opencode/config";
import { memoryExtractionNotice } from "@eidnara/opencode/shared/memory-capture";

type Settings = Pick<EidnaraPluginConfig, "enabled" | "memory" | "history_summarizer">;

/**
 * What `eidnara doctor` warns of where new messages are queued for memory and no model is named that
 * would read them, by the files at its own paths. `inHarness` is what keeps Eidnara from running in
 * the harness, as for `describePastedText`: no new message is queued then.
 */
export function waitingExtractionWarning(
    loaded: { config: Settings; admission: ConfigAdmission } | undefined,
    inHarness?: string,
): string | undefined {
    if (loaded === undefined || loaded.admission.status === "unresolved") return undefined;
    if (inHarness !== undefined || loaded.config.enabled === false) return undefined;
    return memoryExtractionNotice(loaded.config);
}
