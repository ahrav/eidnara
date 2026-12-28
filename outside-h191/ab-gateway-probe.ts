// Seat h191: the comparison's own gateway (`packages/e2e-tests/src/ab-eval/gateway.ts`) between a caller and the
// seat's meter, which stands where Bedrock would. Five calls, each read twice: the record the gateway writes for
// the report, and the meter's line for the same call.
// Run from the repository root with the meter up:
//   AWS_ENDPOINT_URL_BEDROCK_RUNTIME=http://127.0.0.1:18197 bun outside-h191/ab-gateway-probe.ts <control.json> <meter log>
import { mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { BedrockGateway, type CallRecord } from "../packages/e2e-tests/src/ab-eval/gateway";
import { estimatedUsd } from "../packages/e2e-tests/src/ab-eval/results";

const [controlFile, meterLog] = process.argv.slice(2) as [string, string];
const records: CallRecord[] = [];
const dir = mkdtempSync(join(tmpdir(), "h191-gw-"));
const gateway = new BedrockGateway({
    arm: "probe",
    role: "closure",
    workdir: dir,
    dumpDir: dir,
    stripTemperature: false,
    onCall: (record) => records.push(record),
});
await gateway.start();
const meterLines = (): Array<Record<string, unknown>> =>
    readFileSync(meterLog, "utf8")
        .split("\n")
        .filter((line) => line.length > 0)
        .map((line) => JSON.parse(line) as Record<string, unknown>)
        .filter((line) => String(line.door).startsWith("provider"));
const body = (label: string) =>
    JSON.stringify({
        system: [{ text: `seat h191 probe ${label}` }],
        messages: [{ role: "user", content: [{ text: `made-up text of the probe ${label}. ${"filler ".repeat(2000)}` }] }],
        inferenceConfig: { maxTokens: 512 },
    });
const rows: string[] = [];
async function probe(label: string, control: Record<string, unknown>, api: string, abortAfterMs?: number): Promise<void> {
    writeFileSync(`${controlFile}.provider`, JSON.stringify(control));
    const before = meterLines().length;
    const seen = records.length;
    const abort = new AbortController();
    if (abortAfterMs !== undefined) setTimeout(() => abort.abort(), abortAfterMs);
    let caller = "";
    try {
        const response = await fetch(`${gateway.http1Url}/model/us.anthropic.claude-haiku-4-5-20251001-v1%3A0/${api}`, {
            method: "POST",
            headers: { "content-type": "application/json" },
            body: body(label),
            signal: abort.signal,
        });
        const bytes = (await response.arrayBuffer()).byteLength;
        caller = `got ${response.status}, ${bytes} bytes`;
    } catch (error) {
        caller = `gave up: ${String(error).slice(0, 60)}`;
    }
    // The gateway writes its record when the call has ended on its side; the meter when its answer ended or stalled out.
    await Bun.sleep(abortAfterMs !== undefined ? 4_000 : 300);
    const mine = records.slice(seen);
    const theirs = meterLines().slice(before);
    const meter = theirs.map((line) => `${line.outcome} in=${line.inputTokens} out=${line.outputTokens}`).join(" ; ");
    const record = mine.map((r) => `status=${r.status} in=${r.inputTokens} out=${r.outputTokens} retries=${r.retries ?? 0}${r.error ? ` error=${r.error.slice(0, 50)}` : ""}`).join(" ; ");
    rows.push(`| ${label} | ${caller} | ${theirs.length} | ${meter} | ${mine.length} | ${record} | ${estimatedUsd(mine).toFixed(6)} |`);
}
await probe("A whole answer", {}, "converse-stream");
await probe("B answer without usage", { omitUsage: ["other"] }, "converse-stream");
await probe("C caller gone mid-stream", { stallMidStream: { other: 3_000 } }, "converse-stream", 500);
await probe("D throttled twice, then answered", { fail: { other: { status: 429, times: 2 } } }, "converse-stream");
await probe("E plain converse without usage", { omitUsage: ["other"] }, "converse");
writeFileSync(`${controlFile}.provider`, "{}");
console.log("| case | the caller | lines at the meter | the meter (outcome, stated tokens) | records of the gateway | the gateway's record | est $ of the report |");
console.log("| --- | --- | --- | --- | --- | --- | --- |");
for (const row of rows) console.log(row);
await gateway.stop();
process.exit(0);
