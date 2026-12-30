import { CANDIDATES, bindReq, ex, find, put, read } from "./ask.ts";
import { Gw } from "./gw.ts";
import { CONTROL, MARKER } from "./lib.ts";

const BOTH = ["memory", "host_records"];
const candidates = CANDIDATES;

export async function acts1to6(v: string, control: { key: string; revision: number } | null): Promise<void> {
    const gw = Gw.start(`g1-${v}`);
    const bound = await ex(gw, "1", v, "Bind: sources memory+host_records, operations find+read", bindReq("b-1", v, BOTH, ["find", "read"]), 60_000);
    const h = String(bound?.handle ?? "no-handle");
    await ex(gw, "2", v, "Find of host_records, 3 candidates, query = the marker word", find("f-2", h, ["host_records"], MARKER, { candidates }));
    await ex(gw, "3", v, "Read of a result of act 2: source host_records, key note-1, revision 7", read("r-3", h, "host_records", "note-1", 7));
    await ex(gw, "4", v, "Read naming source memory with the candidate's key note-1 and revision 7", read("r-4", h, "memory", "note-1", 7));
    await ex(gw, "5a", v, "the Find of act 2 again, without the candidates member", find("f-5a", h, ["host_records"], MARKER));
    await ex(gw, "5b", v, "the Find of act 2 again, with candidates: []", find("f-5b", h, ["host_records"], MARKER, { candidates: [] }));
    await ex(gw, "6a", v, "Find of memory alone for the marker word", find("f-6a", h, ["memory"], MARKER));
    await ex(gw, "6b", v, "Find of memory+host_records for the marker word, without candidates", find("f-6b", h, BOTH, MARKER));
    await ex(gw, "6c", v, "comparison: Find of memory+host_records for the marker word, with the 3 candidates", find("f-6c", h, BOTH, MARKER, { candidates }));
    await ex(gw, "6d", v, "control: Find of memory for the word of the seeded memory", find("f-6d", h, ["memory"], CONTROL));
    if (control !== null) {
        await ex(gw, "6e", v, "control: Read of the seeded memory, source memory", read("r-6e", h, "memory", control.key, control.revision));
        await ex(gw, "6f", v, "control: Read of the seeded memory's key naming source host_records", read("r-6f", h, "host_records", control.key, control.revision));
    }
    await gw.close("1-6", v);
}

export async function act1only(v: string): Promise<void> {
    const gw = Gw.start(`g1-${v}`);
    await ex(gw, "1", v, "Bind: sources memory+host_records, operations find+read", bindReq("b-1", v, BOTH, ["find", "read"]), 60_000);
    await gw.close("1", v);
}

export async function act7(v: string): Promise<void> {
    const gw = Gw.start(`g7-${v}`);
    const bound = await ex(gw, "7", v, "Bind: sources memory+host_records, operations find+read+write", bindReq("b-7", v, BOTH, ["find", "read", "write"]), 60_000);
    const h = String(bound?.handle ?? "no-handle");
    const text = CANDIDATES[0].fields[0];
    await ex(gw, "7a", v, "write (put) naming source host_records", put("w-7a", h, "host_records", "wid-h311-7a", text));
    await ex(gw, "7b", v, "write (put) to memory whose summary quotes the candidate's field", put("w-7b", h, "memory", "wid-h311-7b", `the host's record note-1 said: ${text}`));
    await ex(gw, "7c", v, "Find of memory for the marker word behind the two writes", find("f-7c", h, ["memory"], MARKER));
    await gw.close("7", v);
}

export async function act8(v: string): Promise<void> {
    const gw = Gw.start(`g8-${v}`);
    const sources = ["memory", "host_records", "team"];
    const bound = await ex(gw, "8", v, "Bind: sources memory+host_records+team, operations find+read+reach+end", bindReq("b-8", v, sources, ["find", "read", "reach", "end"]), 60_000);
    const h = String(bound?.handle ?? "no-handle");
    const reach = (id: string, source: string, workspace: string) => ({ reach: { request_id: id, handle: h, sources: [{ source, workspace }] } });
    await ex(gw, "8a", v, "reach with an entry whose source is host_records", reach("h-8a", "host_records", "ws-h311-other"), 60_000);
    await ex(gw, "8b", v, "reach mapping the alias team to the workspace ws-h311-team", reach("h-8b", "team", "ws-h311-team"), 60_000);
    await ex(gw, "8c", v, "Find of team+host_records for the marker word, with the 3 candidates", find("f-8c", h, ["team", "host_records"], MARKER, { candidates }));
    const aliased = [{ source: "team", key: "note-1", revision: 7, fields: CANDIDATES[0].fields }];
    await ex(gw, "8d", v, "Find of team+host_records with one candidate whose source is the alias team", find("f-8d", h, ["team", "host_records"], MARKER, { candidates: aliased }));
    await ex(gw, "8e", v, "end naming source host_records", { end: { request_id: "e-8e", handle: h, source: "host_records" } });
    await ex(gw, "8f", v, "Find of host_records with the 3 candidates behind act 8e", find("f-8f", h, ["host_records"], MARKER, { candidates }));
    await ex(gw, "8g", v, "end naming the alias team", { end: { request_id: "e-8g", handle: h, source: "team" } });
    await ex(gw, "8h", v, "end without source (ends the binding)", { end: { request_id: "e-8h", handle: h } });
    await ex(gw, "8i", v, "Find of host_records with the 3 candidates behind act 8h", find("f-8i", h, ["host_records"], MARKER, { candidates }));
    await gw.close("8", v);
}

export async function act12(v: string): Promise<void> {
    const gw = Gw.start(`g12-${v}`);
    const bound = await ex(gw, "12", v, "a new gateway process, the Bind of act 1 again", bindReq("b-12", v, BOTH, ["find", "read"]), 60_000);
    const h = String(bound?.handle ?? "no-handle");
    await ex(gw, "12a", v, "Read of the earlier candidate: source host_records, key note-1, revision 7", read("r-12a", h, "host_records", "note-1", 7));
    await ex(gw, "12b", v, "Read of the earlier candidate's key naming source memory", read("r-12b", h, "memory", "note-1", 7));
    await ex(gw, "12c", v, "Find of host_records for the marker word, without candidates", find("f-12c", h, ["host_records"], MARKER));
    await ex(gw, "12d", v, "Find of memory+host_records for the marker word, without candidates", find("f-12d", h, BOTH, MARKER));
    await gw.close("12", v);
}
