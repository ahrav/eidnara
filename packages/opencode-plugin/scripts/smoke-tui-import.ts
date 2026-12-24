// `bun test` imports the TUI from source and does not load `src/tui-compiled`. This
// script detects compiled-only import failures. The `entry.mjs` import takes the
// raw-TSX fallback that bare Bun reaches when the `opentui:runtime-module:*` probe
// fails. The compiled import uses a stand-in for OpenCode's runtime registry,
// resolving each runtime id to its installed package.

import { join } from "node:path";
import { check, finish, installRuntimeRegistryStandIn, pluginRoot } from "./tui-smoke";

const entry = join(pluginRoot, "src/tui/entry.mjs");
const compiledEntry = join(pluginRoot, "src/tui-compiled/index.tsx");

type TuiModule = { default?: { id?: string; tui?: unknown } };

function checkPluginShape(label: string, mod: TuiModule): void {
    check(
        `${label} exports the { id, tui } plugin shape`,
        mod.default?.id === "eidnara-opencode" && typeof mod.default?.tui === "function",
        `got id=${mod.default?.id} tui=${typeof mod.default?.tui}`,
    );
}

try {
    const mod = (await import(entry)) as TuiModule;
    check("entry.mjs imports through the raw-TSX fallback", true);
    checkPluginShape("raw-TSX fallback", mod);
} catch (error) {
    check(
        "entry.mjs imports through the raw-TSX fallback",
        false,
        error instanceof Error ? error.message : String(error),
    );
}

installRuntimeRegistryStandIn();

try {
    const mod = (await import(compiledEntry)) as TuiModule;
    check("tui-compiled/index.tsx imports through the runtime registry stand-in", true);
    checkPluginShape("compiled TUI", mod);
} catch (error) {
    check(
        "tui-compiled/index.tsx imports through the runtime registry stand-in",
        false,
        error instanceof Error ? error.message : String(error),
    );
}

finish("smoke-tui-import");
