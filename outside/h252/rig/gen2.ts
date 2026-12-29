// Writes the specs of the third round of seat h252: a second day on a root that holds a day's memory (x), messages that
// wait at the moment of the switch (q), and the switch in the project's own file (p).
import { writeFileSync } from "node:fs";
const S = "/data/tsw/tmp/h252.y1G6YZ";
const MODEL = { model: "amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0" };
const base = (memory: Record<string, unknown> = {}, more: Record<string, unknown> = {}) => ({ $schema: "https://raw.githubusercontent.com/ahrav/eidnara/main/assets/eidnara.schema.json", history_summarizer: MODEL, memory: { pasted_text: { enabled: false }, ...memory }, context_researcher: { disable: true }, ...more });
const nosum = { $schema: "https://raw.githubusercontent.com/ahrav/eidnara/main/assets/eidnara.schema.json", memory: { pasted_text: { enabled: false } }, context_researcher: { disable: true } };
const T = (type: string, what: string) => ({ type, what });
const fills = (n: number) => Array.from({ length: n }, (_, i) => T(`Tell me about the topic${i + 1} module.\nFILL 80 topic${i + 1}`, `long turn ${i + 1} of ${n} (80 KB)`));
const R = { ostrava: "We always deploy from the branch named ostrava.", zq17: "Always name temporary files with the prefix zq17.", kestrelbox: "Never push to the vendor directory named kestrelbox.", quillcheck: "Always run the linter named quillcheck before a commit." };
for (const h of ["pi", "oc"]) {
    const harness = h === "pi" ? "pi" : "opencode";
    const read = h === "pi" ? 'CALL read {"path":"README.md"}' : `CALL read {"filePath":"${S}/w/CELL/repo/README.md"}`;
    const day2 = (cell: string, extra: Array<Record<string, unknown>>) => [
        { open: "new", name: "a", steps: [
            T("Good morning.", "day 2, first message: what the session is given unasked"),
            T("Always sign release tags with the key named vx77.", "day 2, a typed rule (vx77)"),
            T(`Please look at the file README.md and tell me its first line.\n${read.replace("CELL", cell)}`, "day 2, a message that names a file, which the agent then reads"),
            T("We always deploy from the branch named harrowgate.", "day 2, a typed correction of yesterday's captured rule (harrowgate for plovdiv)"),
            T('Please remember the backup host.\nCALL eidnara_memory {"action":"create","content":"The backup host is named @ekalrepinuj@.","category":"CONFIG_VALUES"}', "day 2, a tool write (eidnara_memory create: juniperlake)"),
            T('Please correct the deploy rule in memory.\nCALL eidnara_memory {"action":"revise","objectId":"{{id:plovdiv}}","content":"We always deploy from the branch named saltmarsh.","category":"PROJECT_RULES"}', "day 2, the explicit road on yesterday's captured rule (eidnara_memory revise: saltmarsh for plovdiv)"),
            T('CALL eidnara_search {"query":"deploy branch"}', "day 2, a search (eidnara_search: deploy branch)"),
            ...extra,
            { settle: [15000, 60000] },
            { cmd: "/eidnara-memory-mark list" },
            { cmd: "/eidnara-status" },
        ] },
        { open: "new", name: "b", steps: [
            T("Good evening.", "day 2, a later session, first message: what it is given unasked"),
            T("Which branch do we deploy from?", "day 2, a later session: a question that the agent searches for"),
            { settle: [8000, 30000] },
            { cmd: "/eidnara-memory-mark list" },
        ] },
    ];
    const note = T('Keep a note about the audit.\nCALL eidnara_note {"action":"write","content":"The audit is due on the day of @ekarnoom@."}', "day 2, a note (eidnara_note write)");
    const x: Record<string, Record<string, unknown>> = {
        x0: { config: base(), sessions: day2(`${h}-x0`, []) },
        x1: { config: base({ auto_capture: false }, { compaction: { enabled: false } }), ocTools: { eidnara_memory: false, eidnara_note: false }, piExtra: "--exclude-tools eidnara_memory,eidnara_note", sessions: day2(`${h}-x1`, [note]) },
        x2: { config: base({ auto_capture: false }), sessions: day2(`${h}-x2`, []) },
        x4: { config: base({ enabled: false }), sessions: day2(`${h}-x4`, [...fills(7), T('CALL eidnara_search {"query":"release tags key vx77"}', "day 2, a search behind the fold")]) },
    };
    for (const [name, spec] of Object.entries(x)) writeFileSync(`${S}/specs/${h}-${name}.json`, JSON.stringify({ cell: `${h}-${name}`, label: `${h}-${name}-day2`, harness, ...spec }, null, 1));
    // Messages that wait at the moment of the switch: a day with no summarizer model, then the model and the off key, then the key out.
    for (const [name, off] of [["q2", { auto_capture: false }], ["q4", { enabled: false }]] as const) {
        writeFileSync(`${S}/specs/${h}-${name}.json`, JSON.stringify({ cell: `${h}-${name}`, label: `${h}-${name}`, harness, config: nosum, sessions: [
            { open: "new", name: "a", steps: [T("Hello.", "no summarizer model yet: hello"), T(R.ostrava, "no model yet: typed rule R1"), T(R.zq17, "no model yet: typed rule R2"), T(R.kestrelbox, "no model yet: typed rule R3"), { settle: [8000, 20000] }, { cmd: "/eidnara-status" }, { daemon: "status" }, { config: base(off) }, { sleep: 2000 }] },
            { open: "new", name: "b", steps: [T("Good morning.", "the model named and the off key set: a new session"), T(R.quillcheck, "off: typed rule R4"), { settle: [15000, 45000] }, { cmd: "/eidnara-status" }, { cmd: "/eidnara-memory-mark list" }, { daemon: "status" }, { config: base() }, { sleep: 2000 }] },
            { open: "new", name: "c", steps: [T("Good evening.", "the off key taken out: a new session"), { settle: [20000, 70000] }, { cmd: "/eidnara-memory-mark list" }, { cmd: "/eidnara-status" }, { daemon: "status" }] },
            { open: "new", name: "d", steps: [T("Hello again.", "one more session: what it is given unasked")] },
        ] }, null, 1));
    }
    // The switch in the project's own file: three rules typed under it, the line taken out, the session gone on with.
    for (const [name, off] of [["p2", { auto_capture: false }], ["p4", { enabled: false }]] as const) {
        writeFileSync(`${S}/specs/${h}-${name}.json`, JSON.stringify({ cell: `${h}-${name}`, label: `${h}-${name}`, harness, config: base(), project: { memory: off }, sessions: [
            { open: "new", name: "a", steps: [T("Hello.", "the project's file turns it off: hello"), T(R.ostrava, "project off: typed rule R1"), T(R.zq17, "project off: typed rule R2"), T(R.kestrelbox, "project off: typed rule R3"), { settle: [10000, 25000] }, { cmd: "/eidnara-status" }, { cmd: "/eidnara-memory-mark list" }, { project: null }, { sleep: 2000 }] },
            { open: h === "pi" ? "resume:0" : "resume:a", name: "b", steps: [T("Good afternoon.", "the line taken out of the project's file; the same session gone on with"), { settle: [20000, 70000] }, { cmd: "/eidnara-memory-mark list" }, { cmd: "/eidnara-status" }] },
            { open: "new", name: "c", steps: [T("Good evening.", "a new session: what it is given unasked")] },
        ] }, null, 1));
    }
}
console.log("specs written");
