// search-freeze.ts (seat h260): three daemon lives in a row that each end before the restart's rebuild of the search reaches the tip.
// Every start of a root with an admitted search begins a rebuild (the lifecycle's cause `CatchUpHoldLost`); a life
// that ends before the rebuild reaches the tip spends one of its three episodes. The kill runs froze the search of
// all eight lineages that way. This run does it with clean stops alone, on a copy of a root whose search was admitted
// and caught up (SOURCE), and then asks what the product says and gives:
//   1. start, wait until the search is admitted and caught up, stop.
//   2. up to 8 short lives: start, WRITES new memories at once (0: none), LIFE_MS, clean stop; after each the
//      lifecycle's record is read (attempt, episodes).
//   3. start, the search's status at 5 s, 30 s and 60 s.
//   4. 40 new memories with one made-up word in each, 10 of them retired; 20 s; the status again; `retrieval.query`
//      for that word (how many of the 30 live ones and of the 10 retired ones the ranking holds).
//   5. `eidnara-host status`, `search status`, `search rebuild`; 30 s; the status and the query again; stop.
// No text of a memory is printed: ids, counts and the product's own status lines.
import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { isSearchLifecycleStatus, searchLifecycleStatus, waitForSearchAdmitted, waitForSearchCaughtUp } from "/data/tsw/checkout/packages/e2e-tests/src/rust-runner/payload-host";
import { launch, log, mkRepo, mkRoot, openWire, start, stop, type Wire } from "../roads/lib";

const NAME = process.argv[2] ?? "sf";
const SOURCE = process.argv[3] ?? "/data/tsw/tmp/h260.FVfAD5/x/rsa-later";
const LIFE_MS = Number(process.argv[4] ?? 3_000);
/** Memories written at the start of each short life, so that its stop leaves the search family behind the tip (0: none). */
const WRITES = Number(process.argv[5] ?? 0);
/** With LIFE_MS 0 a short life ends CUT_MS behind the first change of the lifecycle's record (a new attempt or a spent episode). */
const CUT_MS = Number(process.argv[6] ?? 200);
/** "kill": a short life ends by SIGKILL of the daemon that this script started; "stop": by the launcher's stop. */
const END = process.argv[7] ?? "stop";
/** The largest count of short lives (the loop ends sooner where the allowance is spent). */
const MAX_LIVES = Number(process.argv[8] ?? 10);
const daemonPid = (): number | undefined => {
    try {
        const lifecycle = JSON.parse(readFileSync(join(root.dataDir, "eidnara/run/host-lifecycle.json"), "utf8"));
        if (typeof lifecycle.pid !== "number" || lifecycle.phase !== "running") return undefined;
        return readFileSync(`/proc/${lifecycle.pid}/cmdline`, "utf8").includes("eidnara-host") ? lifecycle.pid : undefined;
    } catch {
        return undefined;
    }
};
const X = "/data/tsw/tmp/h260.FVfAD5/x";
const root = mkRoot(NAME);
const host = { connectionFile: root.connectionFile, hostLog: () => "" };
const repo = mkRepo(join(root.base, "pa"));
const WORD = `quillfeather${NAME}`;

