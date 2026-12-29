// emb20-watch: behind a start, how long until the search family's vectors stand again. Once a second, read-only,
// the counts of the selected family's occurrences, vectors and embedding jobs by state, until every job is embedded
// or failed or nothing changed for 40 s. No session runs meanwhile.
import { spawnSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";

export default async function (ctx: any) {
    const started = Date.now();
    const rows: string[] = [];
    let last = "";
    let lastChange = Date.now();
    for (let tick = 0; tick < Number(process.env.H268_WATCH_S ?? 300); tick += 1) {
        const profile = join(ctx.dataDir, "eidnara", "lifecycle", "search-profile.json");
        let line = "no selection";
        if (existsSync(profile)) {
            const digest = JSON.parse(readFileSync(profile, "utf8")).current;
            const db = join(ctx.dataDir, "search-families", digest, "search", "search.sqlite");
            const run = spawnSync("sqlite3", ["-readonly", db, "select (select count(*) from occurrences), (select count(*) from occurrence_vectors), (select group_concat(state || '=' || n, ' ') from (select state, count(*) n from embedding_jobs group by state order by state))"], { encoding: "utf8", timeout: 10_000 });
            line = `${String(digest).slice(0, 8)} ${run.stdout.trim() || run.stderr.trim().slice(0, 120)}`;
        }
        if (line !== last) {
            rows.push(`${((Date.now() - started) / 1000).toFixed(1)} s: ${line}`);
            last = line;
            lastChange = Date.now();
        }
        if (/\|/.test(line) && !/pending=|admitted=/.test(line) && /embedded=/.test(line)) break;
        if (Date.now() - lastChange > 40_000) break;
        await Bun.sleep(1000);
    }
    return { watchedMs: Date.now() - started, rows, log: String(ctx.host.hostLog()).split("\n").filter((l: string) => /search lifecycle|embedding/i.test(l)).slice(-12) };
}
