// Seat h450: a first look at the editor's door: setup by the README, then one session of `opencode acp`.
import { mkdirSync, existsSync, writeFileSync } from "node:fs";
import { AcpSession } from "./acp";
import { type Lane, personEnv, run, S, setCell } from "./lib";
const [laneName, port, cell] = process.argv.slice(2) as [string, string, string];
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
const setup = run("/usr/bin/bun", [`${S}/rig/tty.ts`, "240000", `${S}/rig/oc-choose.json`, "--", "eidnara", "setup", "--harness", "opencode"], env, `${S}/i`, 300_000);
writeFileSync(`${S}/out/${cell}/1-setup.txt`, setup.out);
console.log(setup.out.split("\n").slice(-30).join("\n"));
setCell(lane, `${cell}-s1`);
const acp = await AcpSession.open(repo, env, `${S}/w/${cell}/s1.jsonl`);
console.log("HELLO", JSON.stringify(acp.hello).slice(0, 1500));
console.log("OPENED", JSON.stringify(acp.opened).slice(0, 3000));
console.log("COMMANDS", JSON.stringify(acp.commands).slice(0, 3000));
const t = await acp.turn("Hello.");
console.log("TURN", JSON.stringify(t).slice(0, 3000));
console.log("TOLD", JSON.stringify(acp.told).slice(0, 3000));
const c = await acp.command("/eidnara-status");
console.log("STATUS", c.slice(0, 6000));
await acp.quit();
console.log("STDERR", acp.stderr.slice(-3000));
process.exit(0);
