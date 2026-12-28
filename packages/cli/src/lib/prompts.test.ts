import { describe, expect, it } from "bun:test";
import { PassThrough } from "node:stream";
import { stripVTControlCharacters } from "node:util";
import { confirm } from "./prompts";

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
