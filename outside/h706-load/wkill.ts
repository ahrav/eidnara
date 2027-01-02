// Seat h706: harness-like clients killed (SIGKILL) with requests under way, again and again, on one daemon; then one
// client more. Counts the kills, the clients that had connected before their kill, and what the last client is told.
// usage: bun run wkill.ts <root> <project> <kills> <parallel> <lanes>
import { spawn } from "bun";
import { envFor, hostCmd, sleep } from "./lib";
const [root, project, killsText, parText, lanes] = process.argv.slice(2);
let left = Number(killsText), kills = 0, connectedBeforeKill = 0, connectFailedLines = 0, notConnected = 0;
const failWords: Record<string, number> = {};
async function one(slot: number) {
  while (left-- > 0) {
    const proc = spawn(["bun", "run", `${import.meta.dir}/wclient.ts`, root, project, `k${slot}`, lanes, "30", "10000", "0"], { env: envFor(root), stdin: "ignore", stdout: "pipe", stderr: "ignore" });
    let text = "";
    const rd = (proc.stdout as ReadableStream<Uint8Array>).getReader();
    const dec = new TextDecoder();
    const pump = (async () => { for (;;) { const { value, done } = await rd.read(); if (done) break; text += dec.decode(value, { stream: true }); } })();
    await sleep(400 + Math.random() * 800);
    proc.kill("SIGKILL"); kills++;
    await proc.exited; await pump;
    if (text.includes('"ev":"connected"')) connectedBeforeKill++; else notConnected++;
    for (const line of text.split("\n")) if (line.includes('"ev":"connect_failed"')) { connectFailedLines++; try { const o = JSON.parse(line); failWords[`${o.key} ${o.msg}`.slice(0, 120)] = (failWords[`${o.key} ${o.msg}`.slice(0, 120)] ?? 0) + 1; } catch {} }
  }
}
const t0 = performance.now();
await Promise.all(Array.from({ length: Number(parText) }, (_, i) => one(i)));
const st = await hostCmd(root, ["status"]);
const last = spawn(["bun", "run", `${import.meta.dir}/wclient.ts`, root, project, "last", "2", "4", "10000", "0"], { env: envFor(root), stdin: "ignore", stdout: "pipe", stderr: "ignore" });
const out = await new Response(last.stdout as any).text();
const end = out.trim().split("\n").filter((l) => l.includes('"ev":"end"')).pop() ?? out.slice(-300);
console.log(JSON.stringify({ seconds: Math.round((performance.now() - t0) / 1000), kills, connected_before_kill: connectedBeforeKill, never_connected_before_kill: notConnected, connect_failed_lines: connectFailedLines, fail_words: failWords, status: (() => { try { const j = JSON.parse(st.out); return `${j.state}/${j.reason}`; } catch { return st.out.slice(0, 100); } })() }));
console.log("last client:", end.slice(0, 400));
process.exit(0);
