import { logFact } from "../shared/logger";
import { foldAuthorityOf } from "./fold-authority";

/** Writes what a plugin makes of the configuration that it was loaded with, in the form that a report can repeat. */
export function logConfiguration(
    load: Parameters<typeof foldAuthorityOf>[0],
    warnings: number,
): void {
    logFact("configuration", {
        state: load.admission.status,
        warnings,
        enabled: load.config.enabled !== false,
    });
    logFact("fold_authority", { kind: foldAuthorityOf(load).kind });
}
