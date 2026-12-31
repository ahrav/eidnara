// Outside seat h478: a record that the store hides from the binding inside its own workspace. The build's seeding
// mode writes a record that one principal alone reads (`"author":<principal>,"own":true`). A host bound for p-1
// holds a Find's result with its state; records of p-2's own and then of p-1's own are written into the same
// workspace, and behind each the host sends its Find with the state it expects.
//
//   H478_SCRATCH=<scratch> bun own.ts <out.json> [writes]
import { spawnSync } from "node:child_process";
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { bound, endDaemon, envOf, HOST, startedDaemon } from "./rig";
import { pairsOf, same } from "./held";

const writes = Number(process.argv[3] ?? "10");
const root = await startedDaemon("c-own");
writeFileSync(join(root, "eidnara/portable-seeding.marker"), "");
const out: Record<string, unknown> = { writes };
const seed = (author: string, name: string, summary: string) => {
    const memory = { category: "FACT", summary, rationale: "", source_kind: "assistant", lineage: "eidnara_memory" };
    const statement = { workspace: "ws-own", existing_project: false, write: { put: { name, memory } }, author, own: true };
    const ran = spawnSync(HOST, ["gateway", "--seed", JSON.stringify(statement)], {
        env: envOf(root),
        stdio: ["ignore", "pipe", "pipe"],
        encoding: "utf8",
    });
    if (ran.status !== 0) throw new Error(`seed: ${ran.stdout} ${ran.stderr}`);
};
try {
    const writer = await bound(root, "ws-own", "p-1");
    for (const summary of ["harbor fees are paid monthly", "the harbor master is Ilse", "the harbor opens at six"]) {
        await writer.put(summary);
    }
    // The daemon's own commits behind the setup land ahead of the host's Find.
    await new Promise((done) => setTimeout(done, 12000));
    const host = await bound(root, "ws-own", "p-1");
    const other = await bound(root, "ws-own", "p-2");
    const first = await host.find("harbor", 2, { expected_state: "" });
    let held = pairsOf(first);
    let state: string = first.answer.state;
    const count = async (name: string, author: string) => {
        const tally = { unchanged: 0, whole_equal: 0, whole_other: 0, the_other_principal_finds_it: 0 };
        for (let at = 0; at < writes; at++) {
            seed(author, `${author}-${at}`, `the harbor note of ${author} alone, entry ${at}`);
            const answer = (await host.find("harbor", 2, { expected_state: state })).answer;
            const unchanged = answer.sources.every((report: any) => report.outcome === "unchanged");
            if (unchanged) tally.unchanged++;
            else if (same(pairsOf({ answer } as any), held)) tally.whole_equal++;
            else tally.whole_other++;
            if (!unchanged) held = pairsOf({ answer } as any);
            state = answer.state;
            // The control: the record is there, for the principal who alone reads it.
            const theirs = await (author === "p-2" ? other : host).find(`entry ${at}`, 1);
            if (theirs.answer.results.length === 1 && theirs.answer.results[0].provenance?.scope === "principal") tally.the_other_principal_finds_it++;
        }
        out[name] = tally;
        console.log(
            `${name.padEnd(52)} unchanged ${tally.unchanged}/${writes} | a whole answer, equal results ${tally.whole_equal}/${writes} | a whole answer, other results ${tally.whole_other}/${writes} | its reader finds the record, scope principal ${tally.the_other_principal_finds_it}/${writes}`,
        );
    };
    await count("a record that p-2 alone reads, in p-1's workspace", "p-2");
    await count("a record that p-1 alone reads", "p-1");
    for (const gateway of [writer, host, other]) await gateway.close();
} finally {
    endDaemon(root);
}
writeFileSync(process.argv[2] ?? "own.json", JSON.stringify(out, null, 1) + "\n");
