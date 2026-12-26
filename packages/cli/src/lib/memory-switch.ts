import { isRecord } from "@eidnara/opencode/shared/record-type-guard";

/** Whether a configuration document, as its file writes it, sets `memory.enabled` to `false`. */
export function writesMemoryOff(document: unknown): boolean {
    const memory = isRecord(document) ? document.memory : undefined;
    return isRecord(memory) && memory.enabled === false;
}

/**
 * What `eidnara doctor` says where the loaded configuration has memory off: each file that says so, by the
 * files that doctor reads and in the order it read them. `undefined` where memory is on, and where none of
 * those files writes the switch as `false`.
 */
export function describeMemoryOff(
    enabled: boolean | undefined,
    files: readonly string[],
): string | undefined {
    if (enabled !== false || files.length === 0) return undefined;
    return `Memory is off for this project: memory.enabled is false in ${files.join(" and in ")}. A new session here is given no project memory and stores none.`;
}
