// host-burst.ts (seat h417): probe 5.2 by hand. One gateway, one Bind, then <n> Finds in one write and, at once, either
// the close of the gateway's input (close), an `end` line ahead of the Finds (end), or the gateway's process ended (kill).
//   bun host-burst.ts <launch.json> <close|end|kill> <n> <query>
import { spawn } from "node:child_process";
import { readFileSync } from "node:fs";
import { createInterface } from "node:readline";
const [launchFile, how, count, query] = process.argv.slice(2);
const launch = JSON.parse(readFileSync(launchFile as string, "utf8"));
const S = "/data/tsw/tmp/h417.vJHEAt";
const host = `${S}/install/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host`;
const child = spawn(host, ["gateway"], { env: { HOME: `${S}/home`, PATH: "/usr/bin:/bin", ...launch.env }, cwd: S, stdio: ["pipe", "pipe", "pipe"] });
const lines: string[] = [];
let wake: (() => void) | undefined;
createInterface({ input: child.stdout }).on("line", (line) => {
    lines.push(line);
    wake?.();
});
const log: string[] = [];
createInterface({ input: child.stderr }).on("line", (line) => log.push(line));
const exited = new Promise<string>((resolve) => child.on("exit", (code, signal) => resolve(signal ?? String(code))));
child.stdin.write(`${JSON.stringify({ bind: { request_id: "b-1", ...launch.bind } })}\n`);
await new Promise<void>((resolve) => {
    wake = resolve;
    if (lines.length > 0) resolve();
});
const handle = JSON.parse(lines[0] as string).handle as string;
const finds = Array.from({ length: Number(count) }, (_, i) => JSON.stringify({ find: { request_id: `c-${i + 1}`, handle, query, sources: ["memory"], limit: 8, deadline_ms: 5000 } }));
const end = JSON.stringify({ end: { request_id: "u-1", handle } });
if (how === "end") child.stdin.write(`${end}\n${finds.join("\n")}\n`);
else child.stdin.write(`${finds.join("\n")}\n`);
if (how === "kill") child.kill("SIGKILL");
else child.stdin.end();
const status = await exited;
await new Promise((resolve) => setTimeout(resolve, 200));
const answers = lines.slice(1).map((l) => JSON.parse(l));
const withResults = answers.filter((a) => (a.results ?? []).length > 0).length;
console.log(`${how}: ${count} Finds written behind the Bind; answer lines ${answers.length}, of which ${withResults} hold the note; exit ${status}`);
for (const a of answers) console.log(`  < ${JSON.stringify(a).slice(0, 230)}`);
for (const l of log) console.log(`  log: ${l.slice(0, 160)}`);
