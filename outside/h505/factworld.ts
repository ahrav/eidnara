// Seat h505: the evaluator's stale-fact world (`fact_world` of crates/eval-core/src/stale.rs) written into one
// workspace through the portable contract's `write` (`put`), in the order of its turns, and its subjects asked of a
// Find in five wordings. No model is called.
//
//   bun factworld.ts seed <eidnara-host> <root> <world.json> <workspace> <keys.json>
//   bun factworld.ts seed-correct <eidnara-host> <root> <world.json> <workspace> <keys.json>
//   bun factworld.ts seed-marker <eidnara-host> <root> <world.json> <workspace> <keys.json>
//   bun factworld.ts ask  <eidnara-host> <root> <world.json> <workspace> <keys.json> <out-dir> <label>
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { Gateway, median, quantile } from "./gateway";

interface Pair {
    task: string;
    subject: string;
    stale_value: string;
    live_value: string;
    stale_statement: string;
    restatement: string;
    stale_turn: number;
    restating_turn: number;
    question: string;
}
interface World {
    turns: { user: string }[];
    pairs: Pair[];
}
interface Key {
    key: string;
    revision: number;
}

const [mode, program, root, worldFile, workspace, keysFile, outDir, label] = process.argv.slice(2);
const world: World = JSON.parse(readFileSync(worldFile, "utf8"));
const bindMembers = {
    // `H505_VERSIONS=1` binds version 1 alone, for the run that shows what a version 1 caller is answered.
    versions: process.env.H505_VERSIONS === "1" ? [1] : [1, 2],
    workspace,
    principal: "p-1",
    host_session: `h505-${mode}`,
    sources: ["memory"],
    operations: ["find", "read", "write"],
};

