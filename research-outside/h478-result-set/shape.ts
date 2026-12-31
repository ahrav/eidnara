// Outside seat h478: the edges of the prototype's shape, each as the answer's line. A binding of version 2 and one
// of version 1 on one workspace; the member `expected_state` as the empty word, a word of another kind, a value
// that is no string and one over its bound, beside a source that is no memory and a query with no term.
//
//   H478_SCRATCH=<scratch> bun shape.ts <out.json>
import { writeFileSync } from "node:fs";
import { endDaemon, Gateway, startedDaemon } from "./rig";

const root = await startedDaemon("c-shape");
const lines: { what: string; line: string }[] = [];
try {
    const two = new Gateway(root);
    await two.bind("ws-shape", "p-1", ["find", "read", "write"], { sources: ["memory", "host_records"] });
    for (const summary of ["harbor fees are paid monthly", "the harbor opens at six"]) await two.put(summary);
    const show = async (what: string, gateway: Gateway, body: Record<string, unknown>) => {
        const called = await gateway.call("find", { handle: gateway.handle, limit: 2, deadline_ms: 5000, ...body });
        lines.push({ what, line: called.line });
        console.log(`${what}:\n  ${called.line}`);
        return called.answer;
    };
    const memory = { query: "harbor", sources: ["memory"] };
    const first = await show("version 2, the empty word", two, { ...memory, expected_state: "" });
    await show("version 2, the word of that answer", two, { ...memory, expected_state: first.state });
    await show("version 2, no member", two, memory);
    await show("version 2, a word of another kind", two, { ...memory, expected_state: "0123456789abcdef0123456789abcdef" });
    await show("version 2, the word with one digit changed", two, { ...memory, expected_state: first.state.replace(/.$/, (digit: string) => (digit === "0" ? "1" : "0")) });
    await show("version 2, a number in the member's place", two, { ...memory, expected_state: 7 });
    await show("version 2, a word of 129 bytes", two, { ...memory, expected_state: "a".repeat(129) });
    await show("version 2, a query with no term and the empty word", two, { query: "", sources: ["memory"], expected_state: "" });
    await show("version 2, memory beside host_records and the empty word", two, { query: "harbor", sources: ["memory", "host_records"], candidates: [], expected_state: "" });
    const one = new Gateway(root);
    const bound = await one.call("bind", { versions: [1], workspace: "ws-shape", principal: "p-1", host_session: "s-one", sources: ["memory"], operations: ["find", "read"] });
    one.handle = bound.answer.handle;
    await show("version 1, the empty word", one, { ...memory, expected_state: "" });
    await show("version 1, no member", one, memory);
    await two.close();
    await one.close();
} finally {
    endDaemon(root);
}
writeFileSync(process.argv[2] ?? "shape.json", JSON.stringify(lines, null, 1) + "\n");
