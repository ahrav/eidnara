import { describe, expect, it } from "bun:test";
import {
    type Answers,
    checks,
    expectedAnswers,
    roundTripCase,
    scriptedAnswer,
} from "./run-tool-only-harness";

const KEY = "mem_0123456789abcdef0123456789abcdef";
const FIND = "mcp__eidnara__memory_find";
const READ = "mcp__eidnara__memory_read";

/** The answers a daemon gives for the case's memory at revision 7, written by hand from the contract. */
const FOUND = `{"request_id":"call-1","results":[{"source":"memory","key":"${KEY}","revision":7,"label":"inferred"}],"sources":[{"source":"memory","outcome":"complete","freshness":"current"}]}`;
const CONTENT = `{"request_id":"call-2","outcome":"content","revision":7,"content":{"category":"DECISION","summary":"echo foxtrot","rationale":"the memory the round trip reads back"},"provenance":{"source_kind":"assistant","lineage":"round-trip","label":"inferred","scope":"workspace"}}`;

describe("the verdict of a run", () => {
    const good: Answers = { find: FOUND, read: CONTENT };
    const verdict = (harness: Partial<Answers>, reference: Partial<Answers>) =>
        Object.values(
            checks(
                expectedAnswers(roundTripCase(), KEY, 7),
                { ...good, ...harness },
                { ...good, ...reference },
            ),
        );

    it("passes the case's expectation, whatever ids the two clients' answers carry", () => {
        expect(verdict({}, { find: FOUND.replace("call-1", "c2") })).toEqual([true, true]);
    });

    it.each([
        ["an empty result list", { find: FOUND.replace(/"results":\[.*?\]/, '"results":[]') }],
        [
            "a report that reads partial",
            { find: FOUND.replace('"complete"', '"partial","gap":"scan_bound"') },
        ],
        ["content of another revision", { read: CONTENT.replace('"revision":7', '"revision":8') }],
        ["another key", { find: FOUND.replace(KEY, KEY.replace("0", "f")) }],
        ["another text", { read: CONTENT.replace("echo foxtrot", "echo") }],
        ["another writer", { read: CONTENT.replace('"assistant"', '"user"') }],
    ])("fails for %s, in both clients or in one", (_name, answers) => {
        expect(verdict(answers, answers)).toEqual([false, true]);
        expect(verdict({}, answers)).toEqual([true, false]);
    });

    it("fails where the two clients read another label", () => {
        const labelled = { find: FOUND.replace("inferred", "disputed") };
        expect(verdict({}, labelled)).toEqual([true, false]);
    });
});

describe("the scripted answers", () => {
    const answer = (tools: string[], ...results: [string, unknown][]) => {
        const content = results.map(([tool_use_id, result]) => ({
            type: "tool_result",
            tool_use_id,
            content: result,
        }));
        const body = {
            tools: tools.map((name) => ({ name })),
            messages: [{ role: "user", content }],
        };
        const scripted = scriptedAnswer(body, roundTripCase().find);
        const call = scripted.content?.[0] as { id: string; name: string; input: unknown };
        return call ? [call.id, call.name, call.input] : scripted.text;
    };
    const find = ["find", FIND, { query: "echo", sources: ["memory"], limit: 5 }];
    const loaded: [string, unknown] = ["load", [{ type: "tool_reference", tool_name: FIND }]];

    it("calls Find at once where the first request holds the two names", () => {
        expect(answer(["Bash", "ToolSearch", FIND, READ])).toEqual(find);
    });

    it("loads the two tools first where a request offers ToolSearch without them, and once", () => {
        const load = ["load", "ToolSearch", { query: `select:${FIND},${READ}` }];
        expect(answer(["Bash", "ToolSearch"])).toEqual(load);
        expect(answer(["Bash", "ToolSearch", FIND, READ], loaded)).toEqual(find);
        expect(answer(["Bash", "ToolSearch"], loaded)).toBe("Done.");
    });

    it("reads the Find's first result and calls nothing more behind the Read", () => {
        const read = ["read", READ, { source: "memory", key: KEY, revision: 7 }];
        expect(answer([FIND, READ], ["find", FOUND])).toEqual(read);
        expect(answer([FIND, READ], ["find", FOUND], ["read", CONTENT])).toBe("Done.");
    });

    it("calls nothing behind a Find that names no result, nor for a request of the harness's own", () => {
        expect(answer([FIND, READ], ["find", '{"results":[]}'])).toBe("Done.");
        expect(answer([FIND, READ], ["find", '{"refusal":"unavailable"}'])).toBe("Done.");
        expect(answer([FIND, READ], ["find", "permission denied"])).toBe("Done.");
        expect(answer(["Bash"])).toBe("Done.");
        expect(scriptedAnswer({}, roundTripCase().find).text).toBe("Done.");
    });
});
