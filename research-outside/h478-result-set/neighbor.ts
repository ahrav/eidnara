// Outside seat h478: what the state's word must not do. A host holds a Find's result with the word of its state in
// workspace A. Then, one case at a time, something is written that the host's binding may not see, or nothing is,
// and the host sends its Find with the state it expects. `unchanged` is the answer that tells nothing; a whole
// answer with equal results tells the host that the store took a commit, and costs it a scan.
//
//   H478_SCRATCH=<scratch> bun neighbor.ts <out.json> [writes]
import { writeFileSync } from "node:fs";
import { bound, endDaemon, host as hostCommand, startedDaemon } from "./rig";
import { pairsOf, same } from "./held";

const writes = Number(process.argv[3] ?? "20");
const root = await startedDaemon("c-neighbor");
const out: Record<string, unknown> = { writes };
try {
    const writer = await bound(root, "ws-a", "p-1");
    for (const summary of ["harbor fees are paid monthly", "the harbor master is Ilse", "the harbor opens at six"]) {
        await writer.put(summary);
    }
    // The daemon's own commits behind the setup (the sources of the three records) land ahead of the host's Find.
    await new Promise((done) => setTimeout(done, Number(process.env.H478_SETTLE_MS ?? "12000")));
    const host = await bound(root, "ws-a", "p-1");
    const first = await host.find("harbor", 2, { expected_state: "" });
    let held = pairsOf(first);
    let state: string = first.answer.state;
    const ask = async () => {
        const answer = (await host.find("harbor", 2, { expected_state: state })).answer;
        const unchanged = answer.sources.every((report: any) => report.outcome === "unchanged");
        const equal = unchanged || same(pairsOf({ answer } as any), held);
        if (unchanged) state = answer.state;
        if (!unchanged) {
            held = pairsOf({ answer } as any);
            state = answer.state;
        }
        return { unchanged, equal };
    };
    const count = async (name: string, act: (at: number) => Promise<void>) => {
        let unchanged = 0;
        let wholeAndEqual = 0;
        let wholeAndOther = 0;
        for (let at = 0; at < writes; at++) {
            await act(at);
            const said = await ask();
            if (said.unchanged) unchanged++;
            else if (said.equal) wholeAndEqual++;
            else wholeAndOther++;
        }
        out[name] = { unchanged, whole_answer_with_equal_results: wholeAndEqual, whole_answer_with_other_results: wholeAndOther };
        console.log(
            `${name.padEnd(58)} unchanged ${unchanged}/${writes} | a whole answer, equal results ${wholeAndEqual}/${writes} | a whole answer, other results ${wholeAndOther}/${writes}`,
        );
    };
    await count("nothing is written", async () => {});
    const neighbor = await bound(root, "ws-b", "p-9");
    await count("a put in another workspace, which matches the query", async (at) => {
        await neighbor.put(`the harbor of the other workspace, entry ${at}`);
    });
    await count("a put in another workspace, which does not match", async (at) => {
        await neighbor.put(`a note of the other workspace, entry ${at}`);
    });
    // The daemon publishes the sources of what was written some seconds behind the writes, in commits of its own.
    const idle = async (name: string) => {
        const from = Date.now();
        await new Promise((done) => setTimeout(done, Number(process.env.H478_IDLE_MS ?? "15000")));
        const said = await ask();
        out[name] = { ms: Date.now() - from, unchanged: said.unchanged, equal: said.equal };
        console.log(`${name.padEnd(58)} ${said.unchanged ? "unchanged" : said.equal ? "a whole answer, equal results" : "a whole answer, other results"}`);
    };
    await idle("a wait of 15 s behind the neighbour's puts");
    // An operator's acts on the neighbour workspace, each once, and a wait behind them.
    const once = async (name: string, args: string[]) => {
        const ran = hostCommand(root, ["workspace", ...args, "--operator", "op-h478"]);
        const said = await ask();
        out[name] = { status: ran.status, printed: ran.out.trim().slice(0, 200), unchanged: said.unchanged, equal: said.equal };
        console.log(`${name.padEnd(58)} ${said.unchanged ? "unchanged" : said.equal ? "a whole answer, equal results" : "a whole answer, other results"} (the command's status ${ran.status})`);
    };
    const theirs = await neighbor.put("a record of the other workspace for the operator");
    await ask();
    await once("an erase of a record of another workspace", ["erase-record", "--workspace", "ws-b", "--key", theirs.answer.key]);
    await once("a delete of another workspace's memory", ["delete-memory", "--workspace", "ws-b"]);
    await once("an archive of another workspace", ["archive", "--workspace", "ws-b"]);
    await idle("a wait of 15 s behind the operator's acts");
    const other = await bound(root, "ws-a", "p-2");
    await count("a put in the same workspace that does not match", async (at) => {
        await other.put(`the pier lamp was checked, entry ${at}`);
    });
    await count("a put in the same workspace that matches", async (at) => {
        await other.put(`the harbor log, entry ${at}`);
    });
    await idle("a wait of 15 s behind the workspace's own puts");
    await idle("a second wait of 15 s");
    for (const gateway of [writer, host, neighbor, other]) await gateway.close();
} finally {
    endDaemon(root);
}
writeFileSync(process.argv[2] ?? "neighbor.json", JSON.stringify(out, null, 1) + "\n");
