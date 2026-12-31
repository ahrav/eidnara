// host.ts: the operator's smallest host of seat h417. It starts one `eidnara-host gateway` as a host starts it, with
// exactly the environment named on its launch line, sends one Bind and then the given Finds and Reads, closes the
// gateway's input and prints every answer line, the gateway's log (standard error) and its exit status.
//
// bun host.ts <launch.json> <step>...
//   launch.json: {"env": {"XDG_DATA_HOME": "..."}, "args": ["gateway"], "bind": {...Bind's fields but request_id...}}
//   step: find:<query>   read:<key>:<revision>   readfound   (reads every result of the last Find)
//         raw:<one request line, with HANDLE where the handle goes>
import { spawn } from "node:child_process";
import { readFileSync } from "node:fs";
import { createInterface } from "node:readline";

const [launchFile, ...steps] = process.argv.slice(2);
const launch = JSON.parse(readFileSync(launchFile, "utf8"));
const S = "/data/tsw/tmp/h417.vJHEAt";
const host = `${S}/install/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host`;
const env: Record<string, string> = {
    HOME: `${S}/home`,
    PATH: "/usr/local/bin:/usr/bin:/bin",
    ...(launch.env ?? {}),
};
console.log(`launch: ${Object.entries(launch.env ?? {}).map(([k, v]) => `${k}=${v}`).join(" ")} eidnara-host ${(launch.args ?? ["gateway"]).join(" ")}`);
const child = spawn(launch.program ?? host, launch.args ?? ["gateway"], { env, cwd: launch.cwd ?? S, stdio: ["pipe", "pipe", "pipe"] });
const log: string[] = [];
createInterface({ input: child.stderr }).on("line", (line) => log.push(line));
const answers = createInterface({ input: child.stdout })[Symbol.asyncIterator]();
const exited = new Promise<number | null>((resolve) => child.on("exit", (code) => resolve(code)));

async function exchange(line: unknown): Promise<any> {
    const text = typeof line === "string" ? line : JSON.stringify(line);
    console.log(`> ${text}`);
    child.stdin.write(`${text}\n`);
    const answer = await Promise.race([answers.next(), exited.then(() => ({ done: true, value: undefined }))]);
    if (answer.done || answer.value === undefined) {
        console.log("< (no answer: the gateway's output ended)");
        return undefined;
    }
    console.log(`< ${answer.value}`);
    return JSON.parse(answer.value);
}

let handle = "none";
if (launch.bind) {
    const bound = await exchange({ bind: { request_id: "b-1", ...launch.bind } });
    handle = bound?.handle ?? "none";
}
let n = 0;
let last: any[] = [];
for (const step of steps) {
    n += 1;
    const [kind, ...rest] = step.split(":");
    const source = launch.source ?? "memory";
    if (kind === "find") {
        const found = await exchange({ find: { request_id: `f-${n}`, handle, query: rest.join(":"), sources: launch.sources ?? [source], limit: 32, deadline_ms: 5000 } });
        last = found?.results ?? [];
        console.log(`  = ${last.length} result(s)`);
    } else if (kind === "read") {
        await exchange({ read: { request_id: `r-${n}`, handle, source, key: rest[0], revision: Number(rest[1] ?? 1), deadline_ms: 5000 } });
    } else if (kind === "readfound") {
        for (const result of last) {
            await exchange({ read: { request_id: `r-${n}`, handle, source: result.source, key: result.key, revision: result.revision, deadline_ms: 5000 } });
        }
    } else if (kind === "raw") {
        await exchange(rest.join(":").replaceAll("HANDLE", handle));
    }
}
child.stdin.end();
const status = await exited;
await new Promise((resolve) => setTimeout(resolve, 100));
for (const line of log) console.log(`log: ${line}`);
console.log(`exit status ${status}`);
