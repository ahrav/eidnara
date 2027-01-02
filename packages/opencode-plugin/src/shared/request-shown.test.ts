import { afterEach, describe, expect, test } from "bun:test";
import { join } from "node:path";
import {
    forgetRequestShown,
    noteRequestBegun,
    noteRequestBehind,
    noteRequestShown,
    noteRequestUnread,
    RowsSoFar,
    requestShownOf,
    rowsShown,
    UNREAD,
} from "./request-shown";

const parity: {
    name: string;
    harness: string;
    shown: unknown[];
    behind: unknown[];
    end: string;
    results_behind: string[];
    waits: boolean;
}[] = await Bun.file(join(import.meta.dir, "__fixtures__/request-shown-parity.json")).json();

/** A message of OpenCode with these parts; a tool part is written `tool:<name>`, or `runs:<name>` ahead of its result. */
function openCode(id: string, ...parts: string[]) {
    const part = (written: string) => {
        const [kind, tool] = written.split(":");
        if (tool === undefined) return { type: kind };
        const status = kind === "runs" ? "running" : "completed";
        return { type: "tool", tool, state: { status } };
    };
    return { info: { id }, parts: parts.map(part) };
}

/** A row of Pi: a tool's result where `tool` is given, the model's message otherwise. */
function pi(id: string, tool?: unknown) {
    const message =
        tool === undefined ? { role: "assistant" } : { role: "toolResult", toolName: tool };
    return { id, message };
}

/** What a write names behind a pass that was served `window`, or that failed where `isShown` is false. */
function named(window: unknown[], behind: unknown[] | undefined, isShown = true) {
    noteRequestBegun("ses", true);
    const soFar = new RowsSoFar();
    const rows = rowsShown(window, soFar);
    if (isShown) noteRequestShown("ses", rows);
    noteRequestBehind("ses", rows, behind ? rowsShown(behind, soFar) : UNREAD);
    return requestShownOf("ses");
}

afterEach(() => forgetRequestShown("ses"));

test("the shared rows hold a result that waits and one that does not, of each host", () => {
    const kinds = new Set(parity.map(({ harness, waits }) => `${harness} ${waits}`));
    expect([...kinds].sort()).toEqual(["opencode false", "opencode true", "pi false", "pi true"]);
});

