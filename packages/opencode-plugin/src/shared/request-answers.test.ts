import { afterEach, describe, expect, test } from "bun:test";
import { join } from "node:path";
import {
    answersOf,
    forgetRequest,
    noteRequestBegun,
    noteRequestRead,
    noteRequestSent,
    noteRequestUnread,
} from "./request-answers";

type Row = Record<string, unknown>;
const parity: {
    name: string;
    harness: string;
    rows: (Row & { info?: Row; message?: Row })[];
    answers: object;
    waits: boolean;
}[] = await Bun.file(join(import.meta.dir, "__fixtures__/request-answers-parity.json")).json();

/** What a write says behind a request whose array is `rows`, where the message at each place has the id `m<place>`. */
function said(rows: readonly unknown[], session = "ses") {
    noteRequestBegun(session, true);
    noteRequestRead(session, rows, (index) => `m${index}`);
    return answersOf(session);
}

const step = (...content: object[]) => ({ role: "assistant", stopReason: "toolUse", content });
const call = (id: string, path: string) => ({
    type: "toolCall",
    id,
    name: "read",
    arguments: { path },
});
const result = (toolName: unknown, more: object = {}) => ({
    role: "toolResult",
    toolName,
    ...more,
});
const asked = { role: "user", content: "ask" };
/** What a write says whose request nobody could read: the daemon refuses it where a tool is listed. */
const untold = { results: [], tools: ["tool"], sessions: [] };
/** A step of OpenCode that calls these tools; `runs:<name>` has no result yet. */
function open(tools: string[], info: object = {}) {
    const parts = tools.map((written) => {
        const name = written.replace("runs:", "");
        const status = name === written ? "completed" : "running";
        return { type: "tool", tool: name, state: { status } };
    });
    return {
        info: { role: "assistant", time: { completed: 1 }, ...info },
        parts: [{ type: "step-start" }, ...parts],
    };
}

afterEach(() => forgetRequest("ses"));

test("the shared rows hold a result that waits and one that does not, of each host", () => {
    const kinds = new Set(parity.map(({ harness, waits }) => `${harness} ${waits}`));
    expect([...kinds].sort()).toEqual(["opencode false", "opencode true", "pi false", "pi true"]);
});

