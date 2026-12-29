import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { plugin } from "bun";
import { TUI_RUNTIME_SPECIFIERS } from "../src/shared/tui-runtime-specifiers";

export const pluginRoot = join(dirname(fileURLToPath(import.meta.url)), "..");

let failures = 0;
// OpenTUI takes an uncaught error for itself, and the process would end with 0. A smoke passes in `finish` alone.
process.exitCode = 1;

export function check(name: string, cond: boolean, detail?: string): void {
    if (cond) {
        console.log(`  ok  ${name}`);
    } else {
        failures++;
        console.log(`FAIL  ${name}${detail ? `: ${detail}` : ""}`);
    }
}

/** Ends the process, with exit code 1 when a check failed. */
export function finish(script: string): never {
    if (failures > 0) console.error(`\n${script}: ${failures} check(s) failed`);
    else console.log(`\n${script}: all checks passed`);
    process.exit(failures > 0 ? 1 : 0);
}

// Bun parses `opentui:runtime-module:<encoded>` as namespace `opentui` with path
// `runtime-module:<encoded>`, so the stand-in matches on that namespace.
const RUNTIME_MODULE_PATH_PREFIX = "runtime-module:";

/** Stands in for OpenCode's runtime registry: each runtime id resolves to its installed package. */
export function installRuntimeRegistryStandIn(): void {
    const knownSpecifiers = new Set<string>(TUI_RUNTIME_SPECIFIERS);
    plugin({
        name: "opentui-runtime-registry-stand-in",
        setup(build) {
            build.onResolve({ filter: /.*/, namespace: "opentui" }, (args) => {
                if (!args.path.startsWith(RUNTIME_MODULE_PATH_PREFIX)) return undefined;
                const specifier = decodeURIComponent(
                    args.path.slice(RUNTIME_MODULE_PATH_PREFIX.length),
                );
                if (!knownSpecifiers.has(specifier)) {
                    throw new Error(
                        `compiled TUI imports ${specifier}, which is not in TUI_RUNTIME_SPECIFIERS`,
                    );
                }
                return { path: Bun.resolveSync(specifier, pluginRoot) };
            });
        },
    });
}
