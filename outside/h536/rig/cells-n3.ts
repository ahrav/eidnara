// Cell N3 of outside seat h536: the `fault` that the gateway's log names for a `write` of `host_references` or of
// `memory` whose form lacks a member or holds one too many, on the default branch behind pull request #2721.
import { Gw, Rec, bind, rid } from "./lib";
import { keep } from "./cells-a";

const rec = new Rec("N3-the-fault-of-a-form");
const ws = `n3-${Date.now()}`;
const gw = new Gw(rec, "A");
const h = (await bind(gw, ws, { sources: ["memory", "host_references"], operations: ["find", "read", "write"] })).handle as string;
const line = (source: string, form: Record<string, unknown>) => ({ write: { request_id: rid("w"), handle: h, source, write_id: rid("wid"), deadline_ms: 5000, ...form } });
const cases: Array<[string, Record<string, unknown>]> = [
    ["a retire of host_references with no order", line("host_references", { retire: { key: "k", revision: 1 } })],
    ["a retire of host_references with no revision", line("host_references", { retire: { key: "k", order: 1 } })],
    ["a refer with no fields", line("host_references", { refer: { key: "k", revision: 1, order: 1 } })],
    ["a refer with no order", line("host_references", { refer: { key: "k", revision: 1, fields: [] } })],
    ["a refer with a member that the contract does not name", line("host_references", { refer: { key: "k", revision: 1, order: 1, fields: [], note: "x" } })],
    ["a retire of memory that holds an order", line("memory", { retire: { key: "k", revision: 1, order: 1 } })],
    ["a retire of host_references whose order is 2^53", line("host_references", { retire: { key: "k", revision: 1, order: 2 ** 53 } })],
];
const seen: string[] = [];
for (const [name, request] of cases) {
    const answer = await gw.ask(request, 5250);
    seen.push(`${name} -> ${JSON.stringify({ ...answer, request_id: "…" })}`);
}
await gw.close();
keep({
    cell: rec.cell,
    event: "seven malformed writes, and the fault that the gateway's log names for each (in the record)",
    steps: seen,
    stands_in_host: [],
    stands_in_store: "not read",
    told: "malformed_request, seven times",
    gap: "yes: the refusal",
    once: "n/a",
    absent: "n/a",
});
