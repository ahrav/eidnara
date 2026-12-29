// One line a step: bun brief.ts <file>
const j = JSON.parse(require("fs").readFileSync(process.argv[2], "utf8"));
for (const s of j.steps) {
    const sent = (s.modelWasSent ?? []).map((r: any) => `${r.caller.slice(0, 4)}:${Math.round((r.bytes ?? 0) / 1000)}k b${r.marks?.block} s${r.marks?.summary} n${r.marks?.native} t${(r.eidnaraTools ?? "").split(",").filter(Boolean).length}`).join(";");
    const extra: any = { ...s };
    for (const k of ["step", "at", "typed", "answered", "said", "modelWasSent", "toldUnasked", "toldAtOpen", "otherCalls", "turns", "stderrAtOpen", "stderrAtClose", "agents", "ref", "words"]) delete extra[k];
    const told = (s.toldUnasked ?? s.toldAtOpen ?? []).filter((t: string) => !/^\[setStatus\]/.test(t));
    console.log(`${s.at} ${s.step} | ${(s.answered ?? s.said ?? "").toString().slice(0, 150).replace(/\n/g, " ")} | ${sent} | ${JSON.stringify(s.otherCalls ?? {})} | told ${told.length ? JSON.stringify(told).slice(0, 400) : 0} | ${JSON.stringify(extra).slice(0, 420)}${s.stderrAtOpen ? ` | ERR-OPEN ${s.stderrAtOpen.slice(0, 200)}` : ""}${s.stderrAtClose ? ` | ERR-CLOSE ${s.stderrAtClose.slice(-200)}` : ""}`);
}
