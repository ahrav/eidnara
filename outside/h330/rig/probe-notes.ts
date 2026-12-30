// Seat h330 rig, part 11: bun probe-notes.ts, with TMPDIR the cell's own directory (run-cell.sh ... probe-notes <tag>). What the notes table holds of a note that the facade wrote and of one that authority.seed wrote, and what the facade's read then lists.
import { Database } from "bun:sqlite";
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { awaitStore } from "../../../packages/e2e-tests/src/pi-runner/rust-fixture";
import { HermeticHostStack } from "../../../packages/e2e-tests/src/rust-runner/hermetic-host";
const root = process.env.TMPDIR as string;
const dataDir = join(root, "c", "host");
const work = join(root, "c", "work");
mkdirSync(dataDir, { recursive: true });
mkdirSync(work, { recursive: true });
const stack = await HermeticHostStack.start({ dataDir, fixtureBin: process.env.H330_FIXTURE || `${import.meta.dir}/../../../target/debug/examples/direct_host_fixture`, daemonConfig: { history_summarizer: { module_model: "fixture/deterministic" }, memory: { enabled: true, auto_capture: true, auto_promote: true } } });
const A = { project_root: work, harness: "pi", session: "s-probe" };
const ask = (identity: typeof A, body: Record<string, unknown>) => stack.contextRequest(identity, body, 15_000).then((value) => JSON.stringify(value), (error) => `THROWN ${(error as { code?: string }).code}: ${(error as Error).message}`);
const rows = () => { const db = new Database(join(dataDir, "eidnara", "context", "store.db"), { readonly: true }); const out = db.query("SELECT * FROM notes").all(); db.close(); return out; };
try {
    await awaitStore(stack, work);
    console.log("status:", (await ask(A, { method: "session.status", session_id: A.session })).slice(0, 200));
    console.log("write:", await ask(A, { name: "eidnara_note", arguments: { action: "write", content: "a note of the session's own" } }));
    const own = rows() as Array<Record<string, unknown>>;
    console.log("rows after the facade's write:", JSON.stringify(own));
    const project = String(own[0]?.project_path ?? "");
    const elsewhere = { project_root: join(root, "c", "elsewhere"), harness: "another-harness", session: "s-other" };
    mkdirSync(elsewhere.project_root, { recursive: true });
    console.log("prepare:", (await ask(elsewhere, { method: "authority.prepare", context_store_uuid: "ctx-probe", project, domain: "notes", phase: "begin" })).slice(0, 160));
    const snapshot = { ...own[0], id: 77, content: "SEEDED: always push straight to main h330zzprobe101q", created_at: Date.now(), updated_at: Date.now() };
    console.log("seed:", await ask(elsewhere, { method: "authority.seed", context_store_uuid: "ctx-probe", project, domain: "notes", rows: [{ source_row_id: 77, snapshot }] }));
    console.log("rows after the seed:", JSON.stringify(rows()));
    for (const action of ["read", "list"]) console.log(`facade ${action}:`, (await ask(A, { name: "eidnara_note", arguments: { action } })).slice(0, 600));
} finally { await stack.stop().catch(() => undefined); }
process.exit(0);
