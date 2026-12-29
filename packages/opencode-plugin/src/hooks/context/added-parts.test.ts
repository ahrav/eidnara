import { describe, expect, it } from "bun:test";

import { findAddedParts, handOn, hasItsBytes, partDigest, slotsWithout } from "./added-parts";

type Part = { id?: string; type: string; text?: string; url?: string };
const row = (id: string | undefined, role: string, ...parts: Part[]) => ({
    info: { ...(id ? { id } : {}), role },
    parts,
});
const text = (id: string, text: string) => ({
    id,
    sessionID: "s1",
    messageID: "m1",
    type: "text",
    text,
});
const SKILLS = "Look for a skill ahead of each task.";
const PROMPT = text("p1", "Write the notes.");
/** As "Superpowers" makes it: a copy of its neighbour, id and all, with another text. */
const COPY = { ...PROMPT, text: SKILLS };
const NOTE = { ...PROMPT, text: "a note behind it" };
const FILE = { ...PROMPT, id: "f1", type: "file", text: undefined, url: "data:,one" };
delete FILE.text;
const M0 = row(undefined, "user", { type: "text", text: "the history" });

/** OpenCode's database: the data of each part under its id, which the data itself does not have. */
const storing =
    (...parts: Part[]) =>
    (messageId: string, shared: readonly string[]): Map<string, string> => {
        const digests = new Map<string, string>();
        for (const { id, type, text, url } of messageId === "m1" ? parts : [])
            if (id !== undefined && shared.includes(id))
                digests.set(id, partDigest(JSON.parse(JSON.stringify({ url, text, type }))));
        return digests;
    };

