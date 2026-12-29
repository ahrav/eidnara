// How the daemon of one data root is found among the processes: by its executable's path under that root.
import { mkdirSync } from "node:fs";
import { type Lane, personEnv, PiSession, run, S, setCell } from "./lib";
const lane: Lane = { name: "a", port: 18231 };
const env = personEnv(lane, `${S}/d/xps`);
mkdirSync(env.XDG_DATA_HOME as string, { recursive: true, mode: 0o700 });
mkdirSync(`${S}/w/xps/plain`, { recursive: true });
setCell(lane, "xps");
const pi = await PiSession.open(`${S}/w/xps/plain`, env, `${S}/w/xps/pi.jsonl`);
await pi.prompt("Hello.");
console.log(run("/home/tsw/research/outside/rig/findd.sh", [env.XDG_DATA_HOME as string], env, S).out);
await pi.quit();
console.log(run("eidnara", ["daemon", "stop"], env, S).out.split("\n")[0]);
process.exit(0);
