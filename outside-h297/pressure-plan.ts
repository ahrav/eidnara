// Seat h297: a session whose window stays full while the provider refuses the summary, as a real session's does:
// every turn behind the fourteenth states 27,000 input tokens, so each request finds the fold due.
// Run: bun outside-h297/pressure-plan.ts <kind> <turns> <think-ms> [retry-after] > plan.json
const [kind = "503", turns = "120", think = "5000", retryAfter] = process.argv.slice(2);
const steps: unknown[] = [
    { op: "refuse", kind, only: ["history_summarizer_fold"], ...(retryAfter ? { retryAfter: Number(retryAfter) } : {}) },
    { op: "open", session: "A1", project: "A" },
];
for (let n = 1; n <= 14; n += 1) steps.push({ op: "turn", session: "A1", text: `opening turn ${n}: go on.`, stated: 3_000 });
for (let n = 15; n <= 14 + Number(turns); n += 1) {
    steps.push({ op: "turn", session: "A1", text: `full window, turn ${n}: go on.`, stated: 27_000 });
    steps.push({ op: "sleep", ms: Number(think) });
}
steps.push({ op: "read", label: "end" }, { op: "lift" });
for (let n = 1; n <= 3; n += 1) {
    steps.push({ op: "turn", session: "A1", text: `behind the refusal, turn ${n}: go on.`, stated: 27_000 });
    steps.push({ op: "sleep", ms: Number(think) });
}
steps.push({ op: "waitFold", session: "A1", count: 1, ms: 120_000 }, { op: "sleep", ms: 5_000 }, { op: "read", label: "recovered" });
console.log(JSON.stringify(steps));
