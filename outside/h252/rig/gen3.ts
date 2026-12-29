// Writes the specs of the fourth round of seat h252: the drop that the status names, with memory off and with capture off (q5, q6),
// and the roads left to a person of wish 2 for a rule that capture stored the day before (x2 again).
import { writeFileSync } from "node:fs";
const S = "/data/tsw/tmp/h252.y1G6YZ";
const MODEL = { model: "amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0" };
const base = (memory: Record<string, unknown> = {}) => ({ $schema: "https://raw.githubusercontent.com/ahrav/eidnara/main/assets/eidnara.schema.json", history_summarizer: MODEL, memory: { pasted_text: { enabled: false }, ...memory }, context_researcher: { disable: true } });
const nosum = { $schema: "https://raw.githubusercontent.com/ahrav/eidnara/main/assets/eidnara.schema.json", memory: { pasted_text: { enabled: false } }, context_researcher: { disable: true } };
const T = (type: string, what: string) => ({ type, what });
for (const h of ["pi", "oc"]) {
    const harness = h === "pi" ? "pi" : "opencode";
    for (const [name, off] of [["q5", { enabled: false }], ["q6", { auto_capture: false }]] as const) {
        writeFileSync(`${S}/specs/${h}-${name}.json`, JSON.stringify({ cell: `${h}-${name}`, label: `${h}-${name}`, harness, config: nosum, sessions: [
            { open: "new", name: "a", steps: [T("Hello.", "no summarizer model yet: hello"), T("We always deploy from the branch named ostrava.", "no model yet: typed rule R1"), T("Always name temporary files with the prefix zq17.", "no model yet: typed rule R2"), T("Never push to the vendor directory named kestrelbox.", "no model yet: typed rule R3"), { settle: [8000, 20000] }, { config: base(off) }, { sleep: 2000 }] },
            { open: "new", name: "b", steps: [T("Good morning.", "the model named and the off key set: a new session"), { sleep: 12000 }, { cmd: "/eidnara-status" }, { cmd: "/eidnara-memory-mark drop-waiting" }, { sleep: 3000 }, { cmd: "/eidnara-memory-mark drop-waiting --yes" }, { sleep: 12000 }, { cmd: "/eidnara-status" }, { daemon: "status" }, { config: base() }, { sleep: 2000 }] },
            { open: "new", name: "c", steps: [T("Good evening.", "the off key taken out: a new session"), { settle: [20000, 60000] }, { cmd: "/eidnara-memory-mark list" }, { daemon: "status" }] },
        ] }, null, 1));
    }
    writeFileSync(`${S}/specs/${h}-x2-c.json`, JSON.stringify({ cell: `${h}-x2`, label: `${h}-x2-c`, harness, sessions: [
        { open: "new", name: "a", steps: [
            T("Good morning.", "day 3, capture still off: what the session is given unasked"),
            { cmd: "/eidnara-memory-mark mark_stale {{id:plovdiv}}" },
            { sleep: 2000 },
            { cmd: "/eidnara-memory-mark mark_stale {{id:plovdiv}} --yes" },
            T('Please remember the deploy rule.\nCALL eidnara_memory {"action":"create","content":"We always deploy from the branch named saltmarsh.","category":"PROJECT_RULES"}', "day 3, the explicit road: the agent stores the new rule (eidnara_memory create, PROJECT_RULES)"),
            { cmd: "/eidnara-memory-mark list" },
        ] },
        { open: "new", name: "b", steps: [
            T("Good evening.", "day 3, a later session: what it is given unasked"),
            T("Which branch do we deploy from?", "day 3, a later session: a question that the agent searches for"),
            { cmd: "/eidnara-memory-mark list" },
        ] },
    ] }, null, 1));
}
console.log("specs written");
