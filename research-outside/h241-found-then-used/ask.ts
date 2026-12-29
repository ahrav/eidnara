// Seat h241: the question a block could ask for the session that reads it, asked from outside the daemon with the
// reads the daemon serves today. For a session that typed rules, which of the rows captured from its own messages
// no longer stand, and what took each out? The block leaves such rows out "because the reading session holds those
// statements in its own conversation"; this is the list that would say when that conversation is out of date.
//
//   1. the session's capture commits: memory_capture_jobs (session_id, message_id, commit_seq) of the Memory Store;
//   2. the rows served as of each such commit whose capture record names the session (`kernel.read`, `as_of`);
//   3. the rows served at the tip (`kernel.read`), and for each row of 2 that is missing or labeled there, its
//      chain's head and caution (`kernel.chain`).
// It changes no code of the product. Run as table.ts is run; evidence in OUT/ask.json.
import { Database } from "bun:sqlite";
import { spawnSync } from "node:child_process";
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { filler, typed } from "./grammar";
import { DATA, OUT, PROJECT, direct, host, note, openPi, requests, sessionDrained, shutdown, startDaemon, startOc, stopDaemon } from "./rig";

interface ReadRow {
    object: { object_id: string; superseded_by: string | null; created_commit_seq?: number };
    labeled: boolean;
    decision?: { payload?: { summary?: string; rationale?: string } };
}
const RULES: [string, string, string][] = [
    ["replaced", "valtren gauge", "kesto417"],
    ["rejected", "dulmar relay", "ravo330"],
    ["stale", "sornek valve", "tiba551"],
    ["disputed", "quorin beacon", "mefu772"],
    ["erased", "talvik hatch", "goru915"],
    ["kept", "kasmir ledger", "weda478"],
];
const read = async (asOf: number | null): Promise<{ rows: ReadRow[]; known_as_of?: number; ms: number }> => {
    const t = performance.now();
    const answer = (await direct({ method: "kernel.read", project_root: PROJECT, surface: "explicit_search", as_of: asOf, gated: false })) as { rows?: ReadRow[]; known_as_of?: number };
    return { rows: answer.rows ?? [], known_as_of: answer.known_as_of, ms: performance.now() - t };
};
const session = (row: ReadRow): { session?: string; quote?: string; message?: string } => {
    try {
        return JSON.parse(row.decision?.payload?.rationale ?? "{}") as { session?: string; quote?: string; message?: string };
    } catch {
        return {};
    }
};

