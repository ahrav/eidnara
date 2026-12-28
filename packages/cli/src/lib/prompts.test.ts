import { describe, expect, it } from "bun:test";
import { spawnSync } from "node:child_process";
import { join } from "node:path";
import { PassThrough } from "node:stream";
import { stripVTControlCharacters } from "node:util";
import { confirm, isPromptCancelledError, selectAutocomplete } from "./prompts";

/** A terminal of a test's own: its keys, what is drawn, and a clock that stands until the test moves it. */
function screenOf() {
    const [input, output] = [new PassThrough(), new PassThrough()];
    let drawn = "";
    output.on("data", (piece) => {
        drawn += piece;
    });
    let now = 0;
    let waits: { until: number; then: () => void }[] = [];
    /** Lets the streams hand on what they hold. */
    const rest = async (): Promise<void> => {
        for (let turn = 0; turn < 5; turn += 1) await new Promise(setImmediate);
    };
    const move = async (ms: number): Promise<void> => {
        await rest();
        now += ms;
        const due = waits.filter(({ until }) => until <= now);
        waits = waits.filter(({ until }) => until > now);
        for (const { then } of due) then();
        await rest();
    };
    return {
        terminal: {
            input,
            output,
            after: (ms: number, then: () => void) => {
                const wait = { until: now + ms, then };
                waits.push(wait);
                return () => {
                    waits = waits.filter((other) => other !== wait);
                };
            },
        },
        move,
        press: async (keys: string): Promise<void> => {
            input.write(keys);
            await rest();
        },
        /** How many waits stand: what the next question has yet to drop, or a letter. */
        waiting: () => waits.length,
        raw: () => drawn,
        screen: () => stripVTControlCharacters(drawn),
    };
}

const [ENTER, LINE_FEED, CTRL_C, CTRL_D, ESCAPE] = ["\r", "\n", "\u0003", "\u0004", "\u001b"];
/** The time in which a question drops what was typed ahead of it. */
const DROP = 10;

/**
 * Asks each question behind the one before it, and types `keys` one at a time. A number is a rest, in milliseconds. `ahead`
 * is typed before the first question stands.
 */
async function typed(keys: (string | number)[], questions: [string, boolean][], ahead = "") {
    const { terminal, move, press, waiting, raw, screen } = screenOf();
    if (ahead !== "") {
        // As a spinner leaves the input.
        terminal.input.pause();
        terminal.input.write(ahead);
    }
    const answers: boolean[] = [];
    let end: unknown;
    const over = (async () => {
        for (const [message, defaultYes] of questions)
            answers.push(await confirm(message, defaultYes, terminal));
    })().catch((error: unknown) => {
        end = error;
    });
    /** How many questions were answered behind each key and each rest. */
    const answered: number[] = [];
    await move(DROP);
    for (const key of keys) {
        const before = answers.length;
        if (typeof key === "string") await press(key);
        else await move(key);
        answered.push(answers.length);
        // The next question drops what was typed ahead of it before it stands.
        if (answers.length > before) await move(DROP);
    }
    if (end === undefined && answers.length === questions.length) await over;
    return { answers, answered, isEnded: isPromptCancelledError(end), waiting, raw, screen };
}

const TWO: [string, boolean][] = [
    ["First?", false],
    ["Second?", true],
];

