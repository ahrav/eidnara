/**
 * Prints the capability cells of each tracked harness for the table under "Supported harnesses and platform" in the
 * repository's README, a line a file: `bun packages/e2e-tests/scripts/support-matrix.ts`.
 */
import { readdirSync } from "node:fs";
import { join } from "node:path";
import { EidnaraConfigSchema } from "@eidnara/opencode/config/schema/eidnara";
import { type HarnessFile, readHarness } from "../src/ab-eval/harness-file";

export const HARNESS_DIR = join(import.meta.dir, "../harnesses");

const COLUMNS = ["tool_access", "memory_writes", "automatic_capture", "history_editing"] as const;

/** Whether the configuration schema turns `member` on where no file sets it. */
function isOnByDefault(member: string): boolean {
    let value: unknown = EidnaraConfigSchema.parse({});
    for (const name of member.split("."))
        value = (value as Record<string, unknown> | undefined)?.[name];
    if (typeof value !== "boolean") throw new Error(`the schema has no switch ${member}`);
    return value;
}

/** The cells of one harness: each capability's state, its reason, and the default of the member that switches it. */
export function capabilityCells({ capabilities }: Pick<HarnessFile, "capabilities">): string[] {
    return COLUMNS.map((name) => {
        const { state, reason, default: member } = capabilities[name];
        const said = reason === undefined ? state : `${state}: ${reason}`;
        if (member === undefined) return said;
        return `${said}; ${isOnByDefault(member) ? "on" : "off"} by default (\`${member}\`)`;
    });
}

if (import.meta.main)
    for (const file of readdirSync(HARNESS_DIR).sort())
        console.log(
            `${file}: | ${capabilityCells(readHarness(join(HARNESS_DIR, file))).join(" | ")} |`,
        );
