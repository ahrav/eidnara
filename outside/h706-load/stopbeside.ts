// Seat h706: `eidnara-host stop` beside clients that have stopped reading their answers, against the README's
// "Beside a client that has stopped reading its answers it can take 10 seconds."
// usage: bun run stopbeside.ts <root> <project of large rows> <hogs> <lanes> <ms between SIGSTOP and stop>
import { spawn } from "bun";
import { envFor, hostCmd, sleep } from "./lib";
const [root, bigProject, hogsText, lanesText, gapText] = process.argv.slice(2);
const hogs = Array.from({ length: Number(hogsText) }, (_, i) => spawn(["bun", "run", `${import.meta.dir}/wclient.ts`, root, bigProject, `hog${i}`, lanesText, "120", "30000", "0"], { env: { ...envFor(root), H706_METHOD: "kernel.read" }, stdin: "ignore", stdout: "ignore", stderr: "ignore" }));
await sleep(8000);
for (const h of hogs) process.kill(h.pid, "SIGSTOP");
const t0 = performance.now();
await sleep(Number(gapText));
const word = (out: string, err: string) => { try { const j = JSON.parse(out); return `${j.state}/${j.reason}${j.remediation ? "/" + j.remediation : ""}`; } catch { return (out + " | " + err).slice(0, 300); } };
const sp = await hostCmd(root, ["stop"]);
console.log(`stop, sent ${gapText} ms after ${hogsText} clients of ${lanesText} lanes were stopped: ${Math.round(sp.ms)} ms, exit ${sp.code}: ${word(sp.out, sp.err)}; stderr: ${sp.err.trim().slice(0, 200)}`);
for (let i = 0; i < 40; i++) {
  const st = await hostCmd(root, ["status"]);
  const wd = word(st.out, st.err);
  if (i === 0 || wd.startsWith("stopped") || wd.startsWith("not_running") || i === 39) console.log(`status ${Math.round(performance.now() - t0)} ms after the SIGSTOP: ${wd}`);
  if (wd.startsWith("stopped") || wd.startsWith("not_running")) break;
  await sleep(1000);
}
for (const h of hogs) { try { process.kill(h.pid, "SIGCONT"); h.kill("SIGKILL"); } catch {} }
process.exit(0);
