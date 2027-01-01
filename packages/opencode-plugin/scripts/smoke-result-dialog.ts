// Draws the shipped dialogs on a terminal of 80 columns by 24 rows, where OpenCode places a
// dialog of 60 columns a quarter down. It reads an answer to its end by keyboard and copies it by
// mouse. It looks for what needs the user at the top of the status, reads that to its end, and reads
// it once more on 40 columns. The preload swaps in the build of `solid-js` that renders, as OpenCode
// does.

import "@opentui/solid/preload";
import { join } from "node:path";
import {
    MEMORY_EXTRACTION_WAITS_NOTICE as EXTRACTION,
    WAITING_MESSAGES_EXPIRE,
} from "../src/shared/memory-capture";
import { youngCheckoutSentence } from "../src/testing/checkout-tree";
import { memoryReadsAs } from "../src/testing/named-person";
import { check, finish, installRuntimeRegistryStandIn, pluginRoot } from "./tui-smoke";

const WIDTH = 80;
const HEIGHT = 24;
const CLOSING_LINE = "enter or esc close";

type Dialog = (props: { api: unknown } & Record<string, unknown>) => never;

installRuntimeRegistryStandIn();
const solid = await import("@opentui/solid");
const compiled = join(pluginRoot, "src/tui-compiled");
const { ResultDialog, WaitDialog } = (await import(join(compiled, "result-dialog.tsx"))) as {
    ResultDialog: Dialog;
    WaitDialog: Dialog;
};
const { StatusDialog } = (await import(join(compiled, "index.tsx"))) as { StatusDialog: Dialog };

/** Opens a dialog as OpenCode does and gives what one screen shows of it. */
async function draw(dialog: Dialog, title: string, own: Record<string, unknown>, columns = WIDTH) {
    let closed = 0;
    const api = {
        theme: {
            current: {
                text: "#ffffff",
                textMuted: "#808080",
                accent: "#00ffff",
                warning: "#ffff00",
                error: "#ff0000",
            },
        },
        ui: { dialog: { clear: () => closed++ } },
        renderer: { getSelection: () => screen.renderer.getSelection() },
    };
    const screen = await solid.testRender(
        () => {
            const frame = solid.createElement("box");
            solid.setProp(frame, "width", Math.min(60, columns - 2));
            solid.setProp(frame, "marginTop", Math.floor(HEIGHT / 4));
            solid.setProp(frame, "paddingTop", 1);
            const props = { api, ...own };
            solid.insert(frame, () => solid.createComponent(dialog, props));
            return frame;
        },
        { width: columns, height: HEIGHT },
    );
    /** Every screen that was read, for a check that fails. */
    const frames: string[] = [];
    /** A screen that no longer changes: a scroll bar that comes narrows the text, which wraps anew. */
    const settled = async (): Promise<string> => {
        let frame = "";
        for (let drawn = 0; drawn < 20; drawn++) {
            await screen.renderOnce();
            const next = screen.captureCharFrame();
            if (next === frame) {
                frames.push(frame);
                return frame;
            }
            frame = next;
        }
        throw new Error(`"${title}" does not settle:\n${frame}`);
    };
    /** The rows of the text between the title and the closing line, without the scroll bar. */
    const rows = async (): Promise<{ y: number; row: string }[]> => {
        const frame = await settled();
        const all = frame.split("\n").map((row) => row.replace(/[^\x20-\x7e]/g, " ").trimEnd());
        const top = all.findIndex((row) => row.includes(title));
        const bottom = all.findIndex((row) => row.includes(CLOSING_LINE));
        if (top < 0 || bottom < top) throw new Error(`"${title}" lost its frame:\n${frame}`);
        return all
            .map((row, y) => ({ y, row }))
            .slice(top + 1, bottom)
            .filter(({ row }) => row.trim() !== "");
    };
    const text = async () => (await rows()).map(({ row }) => row);
    const press = (key: string) => screen.mockInput.pressKeys([key]);
    /** What a drag copies that holds the first letter while the text scrolls to its last. */
    const copyAll = async (): Promise<string> => {
        const [first] = await rows();
        if (!first) throw new Error(`"${title}" shows no text`);
        await screen.mockMouse.pressDown(first.row.search(/\S/), first.y);
        let last = first;
        let before = "";
        for (;;) {
            const shown = await rows();
            last = shown.at(-1) ?? last;
            const now = shown.map(({ row }) => row).join("\n");
            if (now === before) break;
            before = now;
            await press("ARROW_DOWN");
        }
        await screen.mockMouse.moveTo(last.row.length, last.y);
        await screen.mockMouse.release(last.row.length, last.y);
        await settled();
        return screen.renderer.getSelection()?.getSelectedText() ?? "";
    };
    /** Where the closing line stands on the screen. */
    const closingLine = async (): Promise<{ x: number; y: number }> => {
        const all = (await settled()).split("\n");
        const y = all.findIndex((row) => row.includes(CLOSING_LINE));
        return { x: all[y]?.indexOf(CLOSING_LINE) ?? 0, y };
    };
    /** Presses the mouse on the text or on the closing line, and lets it go on the closing line. */
    const releaseOnClosingLine = async (from: "text" | "line"): Promise<void> => {
        const line = await closingLine();
        const [first] = await rows();
        const start = from === "line" || !first ? line : { x: first.row.search(/\S/), y: first.y };
        await screen.mockMouse.pressDown(start.x, start.y);
        if (from === "text") await screen.mockMouse.moveTo(line.x, line.y);
        await screen.mockMouse.release(line.x, line.y);
        await settled();
    };
    const close = () => screen.renderer.destroy();
    return {
        frames,
        settled,
        text,
        press,
        copyAll,
        releaseOnClosingLine,
        closed: () => closed,
        close,
    };
}

