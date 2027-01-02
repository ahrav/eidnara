/** What the searched sessions are held to beside the report: the parts of `retention-sessions.ts` that start no harness. */

import { Database } from "bun:sqlite";
import { afterEach, beforeEach, describe, expect, it } from "bun:test";
import {
    existsSync,
    mkdirSync,
    mkdtempSync,
    realpathSync,
    renameSync,
    rmSync,
    symlinkSync,
    unlinkSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
    inOwnDirectory,
    openCodePluginRecords,
    piEntriesOf,
    piPluginRecords,
    readSearch,
    requireLinks,
    requireSameFixture,
    requireSources,
    requireStored,
    requireTranscript,
    roomFault,
} from "./retention-sessions";

let root = "";
const before = process.env.TMPDIR;
/** Why a test's root, or a directory in it, is none for a session on this machine, or `undefined` where both are. */
const UNFIT = (() => {
    const probe = realpathSync(mkdtempSync(join(tmpdir(), "retention-sessions-test-")));
    try {
        mkdirSync(join(probe, "room"));
        return roomFault(probe) ?? roomFault(join(probe, "room"));
    } finally {
        rmSync(probe, { recursive: true, force: true });
    }
})();
beforeEach(() => {
    root = realpathSync(mkdtempSync(join(tmpdir(), "retention-sessions-test-")));
    process.env.TMPDIR = root;
});
afterEach(() => {
    if (before === undefined) delete process.env.TMPDIR;
    else process.env.TMPDIR = before;
    rmSync(root, { recursive: true, force: true });
});

describe("the directory of a session", () => {
    it("is one at a time, and nothing of it stands behind it, also where it fails", async () => {
        const hold = Promise.withResolvers<void>();
        process.env.GIT_DIR = root;
        let own = "";
        const first = inOwnDirectory(async (_env, at, opened) => {
            own = at;
            opened.push({ dispose: async () => expect(process.env.TMPDIR).toBe(join(at, "tmp")) });
            expect([process.env.GIT_DIR, process.env.NO_PROXY]).toEqual([
                undefined,
                "127.0.0.1,localhost",
            ]);
            await hold.promise;
            throw new Error("the first one failed");
        });
        await expect(inOwnDirectory(async () => "a second one")).rejects.toThrow("still open");
        expect(process.env.TMPDIR).toBe(join(own, "tmp"));
        expect(existsSync(own)).toBe(true);
        hold.resolve();
        await expect(first).rejects.toThrow("the first one failed");
        expect([process.env.TMPDIR, process.env.GIT_DIR, existsSync(own)]).toEqual([
            root,
            root,
            false,
        ]);
        delete process.env.GIT_DIR;
        expect(await inOwnDirectory(async () => "a later one")).toBe("a later one");
    });

    it("is none where a data root would be too long or the directory is not there, and says which", () => {
        const long = join(root, "d".repeat(70));
        mkdirSync(long);
        expect(roomFault(long)).toContain("bytes, over the 82");
        expect(roomFault(join(root, "gone"))).toContain("no such file");
    });

    // What stands above a test's root is the machine's, and the root has this one's length.
    it.skipIf(UNFIT !== undefined)(
        "is one until a file that a harness reads stands above it",
        () => {
            mkdirSync(join(root, "room"));
            expect([roomFault(root), roomFault(join(root, "room"))]).toEqual([
                undefined,
                undefined,
            ]);
            writeFileSync(join(root, "AGENTS.md"), "");
            const fault = `TMPDIR lies below ${join(root, "AGENTS.md")}, which the harnesses would meet`;
            expect(roomFault(join(root, "room"))).toBe(fault);
            expect(roomFault()).toBe(fault);
        },
    );

    it.skipIf(UNFIT === undefined)(
        "prints why the case above skips, and fails where the run is a gate's own",
        () => {
            console.log(`[retention-sessions] SKIPPED: no directory for the case: ${UNFIT}`);
            expect(process.env.CI ? UNFIT : undefined).toBeUndefined();
        },
    );

    it("has the links of the fixture alone", () => {
        const [link, target] = [join(root, "link"), join(root, "target")];
        mkdirSync(target);
        symlinkSync(target, link);
        const links = new Map([[link, target]]);
        requireLinks(links);
        for (const change of [() => symlinkSync(root, link), () => mkdirSync(link), () => {}]) {
            unlinkSync(link);
            change();
            expect(() => requireLinks(links)).toThrow();
            rmSync(link, { recursive: true, force: true });
            symlinkSync(target, link);
        }
    });
});

