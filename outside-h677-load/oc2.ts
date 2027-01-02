// Seat h677: one more `opencode run --command <command>` in the isolated environment that oc.ts made.
import { spawn } from "node:child_process";
import { openCodeChildEnv } from "/data/tsw/checkout/packages/e2e-tests/src/opencode-runner/spawn.ts";
const [base, command, ...args] = process.argv.slice(2);
const env = { configDir: `${base}/config`, dataDir: `${base}/data`, cacheDir: `${base}/cache`, workdir: `${base}/work` };
const child = spawn("opencode", ["run", "--command", command, ...(args.length ? ["--", ...args] : [])], { cwd: env.workdir, env: openCodeChildEnv(env, { fixtureKey: true, extraEnv: { PWD: env.workdir, EIDNARA_LOG_PATH: `${env.cacheDir}/eidnara.log` } }), stdio: ["ignore", "pipe", "pipe"] });
let err = "";
child.stderr.on("data", (c) => { err += String(c); });
const code = await Promise.race([new Promise<number | null>((resolve) => child.once("exit", (c) => resolve(c))), Bun.sleep(120_000).then(() => { child.kill("SIGKILL"); return -1; })]);
console.log(`opencode run --command ${command} ${args.join(" ")}: exit ${code}`);
const lines = Bun.stripANSI(err).split("\n").filter((l) => l.trim());
const want = process.env.GREP ? lines.filter((l) => new RegExp(process.env.GREP!, "i").test(l)) : lines.slice(0, Number(process.env.LINES ?? 14));
console.log(want.join("\n").slice(0, 1800));
process.exit(0);
