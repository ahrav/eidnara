/** A program at a pseudo terminal, which `script` of util-linux gives it, and the screen as its user sees it. */
import { type ChildProcess, spawn } from "node:child_process";

export const ENTER = "\r";
export const DOWN = "\x1b[B";

/** Two columns wide: the East Asian scripts, and the pictures beyond the basic plane. */
const isWide = (code: number): boolean =>
    (code >= 0x1100 && code <= 0x115f) ||
    (code >= 0x2e80 && code <= 0xa4cf) ||
    (code >= 0xac00 && code <= 0xd7a3) ||
    (code >= 0xf900 && code <= 0xfaff) ||
    (code >= 0xfe30 && code <= 0xfe6f) ||
    (code >= 0xff00 && code <= 0xff60) ||
    (code >= 0x1f300 && code <= 0x1faff) ||
    (code >= 0x20000 && code <= 0x3fffd);
const isJoined = (code: number): boolean =>
    (code >= 0x300 && code <= 0x36f) || code === 0x200d || (code >= 0xfe00 && code <= 0xfe0f);

const ESC = "\x1b";
/** A control sequence with its parts, a string for the terminal, another escape, a control character, or one that is shown. */
const TOKEN = [
    `${ESC}\\[([<=>?]?)([\\d;:]*)[ -\\/]*([@-~])`,
    `${ESC}[\\]P_^][\\s\\S]*?(?:\x07|${ESC}\\\\)`,
    `${ESC}[()#%][\\s\\S]`,
    `${ESC}[^\\[\\]P_^()#%]`,
    `[^${ESC}]`,
].join("|");

/** What a terminal shows of a program's output: the sequences that move, erase and scroll. Colours and modes are left out. */
export class Screen {
    /** The lines that have left the top of the screen, as a terminal keeps them to scroll back to. */
    readonly above: string[] = [];
    private cells: string[][];
    private x = 0;
    private y = 0;
    private saved = [0, 0];
    private top = 0;
    private bottom: number;
    private rest = "";
    private main: string[][] | undefined;

    constructor(
        readonly cols: number,
        readonly rows: number,
        /** Where the terminal's own answers go, as a program waits for them ahead of its first picture. */
        private readonly reply: (answer: string) => void = () => undefined,
    ) {
        this.cells = this.blank();
        this.bottom = rows - 1;
    }

    private blank(): string[][] {
        return Array.from({ length: this.rows }, () => this.line());
    }
    private line(): string[] {
        return new Array<string>(this.cols).fill(" ");
    }

    text(): string {
        return this.cells
            .map((line) => line.join("").trimEnd())
            .join("\n")
            .trimEnd();
    }
    /** The screen with what has left it at the top. */
    all(): string {
        return [...this.above, this.text()].join("\n");
    }

    feed(chunk: string): void {
        const text = this.rest + chunk;
        this.rest = "";
        const token = new RegExp(TOKEN, "uy");
        while (token.lastIndex < text.length) {
            const at = token.lastIndex;
            const match = token.exec(text);
            if (match === null) {
                // A sequence that ends in the next chunk. One that never ends is given up.
                if (text.length - at < 65_536) this.rest = text.slice(at);
                return;
            }
            const [whole, prefix = "", values = "", final] = match;
            if (final !== undefined) this.control(prefix, values, final);
            else if (whole.startsWith("\x1b")) this.escape(whole);
            else this.put(whole);
        }
    }

    private put(char: string): void {
        const code = char.codePointAt(0) as number;
        if (char === "\r") this.x = 0;
        else if (char === "\n") this.feedLine();
        else if (char === "\b") this.x = Math.max(0, this.x - 1);
        else if (char === "\t") this.x = Math.min(this.cols - 1, (this.x >> 3) * 8 + 8);
        else if (code >= 0x20 && code !== 0x7f && !isJoined(code)) {
            const width = isWide(code) ? 2 : 1;
            if (this.x + width > this.cols) {
                this.x = 0;
                this.feedLine();
            }
            const line = this.cells[this.y] as string[];
            line[this.x] = char;
            if (width === 2) line[this.x + 1] = "";
            this.x += width;
        }
    }

