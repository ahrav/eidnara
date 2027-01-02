/** The questions of `eidnara setup` at a terminal, and the person who answers them. */
import type { Home } from "./home";
import { DOWN, ENTER, sleep, type Terminal } from "./terminal";

export interface Answer {
    /** Words of the question. */
    readonly question: string;
    /** Words of the line that is taken. */
    readonly line: string;
    /** What is typed into the list's filter first. */
    readonly typed?: string;
}

export interface Talk {
    readonly status: number | undefined;
    readonly seconds: number;
    /** Each question as it was asked, with the line that was taken. */
    readonly asked: readonly { readonly question: string; readonly answer: string }[];
    readonly screen: string;
}

const MOST_MS = 600_000;
const MOST_STEPS = 12;

/** The open question, which is the last one on the screen and ends with a corner. */
function openQuestion(terminal: Terminal): { question: string; body: string } | undefined {
    const lines = terminal.screen.all().trimEnd().split("\n");
    if (lines.at(-1)?.trim() !== "└") return undefined;
    const from = lines.map((line) => line.startsWith("◆")).lastIndexOf(true);
    if (from < 0) return undefined;
    return {
        question: (lines[from] as string).replace(/^◆\s*/, ""),
        body: lines.slice(from).join("\n"),
    };
}

/** Runs `command`, and answers each question by `answers`, or by Enter alone where none of them is meant. */
export async function answerQuestions(
    home: Home,
    command: string,
    cwd: string,
    answers: readonly Answer[],
): Promise<Talk> {
    const began = Date.now();
    const terminal = home.open(command, cwd);
    const asked: { question: string; answer: string }[] = [];
    const chosen = (body: string): string => /● +(.*?)(?: \/ ○.*)?$/m.exec(body)?.[1]?.trim() ?? "";
    try {
        while (!terminal.isOver) {
            if (Date.now() - began > MOST_MS) throw new Error("it is not over in ten minutes");
            await terminal.settled(500, 2_000);
            const open = openQuestion(terminal);
            if (open === undefined || Date.now() - terminal.drewAt < 400) {
                await sleep(50);
                continue;
            }
            const answer = answers.find(({ question }) => open.body.includes(question));
            if (answer?.typed !== undefined) await terminal.pressed(answer.typed);
            let line = chosen(openQuestion(terminal)?.body ?? "");
            for (let step = 0; answer !== undefined && !line.includes(answer.line); step += 1) {
                if (step === MOST_STEPS)
                    throw new Error(`"${open.question}" has no line "${answer.line}"`);
                await terminal.pressed(DOWN);
                line = chosen(openQuestion(terminal)?.body ?? "");
            }
            asked.push({ question: open.question, answer: line });
            await terminal.pressed(ENTER);
        }
        const ended = await terminal.over(5_000);
        return {
            status: ended?.status,
            seconds: (Date.now() - began) / 1_000,
            asked,
            screen: terminal.screen.all().trim(),
        };
    } catch (error) {
        throw new Error(
            `${error instanceof Error ? error.message : error}. The screen was:\n${terminal.screen.text()}`,
        );
    } finally {
        terminal.kill();
    }
}
