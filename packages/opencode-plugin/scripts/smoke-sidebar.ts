// Draws the shipped sidebar over a server of its own: what it says while no server answers, and that
// it learns without an event when a summary ends. The preload swaps in the build of `solid-js` that
// renders, as OpenCode does.

import "@opentui/solid/preload";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { RGBA } from "@opentui/core";
import { getEidnaraStorageDir } from "../src/shared/data-path";
import { EidnaraRpcServer } from "../src/shared/rpc-server";
import { check, finish, installRuntimeRegistryStandIn, pluginRoot } from "./tui-smoke";

const SESSION = "ses_smoke_sidebar";
const directory = mkdtempSync(join(tmpdir(), "eidnara-smoke-sidebar-"));
process.env.XDG_DATA_HOME = directory;
process.env.OPENCODE_TUI_PREFERENCES_FILE = join(directory, "tui-preferences.jsonc");

installRuntimeRegistryStandIn();
const solid = await import("@opentui/solid");
const compiled = join(pluginRoot, "src/tui-compiled");
const { createSidebarContentSlot } = await import(join(compiled, "slots/sidebar-content.tsx"));
const { closeRpc, initRpcClient } = await import(join(compiled, "data/session-rpc.ts"));

const white = RGBA.fromHex("#ffffff");
const colors = ["text", "textMuted", "accent", "warning", "error", "borderActive"];
const theme = {
    current: {
        ...Object.fromEntries(colors.map((name) => [name, white])),
        background: RGBA.fromHex("#000000"),
    },
};
const updated: Array<(event: unknown) => void> = [];
const api = {
    state: { path: { directory } },
    renderer: { requestRender: () => screen.renderer.requestRender() },
    event: {
        on: (name: string, handler: (event: unknown) => void) => {
            if (name === "session.updated") updated.push(handler);
            return () => undefined;
        },
    },
};
const slot = createSidebarContentSlot(api);
const screen = await solid.testRender(
    () => {
        const frame = solid.createElement("box");
        solid.setProp(frame, "width", 42);
        solid.insert(frame, () => slot.slots.sidebar_content({ theme }, { session_id: SESSION }));
        return frame;
    },
    { width: 42, height: 30 },
);

let shown = "";
async function shows(row: RegExp, withinMs: number): Promise<boolean> {
    for (const end = Date.now() + withinMs; Date.now() < end; await Bun.sleep(50)) {
        await screen.renderOnce();
        shown = screen.captureCharFrame();
        if (row.test(shown)) return true;
    }
    return false;
}

for (const label of ["HistorySummarizer", "HistorySegments", "Memories"]) {
    const row = new RegExp(`${label} +unknown`);
    check(
        `without an answer the sidebar gives no number for ${label}`,
        await shows(row, 500),
        shown,
    );
}

let running = true;
const server = new EidnaraRpcServer(getEidnaraStorageDir(), directory);
server.handle("sidebar-snapshot", async () => ({
    sessionId: SESSION,
    inputTokens: 0,
    pendingOpsCount: 0,
    history_segmentCount: 3,
    history_summarizerRunning: running,
    memoryCount: 12,
    memoryState: "available",
}));
await server.start();
initRpcClient(directory);
for (const handler of updated) handler({ properties: { info: { id: SESSION } } });
check("the sidebar names a running summary", await shows(/comparting/, 5_000), shown);
check("the sidebar counts what the server counted", /Memories +12/.test(shown), shown);
running = false;
check("the sidebar learns by itself that it ended", await shows(/izer +idle/, 10_000), shown);

slot.dispose();
closeRpc();
server.stop();
screen.renderer.destroy();
rmSync(directory, { recursive: true, force: true });
finish("smoke-sidebar");