const keep = (name: string): void => {
    const target = join(X, `${NAME}-${name}`);
    mkdirSync(target, { recursive: true, mode: 0o700 });
    log(`kept ${name}`, `${target} exit ${spawnSync("cp", ["-a", `${root.dataDir}/.`, `${target}/`]).status}`);
};
const record = (): string => {
    const path = join(root.dataDir, "search-lifecycle", "intent.json");
    if (!existsSync(path)) return "no intent record";
    const whole = JSON.parse(readFileSync(path, "utf8"));
    const intent = whole.current ?? whole;
    return JSON.stringify({
        under_current: whole.current !== undefined,
        attempt: intent.attempt_id,
        transition: intent.transition,
        cause: intent.cause,
        episodes: intent.episodes,
        target: intent.recovery_target,
        staged_seed: typeof intent.staged_seed_digest === "string" ? intent.staged_seed_digest.slice(0, 8) : intent.staged_seed_digest,
        selected: typeof intent.selected_generation === "string" ? intent.selected_generation.slice(0, 8) : intent.selected_generation,
    });
};
const status = async (label: string, session: string): Promise<void> => {
    const answer = await searchLifecycleStatus(root.connectionFile, repo, session).catch((error: unknown) => `error ${String(error).slice(0, 200)}`);
    log(label, isSearchLifecycleStatus(answer) ? { record: answer.record, admission: answer.admission, progress: answer.progress } : answer);
};
/** True where the record in work holds a staged seed that the search profile names as current (the staged family is selected). */
const stagedSelected = (): "selected" | "completed" | "no" => {
    try {
        const whole = JSON.parse(readFileSync(join(root.dataDir, "search-lifecycle", "intent.json"), "utf8"));
        if (whole.current !== undefined) return "completed";
        const profile = JSON.parse(readFileSync(join(root.dataDir, "eidnara/lifecycle/search-profile.json"), "utf8"));
        return typeof whole.staged_seed_digest === "string" && profile.current === whole.staged_seed_digest ? "selected" : "no";
    } catch {
        return "no";
    }
};
const early = new Map<number, string>();
const earlyRetired = new Set<string>();
const EARLY = `marlinspike${NAME}`;
const created = new Map<number, string>();
const retired = new Set<string>();
const query = async (label: string, wire: Wire): Promise<void> => {
    const answer = await wire.raw({ method: "retrieval.query", project_root: repo, query: `${WORD} ledger rule`, destination: "local", remaining_ms: 20_000 }, 30_000).catch((error: unknown) => `error ${String(error).slice(0, 300)}`);
    if (typeof answer === "string") {
        log(label, answer);
        return;
    }
    const flat = JSON.stringify(answer);
    const live = [...created.values()].filter((id) => !retired.has(id));
    const keys = answer && typeof answer === "object" ? Object.keys(answer as Record<string, unknown>).join(",") : typeof answer;
    const code = (answer as Record<string, unknown>)?.code ?? (answer as Record<string, unknown>)?.terminal ?? (answer as Record<string, unknown>)?.reason;
    log(label, `answer members: ${keys}; code: ${String(code)}; bytes ${flat.length}; of the 30 live new memories the answer names ${live.filter((id) => flat.includes(id)).length}; of the 10 retired ones it names ${[...retired].filter((id) => flat.includes(id)).length}`);
};

// 1
log("copy", `cp -a ${SOURCE}: exit ${spawnSync("cp", ["-a", `${SOURCE}/.`, `${root.dataDir}/`]).status}`);
start(root);
let wire = await openWire(root, repo, `h260-${NAME}-a`);
await waitForSearchAdmitted(host, repo, wire.sessionId, 180_000);
if (END === "kill-selected") {
    for (let i = 0; i < 20; i += 1) {
        const call = `call_${NAME}_early_${i}`;
        const answer = await wire.memory("create", call, { category: "NAMING", content: `h260 ${NAME} ${EARLY} naming rule ${i}: crate ${i * 17 + 2} takes the prefix of its owner` });
        if (/"outcome":"(applied|already applied)"/.test(answer)) early.set(i, wire.objectId(call));
    }
    log("early memories", early.size);
}
log("caught up", (await waitForSearchCaughtUp(host, repo, wire.sessionId, 600_000)).progress);
log("record, caught up", record());
await wire.close();
await stop(root);
log("record, behind the first stop", record());

// 2
for (let life = 1; life <= MAX_LIVES; life += 1) {
    const now0 = record();
    start(root);
    const began = Date.now();
    let wrote = 0;
    if (WRITES > 0) {
        const short = await openWire(root, repo, `h260-${NAME}-life${life}`);
        for (let i = 0; i < WRITES; i += 1) {
            const answer = await short.memory("create", `call_${NAME}_life${life}_${i}`, { category: "CONSTRAINTS", content: `h260 ${NAME} short life ${life} note ${i}: gate ${life * 31 + i} closes at dusk` });
            if (/"outcome":"(applied|already applied)"/.test(answer)) wrote += 1;
        }
        await short.close();
    }
    let changedAt = -1;
    if (LIFE_MS === 0) {
        const before = now0;
        while (Date.now() - began < 60_000) {
            if (record() !== before) {
                changedAt = Date.now() - began;
                break;
            }
            await Bun.sleep(25);
        }
        if (END === "kill-selected") {
            // Wait until the staged family is selected while the record is still in work, at most 3 s.
            const waited = Date.now();
            let state = stagedSelected();
            while (state === "no" && Date.now() - waited < 3_000) {
                await Bun.sleep(1);
                state = stagedSelected();
            }
            log(`short life ${life}`, `the staged family: ${state}, ${Date.now() - waited} ms behind the record's change`);
        } else if (END === "kill-staged") {
            // Wait until the record in work (not yet under `current`) holds a staged seed, at most 3 s.
            const waited = Date.now();
            while (Date.now() - waited < 3_000) {
                const seen = JSON.parse(record()) as { under_current?: boolean; staged_seed?: string | null };
                if (seen.under_current === false && seen.staged_seed) break;
                if (seen.under_current === true) break;
                await Bun.sleep(2);
            }
        } else await Bun.sleep(CUT_MS);
    } else await Bun.sleep(Math.max(0, LIFE_MS - (Date.now() - began)));
    const lived = Date.now() - began;
    const seen = record();
    if (END === "kill" || END === "kill-staged" || END === "kill-selected") {
        const pid = daemonPid();
        if (pid === undefined) log(`short life ${life}`, "no pid of a running daemon found; stopping instead");
        else {
            process.kill(pid, "SIGKILL");
            for (let i = 0; i < 400 && existsSync(`/proc/${pid}`); i += 1) await Bun.sleep(25);
            log(`short life ${life}`, `SIGKILL to pid ${pid} at ${lived} ms; gone: ${!existsSync(`/proc/${pid}`)}; the record at the kill: ${seen}`);
        }
        if (pid === undefined) await stop(root);
    } else await stop(root);
    log(`short life ${life}`, `the record changed ${changedAt} ms behind the start; stop sent at ${lived} ms`);
    const now = record();
    log(`record behind short life ${life} (${LIFE_MS} ms, ${wrote} memories written in it, clean stop)`, now);
    const parsed = JSON.parse(now) as { episodes?: { allowance: number; consumed: number } };
    if (parsed.episodes && parsed.episodes.consumed >= parsed.episodes.allowance) break;
}
keep("blocked");

