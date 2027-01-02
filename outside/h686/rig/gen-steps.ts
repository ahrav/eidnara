// Seat h686: the keys of a long session at a harness's own terminal: bun gen-steps.ts <pi|oc> <turns> > steps.json
// Each turn is the one line "FILL 80 topicN", which the scripted model answers with 80 KB of prose that ends in "the same topicN pass."
const [harness, turnsArg] = process.argv.slice(2);
const turns = Number(turnsArg);
const steps: Array<{ after: string | string[]; send: string; maxMs?: number }> = [];
let after: string | string[] = harness === "pi" ? "eidnara: 0" : "Ask anything";
let maxMs: number | undefined = 60_000;
for (let n = 1; n <= turns; n++) {
    steps.push({ after, send: `FILL 80 topic${n}`, maxMs });
    steps.push({ after: `FILL 80 topic${n}`, send: "<ENTER>", maxMs: 4_000 });
    after = [`the same topic${n} pass`];
    maxMs = 45_000;
}
if (harness === "oc") {
    // What the notice at a refusal names: /compact, then a short message.
    steps.push({ after, send: "/compact", maxMs });
    steps.push({ after: "/compact", send: "<ENTER>", maxMs: 4_000 });
    steps.push({ after: "zzzz-never", send: "go on", maxMs: 25_000 });
    steps.push({ after: "go on", send: "<ENTER>", maxMs: 4_000 });
    steps.push({ after: "zzzz-never", send: "/eidnara-status", maxMs: 25_000 });
    steps.push({ after: "/eidnara-status", send: "<ENTER>", maxMs: 4_000 });
    steps.push({ after: "zzzz-never", send: "<CTRL-C>", maxMs: 15_000 });
    steps.push({ after: "zzzz-never", send: "<CTRL-C>", maxMs: 1_500 });
    steps.push({ after: "zzzz-never", send: "<CTRL-C>", maxMs: 1_500 });
} else {
    steps.push({ after, send: "/eidnara-status", maxMs });
    steps.push({ after: "/eidnara-status", send: "<ENTER>", maxMs: 4_000 });
    steps.push({ after: "Model calls of Eidnara", send: "<CTRL-D>", maxMs: 20_000 });
    steps.push({ after: "zzzz-never", send: "<CTRL-C>", maxMs: 2_000 });
    steps.push({ after: "zzzz-never", send: "<CTRL-C>", maxMs: 1_500 });
}
console.log(JSON.stringify(steps));