const squeezed = (text: string) => text.replace(/[^\x20-\x7e]|\s/g, "");
const open = (title: string, message: string) => draw(ResultDialog, title, { title, message });

/** All of the text, joined from the screens that each press of the down arrow shows. */
async function readToTheEnd(dialog: Awaited<ReturnType<typeof open>>): Promise<string> {
    const rows = await dialog.text();
    let shown = rows.slice();
    for (;;) {
        await dialog.press("ARROW_DOWN");
        const next = await dialog.text();
        let moved = 0;
        while (moved < shown.length && shown.slice(moved).some((row, at) => row !== next[at])) {
            moved++;
        }
        if (moved === 0) return rows.join("").replace(/\s+/g, "");
        rows.push(...next.slice(next.length - moved));
        shown = next;
    }
}

/** An id of 512 bytes, the longest one stored, in which no two rows are alike. */
const longId = (name: string, end = ".") =>
    Array.from({ length: 200 }, (_, at) => `${name}${at}${end}`)
        .join("")
        .slice(0, 512);
const wide = Array.from({ length: 170 }, (_, at) => String.fromCodePoint(0x4e00 + at)).join("");
/** The longest form the command gives an id: every byte of 510 takes three characters. */
const encodedId = `--id=${encodeURIComponent(wide)}`;

// The second id has no place at which a line may break.
const ids = [longId("a"), longId("b", "x"), longId("c")];
const listed = (id: string) => `- ${id}\n  block: A rule.`;
const back = (id: string) => `/eidnara-memory-mark mark_stale ${id}`;
const rejected = (id: string) => `To take it back, run:\n${back(id)}\nReceipt #12.`;
for (const [title, message, wanted] of [
    ["A page of long ids", ids.map(listed).join("\n"), ids],
    ["A rejection", rejected(longId("r")), [back(longId("r")), "Receipt #12."]],
    ["An encoded id", rejected(encodedId), [back(encodedId), "Receipt #12."]],
] as const) {
    const reader = await open(title, message);
    const read = await readToTheEnd(reader);
    const copier = await open(title, message);
    const copied = await copier.copyAll();
    let whole = true;
    for (const part of wanted) {
        const name = part.length > 40 ? `${part.slice(0, 40)}…` : part;
        const shows = read.includes(part.replace(/\s+/g, ""));
        const copies = copied.includes(part);
        check(`"${title}" shows ${name} whole`, shows, read);
        check(`"${title}" copies ${name} in one piece`, copies, copied);
        whole &&= shows && copies;
    }
    if (!whole) console.log([...reader.frames, "THE COPY", ...copier.frames].join("\n=====\n"));
    reader.close();
    copier.close();
}

const short = await open("A short answer", "Nothing was written.");
check("a short answer takes one row", (await short.text()).length === 1);
await short.press("RETURN");
await short.text();
check("enter closes the dialog once", short.closed() === 1, `closed ${short.closed()} times`);
short.close();

const clicked = await open("A click", "Nothing was written.");
await clicked.releaseOnClosingLine("text");
check("a drag that ends on the closing line closes nothing", clicked.closed() === 0);
clicked.close();
const click = await open("A click", "Nothing was written.");
await click.releaseOnClosingLine("line");
check("a click on the closing line closes the dialog once", click.closed() === 1);
click.close();

