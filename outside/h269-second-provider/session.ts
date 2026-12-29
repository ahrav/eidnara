// Sends one Bind and the lines of session.txt to a gateway command and prints each answer with the handle and the keys named.
import { readFileSync } from "node:fs";
const [k1, k2, k3, ...cmd] = process.argv.slice(2);
const p = Bun.spawn(cmd, { stdin: "pipe", stdout: "pipe", stderr: "ignore", env: process.env });
const rd = p.stdout.getReader(); const dec = new TextDecoder(); let buf = "";
async function line(): Promise<string> { while (!buf.includes("\n")) { const { value, done } = await rd.read(); if (done) return "(the output ended)"; buf += dec.decode(value); } const i = buf.indexOf("\n"); const l = buf.slice(0, i); buf = buf.slice(i + 1); return l; }
const send = async (l: string) => { p.stdin.write(l + "\n"); p.stdin.flush(); return await line(); };
const bound = JSON.parse(await send(JSON.stringify({ bind: { request_id: "s01", versions: [1, 2], workspace: "ws-1", principal: "p", host_session: "s", sources: ["memory", "host_records", "team"], operations: ["find", "read", "reach", "end", "write"] } })));
const h = bound.handle;
const name = (s: string) => s.replaceAll(h, "H").replaceAll(k1, "K1").replaceAll(k2, "K2").replaceAll(k3, "K3");
console.log(name(JSON.stringify(bound)));
for (const l of readFileSync("session.txt", "utf8").split("\n").filter(Boolean)) console.log(name(await send(l.replaceAll("@H", h).replaceAll("@K1", k1))));
p.stdin.end();
