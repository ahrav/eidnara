// Draws the shipped sidebar over a server of its own: what it says while no server answers or a read
// fails, and that it learns without an event when a summary ends. The preload swaps in the build of
// `solid-js` that renders, as OpenCode does.

import "@opentui/solid/preload";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { RGBA } from "@opentui/core";
import { getEidnaraStorageDir } from "../src/shared/data-path";
import { EidnaraRpcServer } from "../src/shared/rpc-server";
import { UPDATED_SENTENCE } from "../src/testing/updated-package";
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
const SLOT_COLUMNS = 37;
const draw = (sidebar: typeof slot) =>
    solid.testRender(
        () => {
            const frame = solid.createElement("box");
            solid.setProp(frame, "width", SLOT_COLUMNS);
            solid.insert(frame, () =>
                sidebar.slots.sidebar_content({ theme }, { session_id: SESSION }),
            );
            return frame;
        },
        { width: 42, height: 30 },
    );
const screen = await draw(slot);

let shown = "";
async function shows(row: RegExp, withinMs: number, on = screen): Promise<boolean> {
    for (const end = Date.now() + withinMs; Date.now() < end; await Bun.sleep(50)) {
        await on.renderOnce();
        shown = on.captureCharFrame();
        if (row.test(shown)) return true;
    }
    return false;
}

const NOTICE = { short: "Last summary failed: a reason", text: "not here", first: "not here" };
/** As long as the server cuts one. */
const ROOT = `…${"/worktrees/the-first-repo".slice(-24)}`;
const BLOCK_ROOT = `…${"/the-first-repo/services/api".slice(-24)}`;
const rootRows = (root: string, block: string, count = "12") =>
    new RegExp(`^ *Memories +${count} *\\n *Count of +${root} *\\n *Block of +${block} *$`, "m");
const ROOT_ROWS = rootRows(ROOT, BLOCK_ROOT);
const WIDE_ROOT = "…リ長い名前のディレクトリ";
/** Longer than the sidebar waits between two looks. */
const ONE_MORE_LOOK_MS = 6_000;

for (const label of ["HistorySummarizer", "HistorySegments", "Memories"]) {
    const row = new RegExp(`${label} +unknown`);
    check(
        `without an answer the sidebar gives no number for ${label}`,
        await shows(row, 500),
        shown,
    );
}

let running = true;
let failing = false;
let failure = "sidebar snapshot unavailable";
let reads = 0;
let noSummary = false;
let undrawable = false;
let compacts = true;
let countRoot = ROOT;
let memories = 12;
let inParts = {};
const server = new EidnaraRpcServer(getEidnaraStorageDir(), directory);
server.handle("sidebar-snapshot", async () => {
    reads += 1;
    return failing
        ? { error: failure }
        : {
              sessionId: SESSION,
              inputTokens: 1_000,
              conversationTokens: 1_000,
              pendingOpsCount: 0,
              history_segmentCount: 3,
              history_summarizerRunning: running,
              memoryCount: memories,
              memoryState: "available",
              ...inParts,
              memoryRoot: countRoot,
              blockRoot: BLOCK_ROOT,
              compaction_enabled: compacts,
              ...(noSummary ? { summarizerNotice: NOTICE } : {}),
              // A limit without its percentage: the row that shows both throws.
              ...(undrawable ? { contextLimit: 2_000 } : {}),
          };
});
await server.start();
initRpcClient(directory);
// No event: the first look found no server and left nothing to show, and the sidebar asks again by itself.
check("the sidebar finds a server that came later", await shows(/comparting/, 10_000), shown);
check("the sidebar counts what the server counted", /Memories +12/.test(shown), shown);
check(
    "under the count stand its root and the block's, each whole on a row of its own",
    ROOT_ROWS.test(shown),
    shown,
);
countRoot = WIDE_ROOT;
check(
    "a root of wide letters stands whole on its row too",
    await shows(rootRows(WIDE_ROOT, BLOCK_ROOT), 10_000),
    shown,
);
countRoot = ROOT;
/** OpenCode's event, which the sidebar answers at once and not with its next look. */
const announce = () => {
    for (const handler of updated) handler({ properties: { info: { id: SESSION } } });
};
const FOUR_IN_PARTS = {
    memoryCount: 4,
    memoryBySearchAlone: 1,
    memoryMarkedStale: { count: 2, atLeast: false },
};
inParts = FOUR_IN_PARTS;
announce();
const parts = rootRows(ROOT, BLOCK_ROOT, "4, 1\\+ by search alone \\(2 *\\n *marked stale\\)");
check(
    "a count in parts goes on in a second row and leaves its label whole",
    await shows(parts, 10_000),
    shown,
);
inParts = {};
announce();
await shows(ROOT_ROWS, 10_000);
const notes = shown.replace(/[^\x20-\x7e]|\s/g, "").match(/hygieneexcludes/gi) ?? [];
check("the note at the star stands in the sidebar once", notes.length === 1, shown);
failing = true;
check("a failed read leaves the summary open", await shows(/izer +unknown/, 10_000), shown);
check("and keeps the counts", /Memories +12/.test(shown), shown);
failure = UPDATED_SENTENCE;
const OFF_ROW = /⚠ +Eidnara is off: close and open\s+this harness again/;
const offRows = () => shown.split(OFF_ROW).length - 1;
check(
    "an update takes the counts' place by one row",
    (await shows(OFF_ROW, 10_000)) && offRows() === 1,
    shown,
);
check("and leaves no value", !/Memor|History|unknown/.test(shown), shown);
failure = "sidebar snapshot unavailable";
const failed = reads;
await Bun.sleep(ONE_MORE_LOOK_MS);
check(
    "and a failed read behind it keeps that row",
    reads > failed && (await shows(OFF_ROW, 500)) && offRows() === 1,
    shown,
);
failing = false;
memories = 13;
check(
    "and the counts come back without it",
    (await shows(/Memories +13/, 10_000)) && offRows() === 0,
    shown,
);
memories = 12;
failing = true;
// With the clock ahead the client takes the server for a stranger, and its look ends after ten tries.
const now = Date.now;
Date.now = () => now() + 5 * 60_000;
check("it drops them when they are old", await shows(/Memories +unknown/, 20_000), shown);
Date.now = now;
failing = false;
check("and still finds the server again", await shows(/Memories +12/, 10_000), shown);
running = false;
check("the sidebar learns by itself that it ended", await shows(/izer +idle/, 10_000), shown);

