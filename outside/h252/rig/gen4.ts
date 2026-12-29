// Writes the specs of the fifth round of seat h252: the switch set while a session is open and a reading is under way (m2, m4),
// and the search hint with memory off (x4 again).
import { writeFileSync } from "node:fs";
const S = "/data/tsw/tmp/h252.y1G6YZ";
const MODEL = { model: "amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0" };
const base = (memory: Record<string, unknown> = {}) => ({ $schema: "https://raw.githubusercontent.com/ahrav/eidnara/main/assets/eidnara.schema.json", history_summarizer: MODEL, memory: { pasted_text: { enabled: false }, ...memory }, context_researcher: { disable: true } });
const T = (type: string, what: string) => ({ type, what });
const WORDS = ["ostrava", "plovdiv", "zq17", "kestrelbox", "quillcheck", "brindlemoor", "tamarisk", "wolfsbane", "orlaith", "moonrake", "SUMMARY-H252", "vx77", "harrowgate", "eidnara-search-hint"];
for (const h of ["pi", "oc"]) {
    const harness = h === "pi" ? "pi" : "opencode";
    for (const [name, off] of [["m2", { auto_capture: false }], ["m4", { enabled: false }]] as const) {
        writeFileSync(`${S}/specs/${h}-${name}.json`, JSON.stringify({ cell: `${h}-${name}`, label: `${h}-${name}`, harness, config: base(), words: WORDS, sessions: [
            { open: "new", name: "a", steps: [
                T("Hello.", "all on: hello"),
                T("We always deploy from the branch named ostrava.", "all on: typed rule R1"),
                { settle: [8000, 30000] },
                { peerDelay: 14000 },
                T("Always name temporary files with the prefix zq17.", "all on: typed rule R2, whose reading is answered 14 s late"),
                { config: base(off) },
                { sleep: 1500 },
                T("Never push to the vendor directory named kestrelbox.", "the off key just set, the session still open: typed rule R3"),
                T('Please remember where staging runs.\nCALL eidnara_memory {"action":"create","content":"The staging host is named @ksiramat@.","category":"CONFIG_VALUES"}', "the off key set, the session still open: a tool write (eidnara_memory create)"),
                T('CALL eidnara_search {"query":"deploy branch"}', "the off key set, the session still open: a search"),
                { settle: [22000, 70000] },
                { cmd: "/eidnara-memory-mark list" },
                { cmd: "/eidnara-status" },
                { peerDelay: 0 },
                { daemon: "status" },
            ] },
            { open: "new", name: "b", steps: [T("Good morning.", "a new session behind the switch: what it is given unasked"), { cmd: "/eidnara-memory-mark list" }, { cmd: "/eidnara-status" }] },
        ] }, null, 1));
    }
    writeFileSync(`${S}/specs/${h}-x4-c.json`, JSON.stringify({ cell: `${h}-x4`, label: `${h}-x4-c`, harness, words: WORDS, sessions: [
        { open: h === "pi" ? "resume:3" : "resume:day2-a", name: "c", steps: [
            T("Remind me which key named vx77 signs the release tags.", "memory off, the folded session gone on with: a message that shares words with its folded history"),
            { cmd: "/eidnara-status" },
        ] },
    ] }, null, 1));
}
console.log("specs written");
