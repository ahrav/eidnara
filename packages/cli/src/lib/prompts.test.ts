import { describe, expect, it } from "bun:test";
import { PassThrough } from "node:stream";
import { stripVTControlCharacters } from "node:util";
import { confirm, selectAutocomplete } from "./prompts";

/**
 * Asks each question behind the one before it, and types `keys` one at a time. A number is a rest, in milliseconds. `ahead`
 * is typed before the first question stands.
 */
async function typed(keys: (string | number)[], questions: [string, boolean][], ahead = "") {
    const [input, output] = [new PassThrough(), new PassThrough()];
    if (ahead !== "") {
        // As a spinner leaves the input.
        input.pause();
        input.write(ahead);
    }
    let screen = "";
    output.on("data", (drawn) => {
        screen += drawn;
    });
    const answers: boolean[] = [];
    const over = (async () => {
        for (const [message, defaultYes] of questions)
            answers.push(await confirm(message, defaultYes, { input, output }));
    })();
    /** How many questions were answered behind each key and each rest. */
    const answered: number[] = [];
    for (const key of keys) {
        await Bun.sleep(20);
        if (typeof key === "string") input.write(key);
        await Bun.sleep(typeof key === "string" ? 20 : key);
        answered.push(answers.length);
    }
    await over;
    return { answers, answered, screen: stripVTControlCharacters(screen) };
}

const TWO: [string, boolean][] = [
    ["First?", false],
    ["Second?", true],
];

describe("a question with Yes and No", () => {
    it("takes the Enter behind a letter for its own, and not for the next question", async () => {
        const { answers, answered } = await typed(["y", "\r", "n", "\r"], TWO);
        expect(answers).toEqual([true, false]);
        expect(answered).toEqual([0, 1, 1, 2]);
    });

    it("leaves the next question open, however long it stands", async () => {
        const { answers, answered } = await typed(["y", "\r", 700, "n", "\r"], TWO);
        expect(answers).toEqual([true, false]);
        expect(answered).toEqual([0, 1, 1, 1, 2]);
    });

    it("answers by a letter alone a moment later", async () => {
        const { answers, answered } = await typed(["y", 700, "n", 700], TWO);
        expect(answers).toEqual([true, false]);
        expect(answered).toEqual([0, 1, 1, 2]);
    });

    it("lets a letter be taken back, in either case, and shows the choice", async () => {
        const { answers, screen } = await typed(["Y", "N", "\r"], [["Fetch it?", false]]);
        expect(answers).toEqual([false]);
        expect(screen).toContain("Fetch it?");
        expect(screen).toContain("● Yes / ○ No");
    });

    it("takes no key that was typed before it stood, and ends by a Ctrl-C among them", async () => {
        for (const ahead of ["\r", "y", "y\r\r"]) {
            const { answers, answered } = await typed([700, "n", "\r"], [["Go on?", true]], ahead);
            expect(answers).toEqual([false]);
            expect(answered).toEqual([0, 0, 1]);
        }
        await expect(typed([], [["Go on?", true]], "\r\u0003")).rejects.toThrow("Cancelled.");
    });

    it("answers with what it opened on by Enter alone, and by an arrow with the other", async () => {
        for (const defaultYes of [true, false]) {
            expect((await typed(["\r"], [["Go on?", defaultYes]])).answers).toEqual([defaultYes]);
            const moved = await typed(["\x1b[C", "\r"], [["Go on?", defaultYes]]);
            expect(moved.answers).toEqual([!defaultYes]);
        }
    });
});

describe("a list that is searched by typing", () => {
    const [HAIKU, SONNET] = ["anthropic/claude-haiku-4-5", "anthropic/claude-sonnet-5"];

    async function searched(keys: string[], initialValue?: string) {
        const [input, output] = [new PassThrough(), new PassThrough()];
        let screen = "";
        output.on("data", (drawn) => {
            screen += drawn;
        });
        const options = [HAIKU, SONNET].map((value) => ({ label: value, value }));
        const over = selectAutocomplete("Which?", options, { initialValue }, { input, output });
        for (const key of keys) {
            await Bun.sleep(20);
            input.write(key);
        }
        return { answer: await over, screen: stripVTControlCharacters(screen) };
    }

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
