import { afterEach, describe, expect, test } from "bun:test";
import {
    forgetRequestShown,
    noteRequestBegun,
    noteRequestWindow,
    requestShownOf,
} from "./request-shown";

/** A message of OpenCode with these parts; a tool part is written `tool:<name>`. */
function openCode(id: string, ...parts: string[]) {
    const part = (kind: string) =>
        kind.startsWith("tool:") ? { type: "tool", tool: kind.slice(5) } : { type: kind };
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
    noteRequestWindow("ses", window, behind, isShown);
    return requestShownOf("ses");
}

afterEach(() => forgetRequestShown("ses"));

describe("what a write names of the request that its step answers", () => {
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
                parts: [{ type: "tool", tool, state: { metadata } }],
            };
            expect(named([openCode("m1")], [row])?.results_behind).toEqual([name]);
        }
    });

    test("what cannot be read, told or sent within the daemon's bounds is one result without a name", () => {
        const behind = (rows: unknown[] | undefined) => named([pi("e1")], rows)?.results_behind;
        expect(behind(undefined)).toEqual([""]);
        expect(
            behind([{ neither: true }, 7, { parts: [null, { type: "tool" }] }, pi("e2", 7)]),
        ).toEqual(["", "", "", ""]);
        // The bound is on bytes: 128 letters of two bytes each still fit.
        const [longest, longer] = ["é".repeat(128), `${"é".repeat(128)}t`];
        expect(behind([pi("e2", longest), pi("e3", longer)])).toEqual([longest, ""]);
        const many = (count: number) => Array.from({ length: count }, () => pi("e2", "read"));
        expect(behind(many(1024))).toHaveLength(1024);
        expect(behind(many(1025))).toEqual([""]);
    });

    test("an end that the daemon would not read is none", () => {
        expect(named([pi("e".repeat(254))], [])?.end).toBe(`${"e".repeat(254)}#0`);
        expect(named([pi("e".repeat(255))], [])?.end).toBeNull();
        expect(named([{ message: { role: "assistant" } }], [])?.end).toBeNull();
    });

    test("behind a failed pass the end stands, and each result behind it in the window is named", () => {
        named([openCode("m1", "text"), openCode("m2", "text")], []);
        const window = [
            openCode("m1", "tool:old"),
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
        noteRequestWindow("ses", [pi("e1")], [], true);
        expect(requestShownOf("ses")).toBeUndefined();
    });
});
