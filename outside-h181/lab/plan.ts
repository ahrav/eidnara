// plan.ts: the made-up texts of seat h181's fill. Every sentence is invented; no real project, key or person.
import type { ScriptedCapture } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/answers";

export interface Line {
    readonly typed: string;
    readonly capture: ScriptedCapture;
}

const rule = (typed: string, category: string, extra: Partial<ScriptedCapture> = {}): Line => ({
    typed,
    capture: { category, quote: typed, ...extra },
});

export const PI_A: Line[] = [
    rule("Name every migration file with the prefix zorv_.", "PROJECT_RULES"),
    rule("The staging ledger listens on port 7113.", "CONFIG_VALUES"),
    rule("Never run the fraxil compactor against the canary cluster.", "CONSTRAINTS"),
    rule("The quimby service owns the dunmore queue.", "NAMING"),
    rule("We chose velkar over ostrin for the session cache.", "ARCHITECTURE"),
    rule("Keep every handler of the brindle gateway under 80 lines.", "PROJECT_RULES"),
    rule("The nightly harlow export writes to the bucket tamsin-archive.", "CONFIG_VALUES"),
    rule("Every pull request of the wexley module needs two reviews.", "PROJECT_RULES"),
    rule("The pellam client retries a refused call at most 4 times.", "CONSTRAINTS"),
    rule("Call the import job of the marrow pipeline the sifter.", "NAMING"),
    rule("The corvane index is rebuilt from the ledger, never patched in place.", "ARCHITECTURE"),
    rule("Log lines of the thessaly worker carry the field trace_ulm.", "PROJECT_RULES"),
    {
        typed: "Should we squash the merges of the wexley module? Wait for the release train called umbra.",
        capture: { category: "PROJECT_RULES", quote: "Wait for the release train called umbra." },
    },
    rule("The move of the harlow export to the drennic scheduler is left for next week.", "CONSTRAINTS", {
        lifetime: "current_work",
    }),
    rule("The fenwick dashboard was slow this morning.", "CONFIG_VALUES", { lifetime: "status" }),
];

export const PI_A_CORRECTIONS: Line[] = [
    rule("Correction: the staging ledger now listens on port 7443, not 7113.", "CONFIG_VALUES", {
        replacesContaining: "port 7113",
    }),
    rule("Correction: the pellam client retries a refused call at most 2 times, not 4.", "CONSTRAINTS", {
        replacesContaining: "at most 4 times",
    }),
    rule("Correction: every pull request of the wexley module needs three reviews, not two.", "PROJECT_RULES", {
        replacesContaining: "needs two reviews",
    }),
];

export const OC_A: Line[] = [
    rule("Name every feature flag of the orrin console with the prefix kest_.", "PROJECT_RULES"),
    rule("The preview gallant proxy listens on port 9402.", "CONFIG_VALUES"),
    rule("Never deploy the sorrel worker on a Friday.", "CONSTRAINTS"),
    rule("The ibsen team owns the calder topic.", "NAMING"),
    rule("We chose the yarrow log over the mistral table for audit events.", "ARCHITECTURE"),
    rule("Keep every query of the dovrin reporter under 2 seconds.", "CONSTRAINTS"),
    rule("The weekly tindal digest goes to the list ravel-notes.", "CONFIG_VALUES"),
    rule("Every schema change of the ashby store ships with a rollback script.", "PROJECT_RULES"),
    rule("The lunden cache holds an entry for at most 90 seconds.", "CONFIG_VALUES"),
    rule("Call the cleanup task of the ashby store the sweeper.", "NAMING"),
    rule("The verran router reads its table from the calder topic, never from disk.", "ARCHITECTURE"),
    rule("Test names of the orrin console begin with the word spec_.", "PROJECT_RULES"),
    {
        typed: "May the sorrel worker write to the calder topic? Ask the ibsen team first.",
        capture: { category: "PROJECT_RULES", quote: "Ask the ibsen team first." },
    },
    rule("The split of the dovrin reporter into two binaries stays open until the audit.", "CONSTRAINTS", {
        lifetime: "current_work",
    }),
];

export const OC_A_CORRECTIONS: Line[] = [
    rule("Correction: the preview gallant proxy now listens on port 9512, not 9402.", "CONFIG_VALUES", {
        replacesContaining: "port 9402",
    }),
    rule("Correction: the lunden cache holds an entry for at most 45 seconds, not 90.", "CONFIG_VALUES", {
        replacesContaining: "at most 90 seconds",
    }),
];

export const PI_B: Line[] = [
    rule("Name every fixture of the second project with the prefix bexo_.", "PROJECT_RULES"),
    rule("The second project's halden relay listens on port 6020.", "CONFIG_VALUES"),
    rule("Never import the wexley module into the second project.", "CONSTRAINTS"),
    rule("The second project's owner of the stroud feed is the pavane team.", "NAMING"),
    rule("The second project keeps its state in the ombrel journal alone.", "ARCHITECTURE"),
];

export const OC_B: Line[] = [
    rule("Name every report of the second project with the suffix _nyx.", "PROJECT_RULES"),
    rule("The second project's kellan mirror listens on port 6131.", "CONFIG_VALUES"),
    rule("Never page the pavane team for the stroud feed at night.", "CONSTRAINTS"),
    rule("Call the second project's loader the dray.", "NAMING"),
    rule("The second project renders charts on the server, by the tessel engine.", "ARCHITECTURE"),
];

export const ALL: Line[] = [...PI_A, ...PI_A_CORRECTIONS, ...OC_A, ...OC_A_CORRECTIONS, ...PI_B, ...OC_B];
