// Outside seat h478: the table of change kinds. One workspace a row; a host finds, another gateway makes one change,
// and the host then refreshes its held result by the client rules. Beside it stands a new Find of the saved query.
//
//   H478_SCRATCH=<scratch> bun phantom.ts <out.json>
import { writeFileSync } from "node:fs";
import { bound, endDaemon, host as hostCommand, startedDaemon, type Gateway } from "./rig";
import { pairsOf, refresh, same, sameSet, type Pair } from "./held";

const QUERY = "harbor";
const LIMIT = 2;
const EXPECTS = process.env.H478_EXPECTS === "1";

interface World {
    writer: Gateway;
    other: Gateway;
    /** The pair of each record by its name, as its last write answered it. */
    at: Map<string, Pair>;
    put(name: string, summary: string, by?: Gateway, category?: string): Promise<void>;
    correct(name: string, summary: string): Promise<void>;
    retire(name: string): Promise<void>;
    /** An operator's command on the row's workspace: what it printed and its status. */
    operator(act: string, name?: string): string;
}

interface Row {
    id: string;
    what: string;
    /** A record written last in the setup, ahead of the host's Find. */
    extra?: (world: World) => Promise<void>;
    change: (world: World) => Promise<void>;
    waitMs?: number;
}

const rows: Row[] = [
    { id: "control", what: "nothing changes", change: async () => {} },
    {
        id: "a",
        what: "a later put that matches the saved query, by the binding's principal",
        change: (w) => w.put("P1", "the harbor opens at nine from January"),
    },
    {
        id: "b",
        what: "a later put that matches the saved query, by another principal of the workspace",
        change: (w) => w.put("P1", "the harbor opens at nine from January", w.other),
    },
    {
        id: "c",
        what: "a correction of a matching record below the cut",
        change: (w) => w.correct("M1", "harbor fees are paid weekly"),
    },
    {
        id: "d",
        what: "a correction that makes a record match which did not",
        change: (w) => w.correct("N1", "the lighthouse keeper logs the harbor tide"),
    },
    {
        id: "e",
        what: "a correction of a held record after which it no longer matches",
        change: (w) => w.correct("M4", "the port opens at six"),
    },
    {
        id: "f",
        what: "a correction of the second held record, which still matches",
        change: (w) => w.correct("M3", "ferries leave the harbor every half hour"),
    },
    { id: "g", what: "a retire of a held record", change: (w) => w.retire("M4") },
    {
        id: "h",
        what: "a retire of a held record and a put in its place, with no link between the two",
        change: async (w) => {
            await w.retire("M4");
            await w.put("P1", "the harbor opens at nine from January");
        },
    },
    { id: "i", what: "a retire of a matching record below the cut", change: (w) => w.retire("M1") },
    {
        id: "l",
        what: "an operator's erase of a held record (`workspace erase-record`)",
        change: async (w) => void w.operator("erase-record", "M4"),
    },
    {
        id: "m",
        what: "an operator's delete of the workspace's memory (`workspace delete-memory`)",
        change: async (w) => void w.operator("delete-memory"),
    },
    { id: "j", what: "a later put that does not match the saved query", change: (w) => w.put("P1", "the pier lamp is red now") },
    {
        id: "n",
        what: "an operator's archive of the workspace (`workspace archive`)",
        change: async (w) => void w.operator("archive"),
    },
    {
        id: "k",
        what: "the passing of a held rejected approach's `Expires at`",
        extra: (w) =>
            w.put(
                "X1",
                `Trigger: harbor dredging\nRejected strategy: dredge at noon\nRejection reason: the tide\nExpires at: ${Date.now() + 2500}`,
                w.writer,
                "REJECTED_APPROACH",
            ),
        change: async () => {},
        waitMs: 3000,
    },
];