// 3
start(root);
wire = await openWire(root, repo, `h260-${NAME}-b`);
await Bun.sleep(5_000);
await status("status 5 s behind the start", wire.sessionId);
await Bun.sleep(25_000);
await status("status 30 s behind the start", wire.sessionId);
await Bun.sleep(30_000);
await status("status 60 s behind the start", wire.sessionId);
log("record, 60 s behind the start", record());

// 4
let applied = 0;
for (let i = 0; i < 40; i += 1) {
    const call = `call_${NAME}_new_${i}`;
    const answer = await wire.memory("create", call, { category: "PROJECT_RULES", content: `h260 ${NAME} ${WORD} ledger rule ${i}: entry ${i * 13 + 5} is signed by its owner before noon` });
    if (/"outcome":"(applied|already applied)"/.test(answer)) {
        applied += 1;
        created.set(i, wire.objectId(call));
    } else log(`create ${i}`, answer.slice(0, 160));
}
let gone = 0;
for (let i = 0; i < 10; i += 1) {
    const id = created.get(i);
    if (!id) continue;
    if (/"outcome":"(applied|already applied)"/.test(await wire.memory("archive", `call_${NAME}_new_${i}_retire`, { objectId: id, reason: "h260 retired behind the freeze" }))) {
        gone += 1;
        retired.add(id);
    }
}
let earlyGone = 0;
for (let i = 0; i < 10; i += 1) {
    const id = early.get(i);
    if (!id) continue;
    if (/"outcome":"(applied|already applied)"/.test(await wire.memory("archive", `call_${NAME}_early_${i}_retire`, { objectId: id, reason: "h260 retired behind the freeze" }))) {
        earlyGone += 1;
        earlyRetired.add(id);
    }
}
log("behind the freeze", { created: applied, retired: gone, early_retired: earlyGone });
await Bun.sleep(20_000);
await status("status 20 s behind the new writes", wire.sessionId);
await query("retrieval.query for the new word", wire);
const earlyQuery = async (label: string): Promise<void> => {
    if (early.size === 0) return;
    const answer = await wire.raw({ method: "retrieval.query", project_root: repo, query: `${EARLY} naming rule`, destination: "local", remaining_ms: 20_000 }, 30_000).catch((error: unknown) => `error ${String(error).slice(0, 300)}`);
    const flat = typeof answer === "string" ? answer : JSON.stringify(answer);
    const code = typeof answer === "string" ? "error" : String((answer as Record<string, unknown>)?.terminal ?? (answer as Record<string, unknown>)?.kind);
    log(label, `kind or terminal: ${code}; bytes ${flat.length}; of the ${early.size - earlyRetired.size} live early memories the answer names ${[...early.values()].filter((id) => !earlyRetired.has(id) && flat.includes(id)).length}; of the ${earlyRetired.size} early ones retired behind the block it names ${[...earlyRetired].filter((id) => flat.includes(id)).length}`);
};
await earlyQuery("retrieval.query for the early word");

// 5
log("eidnara-host status", launch(root, ["status"]).stdout.slice(0, 420));
log("eidnara-host search status", `${launch(root, ["search", "status"]).stdout.slice(0, 900)}`);
const rebuild = launch(root, ["search", "rebuild"]);
log("eidnara-host search rebuild", `exit ${rebuild.status} ${rebuild.stdout.slice(0, 500)} ${rebuild.stderr.slice(0, 300)}`);
await Bun.sleep(30_000);
await status("status 30 s behind `search rebuild`", wire.sessionId);
await query("retrieval.query behind `search rebuild`", wire);
await earlyQuery("retrieval.query for the early word behind `search rebuild`");
log("record at the end", record());
await wire.close();
await stop(root);
keep("final");
process.exit(0);