// No event comes from here on: the first look behind a run can fall between a failed model and the next one.
await Bun.sleep(ONE_MORE_LOOK_MS);
const settled = reads;
await Bun.sleep(ONE_MORE_LOOK_MS);
check("and then it asks no more", reads === settled, `${settled} reads, then ${reads}`);
running = true;
for (const handler of updated) handler({ properties: { info: { id: SESSION } } });
await shows(/comparting/, 5_000);
running = false;
noSummary = true;
check("it says that the last try failed", await shows(/izer +last try failed/, 10_000), shown);
noSummary = false;
check("and one look later that it is over", await shows(/izer +idle/, 10_000), shown);

// A collapsed sidebar has places of its own for the count, one of them for a session that Eidnara does not fold.
const preferences = { eidnara: { startCollapsed: true } };
writeFileSync(process.env.OPENCODE_TUI_PREFERENCES_FILE, JSON.stringify(preferences));
inParts = FOUR_IN_PARTS;
for (const folds of [true, false]) {
    compacts = folds;
    const collapsed = createSidebarContentSlot({ ...api, event: { on: () => () => undefined } });
    const view = await draw(collapsed);
    const name = `collapsed, with compaction ${folds ? "on" : "off"}, it has both roots too`;
    check(name, await shows(parts, 5_000, view), shown);
    check("and is collapsed", !shown.includes("Everything else"), shown);
    collapsed.dispose();
    view.renderer.destroy();
}
compacts = true;
inParts = {};
failing = true;
failure = UPDATED_SENTENCE;
const narrow = createSidebarContentSlot({ ...api, event: { on: () => () => undefined } });
const off = await draw(narrow);
check(
    "collapsed, an update leaves the one row",
    (await shows(OFF_ROW, 5_000, off)) && offRows() === 1,
    shown,
);
check("and no value either", !/Memor|History|Status|unknown/.test(shown), shown);
narrow.dispose();
off.renderer.destroy();
failing = false;

// Last, since Solid does not promise a whole screen behind a drawing that threw.
running = true;
undrawable = true;
const drawn = reads;
for (const handler of updated) handler({ properties: { info: { id: SESSION } } });
await Bun.sleep(2 * ONE_MORE_LOOK_MS);
check("a drawing that throws does not end the looks", reads > drawn + 1, `${reads - drawn} reads`);

slot.dispose();
closeRpc();
server.stop();
screen.renderer.destroy();
rmSync(directory, { recursive: true, force: true });
finish("smoke-sidebar");
