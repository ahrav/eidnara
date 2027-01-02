// h717 run 10: the mistyped place with --directory. A project's file is read in under another project's folder, with
// the tip's command and with the branch's (H717_PROTO names it).
import { mkdirSync, writeFileSync } from "node:fs";
import { H, OUT, S, envOf, log, say, seed, startRoot, transcriptTo } from "./lib";

transcriptTo("run10-transcript.log");
const C = "c";
startRoot(C);
const rows: string[] = [];
const row = (text: string) => {
    rows.push(text);
    say(text);
};
const PROTO = process.env.H717_PROTO ?? H;
const file = `${S}/files/run7-p1-1.jsonl`;
const PEOPLE = ["--principal", "ana=ana", "--principal", "bea=bea"];
function run(bin: string, args: string[]): string {
    const ran = Bun.spawnSync([bin, ...args], { env: envOf(C), stdin: "ignore", stdout: "pipe", stderr: "pipe" });
    log(`$ ${bin === H ? "eidnara-host (tip)" : "eidnara-host (branch)"} ${args.join(" ")}\n[status ${ran.exitCode}]\n${ran.stdout}${ran.stderr}`);
    return `status ${ran.exitCode}: ${(ran.stdout.toString().trim() || ran.stderr.toString().trim()).slice(0, 330)}`;
}
for (const [name, bin] of [["three", H], ["four", PROTO]] as const) {
    const dir = `${S}/proj-p1/${name}/app`;
    mkdirSync(dir, { recursive: true });
    for (const n of [1, 2, 3]) {
        seed(C, { workspace: "x", directory: dir, existing_project: true, write: { put: { name: `own-${n}`, memory: { category: "FACT", summary: `othermark ${name} note ${n} of the other project`, rationale: "", source_kind: "assistant", lineage: "eidnara_memory" } } } });
    }
    const which = bin === H ? "the tip's command" : "the branch's command";
    row(`${which}, the project at ${name}/app before: ${run(H, ["workspace", "show", "--workspace", "x", "--directory", dir])}`);
    row(`${which}: import of the file of one/app under --directory ${name}/app: ${run(bin, ["workspace", "import", "--workspace", "x", "--directory", dir, "--operator", "op-h717", "--from", file, ...PEOPLE])}`);
    row(`${which}, the project at ${name}/app behind: ${run(H, ["workspace", "show", "--workspace", "x", "--directory", dir])}`);
    if (bin !== H) {
        row(`${which}, the same with --beside: ${run(bin, ["workspace", "import", "--workspace", "x", "--directory", dir, "--operator", "op-h717", "--from", file, ...PEOPLE, "--beside"])}`);
        row(`${which}, the project at ${name}/app behind that: ${run(H, ["workspace", "show", "--workspace", "x", "--directory", dir])}`);
    }
}
writeFileSync(`${OUT}/run10-table.txt`, rows.join("\n") + "\n");
say("run 10 ended");
