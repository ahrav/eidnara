import type { ConfigAdmission, EidnaraPluginConfig } from "@eidnara/opencode/config";
import {
    isSummarizerTurnedOff,
    memoryExtractionNotice,
} from "@eidnara/opencode/shared/memory-capture";

type Settings = Pick<EidnaraPluginConfig, "enabled" | "memory" | "history_summarizer" | "host">;

/**
 * What `eidnara doctor` warns of where new messages are queued for memory and no model is named that
 * would read them, by the files at its own paths. It asks no daemon, and one that the user started elsewhere can go by
 * another file. `inHarness` is what keeps Eidnara from running in
 * the harness, as for `describePastedText`: no new message is queued then. Where the user's own key turns the
 * summarizer off, each doctor has a line on that key which says what follows.
 */
export function waitingExtractionWarning(
    loaded: { config: Settings; admission: ConfigAdmission } | undefined,
    inHarness?: string,
): string | undefined {
    if (loaded === undefined || loaded.admission.status === "unresolved") return undefined;
    if (inHarness !== undefined || loaded.config.enabled === false) return undefined;
    if (isSummarizerTurnedOff(loaded.config)) return undefined;
    const notice = memoryExtractionNotice(loaded.config);
    if (notice === undefined) return undefined;
    const elsewhere =
        loaded.config.host?.connection_file === undefined
            ? ""
            : ", and the daemon of your host.connection_file can go by others";
    return `By the files that doctor reads${elsewhere}: ${notice}`;
}