const root = await startedDaemon("c-phantom");
const table: unknown[] = [];
try {
    for (const row of rows) {
        const workspace = `ws-${row.id}`;
        const writer = await bound(root, workspace, "p-1");
        const other = await bound(root, workspace, "p-2");
        const host = await bound(root, workspace, "p-1");
        const at = new Map<string, Pair>();
        const operatorSaid: string[] = [];
        const names = (pairs: Pair[]) =>
            pairs.map((pair) => {
                const name = [...at].find(([, known]) => known.key === pair.key)?.[0] ?? "?";
                return `${name}@${pair.revision}`;
            });
        const written = (name: string, called: { answer: any }) => {
            if (called.answer.outcome !== "written") throw new Error(`${row.id} ${name}: ${JSON.stringify(called.answer)}`);
            at.set(name, { key: called.answer.key, revision: called.answer.revision });
        };
        const world: World = {
            writer,
            other,
            at,
            put: async (name, summary, by = writer, category = "FACT") => written(name, await by.put(summary, category)),
            correct: async (name, summary) => {
                const pair = at.get(name)!;
                written(name, await writer.correct(pair.key, pair.revision, summary));
            },
            operator: (act, name) => {
                const key = name === undefined ? [] : ["--key", at.get(name)!.key];
                const ran = hostCommand(root, ["workspace", act, "--workspace", workspace, ...key, "--operator", "op-h478"]);
                const said = `${ran.out.trim()} ${ran.err.trim()} (status ${ran.status})`;
                operatorSaid.push(said);
                return said;
            },
            retire: async (name) => {
                const pair = at.get(name)!;
                const retired = await writer.retire(pair.key, pair.revision);
                if (retired.answer.outcome !== "written") throw new Error(`${row.id} retire: ${JSON.stringify(retired.answer)}`);
            },
        };
        await world.put("N1", "the lighthouse keeper logs the tide");
        await world.put("M1", "harbor fees are paid monthly");
        await world.put("M2", "the harbor master is Ilse");
        await world.put("M3", "ferries leave the harbor hourly");
        await world.put("M4", "the harbor opens at six");
        await world.put("N2", "the pier lamp is green");
        if (row.extra) await row.extra(world);

        // With `H478_EXPECTS=1` the build is the prototype's: the first Find asks for the state's word by the empty one.
        const found = await host.find(QUERY, LIMIT, EXPECTS ? { expected_state: "" } : {});
        const state: string | undefined = found.answer.state;
        const held = pairsOf(found);
        const heldNames = names(held);
        await row.change(world);
        if (row.waitMs) await new Promise((done) => setTimeout(done, row.waitMs));
        const refreshed = await refresh(host, held);
        const fresh = await host.find(QUERY, LIMIT);
        // The prototype's refresh: the same Find with the state it expects, in the place of the Reads.
        const expected = state === undefined ? undefined : await host.find(QUERY, LIMIT, { expected_state: state });
        const expectedSays =
            expected === undefined
                ? undefined
                : expected.answer.sources.every((report: any) => report.outcome === "unchanged")
                  ? "unchanged"
                  : same(pairsOf(expected), pairsOf(fresh))
                    ? "the new result"
                    : "another result than the new Find";
        const freshPairs = pairsOf(fresh);
        // What the host goes on with where it keeps the rule to the letter: the new Find's results behind a `missing`
        // or an `outdated`, and else the pairs its Reads confirmed.
        const ends = refreshed.findsAgain ? freshPairs : refreshed.used;
        const verdict = same(ends, freshPairs)
            ? refreshed.told
                ? "told, and equal behind the rule"
                : "equal"
            : refreshed.told
              ? `told, and ${sameSet(ends, freshPairs) ? "another order" : "other records"} than a new Find`
              : `not told, and ${sameSet(ends, freshPairs) ? "another order" : "other records"} than a new Find`;
        const line = {
            row: row.id,
            change: row.what,
            held: heldNames,
            words: refreshed.words,
            reads: refreshed.reads,
            goes_on_with: names(ends),
            new_find: names(freshPairs),
            new_find_report: fresh.answer.sources,
            verdict,
            operator_said: operatorSaid,
            expected_state: expectedSays,
            expected_answer: expected?.answer,
            read_answers: refreshed.answers,
        };
        table.push(line);
        console.log(
            `${row.id.padEnd(8)} held ${heldNames.join(",")} | reads ${refreshed.words.join(",")} | goes on with ${line.goes_on_with.join(",")} | a new Find ${line.new_find.join(",")} | ${verdict}` +
                (expectedSays === undefined ? "" : ` | expected state: ${expectedSays}`),
        );
        for (const gateway of [writer, other, host]) await gateway.close();
    }
} finally {
    endDaemon(root);
}
writeFileSync(process.argv[2] ?? "phantom.json", JSON.stringify(table, null, 1) + "\n");
