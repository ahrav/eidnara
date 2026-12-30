// Step 1 of the walk: what does this gateway answer a host that binds with `capture` and `infer`?
// usage: bun probe.ts <workspace> <gateway argv...>
import { Gateway, bind, type Binding } from "./host.ts";

const [workspace, ...argv] = process.argv.slice(2);
const gw = new Gateway(argv, "probe");
const bound = await bind(gw, {
  versions: [1, 2], workspace, principal: "alice", host_session: "s-1",
  sources: ["memory"], operations: ["find", "read", "capture", "summarize", "infer"],
});
if (!("mayCapture" in bound)) { console.log(`host: the Bind was not bound: ${JSON.stringify(bound)}`); process.exit(await gw.close() ?? 1); }
const binding = bound as Binding;
console.log(`host: bound at version ${binding.version}; the client rule ${binding.mayCapture ? "allows a capture" : `forbids a capture: ${binding.why}`}`);
// A developer who sends the forms all the same, to read what the build says of each.
const base = { handle: binding.handle, deadline_ms: 1000 };
await gw.send("capture", { ...base, offer: { parts: [{ id: "m-1", by: "user", text: "We deploy on Fridays only after the smoke test passes." }] } });
await gw.send("capture", { ...base, work: {} });
await gw.send("capture", { ...base, result: { work_id: "w-none", output: "" } });
await gw.send("capture", { ...base, result: { work_id: "w-none", outcome: "cancelled" } });
await gw.send("find", { handle: binding.handle, query: "smoke test Fridays", sources: ["memory"], limit: 5, deadline_ms: 2000 });
console.log(`host: the gateway ended with status ${await gw.close()}`);