    private feedLine(): void {
        if (this.y === this.bottom) this.scroll(1);
        else if (this.y < this.rows - 1) this.y += 1;
    }

    private scroll(by: number): void {
        for (let n = 0; n < Math.min(Math.abs(by), this.rows); n += 1) {
            const [from, to] = by > 0 ? [this.top, this.bottom] : [this.bottom, this.top];
            const [gone] = this.cells.splice(from, 1) as [string[]];
            this.cells.splice(to, 0, this.line());
            if (by > 0 && this.top === 0 && this.main === undefined)
                this.above.push(gone.join("").trimEnd());
        }
    }

    private escape(whole: string): void {
        if (whole === "\x1b7") this.saved = [this.x, this.y];
        else if (whole === "\x1b8") [this.x, this.y] = this.saved as [number, number];
        else if (whole === "\x1bM") {
            if (this.y === this.top) this.scroll(-1);
            else this.y = Math.max(0, this.y - 1);
        }
        // White on black, where a program asks for a colour.
        const colour = /^\](10|11|4;\d+);\?/.exec(whole.slice(1))?.[1];
        if (colour !== undefined)
            this.reply(
                `\x1b]${colour};rgb:${colour === "10" ? "ffff/ffff/ffff" : "0000/0000/0000"}\x1b\\`,
            );
    }

    private control(prefix: string, values: string, final: string): void {
        const numbers = values.split(/[;:]/).map(Number);
        const n = Math.max(1, numbers[0] || 1);
        const at = (value: number, most: number): number => Math.max(0, Math.min(most - 1, value));
        if (prefix === "?" && (final === "h" || final === "l")) {
            if (!numbers.some((mode) => mode === 1049 || mode === 47 || mode === 1047)) return;
            if (final === "h" && this.main === undefined) {
                this.main = this.cells;
                this.cells = this.blank();
            } else if (final === "l" && this.main !== undefined) {
                this.cells = this.main;
                this.main = undefined;
            }
            return;
        }
        // A mode that a program asks for is one that this terminal does not know.
        if (prefix === "?" && final === "p") this.reply(`\x1b[?${values};0$y`);
        if (prefix !== "") return;
        const line = this.cells[this.y] as string[];
        switch (final) {
            case "c":
                this.reply("\x1b[?62;22c");
                break;
            case "n":
                if (n === 6) this.reply(`\x1b[${this.y + 1};${this.x + 1}R`);
                break;
            case "A":
            case "F":
                this.y = at(this.y - n, this.rows);
                if (final === "F") this.x = 0;
                break;
            case "B":
            case "E":
                this.y = at(this.y + n, this.rows);
                if (final === "E") this.x = 0;
                break;
            case "C":
                this.x = at(this.x + n, this.cols);
                break;
            case "D":
                this.x = at(this.x - n, this.cols);
                break;
            case "G":
                this.x = at(n - 1, this.cols);
                break;
            case "d":
                this.y = at(n - 1, this.rows);
                break;
            case "H":
            case "f":
                this.y = at(n - 1, this.rows);
                this.x = at((numbers[1] || 1) - 1, this.cols);
                break;
            case "J":
                this.erase(numbers[0] ?? 0);
                break;
            case "K": {
                const [from, to] = [
                    [this.x, this.cols],
                    [0, this.x + 1],
                    [0, this.cols],
                ][numbers[0] ?? 0] ?? [0, 0];
                line.fill(" ", from, to);
                break;
            }
            case "X":
                line.fill(" ", this.x, this.x + n);
                break;
            case "P":
                line.splice(this.x, n);
                while (line.length < this.cols) line.push(" ");
                break;
            case "@":
                line.splice(this.x, 0, ...new Array<string>(Math.min(n, this.cols)).fill(" "));
                line.length = this.cols;
                break;
            case "L":
            case "M": {
                const top = this.top;
                this.top = Math.max(1, this.y);
                // Only the lines from here to the end of the region move, and none of them is kept to scroll back to.
                for (let count = 0; count < Math.min(n, this.rows); count += 1) {
                    if (final === "L") {
                        this.cells.splice(this.bottom, 1);
                        this.cells.splice(this.y, 0, this.line());
                    } else {
                        this.cells.splice(this.y, 1);
                        this.cells.splice(this.bottom, 0, this.line());
                    }
                }
                this.top = top;
                break;
            }
            case "S":
                this.scroll(n);
                break;
            case "T":
                this.scroll(-n);
                break;
            case "r":
                this.top = at(n - 1, this.rows);
                this.bottom = at((numbers[1] || this.rows) - 1, this.rows);
                this.x = 0;
                this.y = 0;
                break;
            case "s":
                this.saved = [this.x, this.y];
                break;
            case "u":
                [this.x, this.y] = this.saved as [number, number];
                break;
        }
    }

    private erase(what: number): void {
        const line = this.cells[this.y] as string[];
        if (what === 0) {
            line.fill(" ", this.x);
            for (let y = this.y + 1; y < this.rows; y += 1) this.cells[y] = this.line();
        } else if (what === 1) {
            line.fill(" ", 0, this.x + 1);
            for (let y = 0; y < this.y; y += 1) this.cells[y] = this.line();
        } else if (what === 2) this.cells = this.blank();
        else if (what === 3) this.above.length = 0;
    }
}

