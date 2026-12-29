// Prints a run's steps briefly: bun show.ts <file> [full-step-regex]
const j = JSON.parse(require("fs").readFileSync(process.argv[2], "utf8"));
const re = process.argv[3] ? new RegExp(process.argv[3]) : undefined;
for (const s of j.steps) {
    if (re) {
        if (re.test(s.step)) console.log(JSON.stringify(s, null, 1));
        continue;
    }
    const sent = (s.modelWasSent ?? []).map((r: any) => `${r.caller[0]}:${r.bytes}b blk${r.marks?.block} sum${r.marks?.summary} nat${r.marks?.native} z${r.marks?.zarquon} todo${r.marks?.todo} note${r.marks?.note} [${r.eidnaraTools}]`).join(" ; ");
    const extra = { ...s };
    for (const k of ["step", "at", "typed", "answered", "said", "modelWasSent", "toldUnasked", "toldAtOpen", "otherCalls", "turns", "stderrAtOpen", "stderrAtClose"]) delete extra[k];
    console.log(`${s.at} ${s.step}\n    ${(s.answered ?? s.said ?? "").toString().slice(0, 260).replace(/\n/g, " ")}\n    sent: ${sent} other: ${JSON.stringify(s.otherCalls ?? {})}\n    told: ${JSON.stringify(s.toldUnasked ?? s.toldAtOpen ?? []).slice(0, 500)}\n    ${JSON.stringify(extra).slice(0, 600)}${s.stderrAtOpen ? `\n    stderrOpen: ${s.stderrAtOpen.slice(0, 300)}` : ""}${s.stderrAtClose ? `\n    stderrClose: ${s.stderrAtClose.slice(-300)}` : ""}`);
}
