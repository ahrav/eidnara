// Seat h237: a labeled row written after a fact's last correction. For the first five rules of the plan the agent
// writes a note with another value (the memory tool's create), and the subject is then asked through the tool's
// search and through a Find and its Reads: which row stands first?
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { typed } from "./grammar";
import type { Plan } from "./plan";
import { Gateway, note, openPi, OUT, sessionDrained, shutdown, startDaemon, stopDaemon } from "./rig";

const plan = (JSON.parse(readFileSync(join(OUT, "ledger.json"), "utf8")) as { plan: Plan }).plan;
const facts = plan.current.filter((fact) => fact.kind === "rule").slice(0, 5);
try {
    await startDaemon("later");
    const pi = await openPi(0);
    await pi.prompt("Good morning.");
    for (const [n, fact] of facts.entries()) {
        const answer = await pi.tool("eidnara_memory", { action: "create", content: typed("note", fact.subject, `laterval${n}77`, false), category: "CONFIG_VALUES" });
        note(`note on ${fact.subject}: ${answer?.text.slice(0, 90)}`);
    }
    await sessionDrained(pi.id);
    let searchFirst = 0;
    let findFirst = 0;
    const gateway = new Gateway();
    await gateway.bind([1]);
    for (const fact of facts) {
        const current = fact.values.at(-1) as string;
        const text = (await pi.tool("eidnara_search", { query: fact.subject }))?.text ?? "";
        const first = (text.split(/\n\n(?=\[\d+\] )/)[1] ?? "").split("\n").slice(0, 2).join(" | ");
        if (first.includes(current)) searchFirst += 1;
        const found = await gateway.find(fact.subject, 3);
        const top = ((found.answer.results ?? []) as { source: string; key: string; revision: number; label?: string }[])[0];
        const read = top ? (await gateway.read(top)).line : "";
        if (read.includes(current)) findFirst += 1;
        note(`${fact.subject}: search first: ${first.slice(0, 230)} || find first: ${read.slice(0, 230)}`);
    }
    await gateway.close();
    await pi.quit();
    note(`first result is the user's current rule: search ${searchFirst} of ${facts.length}, find ${findFirst} of ${facts.length}`);
} catch (error) {
    note(`later ended early: ${String((error as Error)?.stack ?? error).slice(0, 2000)}`);
    process.exitCode = 1;
} finally {
    stopDaemon("later end");
    await shutdown();
}
process.exit(process.exitCode ?? 0);