const WAITS = "Preparing augmentation… Press Escape to cancel. Your prompt is then not sent.";
const wait = await draw(WaitDialog, "/eidnara-aug", { title: "/eidnara-aug", message: WAITS }, 40);
await wait.press("RETURN");
const waiting = squeezed(await wait.settled());
check(
    "40 columns show the wait whole",
    waiting.includes(squeezed(`/eidnara-aug${WAITS}`)),
    waiting,
);
check("enter ends no wait", wait.closed() === 0);
wait.close();

const TRANSFORM_ERROR = "the last pass failed";
const NO_SUMMARY =
    "The last try to summarize this session failed. The call to `openai/gpt-6` was refused.";
const ROOTS =
    "⚠ configuration root mismatch: the daemon reads /home/a/.config/eidnara/eidnara.jsonc";
const RESTART = "and this plugin reads /srv/a/eidnara/eidnara.jsonc; run `eidnara daemon restart`.";
/** A session of usual size with every warning, both sections and all rows of the logger. */
const status = {
    usagePercentage: 14.6,
    inputTokens: 24_600,
    contextLimit: 168_000,
    executeThreshold: 65,
    systemPromptTokens: 6_200,
    docsTokens: 1_100,
    factTokens: 0,
    profileTokens: 0,
    history_segmentTokens: 2_100,
    history_segmentCount: 4,
    historyBlockTokens: 2_100,
    memoryTokens: 900,
    memoryCount: 12,
    memoryState: "available",
    // As long as the server cuts them.
    memoryRoot: "…worktrees/the-first-repo",
    blockRoot: "…he-first-repo/services/a",
    conversationTokens: 5_200,
    toolCallTokens: 3_900,
    toolDefinitionTokens: 5_200,
    totalTags: 41,
    protectedTagCount: 20,
    pendingOpsCount: 0,
    history_summarizerRunning: true,
    lastResponseTime: 0,
    boundaryPresent: true,
    cacheTtl: "5m",
    cacheRemainingMs: 0,
    cacheExpired: false,
    isSubagent: false,
    compressionBudget: null,
    awsCredentials: "environment ready",
    loggerDiagnostics: {
        swallowedWriteCount: 3,
        lastErrorMessage: "disk full",
        lastErrorTime: "2026-01-02T03:04:05.000Z",
    },
    compactionTiming: ["### Compaction Timing", "- Firings 4, published 4"],
    foldAuthorityLines: ["### Fold Authority", "- On disk: Eidnara folds", `- ${ROOTS} ${RESTART}`],
    lastTransformError: TRANSFORM_ERROR,
    summarizerNotice: { short: "not for this window", text: NO_SUMMARY },
    memoryNotice: EXTRACTION,
};

/** What each press of the down arrow shows of the status on a terminal of `columns`, past its end. */
async function scrollStatus(columns: number, own = {}): Promise<string[][]> {
    const s = { ...status, ...own };
    const dialog = await draw(StatusDialog, "Eidnara Status", { s }, columns);
    const screens: string[][] = [];
    for (let presses = 0; presses < 80; presses++) {
        screens.push((await dialog.text()).map((row) => row.trim()));
        await dialog.press("ARROW_DOWN");
    }
    dialog.close();
    return screens;
}
const shows = (screens: string[][], row: RegExp) => screens.flat().some((shown) => row.test(shown));
const printed = (screens: string[][]) => screens.map((rows) => rows.join("\n")).join("\n=====\n");

const usual = await scrollStatus(WIDTH);
const top = squeezed(usual[0]?.join("") ?? "");
// At 80 by 24 with every warning on, no capture row and no message that waits, the opening screen ends inside the last
// sentence of the last warning, which says when a message can be dropped: the screen holds the setup notice up to there,
// and the text the dialog scrolls through holds it whole.
const command = EXTRACTION.replace(WAITING_MESSAGES_EXPIRE, "");
for (const part of [TRANSFORM_ERROR, NO_SUMMARY, `${ROOTS} ${RESTART}`, command]) {
    const name = part.length > 40 ? `${part.slice(0, 40)}…` : part;
    check(`the status opens with "${name}"`, top.includes(squeezed(part)), top);
}
const isWhole = usual.some((rows) => squeezed(rows.join("")).includes(squeezed(EXTRACTION)));
check("the status scrolls to the whole setup notice", isWhole, printed(usual));
const end = usual.at(-1)?.at(-1) ?? "";
check("the status scrolls to its last row", /^Last error time .*05\.000Z$/.test(end), end);
check("the status says who folds", shows(usual, /^On disk: Eidnara folds$/), printed(usual));
let warnings = 0;
let before = 0;
for (const rows of usual) {
    const now = rows.filter((row) => row.includes("configuration root mismatch")).length;
    warnings += Math.max(0, now - before);
    before = now;
}
check("a warning stands in the status once", warnings === 1, printed(usual));
check("a label and its value stand apart", shows(usual, /^Auto-execute +at TTL/), printed(usual));
const rest = /^Everything else\* .*%\)$/;
check("the status names the part that nobody measured", shows(usual, rest), printed(usual));
const summary = /^HistorySummarizer +comparting$/;
check("the status says that a summary runs", shows(usual, summary), printed(usual));
const marked = await scrollStatus(WIDTH, {
    memoryCount: 4,
    memoryMarkedStale: { count: 2, atLeast: false },
    // The roots follow the count, and a row between them would be the count's.
    memoryRoot: undefined,
    blockRoot: undefined,
    windowUnderFloor: 12_000,
});
const noWindow =
    "Context: no window for this model (12,000 tokens stated; Eidnara reads one from 16,000 on)";
