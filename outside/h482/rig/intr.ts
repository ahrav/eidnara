// Seat h482: one line of the operator's, ended by SIGINT (a person's Ctrl-C) some milliseconds behind its start.
// bun intr.ts <root> <ms> <args of eidnara-host ...>   The child is the seat's own process, with default signal handling.
import { spawn } from "node:child_process";
const S = "/data/tsw/tmp/h482.IDlIqV";
const [root, ms, ...args] = process.argv.slice(2) as string[];
const host = process.env.EH ?? `${S}/install/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host`;
const child = spawn(host, args, {
    env: { HOME: `${S}/h-${root}`, XDG_CONFIG_HOME: `${S}/c-${root}`, XDG_DATA_HOME: `${S}/${root}`, PATH: "/usr/local/bin:/usr/bin:/bin", TMPDIR: `${S}/t`, LANG: "C.UTF-8" },
    stdio: ["ignore", "pipe", "pipe"],
});
let out = "", err = "";
child.stdout!.on("data", (d) => (out += d));
child.stderr!.on("data", (d) => (err += d));
const started = performance.now();
setTimeout(() => child.kill("SIGINT"), Number(ms));
child.on("close", (code, signal) => {
    const took = Math.round(performance.now() - started);
    const short = (s: string) => (s === "" ? "(empty)" : s.replaceAll(S, "$S").trimEnd());
    console.log(`SIGINT at ${ms} ms; ended after ${took} ms; exit: ${code === null ? `signal ${signal}` : code}`);
    console.log(`stdout: ${short(out)}`);
    console.log(`stderr: ${short(err)}`);
});
