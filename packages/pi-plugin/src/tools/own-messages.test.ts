import { describe, expect, it } from "bun:test";

import {
    type OwnEntry,
    renderOwnMessages,
    searchOwnMessages,
    unsentMessages,
} from "./own-messages";

const message = (id: string, role: string, text: string): OwnEntry => ({
    type: "message",
    id,
    message: { role, content: [{ type: "text", text }] },
});

/** Five messages, a compaction that keeps from the fourth, and one more message behind it. */
const BRANCH: OwnEntry[] = [
    message("m1", "user", "The retry policy of the uploader is kept in conf/zephyr-retry.toml."),
    message("m2", "assistant", "Noted, the policy file is set up."),
    message("m3", "toolResult", "retry policy uploader dump: secret-looking tool output"),
    message("m4", "user", "Now look at the uploader retry counters in the dashboard."),
    { type: "compaction", id: "c1", firstKeptEntryId: "m4" },
    message("m5", "assistant", "The retry counters of the uploader look fine."),
];

describe("the search of a session's own file", () => {
    it("reads the user's and the assistant's messages ahead of the entry that the newest compaction keeps from", () => {
        // A reading of the whole branch would give m4 and m5 too, which the request still holds, and one of every
        // entry would give the tool's output m3.
        expect(unsentMessages(BRANCH).map(({ entryId }) => entryId)).toEqual(["m1", "m2"]);
    });

    it("reads nothing of a branch without a compaction, since Pi sends each of its messages", () => {
        expect(unsentMessages(BRANCH.filter(({ type }) => type !== "compaction"))).toEqual([]);
        expect(searchOwnMessages(BRANCH.slice(0, 4), "uploader retry policy")).toEqual([]);
    });

    it("finds a message by two words of the question and shows the words around them", () => {
        const hits = searchOwnMessages(BRANCH, "where is the uploader retry policy kept");
        expect(hits.map(({ entryId, role }) => [entryId, role])).toEqual([["m1", "user"]]);
        expect(hits[0]?.snippet).toContain("conf/zephyr-retry.toml");
    });

    it("takes one word of a longer question for no hit, and the one word of a short one for a hit", () => {
        // m2 holds "policy" alone of the three words. A search by any word would give it.
        expect(searchOwnMessages(BRANCH, "policy dashboard counters")).toEqual([]);
        expect(searchOwnMessages(BRANCH, "policy").map(({ entryId }) => entryId)).toEqual([
            "m2",
            "m1",
        ]);
    });

    it("puts the message with the rarer words first and cuts at the limit", () => {
        const branch: OwnEntry[] = [
            message("a", "user", "alpha beta"),
            message("b", "user", "alpha beta gamma"),
            message("c", "user", "alpha beta"),
            { type: "compaction", id: "k", firstKeptEntryId: "end" },
            message("end", "user", "the kept one"),
        ];
        // Each holds alpha and beta; b alone holds gamma, so it counts for more. Of a and c, which count alike, the
        // newer one comes first.
        expect(searchOwnMessages(branch, "alpha beta gamma").map(({ entryId }) => entryId)).toEqual(
            ["b", "c", "a"],
        );
        expect(
            searchOwnMessages(branch, "alpha beta gamma", 1).map(({ entryId }) => entryId),
        ).toEqual(["b"]);
    });

    it("renders nothing for no hit, and each hit with its writer and its entry", () => {
        expect(renderOwnMessages([])).toBe("");
        const text = renderOwnMessages([{ entryId: "m1", role: "user", snippet: "the words" }]);
        expect(text).toContain("[the user, entry m1] the words");
        expect(text).toStartWith("From this session's own file");
    });
});
