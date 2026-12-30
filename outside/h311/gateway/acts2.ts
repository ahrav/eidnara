import { CANDIDATES, bindReq, ex, find, offer, put, read } from "./ask.ts";
import { Gw } from "./gw.ts";
import { MARKER, USERPART } from "./lib.ts";

const BOTH = ["memory", "host_records"];
const candidates = CANDIDATES;
const TOOL_PART = { id: "p-1", by: "tool", text: `${MARKER} the tool said: the staging key rotates on Fridays` };
const USER_PART = { id: "p-2", by: "user", text: `${USERPART} remember that the staging key rotates on Fridays` };

export async function act9(v: string, infer: boolean): Promise<void> {
    const tag = infer ? "9i" : "9";
    const gw = Gw.start(`g${tag}-${v}`);
    const operations = infer ? ["find", "read", "capture", "infer"] : ["find", "read", "capture"];
    const bound = await ex(gw, tag, v, `Bind: sources memory+host_records, operations ${operations.join("+")}`, bindReq("b-9", v, BOTH, operations), 60_000);
    const h = String(bound?.handle ?? "no-handle");
    await ex(gw, `${tag}a`, v, "capture offer: one part by tool with the marker text, one part by user", offer("c-9a", h, [TOOL_PART, USER_PART]));
    await ex(gw, `${tag}b`, v, "capture offer: the part by tool alone", offer("c-9b", h, [TOOL_PART]));
    await ex(gw, `${tag}c`, v, "capture work", { capture: { request_id: "c-9c", handle: h, deadline_ms: 5000, work: {} } });
    await ex(gw, `${tag}d`, v, "Find of memory for the marker word behind the offers", find("f-9d", h, ["memory"], MARKER));
    await ex(gw, `${tag}e`, v, "Find of memory for the word of the user part behind the offers", find("f-9e", h, ["memory"], USERPART));
    await gw.close(tag, v);
}

export async function act10(v: string): Promise<void> {
    const gw = Gw.start(`g10-${v}`);
    const ops = ["find", "read"];
    await ex(gw, "10a", v, 'Bind with a top-level member "retention":"durable"', bindReq("b-10a", v, BOTH, ops, { retention: "durable" }), 60_000);
    const asDurable = [{ source: "host_records", retention: "durable" }, "memory"];
    await ex(gw, "10b", v, 'Bind whose sources entry is {"source":"host_records","retention":"durable"}', bindReq("b-10b", v, asDurable, ops), 60_000);
    const asTransient = ["host_records", { source: "memory", retention: "transient" }];
    await ex(gw, "10c", v, 'Bind whose sources entry is {"source":"memory","retention":"transient"}', bindReq("b-10c", v, asTransient, ops), 60_000);
    const bound = await ex(gw, "10d", v, "a well-formed Bind on the same gateway behind the three refused ones", bindReq("b-10d", v, BOTH, ops), 60_000);
    const h = String(bound?.handle ?? "no-handle");
    const hosted = ["host_records"];
    await ex(gw, "10e", v, 'Find of host_records with candidates and a top-level "retention":"durable"', find("f-10e", h, hosted, MARKER, { candidates, retention: "durable" }));
    await ex(gw, "10f", v, "the Find of act 10e under a handle that no gateway issued", find("f-10f", "no-such-handle", hosted, MARKER, { candidates, retention: "durable" }));
    await ex(gw, "10g", v, "control: the Find of act 2 under a handle that no gateway issued", find("f-10g", "no-such-handle", hosted, MARKER, { candidates }));
    const kept = [{ ...CANDIDATES[0], retention: "durable" }, CANDIDATES[1], CANDIDATES[2]];
    await ex(gw, "10h", v, 'Find of host_records whose first candidate holds "retention":"durable"', find("f-10h", h, hosted, MARKER, { candidates: kept }));
    const asMemory = [{ ...CANDIDATES[0], source: "memory" }];
    await ex(gw, "10i", v, "Find of memory alone with a candidate whose source is memory", find("f-10i", h, ["memory"], MARKER, { candidates: asMemory }));
    await ex(gw, "10j", v, "Find of memory+host_records with a candidate whose source is memory", find("f-10j", h, BOTH, MARKER, { candidates: asMemory }));
    await ex(gw, "10k", v, 'Read of host_records note-1 with a member "retention":"durable"', read("r-10k", h, "host_records", "note-1", 7, { retention: "durable" }));
    await ex(gw, "10l", v, 'write (put) to memory with a member "retention":"transient"', put("w-10l", h, "memory", "wid-h311-10l", CANDIDATES[0].fields[0], { retention: "transient" }));
    const marked = [{ ...TOOL_PART, retention: "transient" }];
    await ex(gw, "10m", v, 'capture offer whose part holds "retention":"transient"', offer("c-10m", h, marked));
    await ex(gw, "10n", v, 'capture offer with a top-level "retention":"transient"', offer("c-10n", h, [TOOL_PART], { retention: "transient" }));
    await ex(gw, "10o", v, "Find of memory for the marker word behind the refusals", find("f-10o", h, ["memory"], MARKER));
    await ex(gw, "10p", v, "Find of host_records, 3 candidates, behind the refusals (the binding still serves)", find("f-10p", h, hosted, MARKER, { candidates }));
    await gw.close("10", v);
}

export async function act11(v: string): Promise<void> {
    const hosted = ["host_records"];
    const text = CANDIDATES[0].fields[0];
    const first = Gw.start(`g11a-${v}`);
    const one = await ex(first, "11a", v, "Bind: sources host_records alone, operations read", bindReq("b-11a", v, hosted, ["read"]), 60_000);
    const h1 = String(one?.handle ?? "no-handle");
    await ex(first, "11a-find", v, "Find of host_records with the 3 candidates", find("f-11a", h1, hosted, MARKER, { candidates }));
    await ex(first, "11a-read", v, "Read of host_records note-1", read("r-11a", h1, "host_records", "note-1", 7));
    await first.close("11a", v);
    const second = Gw.start(`g11b-${v}`);
    const two = await ex(second, "11b", v, "Bind: sources host_records alone, operations find+read+write", bindReq("b-11b", v, hosted, ["find", "read", "write"]), 60_000);
    const h2 = String(two?.handle ?? "no-handle");
    await ex(second, "11b-find", v, "Find of host_records with the 3 candidates", find("f-11b", h2, hosted, MARKER, { candidates }));
    await ex(second, "11b-read", v, "Read of host_records note-1", read("r-11b", h2, "host_records", "note-1", 7));
    await ex(second, "11b-write", v, "write (put) naming source host_records", put("w-11b", h2, "host_records", "wid-h311-11b", text));
    await ex(second, "11b-write-memory", v, "write (put) naming source memory, which this Bind did not list", put("w-11c", h2, "memory", "wid-h311-11c", text));
    await second.close("11b", v);
}
