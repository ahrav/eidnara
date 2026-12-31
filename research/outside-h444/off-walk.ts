#!/usr/bin/env bun
// What the letter of the contract gives for a pointer whose record is deleted while memory is off: outside seat h444.
// usage: off-walk.ts <store directory> <provider.ts>
// Three gateways of the second provider in turn, each one binding of version 2 for the same workspace and principal:
// one made while memory is on, one made while memory is off (SECOND_MEMORY=off), one made when memory is on again.
// Prints each request's answer word for word and, behind each gateway, how often the field's marker stands in the store.
import { readdirSync, readFileSync } from "node:fs";
import * as path from "node:path";

const [dir, script] = process.argv.slice(2);
const marker = "zqtitle7f3a9c";
const scan = () => readdirSync(dir).reduce((sum, f) => { const b = readFileSync(path.join(dir, f)); let c = 0; for (let at = b.indexOf(marker); at >= 0; at = b.indexOf(marker, at + 1)) c++; return sum + c; }, 0);
let n = 0;
async function gateway(name: string, memory: "on" | "off", lines: (handle: string) => [string, any][]) {
  const child = Bun.spawn(["bun", script, "gateway", dir], { stdin: "pipe", stdout: "pipe", stderr: "inherit", env: { ...process.env, SECOND_MEMORY: memory } });
  const reader = child.stdout.getReader();
  let pending = Buffer.alloc(0);
  const answer = async (): Promise<string> => {
    for (;;) {
      const nl = pending.indexOf(10);
      if (nl >= 0) { const line = pending.subarray(0, nl).toString("utf8"); pending = pending.subarray(nl + 1); return line; }
      const { value, done } = await reader.read();
      if (done) throw new Error("the gateway's output ended");
      pending = Buffer.concat([pending, Buffer.from(value)]);
    }
  };
  const send = async (what: string, body: any) => {
    const op = Object.keys(body)[0];
    body[op].request_id = "off-" + ++n;
    child.stdin.write(JSON.stringify(body) + "\n"); await child.stdin.flush();
    const got = await answer();
    console.log(`${name}\t${what}\t${got.replace(/"handle":"[0-9a-f]+"/, '"handle":"..."')}`);
    return JSON.parse(got);
  };
  const bound = await send("bind", { bind: { versions: [2], workspace: "walk", principal: "alice", host_session: "s-" + name, sources: ["memory", "host_references"], operations: ["find", "write"] } });
  for (const [what, body] of lines(bound.handle)) await send(what, body);
  child.stdin.end();
  await child.exited;
  console.log(`${name}\tthe marker of the field in the store's files\t${scan()}`);
}
const refer = (handle: string, order: number) => ({ write: { handle, source: "host_references", write_id: "w-" + order, deadline_ms: 5000, refer: { key: "doc-1", revision: 3, order, fields: [marker, "of a record of the host"] } } });
const retire = (handle: string, id: string) => ({ write: { handle, source: "host_references", write_id: id, deadline_ms: 5000, retire: { key: "doc-1", revision: 3 } } });
const find = (handle: string) => ({ find: { handle, query: marker, sources: ["memory", "host_references"], limit: 5, deadline_ms: 1000 } });

await gateway("on", "on", (h) => [["refer doc-1", refer(h, 1)], ["find", find(h)]]);
// here the host's record doc-1 is deleted, and the user's configuration turns memory off
await gateway("off", "off", (h) => [["retire doc-1", retire(h, "w-retire")], ["find", find(h)], ["refer doc-2", { write: { handle: h, source: "host_references", write_id: "w-9", deadline_ms: 5000, refer: { key: "doc-2", revision: 1, order: 1, fields: ["plain"] } } }]]);
// memory is turned on again
await gateway("on-again", "on", (h) => [["find", find(h)], ["retire doc-1", retire(h, "w-retire")], ["find", find(h)]]);
