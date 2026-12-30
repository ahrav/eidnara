// One row a telling, from the records under out/: bun table.ts [suffix]  (suffix "" for R to N, "-NT" for N to T)
import { existsSync, readFileSync } from "node:fs";
const S = "/data/tsw/tmp/h327.plUT";
const suffix = process.argv[2] ?? "";
type Step = Record<string, unknown> & { step: string };
const v = (x: unknown): string => (x === undefined || x === null ? "." : String(x));
const rows: string[] = [];
rows.push("| telling | S1: read, list; task | 2nd harness asked | correction typed: read, list | task then: old dir's gateway; new dir's | new session: list | same session again: list | task, last | 1st harness, last: block; list | n | s |");
rows.push("|---|---|---|---|---|---|---|---|---|---|---|");
for (const order of ["Z", "A", "B", "Bi", "C1", "C2", "D", "E"])
    for (const direction of ["PO", "OP"])
        for (const place of ["repo", "plain"]) {
            const cell = `${order}-${direction}-${place}${suffix}`;
            const file = `${S}/out/${cell}.json`;
            if (!existsSync(file)) continue;
            const out = JSON.parse(readFileSync(file, "utf8")) as { steps: Step[]; keys: Record<string, unknown>; totalSecs?: number };
            const step = (re: RegExp): Step | undefined => out.steps.find((s) => re.test(s.step));
            const last = (re: RegExp): Step | undefined => [...out.steps].reverse().find((s) => re.test(s.step));
            const req = (s: Step | undefined): string => {
                if (!s) return ".";
                const r = (s.requests as Array<{ blockHas: string; toolHas: string; toolAnswer: string | null }> | undefined) ?? [];
                const refused = r.some((x) => /not confirmed as this install|updated while this session was open/.test(x.toolAnswer ?? ""));
                return refused ? "refused" : `block ${r[0]?.blockHas ?? "."}, search ${r.at(-1)?.toolHas ?? "."}`;
            };
            const k = out.keys ?? {};
            const retrieve = step(/^S3 retrieve/) ?? step(/^M2 retrieve/);
            const typed = step(/^S4 correct/) ?? step(/^M2 correct/);
            const typedList = step(/^S4 list/) ?? step(/^M2 list/);
            const mixedOld = step(/^M3 host task resumes, gateway by the old path/) ?? step(/^D2 host task resumes, gateway by the old path/);
            const mixedNew = step(/^M3 host task resumes, gateway by the new path/) ?? step(/^M3 host task resumes$/) ?? step(/^S5 host task resumes/);
            const task = (s: Step | undefined): string => (s ? (/another_build/.test(String(s.err)) ? "refused another_build" : /discovery_failed/.test(String(s.err)) ? "refused discovery_failed" : `${v(s.resultHas)} ${/answered changed/.test(String(s.line)) ? "changed" : /answered content/.test(String(s.line)) ? "content" : "?"}`) : ".");
            const f1 = step(/^F1 list/);
            const f2 = step(/^F2 list/);
            const f3 = step(/^F3 list/);
            const lastTask = last(/host task resumes/);
            const h1ask = last(/^F5 first harness|^S6 first harness again/);
            const h1list = last(/^F5 list|^S6 list/);
            const count = (String(h1list?.list ?? "").match(/mem_[0-9a-f]{32}/g) ?? []).length;
            rows.push(`| ${cell} | ${k.decisionRead ? "yes" : "no"}, ${v(k.decisionListed)}; ${v(k.taskStart)} | ${req(retrieve)} | ${typed?.readForMemory ? "yes" : "no"}, ${v(typedList?.listHas)} | ${task(mixedOld)}; ${task(mixedNew)} | ${f1 ? v(f1.listHas) : "."} | ${f2 ? v(f2.listHas) : "."}${f3 ? ` (typed again: ${v(f3.listHas)})` : ""} | ${task(lastTask)} | ${req(h1ask)}; ${v(h1list?.listHas)} | ${count} | ${Math.round(Number(out.totalSecs ?? 0))} |`);
        }
console.log(rows.join("\n"));
