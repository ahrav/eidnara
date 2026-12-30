/**
 * A checkout whose own `.eidnara/eidnara.jsonc` turns memory off, for a session that starts in a subdirectory of
 * it. The plugins' project tier is the file at the checkout's root, which the memory tools bind as well; a file in the
 * subdirectory is not the project's to them. The daemon reads the file under the root that a route names, which is the
 * checkout's, but in OpenCode the subdirectory's where the file there turns memory off.
 */
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

/** What the memory tool answers where the plugin read `memory.enabled` as `false`. */
export const MEMORY_DISABLED = "Memory is disabled by configuration";

/**
 * Makes `checkout` a checkout with a subdirectory `sub` and writes the opt-out at its root (`"."`) or in the
 * subdirectory (`"sub"`). Returns the subdirectory, where the session starts.
 */
export function checkoutWithOptOut(checkout: string, where: "." | "sub"): string {
    mkdirSync(join(checkout, ".git"), { recursive: true });
    const start = join(checkout, "sub");
    mkdirSync(start, { recursive: true });
    mkdirSync(join(checkout, where, ".eidnara"), { recursive: true });
    writeFileSync(
        join(checkout, where, ".eidnara", "eidnara.jsonc"),
        '{ "memory": { "enabled": false } }\n',
        { flag: "wx" },
    );
    return start;
}