export interface Ended {
    readonly status: number | undefined;
}

const KEY_MS = 40;

export class Terminal {
    readonly screen: Screen;
    /** When the program last drew something. */
    drewAt = Date.now();
    private readonly child: ChildProcess;
    private ended: Ended | undefined;
    private readonly exit: Promise<Ended>;

    /** Runs `command`, a line for bash, with `env` alone. */
    constructor(
        command: string,
        options: { cwd: string; env: Record<string, string>; cols?: number; rows?: number },
    ) {
        const { cwd, env, cols = 150, rows = 46 } = options;
        this.screen = new Screen(cols, rows, (answer) => this.press(answer));
        // `script` gives a terminal of no size where it has none itself, and its `-e` hands the status on.
        this.child = spawn(
            "script",
            ["-qefc", `stty rows ${rows} cols ${cols}; ${command}`, "/dev/null"],
            { cwd, env: { ...env, SHELL: "/bin/bash" }, stdio: ["pipe", "pipe", "pipe"] },
        );
        const decoder = new TextDecoder();
        const draw = (bytes: Uint8Array): void => {
            this.screen.feed(decoder.decode(bytes, { stream: true }));
            this.drewAt = Date.now();
        };
        this.child.stdout?.on("data", draw);
        this.child.stderr?.on("data", draw);
        this.child.stdin?.on("error", () => undefined);
        this.exit = new Promise((resolve) => {
            const end = (status: number | undefined): void => {
                this.ended ??= { status };
                resolve(this.ended);
            };
            this.child.once("error", () => end(undefined));
            this.child.once("close", (status) => end(status ?? undefined));
        });
    }

    get isOver(): boolean {
        return this.ended !== undefined;
    }
    press(keys: string): void {
        this.child.stdin?.write(keys);
    }
    /** Presses `keys`, and waits until the program has drawn what came of them. */
    async pressed(keys: string): Promise<void> {
        const at = Date.now();
        this.press(keys);
        while (!this.isOver && this.drewAt < at && Date.now() - at < 3_000) await sleep(20);
        await this.settled(250, 5_000);
    }
    /** Types a message as a person does, by keys and not as a paste, and sends it. */
    async say(text: string): Promise<void> {
        for (const part of text.match(/[\s\S]{1,8}/gu) ?? []) {
            this.press(part);
            await sleep(KEY_MS);
        }
        await sleep(300);
        this.press(ENTER);
    }
    /** Waits until nothing was drawn for `quiet` ms. */
    async settled(quiet = 400, most = 15_000): Promise<void> {
        const end = Date.now() + most;
        while (!this.isOver && Date.now() < end && Date.now() - this.drewAt < quiet)
            await sleep(50);
    }
    async over(ms: number): Promise<Ended | undefined> {
        return Promise.race([this.exit, sleep(ms).then(() => this.ended)]);
    }
    kill(): void {
        if (!this.isOver) this.child.kill("SIGKILL");
    }
}

export const sleep = (ms: number): Promise<void> =>
    new Promise((resolve) => setTimeout(resolve, ms));
