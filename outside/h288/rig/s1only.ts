// How often the first typed decision of a fresh data root is read for memory while its session is open:
// bun s1only.ts <lane> <port> <pi|opencode> <repo|plain> <rel|tip> <tag> ; prints one line.
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { eidnara, type Lane, now, OcSession, peerRecords, personEnv, PiSession, run, S, setCell, sleep, waitFor } from "./lib";
const [laneName, port, harness, place, build, tag] = process.argv.slice(2) as string[];
const lane: Lane = { name: laneName as string, port: Number(port) };
const cell = `s1-${harness}-${place}-${build}-${tag}`;
const root = `${S}/w/${cell}`;
const dataRoot = `${S}/d/${cell}`;
const env = personEnv(lane, dataRoot, `${S}/hl-${cell}`, `i-${build}`);
mkdirSync(dataRoot, { recursive: true, mode: 0o700 });
mkdirSync(`${root}/${place}`, { recursive: true });
if (place === "repo") run("bash", ["-c", "git init -q -b main . && echo '# shop' > README.md && git add -A && git -c user.name=h288 -c user.email=h288@example.invalid commit -qm first"], env, `${root}/repo`);
const folder = `${root}/${place}`;
const label = `${cell}-s1`;
setCell(lane, label);
const asked = (): boolean => peerRecords(lane, label).some((r) => r.caller === "memory_capture");
let line = "";
try {
    const t = Date.now();
    if (harness === "pi") {
        const pi = await PiSession.open(folder, env, `${root}/${label}.jsonl`);
        await pi.prompt("We deploy from the release branch only.");
        const read = await waitFor(asked, 30_000);
        const status = pi.told.filter((x) => x.includes("Memory capture")).join(" ; ");
        const list = read ? "" : (await pi.command("/eidnara-memory-mark list")).join(" ").slice(0, 200);
        await pi.quit();
        line = `read=${read} ms=${Date.now() - t} status=[${status}] ${list.replace(/\n/g, " ")}`;
    } else {
        const oc = await OcSession.open(folder, env, `${root}/${label}.jsonl`);
        await oc.prompt("We deploy from the release branch only.");
        const read = await waitFor(asked, 30_000);
        await oc.quit();
        line = `read=${read} ms=${Date.now() - t}`;
    }
    const log = existsSync(`${dataRoot}/.eidnara-coordination/eidnara.log`) ? readFileSync(`${dataRoot}/.eidnara-coordination/eidnara.log`, "utf8") : "";
    line += ` daemonLog=[${log.split("\n").filter((l) => /capture|kernel/.test(l)).map((l) => l.slice(21)).join(" ; ")}]`;
} catch (e) {
    line = `FAILED ${String(e).slice(0, 200)}`;
}
eidnara(["daemon", "stop"], env, folder);
await sleep(300);
spawnSync("bash", [`${S}/rig/killcell.sh`, dataRoot]);
spawnSync("rm", ["-rf", dataRoot, `${S}/hl-${cell}`, root]);
console.log(`${now()} ${cell} ${line}`);
process.exit(0);
