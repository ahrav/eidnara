/** A program of ours that asks at a terminal, and the user who answers it there. */

const DOWN = "\x1b[B";
const ENTER = "\r";
/** Behind this long without a word a question stands whole on the screen. */
const QUIET_MS = 300;
const PROGRAM_MS = 300_000;
/** No list of ours that is answered by its words is longer. */
const MAX_STEPS = 20;

/** `text` without the sequences that move the cursor, clear and colour. */
function plain(text: string): string {
    // biome-ignore lint/suspicious/noControlCharactersInRegex: the sequences begin with one.
    return text.replace(/\x1b\[[0-9;?]*[A-Za-z]/g, "").replaceAll("\r", "");
}

const lastOf = (pattern: RegExp, text: string): string | undefined =>
    [...text.matchAll(pattern)].at(-1)?.[1]?.trim();

export interface Asked {
    readonly question: string;
    /** The line that was taken. Empty where the question shows none. */
    readonly answer: string;
}

export interface Conversation {
    readonly exitCode: number;
    /** Each question that was asked, in order. */
    readonly asked: Asked[];
    /** All that stood on the screen. */
    readonly screen: string;
}

/**
 * Runs `command` at a pseudo terminal. A question that holds a key of `answers` is answered with the line that holds its
 * value, wherever it stands in the list, and each other one with Enter alone. It fails where a question refuses its answer.
 */
export async function answerAtTerminal(
    command: string[],
    options: { cwd: string; env: Record<string, string>; answers: Record<string, string> },
): Promise<Conversation> {
    let output = "";
    let heardAt = Date.now();
    const decoder = new TextDecoder();
    const child = Bun.spawn(command, {
        cwd: options.cwd,
        env: { ...options.env, TERM: "xterm-256color" },
        terminal: {
            cols: 240,
            rows: 80,
            data(_terminal, bytes) {
                output += decoder.decode(bytes, { stream: true });
                heardAt = Date.now();
            },
        },
    });
    const asked: Asked[] = [];
    let isOver = false;
    void child.exited.then(() => {
        isOver = true;
    });
    const send = (key: string): number => {
        const from = output.length;
        child.terminal?.write(key);
        return from;
    };
    try {
        const deadline = Date.now() + PROGRAM_MS;
        // What came since the question began, and since the last key: a key draws anew only what it changes.
        for (let begin = 0, from = 0, steps = 0; !isOver; await Bun.sleep(50)) {
            if (Date.now() > deadline) throw new Error("it is not over in time");
            const drawn = plain(output.slice(from)).trimEnd();
            // An open question ends with this corner, and a line that only tells something does not.
            if (Date.now() - heardAt < QUIET_MS || !drawn.endsWith("└")) continue;
            // A line that warns has the sign of a refused answer too. The open question draws its own behind each such line,
            // and what an arrow draws anew has none.
            if (lastOf(/^([◆▲]) /gm, drawn) === "▲")
                throw new Error(`"${asked.at(-1)?.question}" refuses its answer`);
            const question = lastOf(/◆ +(.*)/g, plain(output.slice(begin)));
            if (question === undefined) continue;
            // A line that informs has the sign of a chosen one, and stands ahead of the question.
            const open = drawn.slice(Math.max(0, drawn.lastIndexOf("\n◆ ")));
            const line = lastOf(/● +(.*)/g, open) ?? "";
            const wanted = Object.entries(options.answers).find(([key]) => question.includes(key));
            if (wanted !== undefined && !line.includes(wanted[1])) {
                if (++steps > MAX_STEPS) throw new Error(`"${question}" has no "${wanted[1]}"`);
                from = send(DOWN);
                continue;
            }
            asked.push({ question, answer: line });
            steps = 0;
            begin = from = send(ENTER);
        }
        return { exitCode: await child.exited, asked, screen: plain(output) };
    } catch (error) {
        throw new Error(`${String(error)}\n--- the terminal ---\n${plain(output)}`);
    } finally {
        child.kill("SIGKILL");
        child.terminal?.close();
    }
}