describe("what the plugin's search answered", () => {
    const WORDS = "lantern quay";
    const miss = `No results found for "${WORDS}" in the memories of /work/quay.`;
    const withheld =
        "What Eidnara withheld by `retention.transient_tools` is in no memory and no summary, so no search finds it. A tool that only reads can be run again for a fresh result.";
    const summary = "A model wrote these summaries.\n\n[messages 1-4] The harbor\n  ";
    const DENSE =
        "Memory: the fused ranking is degraded: dense incomplete (coverage_shortfall).\n\n";
    const one = `Found 1 result for "${WORDS}":\n\n[1] `;

    const hit = ({ inMemories, inSummaries }: ReturnType<typeof readSearch>) =>
        inMemories.length + inSummaries.length > 0;

    it.each<[string, string, [isHit: boolean, isMiss: boolean, saysWithheld: boolean]]>([
        ["nothing, in a project of that name", miss, [false, true, false]],
        ["nothing, and that results are withheld", `${miss}\n${withheld}`, [false, true, true]],
        [
            "nothing, with another trailer",
            `${miss}\nSome of it was withheld.`,
            [false, true, false],
        ],
        [
            "nothing, with half the sentence",
            `${miss}\n${withheld.slice(0, 90)}`,
            [false, true, false],
        ],
        ["nothing, behind a note", `§7§ ${DENSE}${miss}`, [false, true, false]],
        ["a summary with a word", `${miss}\n\n${summary}a Lantern hangs`, [true, false, false]],
        ["another summary", `${miss}\n\n${summary}a rope`, [false, false, false]],
        ["a memory of just the words", `${one}${WORDS}`, [true, false, false]],
        ["another memory", `${one}it was truncated`, [false, false, false]],
        [
            "a memory that quotes the sentence",
            `${one}${withheld}\n[2] a rope`,
            [false, false, false],
        ],
    ])("is %s", (_what, text, [isHit, isMiss, saysWithheld]) => {
        const read = readSearch(text, WORDS, true);
        expect(read).toMatchObject({ isMiss, saysWithheld, isWhole: true });
        expect(hit(read)).toBe(isHit);
    });

    it("is told apart as what the memories and what the summaries hold", () => {
        const text = `${one}${WORDS}\n\n${summary}a rope\n\n[messages 5-8] ${summary}the quay`;
        const sought = ["lantern", "quay", "rope"];
        const read = {
            inMemories: ["lantern", "quay"],
            inSummaries: ["quay", "rope"],
            isWhole: true,
        };
        expect(readSearch(text, WORDS, true, sought)).toMatchObject(read);
        // An answer of another form can repeat the words of its query, and a word beside them is told.
        const other = readSearch("Error: a lantern on a rope", WORDS, true, sought);
        expect([other.inMemories, other.isWhole]).toEqual([["rope"], false]);
    });

    it.each([
        ["an error", "Error: the daemon is not there: a lantern", false],
        ["another search's", miss.replace(WORDS, "a rope"), false],
        [
            "a part of the memories",
            `Memory: the memory read was truncated; older memories were not searched.\n\n${miss}`,
            false,
        ],
        [
            "a part of the words",
            `Memory: searched 1 of 2 words; ask again with fewer words for the rest.\n\n${miss}`,
            false,
        ],
        [
            "an index that changed",
            `Memory: the fused ranking is degraded: lexical unavailable (snapshot_changed), dense incomplete (coverage_shortfall).\n\n${miss}`,
            false,
        ],
        [
            "no summaries",
            `${miss}\n\nThe summaries of this session could not be searched.\n${withheld}`,
            false,
        ],
        [
            "a summary that it leaves out",
            `${miss}\n\n(1 summary of this session was found and is not shown, for want of room)`,
            false,
        ],
        ["a memory that it cuts", `${one}a rope… [truncated]`, false],
        [
            "a part, which has a word",
            `${one}a lantern\n\n(8 results omitted to fit the output budget)`,
            true,
        ],
    ])("is not whole: %s", (_what, text, isHit) => {
        const read = readSearch(text, WORDS, false);
        expect([hit(read), read.isWhole]).toEqual([isHit, false]);
    });

    it("is whole without an index where the stored memories were read in its place", () => {
        for (const note of [
            "ranked search is not set up on this installation, or the daemon has just started; this answer reads the stored rows.",
            "the daemon's ranking is off for this session (disabled): results come from the legacy snapshot scan.",
            "the fused search route is unavailable (lane_not_ready); results come from the legacy snapshot scan.",
        ])
            for (const hasIndex of [false, true])
                expect(readSearch(`Memory: ${note}\n\n${miss}`, WORDS, hasIndex).isWhole).toBe(
                    !hasIndex,
                );
    });
});

describe("the texts that are searched beside the files", () => {
    it("are each given once, and hold what their source is known to hold", () => {
        const given = [
            ["a log", "daemon: ready"],
            ["records", ""],
        ] as const;
        requireSources("behind a stop", given, { "a log": "daemon: ", records: "" });
        const twice = [...given, given[0]];
        for (const [texts, name, holds] of [
            [given, "a log", "another line"],
            [given, "records", "an entry"],
            [given, "answers", ""],
            [twice, "a log", "daemon: "],
        ] as const)
            expect(() => requireSources("behind a stop", texts, { [name]: holds })).toThrow(
                `behind a stop the search was not given ${name} as its source has it`,
            );
    });
});

