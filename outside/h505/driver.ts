// Seat h505's line driver: starts one `eidnara-host gateway`, sends a Bind and then each request line of a file,
// with the handle of the Bind's answer in the place of the word @HANDLE@, and prints each line sent and each answer
// line as it arrived, byte for byte. Usage:
//   bun driver.ts <eidnara-host> <root-dir> <bind-json> <requests-file> [--quiet-requests]
// The root directory holds `data`, `cfg` and `home`, which the gateway is given as its data root, its configuration
// directory and its home.
import { spawn } from "node:child_process";
import { readFileSync } from "node:fs";
import { createInterface } from "node:readline";

const [program, root, bind, requestsFile, ...flags] = process.argv.slice(2);
if (!program || !root || !bind || !requestsFile) {
    console.error("usage: bun driver.ts <eidnara-host> <root-dir> <bind-json> <requests-file>");
    process.exit(2);
}
const quiet = flags.includes("--quiet-requests");
const child = spawn(program, ["gateway"], {
    env: {
        PATH: process.env.PATH ?? "",
        HOME: `${root}/home`,
        XDG_CONFIG_HOME: `${root}/cfg`,
        XDG_DATA_HOME: `${root}/data`,
    },
    stdio: ["pipe", "pipe", "inherit"],
});
const answers = createInterface({ input: child.stdout });
const waiting: ((line: string) => void)[] = [];
const arrived: string[] = [];
answers.on("line", (line) => {
    const next = waiting.shift();
    if (next) next(line);
    else arrived.push(line);
});
function answer(): Promise<string> {
    const line = arrived.shift();
    if (line !== undefined) return Promise.resolve(line);
    return new Promise((resolve) => waiting.push(resolve));
}
async function send(line: string): Promise<string> {
    if (!quiet) console.log(`> ${line}`);
    const started = performance.now();
    child.stdin.write(`${line}\n`);
    const got = await answer();
    const ms = (performance.now() - started).toFixed(1);
    console.log(`< ${got}`);
    console.log(`# ${ms} ms`);
    return got;
}

const bound = JSON.parse(await send(bind));
const handle: string = bound.handle ?? "";
const lines = readFileSync(requestsFile, "utf8")
    .split("\n")
    .filter((line) => line.trim() !== "" && !line.startsWith("#"));
for (const line of lines) {
    await send(line.replaceAll("@HANDLE@", handle));
}
child.stdin.end();
await new Promise((resolve) => child.on("exit", resolve));
