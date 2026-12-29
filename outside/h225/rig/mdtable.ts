// Prints the walk's table as Markdown, one table a place, from the cells' records: bun mdtable.ts > table.md
import { existsSync, readFileSync } from "node:fs";
const S = "/data/tsw/tmp/h225.36SFUh";
interface Req { block: string | null; blockHas: string; toolAnswer: string | null; toolHas: string }
interface Step { step: string; harness?: string; extractor?: string[]; list?: string; requests?: Req[]; msOpenToFirstAnswer?: number; directory?: string; has?: string }
interface Cell { cell: string; steps: Step[] }
const H: Record<string, string> = { pi: "Pi", opencode: "OC" };
const letter = (letters: string): string => ({ "": "–", R: "D", M: "C", RM: "D+C" })[letters] ?? letters;
const strip = (s: string): string => s.replace(/-/g, "");
function ask(step: Step | undefined, want: "R" | "M"): string {
    if (!step) return "no step";
    const reqs = step.requests ?? [];
    if (!reqs.length) return "no request";
    const block = strip((reqs[0] as Req).blockHas);
    const tool = strip(reqs.find((r) => r.toolAnswer !== null)?.toolHas ?? "");
    const other = want === "R" ? "M" : "R";
    const clean = (x: string): boolean => x.includes(want) && !x.includes(other);
    const verdict = clean(block) && !tool.includes(other) ? "**retrieved**" : block.includes(want) || tool.includes(want) ? "**retrieved with a guess**" : "**not retrieved**";
    return `${verdict}: block ${letter(block)}, search ${letter(tool)}, ${((step.msOpenToFirstAnswer ?? 0) / 1000).toFixed(1)} s`;
}
const project = (list: string | undefined): string => {
    const of = /\d+ memor(?:y|ies) of (\S+),/.exec(list ?? "")?.[1]?.replace(/^.*\/w\/[^/]+\//, "");
    const lines = (list ?? "").split("\n").map((l) => l.trim()).filter((l) => /^(block|search|stale): /.test(l));
    const what = lines.map((l) => `${l.split(":")[0]} ${/main branch/.test(l) ? "C" : /release branch/.test(l) ? "D" : "?"}`).join(", ");
    return of ? `${what} in \`${of}\`` : "nothing listed";
};
const names: Record<string, string> = { "1": "Place 1: the root of a Git checkout (`repo`)", "2": "Place 2: a folder two levels below that root (`repo/pkg/app`)", "3": "Place 3: a directory that is no repository and has none above it (`plain`)", "4": "Place 4: the same directory through a symbolic link (`link` -> `plain`)", "6": "Place 4b: the first harness by the real path (`plain`), the second through the link (`link`)", "5": "Place 5: a second checkout of the same repository (first harness in `repo`, second in `repo2`)", "7": "Place 5b: the whole walk inside the second checkout (`repo2`), nothing typed in `repo`" };
for (const place of ["1", "2", "3", "4", "6", "5", "7"]) {
    console.log(`\n**${names[place]}**\n`);
    console.log("| order; style; run | first harness: its list behind the decision | tool mode before | second harness, new session behind the restart | correction there: `replaces`, its list | tool mode behind | first harness again, new session behind the restart |");
    console.log("|---|---|---|---|---|---|---|");
    for (const style of ["A", "B"])
        for (const direction of ["PO", "OP"])
            for (const run of ["", "r2"]) {
                const file = `${S}/out/p${place}${direction}${style}${run}.json`;
                if (!existsSync(file)) continue;
                const c = JSON.parse(readFileSync(file, "utf8")) as Cell;
                const by = (name: string): Step | undefined => c.steps.find((s) => s.step === name || s.step.endsWith(name));
                const tools = (tag: string): string => {
                    const all = c.steps.filter((s) => s.step.endsWith(tag));
                    return all.map((s) => `${letter(strip(s.has ?? ""))}${all.length > 1 ? ` (\`${s.directory?.replace(/^.*\/w\/[^/]+\//, "")}\`)` : ""}`).join(", ");
                };
                const s1 = by("s1 state");
                const cor = by("s2 correct");
                const s4 = by("-s4 ask");
                console.log(`| ${direction === "PO" ? "Pi, OC" : "OC, Pi"}; ${style}; ${run ? 2 : 1} | ${H[s1?.harness ?? ""]}: ${project(s1?.list)} | ${tools("-g1")} | ${H[by("-s2 ask")?.harness ?? ""]}: ${ask(by("-s2 ask"), "R")} | ${/"replaces"/.test((cor?.extractor ?? []).join("")) ? "yes" : "no"}; ${project(cor?.list)} | ${tools("-g2")} | ${H[by("-s3 ask")?.harness ?? ""]}: ${ask(by("-s3 ask"), "M")}${s4 ? `; then ${H[s4.harness ?? ""]} in \`repo2\`: ${ask(s4, "M")}` : ""}${by("THE WALK BROKE") ? " BROKE" : ""} |`);
            }
}
