import { describe, expect, it } from "bun:test";
import { callerOf } from "./bedrock-peer/answers";
import { faultsOf, foldedIn, numbered, numberedAnswer, numbersToFold } from "./numbered-talk";
import { PI_COMPACTED } from "./whole-history";

const HISTORY = `<session-history>\n## 1-3 · told\nIt was told: ${[1, 2, 3].map(numbered).join(" ")}\n</session-history>`;
const SINCE = `<session-history-since>\n## 4-4 · told\nIt was told: ${numbered(4)}\n</session-history-since>`;

describe("a conversation whose messages are numbered", () => {
    it("is whole where each number stands once, in a message or in a summary", () => {
        const request = `${HISTORY}\n${SINCE}\n${numbered(5)} Go on.\n${numbered(6)} Noted.\n${numbered(7)} And?`;
        expect(faultsOf(request, 7)).toEqual([]);
        expect(foldedIn(request)).toEqual([1, 2, 3, 4]);
    });

    it("names what a request lacks and what it has twice", () => {
        const request = `${HISTORY}\n${numbered(3)} Noted.\n${numbered(6)} And?`;
        expect(faultsOf(request, 6)).toEqual(["lacks 4-5", "has twice 3"]);
    });

    it("has a summarizer that hands on the numbers of what it folds, and of nothing ahead of that", () => {
        const messages = `Before: ${numbered(1)}\n<new_messages>\n[2] U: ${numbered(2)} Filler.\n[3] A: ${numbered(3)} Noted.\n</new_messages>`;
        const request = { system: "", messages, lastUser: messages };
        expect(callerOf(request)).toBe("history_summarizer");
        expect(numbersToFold(messages)).toEqual([2, 3]);
        const told = numberedAnswer("history_summarizer", request) ?? "";
        expect(told).toContain('start="2" end="3"');
        for (const tier of ["p1", "p2", "p3"])
            expect(told).toContain(`<${tier}>It was told: (m0002) (m0003)</${tier}>`);
    });

    it("answers the newest number, and leaves a title and an unnumbered prompt to the script", () => {
        const lastUser = `${HISTORY}\n${numbered(8)} Go on.`;
        const request = { system: "", messages: lastUser, lastUser };
        expect(numberedAnswer("conversation", request)).toBe("(m0009) Noted.");
        const title = { ...request, system: "You are a title generator" };
        expect(numberedAnswer("conversation", title)).toBeUndefined();
        const plain = { system: "", messages: "Hello.", lastUser: "Hello." };
        expect(numberedAnswer("conversation", plain)).toBeUndefined();
    });

    it("may have the last message under Pi's own row beside it, and no other", () => {
        const row = `${PI_COMPACTED}\n\n${HISTORY}`;
        const kept = `${row}\n${numbered(3)} Go on.\n${numbered(4)} Noted.\n${numbered(5)} And?`;
        expect(faultsOf(kept, 5)).toEqual([]);
        expect(faultsOf(kept.replace(row, HISTORY), 5)).toEqual(["has twice 3"]);
        expect(faultsOf(`${kept} ${numbered(2)} ${numbered(4)}`, 5)).toEqual(["has twice 2, 4"]);
    });
});