describe("what another plugin put into the first prompt", () => {
    it("is what shares the id of a part and not the data that OpenCode has stored for that", () => {
        for (const [parts, stored, own] of [
            [[COPY, PROMPT], [PROMPT], [PROMPT]],
            [[PROMPT, COPY], [PROMPT], [PROMPT]],
            [
                [COPY, FILE, PROMPT],
                [FILE, PROMPT],
                [FILE, PROMPT],
            ],
            [[{ ...FILE, type: "text", text: SKILLS }, FILE, PROMPT], [FILE], [FILE, PROMPT]],
            [[{ ...FILE, url: "data:,two" }, FILE], [FILE], [FILE]],
            [[COPY, PROMPT, NOTE], [PROMPT], [PROMPT]],
        ] as [Part[], Part[], Part[]][]) {
            const message = row("m1", "user", ...parts);
            const later = row("m2", "user", COPY, PROMPT);
            const target: unknown[] = [row("m0", "assistant", PROMPT), message, later];
            const given = [...target];
            const added = findAddedParts(target, storing(...stored));
            if (!added) throw new Error("no part was found");
            const read = slotsWithout(added, target, 0, 3) as unknown[];
            expect(read).toEqual([given[0], { ...message, parts: own }, later] as never);
            // Each read of a pass gives the same objects, wherever its window begins.
            expect(slotsWithout(added, target, 1, 3)?.[0]).toBe(read[1]);
            expect(slotsWithout(added, target, 2, 3)).toEqual([later]);
            // OpenCode's own array and objects stay as they are.
            for (const [at, slot] of given.entries()) expect(target[at]).toBe(slot);
            expect(message.parts).toEqual(parts);
            handOn(read, added);
            expect(read[1]).toBe(message);
        }
    });

    it("is left where it cannot be told for certain", () => {
        const second = text("p2", "And the date.");
        const edited = { ...PROMPT, text: "Write the notes, please." };
        for (const [parts, stored] of [
            // OpenCode's database cannot be read, or has no such part.
            [[COPY, PROMPT], []],
            // The user has edited the prompt, and what is stored is still the old one.
            [[COPY, edited], [PROMPT]],
            // The copy has the text of another stored part. That is stored under that part's own id.
            [
                [edited, { ...PROMPT, text: second.text }, second],
                [PROMPT, second],
            ],
            // The copies are alike.
            [[PROMPT, { ...PROMPT }], [PROMPT]],
            // Another file than the stored one, and no other sign of whose it is.
            [
                [
                    { ...FILE, url: "data:,two" },
                    { ...FILE, url: "data:,three" },
                ],
                [FILE],
            ],
            // One of two pairs says nothing.
            [[COPY, PROMPT, { ...second, text: SKILLS }, second], [PROMPT]],
            // An added part between two of OpenCode's, which has no place once the daemon has written those.
            [
                [PROMPT, { ...second, text: SKILLS }, second],
                [PROMPT, second],
            ],
            // A part with no id: nothing says that OpenCode has not made it.
            [[{ type: "text", text: SKILLS }, PROMPT], [PROMPT]],
            [[{ type: "text", text: SKILLS }, COPY, PROMPT], [PROMPT]],
            // Parts that share no id, also one that OpenCode has not stored, and a message of one part.
            [[PROMPT, second], [PROMPT]],
            [[PROMPT], [PROMPT]],
        ] as [Part[], Part[]][])
            expect(
                findAddedParts([row("m1", "user", ...parts)], storing(...stored)),
            ).toBeUndefined();
    });

    it("asks OpenCode's database for a part whose id two have, and for no other", () => {
        const asked: string[] = [];
        const ask = (messageId: string, shared: readonly string[]) => {
            asked.push(`${messageId}/${shared}`);
            return storing(PROMPT)(messageId, shared);
        };
        findAddedParts([row("m1", "user", PROMPT, FILE)], ask);
        expect(asked).toEqual([]);
        findAddedParts([row("m1", "user", COPY, PROMPT, FILE)], ask);
        expect(asked).toEqual(["m1/p1"]);
    });

    it("goes out where it stands without Eidnara, and behind a summary at the front as well", () => {
        const begin = () => {
            const target: unknown[] = [
                row("m1", "user", COPY, PROMPT, NOTE),
                row("m2", "assistant"),
            ];
            const added = findAddedParts(target, storing(PROMPT));
            if (!added) throw new Error("no part was found");
            return { target: slotsWithout(added, target, 0, 2) as unknown[], added };
        };
        const tagged = row("m1", "user", { ...PROMPT, text: "§1§ Write the notes." });
        const first = begin();
        first.target.splice(0, 2, M0, tagged);
        handOn(first.target, first.added);
        // Without Eidnara the text is the first of all, and the note is behind the prompt.
        expect(first.target).toEqual([
            { ...M0, parts: [COPY, ...M0.parts] },
            { ...tagged, parts: [...tagged.parts, NOTE] },
        ] as never);
        expect((first.target[0] as typeof M0).parts[0]).toBe(COPY);

        const alone = begin();
        alone.target.splice(0, 2, tagged);
        handOn(alone.target, alone.added);
        expect(alone.target).toEqual([
            { ...tagged, parts: [COPY, ...tagged.parts, NOTE] },
        ] as never);

        const kept = begin();
        kept.target.unshift(M0);
        handOn(kept.target, kept.added);
        expect(kept.target).toEqual([
            { ...M0, parts: [COPY, ...M0.parts] },
            row("m1", "user", PROMPT, NOTE),
            row("m2", "assistant"),
        ] as never);

        const folded = begin();
        folded.target.splice(0, 2, M0, row("m9", "user", PROMPT));
        handOn(folded.target, folded.added);
        expect(folded.target).toEqual([
            { ...M0, parts: [COPY, ...M0.parts, NOTE] },
            row("m9", "user", PROMPT),
        ] as never);
        // The next pass can take from the daemon's message, so that one is copied and not changed.
        expect(M0.parts).toHaveLength(1);

        const bytes = [COPY, NOTE].map((part) => JSON.stringify(part).length + 1);
        expect(folded.added.bytes).toBe(bytes[0]! + bytes[1]!);

        const none = begin();
        none.target.splice(0, 2, row("m3", "assistant"));
        handOn(none.target, none.added);
        expect(none.target).toEqual([row("m3", "assistant")]);
    });

    it("is read with the message as it stands once the host has changed that", () => {
        const changes: [string, (message: ReturnType<typeof row>) => void][] = [
            ["a part is replaced", ({ parts }) => (parts[1] = { ...PROMPT, text: "Another." })],
            ["a part is added", ({ parts }) => parts.push(NOTE)],
            ["a part is taken", ({ parts }) => parts.pop()],
            ["the parts are replaced", (message) => (message.parts = [PROMPT])],
            ["the info is replaced", (message) => (message.info = { id: "m1", role: "user" })],
            ["a member is added", (message) => Object.assign(message, { extra: 1 })],
        ];
        for (const [what, change] of changes) {
            const message = row("m1", "user", COPY, PROMPT, FILE);
            const target: unknown[] = [message];
            const added = findAddedParts(target, storing(PROMPT));
            expect([what, slotsWithout(added, target, 0, 1)?.[0] === message]).toEqual([
                what,
                false,
            ]);
            change(message);
            const sent = slotsWithout(added, target, 0, 1) as unknown[];
            expect([what, sent[0] === message]).toEqual([what, true]);
            if (added) handOn(sent, added);
            expect([what, sent.length, sent[0] === message]).toEqual([what, 1, true]);
        }
        const target: unknown[] = [row("m1", "user", COPY, PROMPT)];
        const added = findAddedParts(target, storing(PROMPT));
        const other = row("m1", "user", PROMPT);
        target[0] = other;
        expect(slotsWithout(added, target, 0, 1)?.[0]).toBe(other);
    });

    it("has the size by which its pass is judged until the host changes it", () => {
        let ran = 0;
        for (const change of [
            (part: Part) => Object.assign(part, { text: `${part.text} And ahead of a review.` }),
            (part: Part) =>
                Object.defineProperty(part, "text", {
                    enumerable: true,
                    get: () => {
                        ran += 1;
                        return SKILLS;
                    },
                }),
        ]) {
            const copy = { ...COPY };
            const added = findAddedParts([row("m1", "user", copy, PROMPT)], storing(PROMPT));
            if (!added) throw new Error("no part was found");
            expect(hasItsBytes(added)).toBe(true);
            change(copy);
            expect(hasItsBytes(added)).toBe(false);
        }
        expect(ran).toBe(0);
    });

    it("is left where reading it runs code of the host's, and none of that runs", () => {
        let ran = 0;
        const runs = <T>(value: T) => ({
            enumerable: true,
            configurable: true,
            get: () => {
                ran += 1;
                return value;
            },
        });
        const trap = new Proxy([COPY, PROMPT], {
            get: (parts, key) => {
                ran += 1;
                return Reflect.get(parts, key);
            },
        });
        const own = [COPY, PROMPT];
        Object.defineProperty(own, "map", runs(Array.prototype.map));
        const slot = [COPY, PROMPT];
        Object.defineProperty(slot, 0, runs(COPY));
        const frozen = Object.freeze([row("m1", "user", COPY, PROMPT)]) as unknown as unknown[];
        const targets = [
            ...[
                [Object.defineProperty({ ...COPY }, "id", runs("p1")), PROMPT],
                [Object.defineProperty({ ...COPY }, "text", runs(SKILLS)), PROMPT],
                [new Proxy({ ...COPY }, {}), PROMPT],
                trap,
                own,
                slot,
            ].map((parts): unknown[] => [{ info: { id: "m1", role: "user" }, parts }]),
            frozen,
            new Proxy([row("m1", "user", COPY, PROMPT)], {}),
        ];
        for (const target of targets)
            expect(findAddedParts(target, storing(PROMPT))).toBeUndefined();
        expect(ran).toBe(0);
    });
});
