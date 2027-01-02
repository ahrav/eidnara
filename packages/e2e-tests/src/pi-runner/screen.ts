import { waitFor } from "../bedrock-peer/scenario";

const ENTER = "\r";
const CTRL_C = "\x03";
/** Pi takes what comes at once for a paste, in which an Enter sends nothing. */
const TYPED_MS = 200;
/** Pi counts a second Ctrl+C as the word to end within half a second. */
const AGAIN_MS = 100;
const DRAWN_MS = 60_000;

/** Pi at a pseudo terminal, as its user has it, by the keys that they press. */
export class PiScreen {
    private output = "";
    /** Where in the text the last keys were pressed. */
    private pressedAt = 0;
    private readonly child: Bun.Subprocess;

    /** `command` is the file that the user's `pi` runs, and `typed` what they type behind `pi`. */
    constructor(
        command: string,
        cwd: string,
        env: Record<string, string>,
        typed: readonly string[] = [],
    ) {
        const decoder = new TextDecoder();
        this.child = Bun.spawn(["node", command, ...typed], {
            cwd,
            env: { ...env, TERM: "xterm-256color" },
            terminal: {
                cols: 160,
                rows: 50,
                data: (_terminal, bytes) => {
                    this.output += decoder.decode(bytes, { stream: true });
                },
            },
        });
    }

    /** All that was drawn since the last keys, without the sequences that move the cursor and colour. */
    text(): string {
        return Bun.stripANSI(this.output).slice(this.pressedAt);
    }

    /** Waits until `text` was drawn since the last keys. */
    async until(text: string): Promise<void> {
        const isDrawn = () => this.text().includes(text) || undefined;
        await waitFor(`"${text}" on Pi's screen`, isDrawn, DRAWN_MS, () =>
            this.text().slice(-3_000),
        );
    }

    /** Presses `keys` as they are, with no Enter behind them. */
    press(keys: string): void {
        this.pressedAt = Bun.stripANSI(this.output).length;
        this.child.terminal?.write(keys);
    }

    async say(text: string): Promise<void> {
        this.press(text);
        await Bun.sleep(TYPED_MS);
        this.press(ENTER);
    }

    async quit(): Promise<void> {
        this.press(CTRL_C);
        await Bun.sleep(AGAIN_MS);
        this.press(CTRL_C);
        await this.child.exited;
    }

    async close(): Promise<void> {
        this.child.kill("SIGKILL");
        await this.child.exited;
        this.child.terminal?.close();
    }
}
