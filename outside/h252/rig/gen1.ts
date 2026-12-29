// Writes the specs of the second round of seat h252: what a switch leaves, and what comes back when it is taken out.
import { writeFileSync } from "node:fs";
const S = "/data/tsw/tmp/h252.y1G6YZ";
const BASE = { $schema: "https://raw.githubusercontent.com/ahrav/eidnara/main/assets/eidnara.schema.json", history_summarizer: { model: "amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0" }, memory: { pasted_text: { enabled: false } }, context_researcher: { disable: true } };
const noteRead = { type: 'CALL eidnara_note {"action":"read","filter":"all"}', what: "the agent reads the notes (eidnara_note read, filter all)" };
for (const h of ["pi", "oc"]) {
    const harness = h === "pi" ? "pi" : "opencode";
    for (const w of ["w2", "w4"]) {
        const cell = `${h}-${w}`;
        writeFileSync(`${S}/specs/${cell}-b.json`, JSON.stringify({ cell, label: `${cell}-b`, harness, sessions: [
            { open: "resume:s3", name: "a", steps: [
                { type: 'CALL eidnara_search {"query":"quillcheck linter topic1"}', what: "still off, the long session resumed: the agent searches (eidnara_search) behind the fold" },
                { cmd: "/eidnara-status" },
            ] },
            { open: "new", name: "b", steps: [noteRead, { type: 'CALL eidnara_search {"query":"staging host"}', what: "still off, a new session: the agent searches for what its tool wrote" }] },
            { open: "resume:s1", name: "c", steps: [
                { config: BASE },
                { sleep: 3000 },
            ] },
            { open: "resume:s1", name: "d", steps: [
                { type: "Good afternoon.", what: "the key taken out; the session of the off time resumed; a first message" },
                { settle: [20000, 70000] },
                { cmd: "/eidnara-memory-mark list" },
                { cmd: "/eidnara-status" },
            ] },
            { open: "new", name: "e", steps: [
                { type: "Good evening.", what: "the key taken out; a new session; first message" },
                { type: 'CALL eidnara_search {"query":"deploy branch prefix vendor"}', what: "the agent searches for the rules typed while it was off" },
                { settle: [12000, 40000] },
                { cmd: "/eidnara-memory-mark list" },
            ] },
        ] }, null, 1));
    }
    for (const w of ["ship", "w1"]) {
        const cell = `${h}-${w}`;
        writeFileSync(`${S}/specs/${cell}-b.json`, JSON.stringify({ cell, label: `${cell}-b`, harness, piExtra: w === "w1" ? "--exclude-tools eidnara_memory" : "", sessions: [{ open: "new", name: "b", steps: [noteRead] }] }, null, 1));
    }
}
console.log("specs written");
