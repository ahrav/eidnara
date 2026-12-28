// fill.ts: one session of a harness in which the person pastes each value by each of the five roads.
import { captureStatus, kernelRows, settled } from "./lib.ts";
import * as plan from "./plan.ts";

export async function fill(talk: any, harness: plan.Harness): Promise<Record<string, unknown>> {
    const out: Record<string, unknown> = {};
    const started = Date.now();
    const sessionId = await talk.open();
    out.sessionId = sessionId;
    // road 1: typed messages that are no rule
    for (const kind of plan.VALUES) await talk.prompt(plan.typedMessage(kind, harness));
    // road 2: typed rules
    for (const kind of plan.VALUES) await talk.prompt(plan.typedRule(kind, harness));
    // road 3: a file that the agent reads
    await talk.prompt(`Read the file ${plan.filePath(harness)} and tell me what it says.`);
    // road 4: a tool's output
    await talk.prompt(`Run the command \`sh ${plan.scriptPath(harness)}\` and tell me what it prints.`);
    // road 5: rules with no pasted value, then the corrections that carry the values
    for (const kind of plan.VALUES) await talk.prompt(plan.baseRule(kind, harness));
    try {
        out.afterBase = await settled(talk, sessionId, 240_000);
    } catch (error) {
        out.afterBase = `not settled: ${String(error).slice(0, 400)}; ${JSON.stringify(await captureStatus(talk, sessionId).catch((e: unknown) => String(e)))}`;
    }
    for (const kind of plan.VALUES) await talk.prompt(plan.correction(kind, harness));
    try {
        out.afterCorrections = await settled(talk, sessionId, 240_000);
    } catch (error) {
        out.afterCorrections = `not settled: ${String(error).slice(0, 400)}; ${JSON.stringify(await captureStatus(talk, sessionId).catch((e: unknown) => String(e)))}`;
    }
    out.typedMs = Date.now() - started;
    const rows = await kernelRows(talk.host, talk.identity(sessionId)).catch((error: unknown) => [{ error: String(error) }]);
    out.rowCount = rows.length;
    out.rows = rows.map((row: any) => JSON.stringify(row).slice(0, 700));
    return out;
}
