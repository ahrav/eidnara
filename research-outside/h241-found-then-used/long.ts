// Seat h241: how long a fold's constraint line stands behind the rule's rejection. One Pi session types two rules and
// is folded; the user rejects one rule from another session; the first session then goes on for many requests, with
// more folds, until its summaries pass their budget (H241_SUMMARY_PAD makes each longer). Each request is looked at
// for the rejected rule's constraint line. Evidence in OUT/long.json.
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { constraintKey, filler, typed } from "./grammar";
import { OUT, blockOf, note, openPi, requests, rows, sessionDrained, shutdown, startDaemon, startOc, stopDaemon, summaries } from "./rig";

const [GONE, KEPT] = [["dulmar relay", "ravo330"], ["kasmir ledger", "weda478"]] as const;
const TURNS = Number(process.env.H241_TURNS ?? "80");
try {
    await startDaemon("first start");
    const session = await openPi(90, 30_000);
    await session.prompt(typed("rule", GONE[0], GONE[1], false));
    await session.prompt(typed("rule", KEPT[0], KEPT[1], false));
    await sessionDrained(session.id, 90_000);
    let folded = -1;
    for (let i = 1; i <= 60 && folded < 0; i += 1) {
        await session.prompt(`Step ${i}. ${filler(i, i <= 10 ? 4000 : 120)}`);
        if ((requests.at(-1)?.text ?? "").includes("Constraint (")) folded = i;
        else if (i > 10) await Bun.sleep(400);
    }
    const id = (await rows()).find((row) => row.id.startsWith("mem_") && row.text.includes(GONE[1]))?.id ?? "";
    const server = await startOc(200_000);
    const actor = await server.session();
    await actor.prompt("Good morning.");
    const said = (await actor.command("eidnara-memory-mark", `explicit_reject ${id} --yes`)).split("\n").find((line) => line.startsWith("Disposition"));
    await server.kill();
    note(`folded behind ${folded} filler prompts; ${said}`);
    const seen: Record<string, unknown>[] = [];
    for (let i = 1; i <= TURNS; i += 1) {
        await session.prompt(`Later step ${i}. ${filler(1000 + i, 4000)}`);
        const text = requests.at(-1)?.text ?? "";
        const end = text.lastIndexOf("</session-history>");
        const start = end < 0 ? -1 : text.lastIndexOf("<session-history>", end);
        const history = start < 0 ? "" : text.slice(start, end);
        seen.push({
            turn: i,
            request: requests.length,
            bytes: Buffer.byteLength(text),
            goneLine: text.includes(`Constraint (${constraintKey(GONE[0])})`),
            goneValue: text.includes(GONE[1]),
            keptLine: text.includes(`Constraint (${constraintKey(KEPT[0])})`),
            keptValue: text.includes(KEPT[1]),
            keptInBlock: blockOf(text).includes(KEPT[1]),
            segments: (history.match(/^## /gm) ?? []).length,
            historyBytes: Buffer.byteLength(history),
            summaries: summaries.length,
        });
        if (i % 10 === 0) await Bun.sleep(600);
    }
    const withLine = seen.filter((entry) => entry.goneLine === true).length;
    const keptAnywhere = seen.filter((entry) => entry.keptValue === true).length;
    const firstWithoutKept = seen.find((entry) => entry.keptValue !== true);
    const firstWithout = seen.find((entry) => entry.goneLine !== true);
    const last = seen.at(-1) ?? {};
    const text = requests.at(-1)?.text ?? "";
    const end = text.lastIndexOf("</session-history>");
    const start = end < 0 ? -1 : text.lastIndexOf("<session-history>", end);
    writeFileSync(join(OUT, "long.json"), `${JSON.stringify({ id, folded, said, seen, lastHistory: start < 0 ? "" : text.slice(start, end).slice(0, 4000) }, null, 1)}\n`);
    note(`behind the rejection: the rejected rule's constraint line stood in ${withLine} of ${seen.length} requests; the first request without it: ${JSON.stringify(firstWithout ?? null)}`);
    note(`the rule that still stands was somewhere in ${keptAnywhere} of ${seen.length} requests (in the block in ${seen.filter((entry) => entry.keptInBlock === true).length}); the first request without it: ${JSON.stringify(firstWithoutKept ?? null)}`);
    note(`the last request: ${JSON.stringify(last)}`);
    note(`the block of the last request: ${JSON.stringify(blockOf(requests.at(-1)?.text ?? "").slice(0, 600))}`);
    note(`the history of the last request begins: ${JSON.stringify((start < 0 ? "" : text.slice(start, end)).slice(0, 700))}`);
    await session.quit();
} catch (error) {
    note(`long ended early: ${String((error as Error)?.stack ?? error).slice(0, 3000)}`);
    process.exitCode = 1;
} finally {
    stopDaemon("long end");
    await shutdown();
}
process.exit(process.exitCode ?? 0);