describe("what a write says of the results that its step answers", () => {
    // The daemon's test over the same rows holds that a write which says this is refused exactly where its own walk finds
    // that a result waits (`transient_write_tests.rs`).
    test.each(parity)("$harness: $name", ({ harness, rows, answers }) => {
        const sent = harness === "pi" ? rows.map(({ message }) => message) : rows;
        const idAt = (index: number) => rows[index]?.info?.id ?? rows[index]?.id;
        noteRequestBegun("ses", true);
        noteRequestRead("ses", sent, idAt);
        expect(answersOf("ses")).toEqual(answers as never);
        // The same where the request ahead of it was read, whose files are kept.
        for (const count of [sent.length - 1, sent.length]) {
            noteRequestBegun("ses", true);
            noteRequestRead("ses", sent.slice(0, count), idAt);
        }
        expect(answersOf("ses")).toEqual(answers as never);
    });

    test("each result behind the last step that ended, and none that such a step has answered", () => {
        const rows = [
            asked,
            step(),
            result("vault"),
            step(),
            result("read"),
            result("bash"),
            asked,
        ];
        expect(said(rows)).toEqual({
            results: ["m4", "m5"],
            tools: ["read", "bash"],
            sessions: [],
        });
        expect(said([...rows, step()])).toEqual({ results: [], tools: [], sessions: [] });
        // A step that broke off answers nothing, and neither does a summary of the host's.
        for (const stopReason of ["error", "aborted"])
            expect(said([...rows, { ...step(), stopReason }])?.tools).toEqual(["read", "bash"]);
        expect(said([...rows, { role: "compactionSummary" }])?.tools).toEqual(["read", "bash"]);
    });

    test("each request is read as it stands, whatever the one ahead of it held in the same place", () => {
        const first = [asked, step(), result("read"), step(), asked];
        said(first);
        const inserted = [...first.slice(0, 4), result("vault"), asked];
        expect(said(inserted)).toEqual({ results: ["m4"], tools: ["vault"], sessions: [] });
        const replaced = [...first.slice(0, 4), result("vault")];
        expect(said(replaced)).toEqual({ results: ["m4"], tools: ["vault"], sessions: [] });
        expect(said(first)?.tools).toEqual([]);
    });

    test("in OpenCode the results of a step stand in its own message, and only an ended step answers", () => {
        const first = open(["vault"]);
        expect(said([asked, first])?.tools).toEqual(["vault"]);
        expect(said([first, open(["bash", "runs:read"])])).toEqual({
            results: ["m1"],
            tools: ["bash"],
            sessions: [],
        });
        for (const info of [{ time: {} }, { error: { name: "APIError" } }, { summary: true }])
            expect(said([first, open(["bash"], info)])?.tools).toEqual(["vault", "bash"]);
        // One with an end of its own has answered, whatever became of its message.
        const ended = open(["bash"], { time: {} });
        ended.parts.push({ type: "step-finish" });
        expect(said([first, ended])?.tools).toEqual(["bash"]);
        // What the person ran stands in an assistant's message without a step.
        const ran = { ...open(["bash"]), parts: open(["bash"]).parts.slice(1) };
        expect(said([first, ran])?.tools).toEqual(["vault", "bash"]);
        // Two steps of one message: the second answers the first.
        const two = { ...first, parts: [...first.parts, ...open(["bash"]).parts] };
        expect(said([two])?.tools).toEqual(["bash"]);
    });

    test("a read of a saved output brings the tools of that, also where an earlier request held it", () => {
        const saved = result("vault", { details: { fullOutputPath: "/made/1" } });
        const shown = [step(), saved];
        const reads = [step(call("c2", "/made/1")), result("read", { toolCallId: "c2" })];
        expect(said([...shown, ...reads])?.tools).toEqual(["read", "vault"]);
        forgetRequest("ses");
        said(shown);
        expect(said([...shown, ...reads])?.tools).toEqual(["read", "vault"]);
        // And so does a copy of the copy.
        const again = result("read", { toolCallId: "c2", fullOutputPath: "/made/2" });
        const third = [step(call("c3", "/made/2")), result("bash", { toolCallId: "c3" })];
        said([...shown, reads[0], again]);
        expect(said([...shown, reads[0], again, ...third])?.tools).toEqual([
            "bash",
            "read",
            "vault",
        ]);
    });

    test("a call names a file by a text of its arguments, which can stand in the message where it began", () => {
        const read = (state: object) => ({ type: "tool", callID: "c2", tool: "read", state });
        const row = (...parts: object[]) => ({
            ...open([]),
            parts: [{ type: "step-start" }, ...parts],
        });
        const saved = open(["vault"]);
        Object.assign(saved.parts[1] as object, {
            state: { status: "completed", metadata: { outputPath: "/made/1" } },
        });
        const begun = row(read({ status: "running", input: { filePath: "/made/1" } }));
        const ended = row(read({ status: "completed" }));
        for (const shown of [[], [saved], [saved, begun]]) {
            forgetRequest("ses");
            if (shown.length > 0) said(shown);
            expect(said([saved, begun, ended])?.tools).toEqual(["read", "vault"]);
        }
        const names = row(read({ status: "completed", input: { "/made/1": true } }));
        expect(said([saved, names])?.tools).toEqual(["read"]);
    });

    test("a saved file is found in Pi's notice and in no other text, and in time whatever a tool prints", () => {
        const reads = (text: string, path: string) => {
            forgetRequest("ses");
            const printed = result("ledger", { content: [{ text }] });
            return said([printed, step(call("c2", path)), result("read", { toolCallId: "c2" })])
                ?.tools;
        };
        const [file, found] = ["/made/saved/1", ["read", "ledger"]];
        expect(reads(`made\n[Full output: ${file} (read it whole)]\nmade`, file)).toEqual(found);
        expect(reads(`[Showing lines 1-9 of 12. Full output: ${file}]`, file)).toEqual(found);
        expect(reads(`[Showing lines 1-9 of 12. Full output: ${file}]`, "/made/other")).toEqual([
            "read",
        ]);
        expect(reads(`Full output: ${file}`, file)).toEqual(["read"]);
        // No file's whole path: each call would name it.
        for (const none of ["a", "/", ""])
            expect(reads(`[Full output: ${none}]`, "/a")).toEqual(["read"]);
        // An expression that looked again from each place would take minutes here, past the runner's own limit.
        for (const end of ["", "]"])
            expect(reads(`[${"Full output: a (read ".repeat(20_000)}${end}`, file)).toEqual([
                "read",
            ]);
        // Past 256 files each later call can read one that is not held. One that is named again counts once.
        const lines = (count: number, distinct = count) =>
            Array.from({ length: count }, (_, at) => `[Full output: /made/${at % distinct}]`).join(
                "\n",
            );
        expect(reads(lines(256), "/a")).toEqual(["read"]);
        expect(reads(lines(2_000, 256), "/a")).toEqual(["read"]);
        expect(reads(lines(257), "/a")).toEqual(["read", "tool"]);
        expect(reads(lines(200_000), "/a")).toEqual(["read", "tool"]);
    });

    test("only a call of the model says what a result of Pi has read, and two under one id are not told apart", () => {
        const saved = result("vault", { fullOutputPath: "/made/1" });
        const read = result("read", { toolCallId: "c2" });
        const user = { role: "user", content: [call("c2", "/made/other")] };
        expect(said([saved, step(call("c2", "/made/1")), user, read])?.tools).toEqual([
            "read",
            "vault",
        ]);
        for (const paths of [
            ["/made/1", "/made/other"],
            ["/made/other", "/made/1"],
        ]) {
            const both = step(...paths.map((path) => call("c2", path)));
            expect(said([saved, both, read])?.tools).toEqual(["read", "vault"]);
        }
        // A later turn can use an id again.
        const later = [step(call("c2", "/made/other")), read];
        expect(said([saved, step(call("c2", "/made/1")), read, ...later])?.tools).toEqual(["read"]);
    });

    test("what the daemon would not read is a result without a name, and none of its ids", () => {
        // The bound is on bytes: 128 letters of two bytes each still fit.
        const [longest, longer] = ["é".repeat(128), `${"é".repeat(128)}t`];
        // The wire takes no half of a surrogate pair, and a whole one it does.
        const names = [longest, longer, "a\ud83d", "\u{1f600}", 7, null];
        expect(said([step(), ...names.map((name) => result(name))])?.tools).toEqual([
            longest,
            "tool",
            "\u{1f600}",
        ]);
        noteRequestBegun("ses", true);
        noteRequestRead(
            "ses",
            [step(), result("read"), result("read")],
            (at) => [0, longer, "m2"][at],
        );
        expect(answersOf("ses")?.results).toEqual(["m2"]);
        const many = (count: number) =>
            said([step(), ...Array.from({ length: count }, () => result("read"))]);
        expect(many(1_024)?.results).toHaveLength(1_024);
        expect(many(1_025)).toEqual({ results: [], tools: ["tool"], sessions: [] });
    });

    test("a request that cannot be read says that nobody can tell, and no accessor runs", () => {
        let reads = 0;
        const planted = Object.defineProperty({ role: "user" }, "content", {
            get: () => {
                reads += 1;
                return "ask";
            },
            enumerable: true,
        });
        const revoked = Proxy.revocable(asked, {});
        revoked.revoke();
        for (const row of [planted, new Proxy(asked, {}), revoked.proxy, 7, undefined]) {
            expect(said([step(), result("vault")])).toBeDefined();
            expect(said([step(), result("vault"), row])).toEqual(untold);
        }
        expect(reads).toBe(0);
    });

    test("one whose session cannot be told counts for each that is kept and for one never seen, and for none without a list", () => {
        const sessions = ["ses", "ses-b", "ses-bare", "ses-never"];
        try {
            noteRequestBegun("ses-bare", false);
            for (const session of ["ses", "ses-b"]) said([asked], session);
            noteRequestRead("ses-bare", [step(), result("vault")], () => "m1");
            noteRequestSent("ses-bare")([result("vault")]);
            const clean = { results: [], tools: [], sessions: [] };
            const seen = sessions.slice(0, 3);
            expect(seen.map(answersOf)).toEqual([clean, clean, undefined]);
            noteRequestUnread(false);
            expect(seen.map(answersOf)).toEqual([untold, untold, undefined]);
            noteRequestUnread(true);
            expect(sessions.map(answersOf)).toEqual([untold, untold, undefined, untold]);
            noteRequestBegun("ses-b", true);
            expect([said([asked]), answersOf("ses-b")]).toEqual([clean, untold]);
        } finally {
            for (const session of sessions) forgetRequest(session);
        }
    });

    test("what was changed in its place while the pass was under way counts as well, until the next request begins", () => {
        const first = [step(), result("read"), result("bash")];
        noteRequestBegun("ses", true);
        const noteSent = noteRequestSent("ses");
        noteRequestRead("ses", first, (index) => `m${index}`);
        noteSent([step(), result("vault"), result("bash")]);
        const both = { results: ["m1", "m2"], tools: ["read", "bash", "vault"], sessions: [] };
        expect(answersOf("ses")).toEqual(both);
        noteSent([new Proxy(asked, {})]);
        expect(answersOf("ses")).toEqual(untold);
        noteSent(first);
        expect(answersOf("ses")).toEqual(untold);
        // One that leaves late says nothing of the next one.
        noteRequestBegun("ses", true);
        noteRequestRead("ses", first, () => undefined);
        const late = noteRequestSent("ses");
        expect(said([asked])?.tools).toEqual([]);
        late(first);
        expect(answersOf("ses")?.tools).toEqual([]);
    });
});
