/**
 * The count of `rules-that-arrive.ts` over the made-up messages of `rules-that-arrive.jsonl`. `EIDNARA_E2E_UPDATE_TO` names
 * the install of a build that takes each of these messages in.
 */
import { describe, expect, it } from "bun:test";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { count, type Message, readMessages, stands } from "./rules-that-arrive";

const RELEASE = process.env.EIDNARA_E2E_UPDATE_TO ?? "";
const MADE_UP = readMessages(join(import.meta.dir, "rules-that-arrive.jsonl"));
const RULES = MADE_UP.flatMap(({ rules }) => rules).length;

const plain = (
    messages: readonly Message[],
    named?: (message: Message) => readonly string[],
    say?: (line: string) => void,
) => count(messages, { release: RELEASE, situations: ["plain"], atOnce: 3, named, say });

describe("the count of rules that arrive", () => {
    it("finds a rule over a line's indent and behind the block's escapes, and no part of one", () => {
        const block = "mem_1: User stated: Write `List&lt;Item&gt;` &amp;\n  never `&amp;lt;`.";
        expect(stands(block, "Write `List<Item>` &\nnever `&lt;`.")).toBe(true);
        expect(stands(block, "Write `List<Item>` & never `&lt;`. Always.")).toBe(false);
    });

    it("names the line of a message that it cannot read, and not its text", () => {
        const dir = mkdtempSync(join(tmpdir(), "eidnara-messages-"));
        const file = join(dir, "messages.jsonl");
        const good = JSON.stringify({ id: "a", text: "Sign each commit.", rules: [] });
        try {
            for (const bad of [
                "Sign",
                '{"id":"b","text":"Sign"}',
                '{"id":"b","text":"c","rules":[" "]}',
            ]) {
                writeFileSync(file, `${good}\n\n${bad}\n`);
                expect(() => readMessages(file)).toThrow(
                    /^line 3 of the messages has no id, text and list of rules$/,
                );
            }
        } finally {
            rmSync(dir, { recursive: true, force: true });
        }
    });

    it.skipIf(RELEASE === "")("has every made-up rule in the next session", async () => {
        expect((await plain(MADE_UP)).get("plain")).toEqual({
            notRead: 0,
            rulesNotRead: 0,
            rules: RULES,
            arrived: RULES,
        });
    });

    it.skipIf(RELEASE === "")("has one fewer where the extractor leaves one out", async () => {
        const leftOut = MADE_UP.find(({ id }) => id === "two-rules")?.rules[1];
        const named = ({ rules }: Message) => rules.filter((rule) => rule !== leftOut);
        expect((await plain(MADE_UP, named)).get("plain")).toEqual({
            notRead: 0,
            rulesNotRead: 0,
            rules: RULES,
            arrived: RULES - 1,
        });
    });

    it.skipIf(RELEASE === "")(
        "counts a rule that README keeps out of the block as not there",
        async () => {
            const rule = "Always sort the imports of a module by their path.";
            const list = { id: "list", text: `From now on:\n\n- ${rule}`, rules: [rule] };
            expect((await plain([list])).get("plain")).toEqual({
                notRead: 0,
                rulesNotRead: 0,
                rules: 1,
                arrived: 0,
            });
        },
    );

    it.skipIf(RELEASE === "")(
        "counts a case that failed apart, by its id and its step",
        async () => {
            const said: string[] = [];
            const unlike = {
                id: "unlike",
                text: "Sign each commit.",
                rules: ["Sign every commit."],
            };
            const counts = await plain([unlike], undefined, (line) => said.push(line));
            expect(counts.get("plain")).toEqual({
                notRead: 1,
                rulesNotRead: 1,
                rules: 1,
                arrived: 0,
            });
            expect(said).toEqual([
                "NOT READ: unlike, plain, a label that is not in the message word for word",
            ]);
        },
    );

    it.skipIf(RELEASE !== "")("prints why it skips", () => {
        console.log("[rules-that-arrive] SKIPPED: EIDNARA_E2E_UPDATE_TO names no install");
    });
});
