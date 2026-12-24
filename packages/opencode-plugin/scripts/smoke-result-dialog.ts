// Draws the shipped result dialog on a terminal of 80 columns by 24 rows, where OpenCode places a
// dialog of 60 columns a quarter down, reads it to its end by keyboard and copies it by mouse. The
// preload swaps in the build of `solid-js` that renders, as OpenCode does.

import "@opentui/solid/preload";
import { join } from "node:path";
import { check, finish, installRuntimeRegistryStandIn, pluginRoot } from "./tui-smoke";

const WIDTH = 80;
const HEIGHT = 24;
const CLOSING_LINE = "enter or esc close";

type Dialog = (props: { api: unknown; title: string; message: string }) => never;

installRuntimeRegistryStandIn();
const solid = await import("@opentui/solid");
const compiledDialog = join(pluginRoot, "src/tui-compiled/result-dialog.tsx");
const { ResultDialog } = (await import(compiledDialog)) as { ResultDialog: Dialog };

/** Opens the dialog as OpenCode does and gives what one screen shows of it. */
async function open(title: string, message: string) {
    let closed = 0;
    const api = {
        theme: { current: { text: "#ffffff", textMuted: "#808080" } },
        ui: { dialog: { clear: () => closed++ } },
        renderer: { getSelection: () => screen.renderer.getSelection() },
    };
    const screen = await solid.testRender(
        () => {
            const frame = solid.createElement("box");
            solid.setProp(frame, "width", 60);
            solid.setProp(frame, "marginTop", Math.floor(HEIGHT / 4));
            solid.setProp(frame, "paddingTop", 1);
            const props = { api, title, message };
            solid.insert(frame, () => solid.createComponent(ResultDialog, props));
            return frame;
        },
        { width: WIDTH, height: HEIGHT },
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
    return { frames, text, press, copyAll, releaseOnClosingLine, closed: () => closed, close };
}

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

finish("smoke-result-dialog");
