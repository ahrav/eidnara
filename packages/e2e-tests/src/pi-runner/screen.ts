const ENTER = "\r";
const CTRL_C = "\x03";
/** Pi takes what comes at once for a paste, in which an Enter sends nothing. */
const TYPED_MS = 200;
/** Pi counts a second Ctrl+C as the word to end within half a second. */
const AGAIN_MS = 100;

/** Pi at a pseudo terminal, as its user has it, by the keys that they press. */
export class PiScreen {
    private output = "";
    private readonly child: Bun.Subprocess;

    /** `command` is the file that the user's `pi` runs. */
    constructor(command: string, cwd: string, env: Record<string, string>) {
        const decoder = new TextDecoder();
        this.child = Bun.spawn(["node", command], {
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

    /** All that was drawn, without the sequences that move the cursor and colour. */
    text(): string {
        return Bun.stripANSI(this.output);
    }

    /** Presses `keys` as they are, with no Enter behind them. */
    press(keys: string): void {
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
