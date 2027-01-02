// Seat h677: the memory tool and the search in a real OpenCode 1.19.6 session (`opencode serve`, the built plugin, a scripted model that
// calls one tool), by the e2e package's own harness, against the seat's daemon and under the name alice:
// the same words created twice before and behind 8,300 references of a host, and a search for a note that stands.
import { RustTestHarness } from "/data/tsw/checkout/packages/e2e-tests/src/rust-harness.ts";
import { runScriptedToolCall } from "/data/tsw/checkout/packages/e2e-tests/src/scripted-tool-call.ts";
import { Gateway } from "./lib";
import { Wire } from "./wire";
const [root, refsText] = process.argv.slice(2);
const refs = Number(refsText ?? 8300);
const h: any = await (RustTestHarness as any).createWithHost(
  { mockDefault: { text: "Done." }, eidnaraConfig: { principal: "alice" } },
  async () => ({ connectionFile: `${root}/eidnara/run/connection.json`, hostLog: () => "", stop: async () => {} }),
);
const dir = h.env.workdir;
console.log(`OpenCode serves; project ${dir}`);
const clip = (s: string, n = 700) => s.replace(/\s+/g, " ").slice(0, n);
async function call(tool: string, input: Record<string, unknown>, label: string) {
  const t0 = performance.now();
  try {
    const { resultText } = await runScriptedToolCall(h, await h.createSession(), { tool, input, prompt: "Do it." });
    console.log(`--- ${label} (${((performance.now() - t0) / 1000).toFixed(1)} s): ${clip(resultText)}`);
  } catch (e: any) { console.log(`--- ${label}: threw ${clip(String(e?.message ?? e), 500)}`); }
  h.resetMock?.();
}
try {
  await call("eidnara_memory", { action: "create", content: "The tide table hangs beside the chart room door.", category: "ARCHITECTURE" }, "create, first, no reference");
  await call("eidnara_memory", { action: "create", content: "The tide table hangs beside the chart room door.", category: "ARCHITECTURE" }, "create, the same words again, no reference");
  const identity = { project_root: dir, harness: "opencode", session: "oc3-open", principal: "alice" };
  const wire = await Wire.connect(root, identity);
  const before = (await wire.request(identity, { method: "kernel.read", surface: "explicit_search", gated: false })).answer as any;
  console.log(`the read before: rows ${before.rows?.length} truncated ${before.truncated}`);
  const g = new Gateway(root);
  await g.bind("oc3-ws", "alice", { directory: dir, existing_project: true, host_session: "oc3-host" });
  const t0 = performance.now();
  for (let n = 0; n < refs; n++) { const a = await g.write(`oc3-ref-${n}`, { refer: { key: `tickets/${n}`, revision: 1, order: 1, fields: [`ticket ${n}`] } }, "host_references"); if (a.answer.outcome !== "written") { console.log(JSON.stringify(a.answer)); break; } }
  await g.close();
  const after = (await wire.request(identity, { method: "kernel.read", surface: "explicit_search", gated: false })).answer as any;
  console.log(`${refs} references handed in under alice in ${((performance.now() - t0) / 1000).toFixed(0)} s; the read behind: rows ${after.rows?.length} truncated ${after.truncated}`);
  await wire.close();
  await call("eidnara_memory", { action: "create", content: "The tide table hangs beside the chart room door.", category: "ARCHITECTURE" }, "create, the same words a third time, behind the references");
  await call("eidnara_memory", { action: "create", content: "The signal flags are kept in the locker under the bridge.", category: "ARCHITECTURE" }, "create, new words, behind the references");
  await call("eidnara_memory", { action: "create", content: "The signal flags are kept in the locker under the bridge.", category: "ARCHITECTURE" }, "create, those words again, behind the references");
  await call("eidnara_search", { query: "tide table chart room" }, "search for the first note, behind the references");
} finally {
  await h.dispose().catch((e: any) => console.log(`dispose: ${String(e).slice(0, 200)}`));
  console.log(`isolated env: ${dir.replace(/\/work$/, "")}`);
}
process.exit(0);