describe("the harness's own store", () => {
    it("has the text as it was sent, and no other", () => {
        requireStored("the answer", "a rope", "a rope");
        for (const other of [undefined, "", "a rope.", "so a rope"])
            expect(() => requireStored("the answer", "a rope", other)).toThrow("did not store");
    });

    it("has the plugin's records told from Pi's", () => {
        const lines = [
            { type: "message", message: { content: "Pi's" } },
            { type: "custom", customType: "eidnara-typed", data: { text: "the plugin's" } },
            { type: "custom", customType: "another", data: { text: "another plugin's" } },
            { type: "compaction", summary: "Pi's summary" },
            { type: "compaction", summary: "Eidnara's", details: { eidnaraSummarySha256: "0f" } },
        ].map((entry) => JSON.stringify(entry));
        expect(piPluginRecords(`${lines.join("\n")}\n`)).toBe(`${lines[1]}\n${lines[4]}`);
    });

    it("is Pi's own file of the session, whose messages of the model's have an id each", () => {
        const said = (id?: unknown) => ({ type: "message", id, message: { role: "assistant" } });
        const typed = { type: "message", message: { role: "user" } };
        const file = (...entries: object[]) =>
            entries.map((entry) => `${JSON.stringify(entry)}\n`).join("");
        const header = { type: "session", id: "one" };
        expect(piEntriesOf(file(header, typed, said("a"), said("b")), "one")).toHaveLength(3);
        for (const other of ["", file(said("one")), file({ ...header, id: "another" }, said("a"))])
            expect(() => piEntriesOf(other, "one")).toThrow("not the one of session one");
        for (const id of [undefined, "", 7, "a"])
            expect(() => piEntriesOf(file(header, said("a"), typed, said(id)), "one")).toThrow(
                "entry 4 of Pi's file is a model's message with no id of its own",
            );
    });

    it("is no file that Pi names outside its own directory of sessions", () => {
        const sessions = "/home/pi/sessions";
        for (const file of [`${sessions}/--work--/a.jsonl`, `${sessions}/..a.jsonl`])
            expect(requireTranscript(file, sessions)).toBe(file);
        const near = ["", "-2/a.jsonl", "/../a.jsonl"].map((end) => `${sessions}${end}`);
        for (const other of [...near, undefined, "", {}, "sessions/a.jsonl", "/home/data/a.jsonl"])
            expect(() => requireTranscript(other, sessions)).toThrow("no file below");
    });

    it("has the plugin's records told from OpenCode's", () => {
        const store = new Database(":memory:");
        store.run("CREATE TABLE session(id TEXT, title TEXT)");
        store.run("CREATE TABLE message(id TEXT, session_id TEXT, data TEXT)");
        store.run("CREATE TABLE part(id TEXT, message_id TEXT, session_id TEXT, data TEXT)");
        store.run(
            "INSERT INTO session VALUES ('s', 'OpenCode''s'), ('other', 'a title of the plugin''s')",
        );
        const put = (id: string, session: string, message: object, part: object) => {
            store
                .query("INSERT INTO message VALUES (?1, ?2, ?3)")
                .run(id, session, JSON.stringify(message));
            store
                .query("INSERT INTO part VALUES (?1, ?2, ?3, ?4)")
                .run(`part of ${id}`, id, session, JSON.stringify(part));
        };
        put(
            "own",
            "s",
            { providerID: "amazon-bedrock" },
            { text: "OpenCode's", metadata: { a: 1 } },
        );
        put(
            "typed",
            "s",
            {},
            { text: "OpenCode's", metadata: { "eidnara-typed": "what was typed" } },
        );
        put("summary", "s", { providerID: "eidnara" }, { text: "a summary" });
        put("notice", "s", {}, { text: "a notice", ignored: true });
        put("marker", "s", {}, { type: "compaction", eidnara: true });
        put("work", "other", {}, { text: "of a session of its own" });
        const written = openCodePluginRecords(store, "s");
        for (const text of [
            "a title",
            "what was typed",
            "a summary",
            "a notice",
            "part of marker",
            "its own",
        ])
            expect(written).toContain(text);
        for (const text of ["OpenCode's", "part of own", "part of typed", "amazon"])
            expect(written).not.toContain(text);
    });
});

describe("the fixture daemon of a run", () => {
    it("is the file that the run first started, and none that a build writes under its name later", () => {
        const fixture = join(root, "fixture");
        writeFileSync(fixture, "the first build");
        requireSameFixture(fixture);
        requireSameFixture(fixture);
        // As cargo writes a build: a new file, moved to the old name.
        writeFileSync(join(root, "built"), "the next build");
        renameSync(join(root, "built"), fixture);
        expect(() => requireSameFixture(fixture)).toThrow("changed under the run");
        // It holds to the first from then on, so no later session of the run starts either.
        expect(() => requireSameFixture(fixture)).toThrow("changed under the run");
    });
});
