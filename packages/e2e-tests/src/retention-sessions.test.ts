/** What the searched sessions are held to beside the report: the parts of `retention-sessions.ts` that start no harness. */

import { Database } from "bun:sqlite";
import { afterEach, beforeEach, describe, expect, it } from "bun:test";
import {
    existsSync,
    mkdirSync,
    mkdtempSync,
    realpathSync,
    rmSync,
    symlinkSync,
    unlinkSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
    inOwnDirectory,
    openCodePluginRecords,
    piPluginRecords,
    readSearch,
    requireLinks,
    requireStored,
} from "./retention-sessions";

let root = "";
const before = process.env.TMPDIR;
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
        let own = "";
        const first = inOwnDirectory(async (_env, at, opened) => {
            own = at;
            opened.push({ dispose: async () => expect(process.env.TMPDIR).toBe(join(at, "tmp")) });
            await hold.promise;
            throw new Error("the first one failed");
        });
        await expect(inOwnDirectory(async () => "a second one")).rejects.toThrow("still open");
        expect(process.env.TMPDIR).toBe(join(own, "tmp"));
        expect(existsSync(own)).toBe(true);
        hold.resolve();
        await expect(first).rejects.toThrow("the first one failed");
        expect([process.env.TMPDIR, existsSync(own)]).toEqual([root, false]);
        expect(await inOwnDirectory(async () => "a later one")).toBe("a later one");
    });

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
        "What Eidnara withheld by `retention.transient_tools` is in no memory and no summary, so no search finds it.";
    const summary = "A model wrote these summaries.\n\n[messages 1-4] The harbor\n  ";
    const NOTE =
        "Memory: the fused search route is unavailable (lane_not_ready); results come from the legacy snapshot scan.\n\n";

    it.each<[string, string, [isHit: boolean, isMiss: boolean, saysWithheld: boolean]]>([
        ["nothing, in a project of that name", miss, [false, true, false]],
        ["nothing, and that results are withheld", `${miss}\n${withheld}`, [false, true, true]],
        ["nothing, behind a note", `§7§ ${NOTE}${miss}`, [false, true, false]],
        ["a summary with a word", `${miss}\n\n${summary}a Lantern hangs`, [true, false, false]],
        ["another summary", `${miss}\n\n${summary}a rope`, [false, false, false]],
        [
            "a memory of just the words",
            `Found 1 result for "${WORDS}":\n\n[1] ${WORDS}`,
            [true, false, false],
        ],
        [
            "another memory",
            `Found 2 results for "${WORDS}":\n\n[1] it was truncated`,
            [false, false, false],
        ],
        [
            "a memory that quotes the sentence",
            `Found 1 result for "${WORDS}":\n\n[1] ${withheld}\n[2] a rope`,
            [false, false, false],
        ],
    ])("is %s", (_what, text, [isHit, isMiss, saysWithheld]) => {
        expect(readSearch(text, WORDS)).toEqual({ isHit, isMiss, saysWithheld });
    });

    it.each([
        ["Error: the daemon is not there"],
        [
            `Memory: the memory read was truncated; older memories were not searched.\n\n${miss}\n${withheld}`,
        ],
        [`Memory: the fused ranking is degraded: lexical incomplete (deadline).\n\n${miss}`],
        [`${miss}\n\nThe summaries of this session could not be searched.\n${withheld}`],
    ])("is refused where a part was not read, case %#", (text) => {
        expect(() => readSearch(text, WORDS)).toThrow("did not read all");
    });

    it.each([
        [
            `${miss}\n\n(1 summary of this session was found and is not shown, for want of room or by the limit.)`,
        ],
        [
            `Found 9 results for "${WORDS}":\n\n[1] a rope\n\n(8 results omitted to fit the output budget)`,
        ],
    ])("is refused where it leaves out what it found, case %#", (text) => {
        expect(() => readSearch(text, WORDS)).toThrow("does not show all");
    });
});

describe("the harness's own store", () => {
    it("has the text as it was sent, and no digest or other text in its place", () => {
        const places = (harness: string[]) => ({
            product: { places: ["store: bytes: value"], further: [] },
            harness,
        });
        requireStored("the answer", places(["opencode.db: cell part.data: value"]));
        for (const other of [[], ["opencode.db: cell part.data: hex digest"]])
            expect(() => requireStored("the answer", places(other))).toThrow("did not store");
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

    it("has the plugin's records told from OpenCode's", () => {
        const store = new Database(":memory:");
        store.run("CREATE TABLE message(id TEXT, session_id TEXT, data TEXT)");
        store.run("CREATE TABLE part(message_id TEXT, data TEXT)");
        const put = (id: string, session: string, message: object, part: object) => {
            const written = [message, part].map((data) => JSON.stringify(data)) as [string, string];
            store.query("INSERT INTO message VALUES (?1, ?2, ?3)").run(id, session, written[0]);
            store.query("INSERT INTO part VALUES (?1, ?2)").run(id, written[1]);
            return written.join("\n");
        };
        put("own", "s", { providerID: "amazon-bedrock" }, { text: "OpenCode's" });
        const plugins = [
            put("summary", "s", { providerID: "eidnara" }, { text: "a summary" }),
            put("notice", "s", {}, { text: "a notice", ignored: true }),
            put("marker", "s", {}, { type: "compaction", eidnara: true }),
            put("work", "other", {}, { text: "of a session of the plugin's own" }),
        ];
        expect(openCodePluginRecords(store, "s")).toBe(plugins.join("\n"));
    });
});
