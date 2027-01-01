// lines.ts: seat h507's host of the plain gateway (`eidnara-host gateway`, the contract's lines on standard input and
// output): it sends a Bind, takes the handle from its answer, and sends each further line with HANDLE in the handle's
// place, one at a time, printing every line sent and every answer.
//
//   bun lines.ts <eidnara-host> '<bind line>' '<line>'...
import { spawn } from "node:child_process";

const [hostBin, bind, ...lines] = process.argv.slice(2);
const child = spawn(hostBin, ["gateway"], { stdio: ["pipe", "pipe", "pipe"], env: process.env });
let stderr = "";
child.stderr.on("data", (chunk) => (stderr += String(chunk)));
let buffer = "";
const answers: ((line: string) => void)[] = [];
child.stdout.on("data", (chunk) => {
    buffer += String(chunk);
    for (let at = buffer.indexOf("\n"); at >= 0; at = buffer.indexOf("\n")) {
        const line = buffer.slice(0, at);
        buffer = buffer.slice(at + 1);
        answers.shift()?.(line);
    }
});
const exchange = (line: string) =>
    new Promise<string>((resolve) => {
        answers.push(resolve);
        child.stdin.write(`${line}\n`);
        setTimeout(() => resolve("(no answer in 15 s)"), 15_000);
    });
console.log(`> ${bind}`);
const bound = await exchange(bind);
const handle = /"handle":"([^"]+)"/.exec(bound)?.[1] ?? "";
console.log(`< ${bound.replace(handle, "<handle>")}`);
for (const line of lines) {
    console.log(`> ${line}`);
    console.log(`< ${(await exchange(line.replaceAll("HANDLE", handle))).replace(handle, "<handle>")}`);
}
child.stdin.end();
await new Promise((resolve) => setTimeout(resolve, 300));
console.log(`stderr: ${stderr.trim().split("\n").length} lines`);
process.exit(0);
