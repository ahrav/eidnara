import { readFileSync } from "node:fs";
const jsonl = (f: string) => readFileSync(f, "utf8").split("\n").filter(Boolean).map((l) => JSON.parse(l));
for (const run of process.argv.slice(2)) {
    const marks = jsonl(`${run}/meter/marks.jsonl`);
    const reqs = jsonl(`${run}/meter/requests.jsonl`).filter((r) => (r.system ?? "").startsWith("# History Summarizer"));
    for (const r of reqs) {
        const arm = r.label.split("|")[0];
        const end = marks.filter((x) => x.ev === "prompt:end" && x.arm === arm && x.t <= r.t0).at(-1);
        const turn = marks.filter((x) => x.ev === "turn" && x.arm === arm && x.t <= r.t0).at(-1);
        console.log(run.split("/").at(-1), arm.slice(17), "summary under turn", turn?.key, turn?.kind, "began", Math.round(r.t0 - end.t), "ms behind the prompt's end");
    }
}