const saysNoWindow = (screens: string[][]) =>
    screens.some((rows) => squeezed(rows.join("")).includes(squeezed(noWindow)));
check("the status says that the model has no window", saysNoWindow(marked), printed(marked));
check("the status says so of no other model", !saysNoWindow(usual), printed(usual));
const memories = marked.some((rows) => squeezed(rows.join("")).includes("Memories4(2markedstale)"));
check("the status counts the memories marked stale apart", memories, printed(marked));

const narrow = await scrollStatus(40);
for (const [label, row] of [
    ["Protected tags", /^Protected tags +20$/],
    ["HistorySegments", /^HistorySegments +4$/],
] as const) {
    check(`40 columns show "${label}" with its value`, shows(narrow, row), printed(narrow));
}

// Beside another section a long path goes on in a second row, so the rows are read as one text.
const unfolded = await scrollStatus(WIDTH, { compaction_enabled: false });
const roots =
    /12Countofworktrees\/the-first-repoBlockofhe-first-repo\/services\/a(CompactionTiming|Reductions)/;
for (const [name, screens] of [
    ["80 columns", usual],
    ["40 columns", narrow],
    ["compaction off", unfolded],
] as const) {
    const drawn = screens.some((rows) => roots.test(squeezed(rows.join(""))));
    check(
        `${name}: both roots stand whole under the count, and no count of the block`,
        drawn,
        printed(screens),
    );
}
for (const row of [/^Count of +worktrees\//, /^Block of +he-first-/]) {
    check(`80 columns: a row begins as ${row}`, shows(usual, row), printed(usual));
}

const PERSON = "Name: alice (from /home/a/.config/eidnara/eidnara.jsonc, read at noon)";
const READS_AS = memoryReadsAs("bob");
const REFUSED =
    "Capture is refused for this session: Eidnara keeps it for another folder, or under another name than the one it has now, or under none. So what you type in it is not kept for new memory. To save memory here, start a new session and type it again there.";
const YOUNG_CHECKOUT = youngCheckoutSentence("2d ago");
for (const [name, columns] of [
    ["80 columns", WIDTH],
    ["40 columns", 40],
] as const) {
    const screens = await scrollStatus(columns, {
        // The server sends the notice for a session of one root alone.
        blockRoot: undefined,
        checkoutNotice: YOUNG_CHECKOUT,
        personLine: `${PERSON}\n${READS_AS}`,
        captureStatus: REFUSED,
    });
    const isNamed = screens.some((rows) => squeezed(rows.join("")).includes(squeezed(PERSON)));
    check(`${name}: the status says whose name the session has`, isNamed, printed(screens));
    const second = squeezed(READS_AS);
    const isBehind = screens.some((rows) =>
        squeezed(rows.join("")).includes(squeezed(PERSON) + second),
    );
    check(`${name}: and behind it whom its memory commands read as`, isBehind, printed(screens));
    const begins = screens.some((rows) => rows.some((row) => /^\W*The memory/.test(row)));
    check(`${name}: on a line of its own`, begins, printed(screens));
    const notice = squeezed(YOUNG_CHECKOUT);
    const drawn = screens.some((rows) => squeezed(rows.join("")).includes(notice));
    check(`${name}: the notice on a young checkout stands whole`, drawn, printed(screens));
    const refusal = screens.some((rows) => squeezed(rows.join("")).includes(squeezed(REFUSED)));
    check(`${name}: a refused session's status says so whole`, refusal, printed(screens));
}

finish("smoke-result-dialog");