describe("a question with Yes and No", () => {
    it("takes the Enter behind a letter for its own, and not for the next question", async () => {
        const { answers, answered } = await typed(["y", ENTER, "n", ENTER], TWO);
        expect(answers).toEqual([true, false]);
        expect(answered).toEqual([0, 1, 1, 2]);
    });

    it("leaves the next question open, however long it stands", async () => {
        const { answers, answered } = await typed(["y", ENTER, 60_000, "n", ENTER], TWO);
        expect(answers).toEqual([true, false]);
        expect(answered).toEqual([0, 1, 1, 1, 2]);
    });

    it("answers by a letter alone half a second later", async () => {
        const { answers, answered } = await typed(["y", 499, 1, "n", 500], TWO);
        expect(answers).toEqual([true, false]);
        expect(answered).toEqual([0, 0, 1, 1, 2]);
    });

    it("lets a letter be taken back, in either case, and shows the choice", async () => {
        const { answers, screen } = await typed(["Y", "N", ENTER], [["Fetch it?", false]]);
        expect(answers).toEqual([false]);
        expect(screen()).toContain("Fetch it?");
        expect(screen()).toContain("● Yes / ○ No");
    });

    it("takes a line feed for an Enter, behind a letter and alone", async () => {
        for (const [letter, said] of [
            ["n", false],
            ["y", true],
        ] as const) {
            for (const keys of [[letter, LINE_FEED], [`${letter}${LINE_FEED}`]]) {
                const { answers, answered } = await typed(keys, TWO);
                expect(answers).toEqual([said]);
                expect(answered.at(-1)).toBe(1);
            }
        }
        for (const defaultYes of [true, false])
            expect((await typed([LINE_FEED], [["Go on?", defaultYes]])).answers).toEqual([
                defaultYes,
            ]);
    });

    it("takes no key that was typed before it stood", async () => {
        for (const ahead of [ENTER, "y", `y${ENTER}${ENTER}`, ESCAPE]) {
            const { answers, answered } = await typed(
                [60_000, "n", ENTER],
                [["Go on?", true]],
                ahead,
            );
            expect(answers).toEqual([false]);
            expect(answered).toEqual([0, 0, 1]);
        }
    });

    it("loses no answer to the half of an arrow that was typed before it stood", async () => {
        // The half comes ahead of the first question, or in one piece with the Enter that ends it.
        for (const half of [ESCAPE, `${ESCAPE}[`, `${ESCAPE}[1`]) {
            const ahead = await typed(["n", ENTER], [["Go on?", true]], half);
            expect([half, ahead.answers]).toEqual([half, [false]]);
            const behind = await typed([`${ENTER}${half}`, "n", ENTER], TWO);
            expect([half, behind.answers]).toEqual([half, [false, false]]);
        }
    });

    it("answers with what it opened on by Enter alone, and by an arrow with the other", async () => {
        for (const defaultYes of [true, false]) {
            expect((await typed([ENTER], [["Go on?", defaultYes]])).answers).toEqual([defaultYes]);
            const moved = await typed([`${ESCAPE}[C`, ENTER], [["Go on?", defaultYes]]);
            expect(moved.answers).toEqual([!defaultYes]);
        }
    });

    it.each([
        ["Ctrl-C", CTRL_C],
        ["Ctrl-D", CTRL_D],
        ["a Ctrl-C behind an Escape in one read", `${ESCAPE}${CTRL_C}`],
        ["a Ctrl-D behind the half of an arrow", `${ESCAPE}[${CTRL_D}`],
    ])("ends by %s, alone, behind a letter, in one piece with an Enter, and typed ahead", async (_, key) => {
        for (const [keys, ahead, said] of [
            [[key], "", []],
            [["y", key, 60_000], "", []],
            [[`${ENTER}${key}`], "", []],
            [[], `${ENTER}${key}`, []],
            [["y", ENTER, key], "", [true]],
        ] as [string[], string, boolean[]][]) {
            const { answers, isEnded, waiting, raw } = await typed(keys, TWO, ahead);
            expect([keys, isEnded, answers]).toEqual([keys, true, said]);
            // No letter waits any more, and the cursor is there again.
            expect(waiting()).toBe(0);
            expect(raw().lastIndexOf("\u001b[?25h")).toBeGreaterThanOrEqual(
                raw().lastIndexOf("\u001b[?25l"),
            );
        }
    });

    it("ends with its input, also where a letter waits and where the input was over before", async () => {
        for (const letter of ["", "y"]) {
            const { terminal, move, press, waiting, raw } = screenOf();
            const asked = confirm("Go on?", true, terminal).catch((error: unknown) => error);
            await move(DROP);
            if (letter !== "") await press(letter);
            terminal.input.end();
            expect(isPromptCancelledError(await asked)).toBe(true);
            expect(waiting()).toBe(0);
            expect(raw().lastIndexOf("\u001b[?25h")).toBeGreaterThan(
                raw().lastIndexOf("\u001b[?25l"),
            );
            const next = confirm("And now?", true, terminal).catch((error: unknown) => error);
            await move(DROP);
            expect(isPromptCancelledError(await next)).toBe(true);
        }
    });
});

