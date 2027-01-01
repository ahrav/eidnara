// Seat h570: sends the request lines of a file through one gateway under one binding and prints each line and its
// answer word for word. `HANDLE` in a line stands for the binding's handle.
// Run: bun say.ts <program> <principal> <file of request lines> [--sources=a,b] [--ops=find,read,write] [NAME=VALUE ...]
import { readFileSync } from "node:fs";
import { Gateway } from "./lib";
const [program, principal, file, ...rest] = process.argv.slice(2);
const option = (name: string) => rest.find((word) => word.startsWith(`--${name}=`))?.slice(name.length + 3);
const extra = Object.fromEntries(rest.filter((word) => !word.startsWith("--") && word.includes("=")).map((word) => [word.slice(0, word.indexOf("=")), word.slice(word.indexOf("=") + 1)]));
const gateway = new Gateway(program, extra);
const bound = await gateway.bind(principal, `${principal}-say`, (option("sources") ?? "memory,host_records,host_references").split(","), (option("ops") ?? "find,read,write").split(","));
console.log(`# ${program} ${JSON.stringify(extra)} principal ${principal}`);
for (const line of readFileSync(file, "utf8").split("\n")) {
    if (line.trim() === "" || line.startsWith("#")) { if (line.startsWith("#")) console.log(line); continue; }
    const [got, ms] = await gateway.raw(`${line.replaceAll("HANDLE", bound.handle)}\n`);
    console.log(`> ${line}`);
    console.log(`< ${got}   (${ms.toFixed(2)} ms)`);
}
const log = await gateway.end();
if (rest.includes("--log")) console.log(log);