describe("what a write names of the request that its step answers", () => {
    // The daemon's test over the same rows holds that each result which waits is refused by these names
    // (`transient_write_tests.rs`).
    test.each(parity)("$harness: $name", ({ shown, behind, end, results_behind }) => {
        expect(named(shown, behind)).toEqual({ end, results_behind });
        named(shown, []);
        expect(named([...shown, ...behind], [], false)).toEqual({ end, results_behind });
    });

    test("each result behind a served window by its tool, of OpenCode and of Pi", () => {
        const behind = [openCode("msg_3", "step-start", "tool:github_search", "text", "tool:bash")];
        expect(named([openCode("msg_1"), openCode("msg_2", "text", "tool:read")], behind)).toEqual({
            end: "msg_2#2",
            results_behind: ["github_search", "bash"],
        });
        const rows = [pi("e8"), pi("e9", "vault"), pi("e10", "read")];
        expect(named([pi("e7")], rows)).toEqual({
            end: "e7#0",
            results_behind: ["vault", "read"],
        });
    });

    test("a line that the user ran with ! in Pi is a result of bash, and one with !! is none", () => {
        const line = (id: string, more: object) => ({
            id,
            message: { role: "bashExecution", command: "ls", output: "made", ...more },
        });
        const behind = [
            line("e2", {}),
            line("e3", { excludeFromContext: true }),
            line("e4", { excludeFromContext: false }),
        ];
        expect(named([pi("e1")], behind)?.results_behind).toEqual(["bash", "bash"]);
    });

    test("a script of Pi is named with each tool that it called, or one unknown where the record is not whole", () => {
        const vault = { id: "c/1", name: "vault" };
        for (const [nestedCalls, called] of [
            [{ calls: [vault], complete: true }, ["vault"]],
            [{ calls: [vault, {}], complete: true }, ["vault", ""]],
            [{ calls: [], complete: true }, []],
            [{ calls: [vault], complete: false }, [""]],
            [null, [""]],
        ] as const) {
            const message = { role: "toolResult", toolName: "codemode", nestedCalls };
            const member = named([pi("e1")], [{ id: "e2", message }]);
            expect(member?.results_behind).toEqual(["codemode", ...called]);
        }
    });

    test("a subagent's report in OpenCode is one unknown result, since its session can wait for a listed one", () => {
        for (const [tool, metadata, name] of [
            ["task", { sessionId: "child" }, ""],
            ["task", {}, "task"],
            ["lathe", { sessionId: "child" }, "lathe"],
        ] as const) {
            const row = {
                info: { id: "m2" },
                parts: [{ type: "tool", tool, state: { status: "completed", metadata } }],
            };
            expect(named([openCode("m1")], [row])?.results_behind).toEqual([name]);
        }
    });

    test("a saved file is found in Pi's notice and in no other text, and in time whatever a tool prints", () => {
        const reads = (text: string, path: string) => {
            const call = { type: "toolCall", id: "c2", name: "read", arguments: { path } };
            const printed = { role: "toolResult", toolName: "ledger", content: [{ text }] };
            const result = { role: "toolResult", toolName: "read", toolCallId: "c2" };
            const rows = [printed, { role: "assistant", content: [call] }, result];
            return named(
                [pi("e1")],
                rows.map((message, at) => ({ id: `e${at + 2}`, message })),
            )?.results_behind.at(-1);
        };
        const file = "/made/saved/1";
        expect(reads(`made\n[Full output: ${file} (read it whole)]\nmade`, file)).toBe("");
        expect(reads(`[Showing lines 1-9 of 12. Full output: ${file}]`, file)).toBe("");
        expect(reads(`[Showing lines 1-9 of 12. Full output: ${file}]`, "/made/other")).toBe(
            "read",
        );
        expect(reads(`Full output: ${file}`, file)).toBe("read");
        // No file's whole path: each call would name it.
        for (const none of ["a", "/", ""])
            expect(reads(`[Full output: ${none}]`, "/a")).toBe("read");
        // A guard of how the work grows, and not of speed: an expression that looked again from each place took minutes.
        const begun = performance.now();
        for (const end of ["", "]"])
            expect(reads(`[${"Full output: a (read ".repeat(20_000)}${end}`, file)).toBe("read");
        expect(performance.now() - begun).toBeLessThan(4_000);
    });

    test("past 256 saved files each later call names one, and a file that is named again counts once", () => {
        const lines = (count: number, distinct: number) =>
            Array.from({ length: count }, (_, at) => `[Full output: /made/${at % distinct}]`).join(
                "\n",
            );
        const after = (count: number, distinct = count) => {
            const call = { type: "toolCall", id: "c2", name: "read", arguments: { path: "/a" } };
            const messages = [
                {
                    role: "toolResult",
                    toolName: "ledger",
                    content: [{ text: lines(count, distinct) }],
                },
                { role: "assistant", content: [call] },
                { role: "toolResult", toolName: "read", toolCallId: "c2" },
            ];
            const rows = messages.map((message, at) => ({ id: `e${at + 2}`, message }));
            return named([pi("e1")], rows)?.results_behind;
        };
        expect(after(256)).toEqual(["ledger", "read"]);
        expect(after(2_000, 256)).toEqual(["ledger", "read"]);
        // More than one call can take as its arguments.
        expect(after(200_000)).toEqual(["ledger", ""]);
        expect(after(257)).toEqual(["ledger", ""]);
    });

    test("only a call of the model says what a result of Pi has read", () => {
        const call = (id: string, path: string) => ({
            type: "toolCall",
            id,
            name: "read",
            arguments: { path },
        });
        const messages = [
            { role: "toolResult", toolName: "ledger", details: { fullOutputPath: "/made/1" } },
            { role: "assistant", content: [{ type: "text", text: "so" }, call("c2", "/made/1")] },
            { role: "user", content: [call("c2", "/made/other")] },
            { role: "toolResult", toolName: "read", toolCallId: "c2" },
            // A later turn can use an id again.
            { role: "assistant", content: [call("c2", "/made/other")] },
            { role: "toolResult", toolName: "read", toolCallId: "c2" },
        ];
        const rows = messages.map((message, at) => ({ id: `e${at + 2}`, message }));
        expect(named([pi("e1")], rows)?.results_behind).toEqual(["ledger", "", "read"]);
        // Two calls of one message under one id cannot be told apart by their results.
        for (const paths of [
            ["/made/1", "/made/other"],
            ["/made/other", "/made/1"],
        ]) {
            const content = paths.map((path) => call("c2", path));
            const two = { id: "e3", message: { role: "assistant", content } };
            const both = [rows[0], two, rows[3], rows[3]];
            expect(named([pi("e1")], both)?.results_behind).toEqual(["ledger", "", ""]);
        }
    });

    test("what cannot be read, told or sent within the daemon's bounds is one result without a name", () => {
        const behind = (rows: unknown[] | undefined) => named([pi("e1")], rows)?.results_behind;
        expect(behind(undefined)).toEqual([""]);
        expect(
            behind([
                { neither: true },
                7,
                { parts: [null, { type: "tool", state: { status: "error" } }] },
                { parts: 7, message: { role: "toolResult", toolName: "read" } },
                pi("e2", 7),
            ]),
        ).toEqual(["", "", "", "", ""]);
        // The bound is on bytes: 128 letters of two bytes each still fit.
        const [longest, longer] = ["é".repeat(128), `${"é".repeat(128)}t`];
        expect(behind([pi("e2", longest), pi("e3", longer)])).toEqual([longest, ""]);
        // The wire takes no half of a surrogate pair, and a whole one it does.
        expect(behind([pi("e2", "a\ud83d"), pi("e3", "\ude00"), pi("e4", "\u{1f600}")])).toEqual([
            "",
            "",
            "\u{1f600}",
        ]);
        const many = (count: number) => Array.from({ length: count }, () => pi("e2", "read"));
        expect(behind(many(1024))).toHaveLength(1024);
        expect(behind(many(1025))).toEqual([""]);
    });

    test("an end that the daemon would not read is none", () => {
        expect(named([pi("e".repeat(254))], [])?.end).toBe(`${"e".repeat(254)}#0`);
        expect(named([pi("e".repeat(255))], [])?.end).toBeNull();
        expect(named([{ message: { role: "assistant" } }], [])?.end).toBeNull();
        expect(named([pi("e\ud83d")], [])?.end).toBeNull();
        // An object without a prototype has no text form.
        expect(named([{ info: { id: Object.create(null) }, parts: [] }], [])?.end).toBeNull();
    });

    // The order of the daemon's `message_key` and `tool_name` and of its look at a row (`codec/opencode.rs`).
    test("a row of OpenCode is read by the fields that the daemon reads", () => {
        const part = { type: "tool", tool: 7, toolName: "vault", status: "completed" };
        expect(named([{ info: {}, id: "m1", parts: [] }], [])?.end).toBe("m1#0");
        expect(named([{ info: { id: 7 }, id: "m1", parts: [] }], [])?.end).toBe("m1#0");
        const both = { id: "m2", message: { role: "assistant" }, parts: [part] };
        for (const isShown of [true, false])
            expect(
                named(isShown ? [pi("e1")] : [both], isShown ? [both] : [], isShown)
                    ?.results_behind,
            ).toEqual(["vault"]);
    });

    test("a tool that finishes in a message that the daemon was shown is a result behind it, under the same id and count", () => {
        const window = (tool: string) => [openCode("m1", tool), openCode("m2", tool, "text")];
        // A tool that only runs brings nothing yet, in the window and behind it.
        expect(named(window("runs:vault"), [openCode("m3", "runs:read")])?.results_behind).toEqual(
            [],
        );
        expect(named(window("runs:vault"), [], false)).toEqual({ end: "m2#2", results_behind: [] });
        for (const finished of ["tool:vault", "tool:"]) {
            const name = finished.slice(5);
            expect(named(window(finished), [], false)?.results_behind).toEqual([name, name]);
        }
        // So is one that finishes as its message, ahead of the end, gains another part, and one that comes beside it.
        named([openCode("m1", "text", "runs:vault"), openCode("m2", "text")], []);
        const grown = [openCode("m1", "text", "tool:vault", "text"), openCode("m2", "text")];
        expect(named(grown, [], false)?.results_behind).toEqual(["vault"]);
        named([openCode("m1", "runs:read"), openCode("m2", "text")], []);
        const beside = [openCode("m1", "runs:read", "tool:vault"), openCode("m2", "text")];
        expect(named(beside, [], false)?.results_behind).toEqual(["vault"]);
        // So is one in a message where none ran, and one that stood there then is not named again beside it.
        named([openCode("m1", "tool:bash", "text"), openCode("m2", "text")], []);
        const added = [openCode("m1", "tool:bash", "tool:vault"), openCode("m2", "text")];
        expect(named(added, [], false)?.results_behind).toEqual(["vault"]);
        // Shown once, it stands at the end, and only what comes later is behind it.
        named(window("tool:vault"), []);
        expect(named(window("tool:vault"), [], false)?.results_behind).toEqual([]);
    });

    test("behind a failed pass the end stands, and each result behind it in the window is named", () => {
        named([openCode("m1", "text"), openCode("m2", "text")], []);
        const window = [
            openCode("m1", "text"),
            openCode("m2", "text"),
            openCode("m3", "tool:vault"),
        ];
        expect(named(window, [], false)).toEqual({ end: "m2#1", results_behind: ["vault"] });
        // The rest of a window that was cut is one result that nobody has read.
        expect(named(window, undefined, false)?.results_behind).toEqual(["vault", ""]);
        // The message has grown since it was served, so it is another end, and each result of the window is behind it.
        const grown = [openCode("m1", "tool:old"), openCode("m2", "text", "tool:vault")];
        expect(named(grown, [], false)).toEqual({
            end: "m2#1",
            results_behind: ["old", "vault"],
        });
    });

    test("a session that was served nothing names each result of the window, and no end", () => {
        const window = [{ message: { role: "toolResult", toolName: "vault" } }, pi("e2", "read")];
        expect(named(window, [], false)).toEqual({ end: null, results_behind: ["vault", "read"] });
    });

    test("a request whose pass says nothing leaves one unknown result, and where no tool is listed nothing is named", () => {
        named([pi("e1")], []);
        noteRequestBegun("ses", true);
        expect(requestShownOf("ses")).toEqual({ end: "e1#0", results_behind: [""] });
        noteRequestBegun("ses", false);
        expect(requestShownOf("ses")).toBeUndefined();
        noteRequestShown("ses", rowsShown([pi("e1")], new RowsSoFar()));
        noteRequestBehind("ses", [], UNREAD);
        expect(requestShownOf("ses")).toBeUndefined();
    });

    test("a request that nobody reads leaves one unknown result, in each session where it can be of any", () => {
        const sessions = ["ses", "ses-b", "ses-bare"];
        try {
            for (const session of ["ses", "ses-b"]) {
                noteRequestBegun(session, true);
                noteRequestShown(session, rowsShown([pi("e1")], new RowsSoFar()));
                noteRequestBehind(session, [], []);
            }
            const clean = { end: "e1#0", results_behind: [] };
            const unread = { end: "e1#0", results_behind: [""] };
            noteRequestUnread("ses");
            expect(sessions.map(requestShownOf)).toEqual([unread, clean, undefined]);
            noteRequestUnread();
            expect(sessions.map(requestShownOf)).toEqual([unread, unread, undefined]);
            // A pass that was under way ahead of it is of an older request: the daemon holds its end by now, and that is all.
            noteRequestShown("ses", rowsShown([pi("e2")], new RowsSoFar()));
            noteRequestBehind("ses", [], []);
            expect(requestShownOf("ses")).toEqual({ end: "e2#0", results_behind: [""] });
            expect(named([pi("e2")], [])).toEqual({ end: "e2#0", results_behind: [] });
        } finally {
            forgetRequestShown("ses-b");
        }
    });
});
