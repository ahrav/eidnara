// Seat h297: two further plans. Run: bun outside-h297/more-plans.ts <three|queue> [kind] > plan.json
// three: three sessions of two projects whose windows stay full while the provider refuses the summary; one typed
//        turn each five seconds, the sessions in turn.
// queue: one session in which 560 short rules are typed while the provider refuses capture's calls, to meet the
//        queue's bound of 1,024 waiting messages a project; then the provider answers and three more turns follow.
const [which = "three", kind = "503", after = "3"] = process.argv.slice(2);
const steps: unknown[] = [];
if (which === "three") {
    steps.push({ op: "refuse", kind, only: ["history_summarizer_fold"] });
    const sessions = [["A1", "A"], ["A2", "A"], ["B1", "B"]];
    for (const [session, project] of sessions) steps.push({ op: "open", session, project });
    for (let n = 1; n <= 8; n += 1)
        for (const [session] of sessions) steps.push({ op: "turn", session, text: `${session} opening turn ${n}: go on.`, stated: 3_000 });
    for (let n = 9; n <= 48; n += 1)
        for (const [session] of sessions) {
            steps.push({ op: "turn", session, text: `${session} full window, turn ${n}: go on.`, stated: 27_000 });
            steps.push({ op: "sleep", ms: 5_000 });
        }
    steps.push({ op: "read", label: "end" }, { op: "lift" });
    for (let n = 1; n <= 2; n += 1)
        for (const [session] of sessions) {
            steps.push({ op: "turn", session, text: `${session} behind the refusal, turn ${n}: go on.`, stated: 27_000 });
            steps.push({ op: "sleep", ms: 5_000 });
        }
    steps.push({ op: "sleep", ms: 30_000 }, { op: "read", label: "recovered" });
} else {
    steps.push({ op: "refuse", kind, only: ["capture_extraction", "capture_statement_reading", "capture_change_reading"] });
    steps.push({ op: "open", session: "A1", project: "A" });
    for (let n = 1; n <= 560; n += 1)
        steps.push({ op: "turn", session: "A1", text: `Standing rule ${n}: Keep the note numbered ${n} in the file zq${n}.`, stated: 500 });
    steps.push({ op: "sleep", ms: 10_000 }, { op: "read", label: "end" }, { op: "lift" });
    // `after`: the typed turns behind the provider's return, each of which is a checkpoint that can offer again what was refused.
    for (let n = 1; n <= Number(after); n += 1) {
        steps.push({ op: "turn", session: "A1", text: `behind the refusal, turn ${n}: go on.`, stated: 500 });
        if (Number(after) > 3) steps.push({ op: "sleep", ms: 500 });
    }
    steps.push({ op: "waitCapture", session: "A1", ms: 240_000 }, { op: "sleep", ms: 20_000 }, { op: "read", label: "recovered" });
}
console.log(JSON.stringify(steps));
