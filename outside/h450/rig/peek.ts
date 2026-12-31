// Seat h450: what the server inside `opencode acp` answers a command with, read from outside while an editor's session runs.
//   H450_INSTALL=i2 bun peek.ts <lane> <port> <cell> <httpPort>
import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import { AcpSession } from "./acp";
import { INSTALL, type Lane, personEnv, run, S, setCell } from "./lib";
const [laneName, port, cell] = process.argv.slice(2) as [string, string, string];
const httpPort = process.env.H450_HTTP_PORT ?? "18499";
const lane: Lane = { name: laneName, port: Number(port) };
const env = personEnv(lane, cell, ["o196"]);
const repo = `${S}/w/${cell}/repo`;
mkdirSync(`${S}/d/${cell}`, { recursive: true, mode: 0o700 });
mkdirSync(`${S}/out/${cell}`, { recursive: true });
if (!existsSync(`${repo}/.git`)) {
    mkdirSync(repo, { recursive: true });
    run("bash", ["-c", "git init -q -b trunk . && echo '# shop' > README.md && git add -A && git -c user.name=h450 -c user.email=h450@example.invalid commit -qm first"], env, repo);
}
setCell(lane, `${cell}-setup`);
writeFileSync(`${S}/out/${cell}/1-setup.txt`, run("/usr/bin/bun", [`${S}/rig/tty.ts`, "240000", `${S}/rig/oc-choose.json`, "--", "eidnara", "setup", "--harness", "opencode"], env, INSTALL, 300_000).out);
setCell(lane, `${cell}-s1`);
const acp = await AcpSession.open(repo, env, `${S}/w/${cell}/s1.jsonl`, undefined, true, repo, `--port ${httpPort} --print-logs --log-level DEBUG`);
await acp.turn("Hello.");
const viaEditor = await acp.turn("/eidnara-flush");
console.log("EDITOR", JSON.stringify({ error: viaEditor.error, result: viaEditor.result, text: viaEditor.text }));
const response = await fetch(`http://127.0.0.1:${httpPort}/session/${acp.id}/command?directory=${encodeURIComponent(repo)}`, { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ command: "eidnara-flush", arguments: "" }) });
console.log("HTTP", response.status, response.headers.get("content-type"), JSON.stringify(await response.text()).slice(0, 600));
await acp.quit();
console.log("STDERR-TAIL", acp.stderr.split("\n").filter((l) => /command|error|Error|fail/i.test(l)).slice(-25).join("\n").slice(0, 5000));
run("eidnara", ["daemon", "stop"], env, repo);
process.exit(0);
