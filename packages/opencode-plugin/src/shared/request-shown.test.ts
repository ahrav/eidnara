import { describe, expect, test } from "bun:test";
import {
    forgetRequestShown,
    noteRequestBegun,
    noteRequestShown,
    requestShownMember,
    requestShownOf,
} from "./request-shown";

/** A message of OpenCode with these parts; a tool part is written `tool:<name>`. */
function openCode(id: string, ...parts: string[]) {
    const part = (kind: string) =>
        kind.startsWith("tool:")
            ? { type: "tool", tool: kind.slice(5), state: { status: "completed", output: "made" } }
            : { type: kind };
    return { info: { id }, parts: parts.map(part) };
}

/** A row of Pi: a tool's result where `tool` is given, the model's message otherwise. */
function pi(id: string, tool?: string) {
    const message = tool ? { role: "toolResult", toolName: tool } : { role: "assistant" };
    return { id, message };
}

describe("what a write names of the request that its step answers", () => {
    test("a session that no pass began names nothing, and one whose pass began names no end and one result that it cannot tell", () => {
        expect(requestShownOf("none")).toBeUndefined();
        expect(requestShownMember("none")).toEqual({});
        noteRequestBegun("begun");
        expect(requestShownMember("begun")).toEqual({
            request_shown: { end: null, results_behind: [""] },
        });
    });

    test("a window that went to the array's end names its last message with the count of its parts and no result behind", () => {
        noteRequestShown(
            "whole",
            "msg_2",
            openCode("msg_2", "step-start", "tool:vault", "text"),
            [],
        );
        expect(requestShownOf("whole")).toEqual({ end: "msg_2#3", results_behind: [] });
        // The next request's pass has begun and is not served yet: the end stands, and what is behind it is not told.
        noteRequestBegun("whole");
        expect(requestShownOf("whole")).toEqual({ end: "msg_2#3", results_behind: [""] });
    });

    test("a window that the array goes on behind names each result behind it, of Pi and of OpenCode", () => {
        noteRequestShown("cut-pi", "e7", pi("e7"), [
            pi("e8"),
            pi("e9", "vault"),
            pi("e10", "read"),
        ]);
        expect(requestShownOf("cut-pi")).toEqual({
            end: "e7#0",
            results_behind: ["vault", "read"],
        });
        const behind = [openCode("msg_3", "step-start", "tool:github_search", "tool:bash")];
        noteRequestShown("cut-oc", "msg_2", openCode("msg_2", "text"), behind);
        expect(requestShownOf("cut-oc")).toEqual({
            end: "msg_2#1",
            results_behind: ["github_search", "bash"],
        });
    });

    test("what cannot be read or told is one result without a name", () => {
        noteRequestShown("unread", "e1", pi("e1"), undefined);
        expect(requestShownOf("unread")?.results_behind).toEqual([""]);
        noteRequestShown("odd", "e1", pi("e1"), [{ neither: true }, 7]);
        expect(requestShownOf("odd")?.results_behind).toEqual(["", ""]);
        noteRequestShown("long", "e1", pi("e1"), [
            pi("e2", "t".repeat(257)),
            pi("e3", "t".repeat(256)),
        ]);
        expect(requestShownOf("long")?.results_behind).toEqual(["", "t".repeat(256)]);
        const many = Array.from({ length: 1025 }, (_, index) => pi(`e${index}`, "read"));
        noteRequestShown("many", "e0", pi("e0"), many);
        expect(requestShownOf("many")?.results_behind).toEqual([""]);
        // A message without an id names no end, so nothing behind it counts as told.
        noteRequestShown("unnamed", undefined, pi("e1"), []);
        expect(requestShownOf("unnamed")).toEqual({ end: null, results_behind: [""] });
    });

    test("a pass that brings no answer leaves the end that was served last and one result that cannot be told", () => {
        noteRequestShown(
            "failed",
            "msg_2",
            openCode("msg_2", "step-start", "tool:vault", "text"),
            [],
        );
        noteRequestBegun("failed");
        expect(requestShownOf("failed")).toEqual({ end: "msg_2#3", results_behind: [""] });
        forgetRequestShown("failed");
        expect(requestShownOf("failed")).toBeUndefined();
    });
});