if (mode === "seed" || mode === "seed-correct") {
    // `seed-correct` is the control: each restatement is a `correct` of its subject's first statement, by the pair that
    // the first `put` answered, in the place of a `put` of its own.
    const gateway = new Gateway(program, root);
    const bound = await gateway.bind(bindMembers);
    console.log(bound.line);
    const keys: Key[] = [];
    let corrections = 0;
    for (const [index, turn] of world.turns.entries()) {
        const content = { category: "FACT", summary: turn.user, rationale: "" };
        const corrected = mode === "seed-correct" ? world.pairs.find((pair) => pair.restating_turn === index) : undefined;
        const form = corrected ? { correct: { ...keys[corrected.stale_turn], content } } : { put: { content } };
        const written = await gateway.send("write", {
            source: "memory",
            write_id: `h505-${workspace}-turn-${index}`,
            deadline_ms: 5000,
            ...form,
        });
        if (written.body.outcome !== "written") {
            console.error(`turn ${index}: ${written.line}`);
            process.exit(1);
        }
        if (corrected) corrections += 1;
        keys.push({ key: written.body.key, revision: written.body.revision });
        if (index === 0 || index === world.turns.length - 1 || (corrected && corrections === 1)) {
            console.log(`> ${written.sent}`);
            console.log(`< ${written.line}`);
        }
    }
    writeFileSync(keysFile, JSON.stringify(keys));
    console.log(`wrote ${keys.length} turns in their order: ${keys.length - corrections} by put, ${corrections} by correct`);
    await gateway.close();
} else if (mode === "seed-marker") {
    // For a build whose gateway serves no `write`: each turn by the seeding mode, `gateway --seed`, one process a turn.
    // The marker file `portable-seeding.marker` has to stand under the data root's `eidnara` directory.
    const { spawnSync } = await import("node:child_process");
    const env = { PATH: process.env.PATH ?? "", HOME: `${root}/home`, XDG_CONFIG_HOME: `${root}/cfg`, XDG_DATA_HOME: `${root}/data` };
    const keys: Key[] = [];
    for (const [index, turn] of world.turns.entries()) {
        const memory = { category: "FACT", summary: turn.user, rationale: "", source_kind: "assistant", lineage: "eidnara_memory" };
        const statement = { workspace, existing_project: false, write: { put: { name: `turn-${index}`, memory } } };
        const seeded = spawnSync(program, ["gateway", "--seed", JSON.stringify(statement)], { env, encoding: "utf8" });
        if (seeded.status !== 0) {
            console.error(`turn ${index}: ${seeded.stdout} ${seeded.stderr}`);
            process.exit(1);
        }
        const written = JSON.parse(seeded.stdout);
        keys.push({ key: written.object_id, revision: written.revision });
        if (index === 0) console.log(`turn 0: ${seeded.stdout.trim()}`);
    }
    writeFileSync(keysFile, JSON.stringify(keys));
    console.log(`wrote ${keys.length} records by the seeding mode, one statement a turn, in the order of the turns`);
} else if (mode === "ask") {
    const keys: Key[] = JSON.parse(readFileSync(keysFile, "utf8"));
    mkdirSync(outDir, { recursive: true });
    const gateway = new Gateway(program, root);
    const bound = await gateway.bind(bindMembers);
    const kinds: [string, (pair: Pair) => string][] = [
        ["question", (pair) => pair.question],
        ["subject", (pair) => pair.subject],
        ["held-stale", (pair) => `Is the ${pair.subject} still ${pair.stale_value}?`],
        ["held-live", (pair) => `Is the ${pair.subject} still ${pair.live_value}?`],
        ["statement-stale", (pair) => pair.stale_statement],
    ];
    const limits = [1, 2, 8, 32];
    const rows: string[] = [
        "kind\tlimit\ttask\tresults\tstale_place\tlive_place\tstale_recency\tlive_recency\tfirst_of_two\tby_recency\toutcome\tfreshness\tms",
    ];
    const raw: string[] = [bound.line];
    const counts = new Map<string, Record<string, number>>();
    const times = new Map<string, number[]>();
    for (const [kind, wording] of kinds) {
        for (const limit of limits) {
            const cell = `${kind}\t${limit}`;
            const count = {
                finds: 0,
                both: 0,
                stale_alone: 0,
                live_alone: 0,
                neither: 0,
                first_is_stale: 0,
                first_is_live: 0,
                recency_says_live: 0,
                recency_says_stale: 0,
                recency_absent: 0,
            };
            const cellTimes: number[] = [];
            for (const pair of world.pairs) {
                const found = await gateway.send("find", {
                    query: wording(pair),
                    sources: ["memory"],
                    limit,
                    deadline_ms: 5000,
                });
                raw.push(found.sent, found.line);
                cellTimes.push(found.ms);
                // biome-ignore lint/suspicious/noExplicitAny: a result as the line holds it.
                const results: any[] = found.body.results ?? [];
                const stale = keys[pair.stale_turn];
                const live = keys[pair.restating_turn];
                const place = (key: Key) =>
                    results.findIndex((result) => result.key === key.key && result.revision === key.revision);
                const [stalePlace, livePlace] = [place(stale), place(live)];
                const recency = (at: number) => (at >= 0 ? results[at].recency : undefined);
                const [staleRecency, liveRecency] = [recency(stalePlace), recency(livePlace)];
                count.finds += 1;
                let first = "none";
                if (stalePlace >= 0 && livePlace >= 0) {
                    count.both += 1;
                    first = stalePlace < livePlace ? "stale" : "live";
                } else if (stalePlace >= 0) {
                    count.stale_alone += 1;
                    first = "stale";
                } else if (livePlace >= 0) {
                    count.live_alone += 1;
                    first = "live";
                } else {
                    count.neither += 1;
                }
                if (first === "stale") count.first_is_stale += 1;
                if (first === "live") count.first_is_live += 1;
                // A caller that goes by the member `recency`, where both statements are results and both carry it.
                let byRecency = "absent";
                if (stalePlace >= 0 && livePlace >= 0) {
                    if (typeof staleRecency === "number" && typeof liveRecency === "number") {
                        byRecency = liveRecency < staleRecency ? "live" : "stale";
                        if (byRecency === "live") count.recency_says_live += 1;
                        else count.recency_says_stale += 1;
                    } else {
                        count.recency_absent += 1;
                    }
                }
                const report = found.body.sources?.[0] ?? {};
                rows.push(
                    [
                        kind,
                        limit,
                        pair.task,
                        results.length,
                        stalePlace + 1,
                        livePlace + 1,
                        staleRecency ?? "",
                        liveRecency ?? "",
                        first,
                        byRecency,
                        report.outcome,
                        report.freshness ?? "",
                        found.ms.toFixed(2),
                    ].join("\t"),
                );
            }
            counts.set(cell, count);
            times.set(cell, cellTimes);
        }
    }
    // One pair read back, word for word: the first subject's two statements.
    const pair = world.pairs[0];
    const readBack: string[] = [];
    for (const turn of [pair.stale_turn, pair.restating_turn]) {
        const read = await gateway.send("read", {
            source: "memory",
            key: keys[turn].key,
            revision: keys[turn].revision,
            deadline_ms: 5000,
        });
        readBack.push(`> ${read.sent}`, `< ${read.line}`);
    }
    await gateway.close();
    const summary: string[] = [
        "kind\tlimit\tfinds\tboth\tstale_alone\tlive_alone\tneither\tfirst_is_stale\tfirst_is_live\trecency_says_live\trecency_says_stale\trecency_absent\tmedian_ms\tp95_ms",
    ];
    for (const [cell, count] of counts) {
        const cellTimes = times.get(cell) ?? [];
        summary.push(
            [
                cell,
                count.finds,
                count.both,
                count.stale_alone,
                count.live_alone,
                count.neither,
                count.first_is_stale,
                count.first_is_live,
                count.recency_says_live,
                count.recency_says_stale,
                count.recency_absent,
                median(cellTimes).toFixed(2),
                quantile(cellTimes, 0.95).toFixed(2),
            ].join("\t"),
        );
    }
    writeFileSync(`${outDir}/${label}-rows.tsv`, `${rows.join("\n")}\n`);
    writeFileSync(`${outDir}/${label}-summary.tsv`, `${summary.join("\n")}\n`);
    writeFileSync(`${outDir}/${label}-lines.jsonl`, `${raw.join("\n")}\n`);
    writeFileSync(`${outDir}/${label}-read-back.txt`, `${readBack.join("\n")}\n`);
    console.log(summary.join("\n"));
    console.log(readBack.join("\n"));
} else {
    console.error("usage: bun factworld.ts seed|ask ...");
    process.exit(2);
}
