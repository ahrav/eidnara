// Seat h319: the prototype of the table's words: reasons in the three harness files, then the README's rows made from them.
import { readFileSync, writeFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
const root = process.argv[2] as string;
const H = `${root}/packages/e2e-tests/harnesses`;
type Caps = Record<string, { state: string; reason?: string; default?: string }>;
// The file keeps its own layout: each reason is put into the file as text, and the file is read again to see that it took.
const edit = (file: string, change: (c: Caps) => void): void => {
    let text = readFileSync(`${H}/${file}`, "utf8");
    const before = (JSON.parse(text) as { capabilities: Caps }).capabilities;
    const after = JSON.parse(JSON.stringify(before)) as Caps;
    change(after);
    for (const k of Object.keys(after)) {
        const [was, now] = [before[k]?.reason, after[k]?.reason];
        if (was === now || now === undefined) continue;
        const at = text.indexOf(`"${k}": {`);
        const end = text.indexOf("}", at);
        const block = text.slice(at, end);
        const next = was === undefined ? block.replace(/("state": "[a-z]+")/, `$1,\n            "reason": ${JSON.stringify(now)}`) : block.replace(`"reason": ${JSON.stringify(was)}`, `"reason": ${JSON.stringify(now)}`);
        if (next === block) throw new Error(`${file}: ${k} did not take`);
        text = text.slice(0, at) + next + text.slice(end);
    }
    if (JSON.stringify((JSON.parse(text) as { capabilities: Caps }).capabilities) !== JSON.stringify(after)) throw new Error(`${file}: the file does not read as meant`);
    writeFileSync(`${H}/${file}`, text);
};
const waits = "what you type waits on disk from the first message, up to 30 days, and is read into memory once a summarizer model is named at `eidnara setup`";
const tools = (own: string): string => `${own}, and \`eidnara_reduce\` where Eidnara folds; with \`memory.enabled\` false the two memory tools stay listed and answer an error, and \`enabled\` false alone takes the tools out`;
edit("pi.json", (c) => {
    (c.tool_access as { reason?: string }).reason = tools("`eidnara_search`, `eidnara_memory`, `eidnara_note`, `todowrite`");
    (c.automatic_capture as { reason?: string }).reason = waits;
    (c.history_editing as { reason?: string }).reason = "once a summarizer model is named at `eidnara setup`; the summaries stand in Pi's own session file";
});
edit("opencode.json", (c) => {
    (c.tool_access as { reason?: string }).reason = tools("`eidnara_search`, `eidnara_memory`, `eidnara_note`");
    (c.automatic_capture as { reason?: string }).reason = waits;
    (c.history_editing as { reason?: string }).reason = "once a summarizer model is named at `eidnara setup`; the summaries stand in Eidnara's store alone, so run `/compact` before Eidnara is turned off";
});
edit("claude-code.json", (c) => {
    (c.automatic_capture as { reason?: string }).reason = "the tool mode serves tool access alone; what a Read returns is kept in the harness's own transcript, which no command of Eidnara reaches";
});
const printed = spawnSync("bun", [`${root}/packages/e2e-tests/scripts/support-matrix.ts`], { encoding: "utf8" });
if (printed.status !== 0) throw new Error(printed.stderr);
const rows: Record<string, string> = { "pi.json": "| Pi ", "opencode.json": "| OpenCode ", "claude-code.json": "| Claude Code " };
const readme = readFileSync(`${root}/README.md`, "utf8").split("\n");
for (const line of printed.stdout.trim().split("\n")) {
    const [file, cells] = [line.slice(0, line.indexOf(": ")), line.slice(line.indexOf(": ") + 2)];
    const at = readme.findIndex((l) => l.startsWith(rows[file as string] as string) && l.split(" | ").length >= 6);
    if (at < 0) throw new Error(`no row for ${file}`);
    const head = (readme[at] as string).split(" | ").slice(0, 2).join(" | ");
    readme[at] = `${head} ${cells}`;
}
writeFileSync(`${root}/README.md`, readme.join("\n"));
console.log(printed.stdout);
