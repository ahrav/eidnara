import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { answerAtTerminal } from "./terminal-answers";

/** For a program that starts Bun, waits by itself for more than a second and is drawn on a busy host. */
const RUN_MS = 60_000;

/** The questions of `eidnara setup` by its own prompts. It prints what it was answered as its last line. */
const PROGRAM = `
import { confirm, log, outro, selectAutocomplete, selectOne, spinner, text } from ${JSON.stringify(join(import.meta.dir, "../../cli/src/lib/prompts.ts"))};
const s = spinner();
s.start("Looking");
await Bun.sleep(400);
s.stop("Found 2 models");
const option = (value: string) => ({ label: value, value });
const taken = [await selectOne("History summarizer", ["Keep it", "Choose a model", "No summarizer: remove it"].map(option))];
log.success("a line with the sign of an open question");
log.info("a line with the sign of a chosen answer");
await Bun.sleep(1_000);
log.warn("a line with the sign of a refused answer");
taken.push(await selectAutocomplete("Select a model", ["a/one", "b/two"].map(option)));
log.warn("another one");
taken.push(String(await confirm("Is it so?", false)));
log.info("another line with the sign of a chosen answer");
taken.push(await text("A name?", { initialValue: "standing" }));
outro("Done");
console.log("TAKEN " + JSON.stringify(taken));
process.exit(3);
`;

describe("a program that asks at a terminal", () => {
    let dir: string;
    let command: string[];
    beforeAll(() => {
        dir = mkdtempSync(join(tmpdir(), "eidnara-terminal-"));
        command = [process.execPath, join(dir, "asks.ts")];
        writeFileSync(command[1] as string, PROGRAM);
    });
    afterAll(() => rmSync(dir, { recursive: true, force: true }));

    const run = (answers: Record<string, string>) =>
        answerAtTerminal(command, {
            cwd: dir,
            env: { PATH: process.env.PATH ?? "", HOME: dir },
            answers,
        });
    const takenBy = ({ screen }: { screen: string }) =>
        JSON.parse(/TAKEN (.*)/.exec(screen)?.[1] ?? "[]") as string[];

    it(
        "is answered with the line that holds the given words, and with Enter elsewhere",
        async () => {
            const said = await run({
                "History summarizer": "No summarizer",
                "Select a model": "b/two",
            });
            expect(takenBy(said)).toEqual([
                "No summarizer: remove it",
                "b/two",
                "false",
                "standing",
            ]);
            expect(said.exitCode).toBe(3);
            expect(said.asked.map(({ question }) => question)).toEqual([
                "History summarizer",
                "Select a model",
                "Is it so?",
                "A name?",
            ]);
            expect(said.asked[0]?.answer).toBe("No summarizer: remove it");
            // A question for a text shows no chosen line, whatever a line ahead of it looks like.
            expect(said.asked[3]?.answer).toBe("");
        },
        RUN_MS,
    );

    it(
        "is answered with what stands first where nothing is given",
        async () => {
            const said = await run({ "Select a model": "a/one" });
            expect(takenBy(said)).toEqual(["Keep it", "a/one", "false", "standing"]);
        },
        RUN_MS,
    );

    it(
        "takes no model of the list by Enter alone, and fails with what the question says",
        async () => {
            await expect(run({})).rejects.toThrow(
                /"Select a model" refuses its answer[\s\S]*Nothing is chosen yet\./,
            );
        },
        RUN_MS,
    );

    it(
        "fails with the screen where no line holds the words",
        async () => {
            const failed = run({ "History summarizer": "Nowhere" });
            await expect(failed).rejects.toThrow(
                /"History summarizer" has no "Nowhere"[\s\S]*Keep it/,
            );
        },
        RUN_MS,
    );
});
