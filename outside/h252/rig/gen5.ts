// Writes the specs of the sixth round of seat h252: a rule typed at the start of a long session, behind a fold whose summary quotes nothing (t0, t2, t4).
import { writeFileSync } from "node:fs";
const S = "/data/tsw/tmp/h252.y1G6YZ";
const MODEL = { model: "amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0" };
const base = (memory: Record<string, unknown> = {}) => ({ $schema: "https://raw.githubusercontent.com/ahrav/eidnara/main/assets/eidnara.schema.json", history_summarizer: MODEL, memory: { pasted_text: { enabled: false }, ...memory }, context_researcher: { disable: true } });
const T = (type: string, what: string) => ({ type, what });
const fills = (n: number) => Array.from({ length: n }, (_, i) => T(`Tell me about the topic${i + 1} module.\nFILL 80 topic${i + 1}`, `long turn ${i + 1} of ${n} (80 KB)`));
for (const h of ["pi", "oc"]) {
    const harness = h === "pi" ? "pi" : "opencode";
    for (const [name, off] of [["t0", {}], ["t2", { auto_capture: false }], ["t4", { enabled: false }]] as const) {
        writeFileSync(`${S}/specs/${h}-${name}.json`, JSON.stringify({ cell: `${h}-${name}`, label: `${h}-${name}`, harness, config: base(off), sessions: [
            { open: "new", name: "a", steps: [
                { peerFlag: "plainsummary" },
                T("Hello.", "hello"),
                T("Always run the linter named quillcheck before a commit.", "a rule typed at the start of the long session"),
                { settle: [8000, 30000] },
                ...fills(9),
                T("Go on with the next module.", "behind the fold: an ordinary message (does the request still hold the rule, and where)"),
                T("Which linter do we run before a commit?", "behind the fold: the person asks for the rule (the agent searches where it has the tool)"),
                { cmd: "/eidnara-status" },
            ] },
        ] }, null, 1));
    }
}
console.log("specs written");
