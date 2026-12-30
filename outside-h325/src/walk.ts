// The host's own walk, with no suite between: `bun run src/walk.ts <record.json> <gateway command...>`.
// It binds, finds, reads, and where the binding lets it, puts, corrects and retires, and writes a joint record of
// its own. The record's three names come from outside the wire, since no answer of the contract carries them:
// H325_HOST_REVISION (this host's commit), H325_BUILD_NAME (the manifest's `build.sha256`) and the version in
// Bind's answer.
import { writeFileSync } from "node:fs";
import { Host } from "./host.ts";

const [record, ...command] = process.argv.slice(2);
const host = new Host(command, process.env.H325_GATEWAY_LOG);
const steps: { step: string; answer: unknown }[] = [];
const note = (step: string, answer: unknown) => { steps.push({ step, answer }); return answer; };
const content = (summary: string) => ({ category: "FACT", summary, rationale: "written by the walk of the outside seat h325" });

const bound = await host.bind({
  versions: [2, 1], workspace: process.env.H325_WORKSPACE ?? "ws-1", principal: "h325", host_session: "walk-1",
  sources: ["memory"], operations: ["find", "read", "write"],
});
note("bind", "handle" in bound ? { ...bound, handle: "(left out)" } : bound);
if ("handle" in bound) {
  const query = process.env.H325_QUERY ?? "harbor";
  const found = await host.find(query, ["memory"], 5, 2000);
  note(`find ${query}`, found);
  const first = "results" in found ? found.results[0] : undefined;
  if (first) note("read of the first result", await host.readCurrent(first.source, first.key, first.revision, 2000));
  if (host.mayWrite()) {
    const put = await host.write(`h325-put-${crypto.randomUUID()}`, 5000, { put: { content: content("the ferry leaves at seven") } });
    note("write put", put);
    if (process.env.H325_RESEND) {
      // "A write sent again": the same form and content under the same `write_id` and a new request id.
      const id = "h325-put-sent-twice";
      note("write put, first send under one write_id", await host.write(id, 5000, { put: { content: content("the tide table hangs by the door") } }));
      note("write put, sent again under that write_id", await host.write(id, 5000, { put: { content: content("the tide table hangs by the door") } }));
      note("write put, other content under that write_id", await host.write(id, 5000, { put: { content: content("another text under a used write_id") } }));
      note("find tide", await host.find("tide", ["memory"], 5, 2000));
    }
    if ("outcome" in put && put.outcome === "written") {
      const pair = { key: put.key!, revision: put.revision! };
      note("read of the put", await host.read("memory", pair.key, pair.revision, 2000));
      const corrected = await host.write(`h325-correct-${crypto.randomUUID()}`, 5000, { correct: { ...pair, content: content("the ferry leaves at eight") } });
      note("write correct", corrected);
      note("read of the pair ahead of the correct", await host.read("memory", pair.key, pair.revision, 2000));
      const current = await host.readCurrent("memory", pair.key, pair.revision, 2000);
      note("read that follows `changed`", current);
      note("find eight", await host.find("eight", ["memory"], 5, 2000));
      if ("outcome" in corrected && corrected.outcome === "written") {
        note("write retire", await host.write(`h325-retire-${crypto.randomUUID()}`, 5000, { retire: { key: corrected.key!, revision: corrected.revision! } }));
        note("read behind the retire", await host.read("memory", corrected.key!, corrected.revision!, 2000));
      }
    }
  } else {
    const memory = bound.capabilities.find((c) => c.source === "memory");
    note("write", { sent: false, why: `the client rules forbid it: version ${bound.version}, memory lists ${JSON.stringify(memory?.operations)}` });
    if (process.env.H325_PROBE) {
      // Outside the client rules, to see the build's own word for a `write` it does not serve.
      note("probe: a write put sent all the same", await host.call("write", { handle: bound.handle, source: "memory", write_id: "h325-probe", deadline_ms: 2000, put: { content: content("a probe") } }));
    }
  }
}
const status = await host.close();
writeFileSync(record!, JSON.stringify({
  host_revision: process.env.H325_HOST_REVISION ?? "unnamed",
  build: process.env.H325_BUILD_NAME ?? "unnamed",
  contract_versions_offered: [2, 1],
  contract_version_bound: "version" in bound ? bound.version : null,
  gateway_exit_status: status,
  answer_lines_discarded: host.gateway.discarded.length,
  steps,
}, null, 2) + "\n");