try {
    await startDaemon("first start");
    spawnSync("git", ["add", "README.md"], { cwd: PROJECT });
    spawnSync("git", ["-c", "user.name=h241", "-c", "user.email=h241@example.invalid", "commit", "-q", "-m", "readme"], { cwd: PROJECT });
    const typist = await openPi(90, 30_000);
    for (const [, subject, value] of RULES) await typist.prompt(typed("rule", subject, value, false));
    note(`drained: ${await sessionDrained(typist.id, 90_000)}`);
    for (let i = 1; i <= 40 && !(requests.at(-1)?.text ?? "").includes("Constraint ("); i += 1) {
        await typist.prompt(`Step ${i}. ${filler(i, i <= 10 ? 4000 : 120)}`);
        if (i > 10) await Bun.sleep(400);
    }
    await typist.quit();
    const before = await read(null);
    const idOf = (value: string): string => before.rows.find((row) => row.object.object_id.startsWith("mem_") && (row.decision?.payload?.summary ?? "").includes(value))?.object.object_id ?? "";
    const server = await startOc(200_000);
    const actor = await server.session();
    await actor.prompt("Good morning.");
    await actor.prompt(typed("rule", "valtren gauge", "pimra208", true));
    note(`the later statement drained: ${await sessionDrained(actor.id, 90_000)}`);
    const oid = spawnSync("git", ["rev-parse", "HEAD:README.md"], { cwd: PROJECT, encoding: "utf8" }).stdout.trim();
    const said = [
        await actor.command("eidnara-memory-mark", `explicit_reject ${idOf("ravo330")} --yes`),
        await actor.command("eidnara-memory-mark", `mark_stale ${idOf("tiba551")} --yes`),
        await actor.command("eidnara-memory-mark", `mark_disputed ${idOf("mefu772")} --path README.md@${oid} --yes`),
    ].map((text) => text.split("\n").find((line) => line.startsWith("Disposition")) ?? text.slice(0, 80));
    const erased = host("workspace", "erase-record", "--workspace", "any", "--directory", PROJECT, "--key", idOf("goru915"), "--operator", "h241");
    note(`changes: ${JSON.stringify(said)}; erase exit ${erased.status}: ${erased.out.trim()}`);
    await server.kill();

    // ---- the question
    const t0 = performance.now();
    const db = new Database(join(DATA, "eidnara/context/store.db"), { readonly: true });
    db.run("PRAGMA busy_timeout = 5000");
    const jobs = db.query<{ message_id: string; commit_seq: number }, [string]>("SELECT message_id, commit_seq FROM memory_capture_jobs WHERE session_id = ? AND commit_seq IS NOT NULL ORDER BY commit_seq").all(typist.id);
    db.close();
    const commits = [...new Set(jobs.map((job) => job.commit_seq))];
    const sqlMs = performance.now() - t0;
    const own = new Map<string, { id: string; quote: string; textAsOf: string; commit: number; message: string }>();
    const reads: number[] = [];
    for (const commit of commits) {
        const then = await read(commit);
        reads.push(Math.round(then.ms * 10) / 10);
        for (const row of then.rows) {
            const record = session(row);
            if (record.session !== typist.id || !row.object.object_id.startsWith("mem_") || own.has(row.object.object_id)) continue;
            own.set(row.object.object_id, { id: row.object.object_id, quote: record.quote ?? "", textAsOf: row.decision?.payload?.summary ?? "", commit, message: record.message ?? "" });
        }
    }
    const tip = await read(null);
    const now = new Map(tip.rows.map((row) => [row.object.object_id, row]));
    const asked = [...own.values()].filter((row) => now.get(row.id) === undefined || now.get(row.id)?.labeled === true);
    const tc = performance.now();
    const chain = asked.length === 0 ? { chains: [] } : ((await direct({ method: "kernel.chain", project_root: PROJECT, ids: asked.map((row) => row.id) })) as { chains?: Record<string, unknown>[] });
    const chainMs = performance.now() - tc;
    const lines = asked.map((row, at) => {
        const entry = chain.chains?.[at] ?? {};
        const served = now.get(row.id);
        let word: string;
        if (served?.labeled) word = entry.caution === "outdated" ? "marked stale by the user" : entry.caution === "disputed" ? "disputed" : "labeled";
        else if (entry.state !== "resolved") word = `no longer served (chain ${String(entry.state)})`;
        else if (entry.head_id !== row.id) word = entry.head_live === true ? `replaced by ${String(entry.head_id)}` : "replaced, and its replacement was taken out";
        else word = entry.head_live === true ? "taken out by the user (hidden from every read)" : "retired or erased";
        // The quote is given where the read as of the capture's commit still holds the words.
        const quote = row.quote && row.textAsOf.includes(row.quote) ? `: "${row.quote}"` : ` (the store holds no text of it: ${JSON.stringify(row.textAsOf.slice(0, 60))})`;
        return { id: row.id, word, line: `${row.id}: ${word}${quote}`, chain: entry };
    });
    const totalMs = performance.now() - t0;
    // The erased rule was the fifth message typed: what a read as of its capture commit gives of it now.
    const erasedCommit = jobs[4]?.commit_seq ?? 0;
    const asOfErased = (await direct({ method: "kernel.read", project_root: PROJECT, surface: "explicit_search", as_of: erasedCommit, gated: false })) as { rows?: Record<string, unknown>[] };
    const erasedId = idOf("goru915");
    const erasedRow = (asOfErased.rows ?? []).find((row) => (row.object as { object_id?: string } | undefined)?.object_id === erasedId);
    const holdsErasedText = JSON.stringify(asOfErased).includes("goru915");
    const result = {
        session: typist.id,
        captureJobs: jobs.length,
        captureCommits: commits,
        ownRowsFound: own.size,
        stillServedUnlabeled: [...own.values()].filter((row) => now.get(row.id) !== undefined && now.get(row.id)?.labeled !== true).map((row) => row.quote),
        lines,
        ms: { sql: Math.round(sqlMs * 10) / 10, readsAsOf: reads, readAtTip: Math.round(tip.ms * 10) / 10, chain: Math.round(chainMs * 10) / 10, total: Math.round(totalMs * 10) / 10 },
        tipRows: tip.rows.length,
        erased: { id: erasedId, commit: erasedCommit, rowsAsOf: (asOfErased.rows ?? []).length, rowAsOf: erasedRow ?? null, asOfReadHoldsTheErasedText: holdsErasedText },
    };
    writeFileSync(join(OUT, "ask.json"), `${JSON.stringify(result, null, 1)}\n`);
    note(`the session's own rows: ${own.size} from ${commits.length} capture commits of ${jobs.length} jobs; still standing: ${result.stillServedUnlabeled.length}`);
    for (const { line } of lines) note(`  ${line}`);
    note(`the erased rule ${erasedId} in a read as of its capture commit ${erasedCommit}: ${erasedRow ? JSON.stringify(erasedRow).slice(0, 700) : "no row"}; that read holds the erased text: ${holdsErasedText}`);
    note(`time: ${JSON.stringify(result.ms)} (each read opens a connection and a route of its own)`);
} catch (error) {
    note(`ask ended early: ${String((error as Error)?.stack ?? error).slice(0, 3000)}`);
    process.exitCode = 1;
} finally {
    stopDaemon("ask end");
    await shutdown();
}
process.exit(process.exitCode ?? 0);
