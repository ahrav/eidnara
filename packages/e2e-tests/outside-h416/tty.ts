/**
 * Outside seat h416 (use, ergonomics; O5.3): runs a command at a pseudo terminal and types scripted keys.
 * Each step waits for a text that must stand on the screen since the last key, then sends its keys.
 * Returns all that stood on the screen, without cursor and colour sequences. No part of a tree that lands.
 */
export interface TtyStep {
    after: string;
    send: string;
    /** Done ahead of the keys, as a person does something in another window. */
    before?: () => void;
}

export interface TtyRun {
    screen: string;
    exit: number | "killed at the time limit";
    stepsDone: number;
}

/** A cursor or colour sequence of the terminal. */
const SEQUENCE = new RegExp(`${String.fromCharCode(27)}\\[[0-9;?]*[A-Za-z]`, "g");

const plain = (text: string): string =>
    text
        .replace(SEQUENCE, "")
        .replaceAll("\r", "");

const keys = (send: string): string =>
    send
        .replaceAll("<ENTER>", "\r")
        .replaceAll("<DOWN>", "\x1b[B")
        .replaceAll("<UP>", "\x1b[A")
        .replaceAll("<ESC>", "\x1b")
        .replaceAll("<CTRL-C>", "\x03");

export async function runAtTerminal(
    command: string[],
    steps: TtyStep[],
    options: { env: Record<string, string>; cwd: string; timeoutMs: number; cols?: number },
): Promise<TtyRun> {
    let output = "";
    let heardAt = Date.now();
    const decoder = new TextDecoder();
    const child = Bun.spawn(command, {
        env: { ...options.env, TERM: "xterm-256color" },
        cwd: options.cwd,
        terminal: {
            cols: options.cols ?? 200,
            rows: 60,
            data(_terminal, bytes) {
                output += decoder.decode(bytes, { stream: true });
                heardAt = Date.now();
            },
        },
    });
    let over = false;
    void child.exited.then(() => {
        over = true;
    });
    const deadline = Date.now() + options.timeoutMs;
    let from = 0;
    let stepsDone = 0;
    for (const step of steps) {
        while (!over && Date.now() < deadline) {
            await Bun.sleep(50);
            if (Date.now() - heardAt < 400) continue;
            if (plain(output.slice(from)).includes(step.after)) break;
        }
        if (over || Date.now() >= deadline) break;
        from = output.length;
        step.before?.();
        child.terminal?.write(keys(step.send));
        stepsDone += 1;
    }
    while (!over && Date.now() < deadline) await Bun.sleep(100);
    if (!over) child.kill("SIGKILL");
    const exit = over ? await child.exited : ("killed at the time limit" as const);
    child.terminal?.close();
    return { screen: plain(output), exit, stepsDone };
}
