// Seat h241: the ranked search behind a change, while the search projection is behind the store. With the fixture
// admission of the repository's own end-to-end tests installed (`search_admission_records`), `eidnara_search` is
// answered by the ranked route. A rule is typed and found; then it is replaced by a later statement, and a second
// rule is typed. From that instant one session searches again and again, with nothing between but the search, until
// the new text is found: each answer is kept with the projection's lag at that moment.
// It changes no code of the product. Run as table.ts is run; evidence in OUT/lag.json.
import { spawnSync } from "node:child_process";
import { mkdtempSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { typed } from "./grammar";
import { INST, OUT, SRC, host, note, openPi, sessionDrained, shutdown, startDaemon, startOc, stopDaemon } from "./rig";

type Status = { record?: { state?: string }; admission?: { state?: string }; progress?: { lag_commits?: number | null; checkpoint?: number | null; tip?: number | null } };
const status = (): Status => {
    try {
        return JSON.parse(host("search", "status").out.trim()) as Status;
    } catch {
        return {};
    }
};
async function level(timeoutMs: number): Promise<Status> {
    const end = Date.now() + timeoutMs;
    for (;;) {
        const now = status();
        if ((now.record?.state === "current" && now.admission?.state === "admitted" && now.progress?.lag_commits === 0) || Date.now() > end) return now;
        await Bun.sleep(250);
    }
}

try {
    await startDaemon("first start");
    const admitted = process.env.H241_NO_ADMISSION !== "1";
    const out = mkdtempSync(join(process.env.TMPDIR ?? "/tmp", "adm-"));
    const bundle = join(INST, "node_modules/@eidnara/host-linux-x64-gnu/payload/model/gte-modernbert-base-f32/manifest.json");
    const made = spawnSync(`${SRC}/target/debug/examples/search_admission_records`, [bundle, out], { encoding: "utf8" });
    const installed = admitted ? host("install-search-admission", join(out, "runtime-manifest.json"), join(out, "campaign-evidence.json")) : { status: null, out: "(the control: no admission installed)", err: "" };
    note(`search admission: records exit ${made.status}; install exit ${installed.status}: ${(installed.out + installed.err).trim().slice(0, 200)}`);
    const typist = await openPi(1, 200_000);
    const server = await startOc(200_000);
    const asker = await server.session();
    await asker.prompt("Good morning.");
    const series: Record<string, unknown> = {};
    const runs = Number(process.env.H241_LAG_RUNS ?? "3");
    for (let run = 1; run <= runs; run += 1) {
        const subject = `valtren${run} gauge`;
        const other = `dulmar${run} relay`;
        const [v1, v2, v3] = [`kesto${run}17`, `pimra${run}08`, `ravo${run}30`];
        await typist.prompt(typed("rule", subject, v1, false));
        await sessionDrained(typist.id, 90_000);
        const ready = admitted ? await level(180_000) : status();
        const first = (await asker.tool("eidnara_search", { query: subject }))?.text ?? "";
        note(`run ${run}: level at ${JSON.stringify(ready.progress)}; the first search holds the rule: ${first.includes(v1)}; route ${/match=(\w+)/.exec(first)?.[1]}`);
        // The change: the later statement, and a second rule beside it.
        await typist.prompt(`${typed("rule", subject, v2, true)} ${typed("rule", other, v3, false)}`);
        await sessionDrained(typist.id, 90_000);
        const t0 = performance.now();
        const seen: { ms: number; lag: number | null | undefined; old: boolean; fresh: boolean; second: boolean; notes: string[]; results: string }[] = [];
        for (let i = 0; i < 400; i += 1) {
            const lag = status().progress?.lag_commits;
            const answer = (await asker.tool("eidnara_search", { query: subject }))?.text ?? "";
            const twin = (await asker.tool("eidnara_search", { query: other }))?.text ?? "";
            const entry = {
                ms: Math.round(performance.now() - t0),
                lag,
                old: answer.includes(v1),
                fresh: answer.includes(v2),
                second: twin.includes(v3),
                notes: `${answer}\n${twin}`.split("\n").filter((line) => line.includes("Memory:")),
                results: /Found (\d+) results?|No results found/.exec(answer)?.[0] ?? "",
            };
            seen.push(entry);
            if (entry.fresh && entry.second) break;
            await Bun.sleep(150);
        }
        const blind = seen.filter((entry) => !entry.fresh);
        const gone = seen.filter((entry) => !entry.old && !entry.fresh);
        const last = seen.at(-1);
        series[`run${run}`] = { searches: seen.length, seen };
        note(
            `run ${run}: ${seen.length} pairs of searches until both new texts were found, ${last?.ms} ms; without the new statement: ${blind.length} (${blind.at(-1)?.ms ?? 0} ms); with neither the old nor the new: ${gone.length}; with the old as current: ${seen.filter((entry) => entry.old).length}; without the second rule: ${seen.filter((entry) => !entry.second).length}; answers that hold a note: ${seen.filter((entry) => entry.notes.length > 0).length}; lag at the first search ${seen[0]?.lag}, largest ${Math.max(...seen.map((entry) => entry.lag ?? 0))}`,
        );
        if (seen[0]) note(`   the first answers: ${JSON.stringify(seen.slice(0, 3))}`);
    }
    writeFileSync(join(OUT, "lag.json"), `${JSON.stringify(series, null, 1)}\n`);
    await typist.quit();
    await server.kill();
} catch (error) {
    note(`lag ended early: ${String((error as Error)?.stack ?? error).slice(0, 3000)}`);
    process.exitCode = 1;
} finally {
    stopDaemon("lag end");
    await shutdown();
}
process.exit(process.exitCode ?? 0);