describe("a spinner", () => {
    // Clack answers a Ctrl-C under it with `process.exit(0)`. The command runs under Node.js, and Bun gives another status
    // where one is set as the process ends.
    it.each([
        ["that turns", "", 0, 1],
        ["that turns, with a status of its own", "", 143, 143],
        ["that has stopped", 's.stop("Found it");', 0, 0],
    ])("%s: the status with which the process ends", (_, stop, status, seen) => {
        const code = `const { spinner } = await import(${JSON.stringify(join(import.meta.dir, "prompts.ts"))}); const s = spinner(); s.start("Looking"); ${stop} process.exit(${status});`;
        const ended = spawnSync("node", ["-e", code], { encoding: "utf8" });
        expect([ended.status, ended.stderr]).toEqual([seen, ""]);
    });

    it.each([
        ["a Ctrl-C", "\x03", "", 1],
        ["a Ctrl-C behind another key in one read", "a\x03", "", 1],
        ["a Ctrl-C behind one that Clack has not answered yet", "\r\r\x03", "", 1],
        ["a Ctrl-C behind an Escape in one read", `${ESCAPE}\x03`, "", 1],
        ["a Ctrl-C behind the half of an arrow", `${ESCAPE}[\x03`, "", 1],
        ["Ctrl-D", CTRL_D, "", 1],
        ["SIGINT", "", "SIGINT", 1],
        ["SIGTERM", "", "SIGTERM", 143],
        ["SIGHUP", "", "SIGHUP", 129],
        ["another key", "a", "", 7],
    ])("ends the command by %s, and by no other key", (_, input, signal, seen) => {
        const code = `const { spinner } = await import(${JSON.stringify(join(import.meta.dir, "prompts.ts"))}); spinner().start("Looking"); setTimeout(() => process.exit(7), 1000); if ("${signal}") process.kill(process.pid, "${signal}");`;
        const ended = spawnSync("node", ["-e", code], { encoding: "utf8", input });
        expect([ended.status, ended.stderr]).toEqual([seen, ""]);
    });

    // As setup asks a harness for its version, and the loop hears of nothing until the harness has answered.
    it.each([
        ["a timer", "setTimeout(work, 1);"],
        ["a read", 'process.getBuiltinModule("node:fs").readFile("package.json", work);'],
        ["a promise", "await null; work();"],
        [
            "another spinner behind it",
            "setTimeout(() => { work(); spinner().start('And now'); }, 1);",
        ],
    ])("hears a signal that came while the command worked without a pause, begun by %s", (_, begin) => {
        const code = `const { spinner } = await import(${JSON.stringify(join(import.meta.dir, "prompts.ts"))}); const s = spinner(); s.start("Looking"); const work = () => { process.kill(process.pid, "SIGTERM"); for (const until = Date.now() + 100; Date.now() < until; ); s.stop("Found it"); }; setTimeout(() => process.exit(7), 1000); ${begin}`;
        const ended = spawnSync("node", ["-e", code], { encoding: "utf8" });
        expect([ended.status, ended.stderr]).toEqual([143, ""]);
    });

    it("gives the keys and the signals back once it has stopped", () => {
        const code = `const { spinner } = await import(${JSON.stringify(join(import.meta.dir, "prompts.ts"))}); const count = () => ["SIGINT", "SIGTERM", "SIGHUP", "exit"].map((name) => process.listenerCount(name)).concat(process.stdin.listenerCount("keypress")).join(); const before = count(); const s = spinner(); s.start("Looking"); s.stop("Found it"); await new Promise((then) => setTimeout(then, 50)); console.error(before === count());`;
        const ended = spawnSync("node", ["-e", code], { encoding: "utf8" });
        expect([ended.status, ended.stderr]).toEqual([0, "true\n"]);
    });
});

describe("a list that is searched by typing", () => {
    const [HAIKU, SONNET] = ["anthropic/claude-haiku-4-5", "anthropic/claude-sonnet-5"];

    async function searched(keys: string[], initialValue?: string) {
        const { terminal, move, press, screen } = screenOf();
        const options = [HAIKU, SONNET].map((value) => ({ label: value, value }));
        const over = selectAutocomplete("Which?", options, { initialValue }, terminal);
        // A key can end the list ahead of the wait for its answer.
        over.catch(() => undefined);
        await move(DROP);
        for (const key of keys) await press(key);
        return { answer: await over, screen: screen() };
    }

    it("ends by Ctrl-D and with its input, as by Ctrl-C", async () => {
        for (const key of [CTRL_C, CTRL_D, `son${CTRL_D}`])
            await expect(searched([key])).rejects.toThrow("Cancelled.");
        const { terminal, move } = screenOf();
        const options = [{ label: HAIKU, value: HAIKU }];
        const over = selectAutocomplete("Which?", options, {}, terminal).catch((error) => error);
        await move(DROP);
        terminal.input.end();
        expect(isPromptCancelledError(await over)).toBe(true);
    });

    it("stays where nothing matches, says so, and goes on with the word once it is mended", async () => {
        const [BACK, ENTER] = ["\u007f", "\r"];
        const { answer, screen } = await searched(["sonet", ENTER, BACK, BACK, "net", ENTER]);
        expect(answer).toBe(SONNET);
        expect(screen).toContain("No line of the list has that. Change what you typed.");
    });

    it("stays there with a model that stands, too, and keeps that one by Enter alone", async () => {
        const [BACK, ENTER] = ["\u007f", "\r"];
        expect((await searched([ENTER], SONNET)).answer).toBe(SONNET);
        const keys = ["x", ENTER, BACK, "haiku", ENTER];
        const { answer, screen } = await searched(keys, SONNET);
        expect(answer).toBe(HAIKU);
        expect(screen).toContain("No line of the list has that.");
    });

    it("puts the cursor on a model for a word that (none) has as well", async () => {
        const [DOWN, BACK, ENTER] = ["\u001b[B", "\u007f", "\r"];
        // Behind a refusal the arrow would take the first model.
        for (const word of ["e", "ON"]) {
            const { answer, screen } = await searched([word, ENTER, DOWN, ENTER]);
            expect([word, answer]).toEqual([word, word === "e" ? HAIKU : SONNET]);
            expect(screen).not.toContain("Nothing is chosen yet");
        }
        // Without the word every line is back, and the cursor stays where it is shown.
        const emptied = await searched(["e", BACK, ENTER]);
        expect(emptied.answer).toBe(HAIKU);
        expect(emptied.screen).toContain(`○ (none)\n│  ● ${HAIKU}`);
    });

    it("finds a word with blanks around it", async () => {
        expect((await searched([" Haiku ", "\r"])).answer).toBe(HAIKU);
    });
});
