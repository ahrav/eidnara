// reread.ts READOUT.json OUT.json WAIT_MS: reads every record of READOUT under each of its bindings twice, WAIT_MS
// apart, and compares the bytes of the two answer lines without the request id; then compares the bindings.
import { writeFileSync } from "node:fs";
import { Gw } from "./gw.ts";

const [readoutPath, out, waitMs = "65000"] = process.argv.slice(2) as [string, string, string?];
const readout = JSON.parse(await Bun.file(readoutPath).text());
const config = readout.config;
const strip = (raw: string) => raw.replace(/"request_id":"[^"]*",?/, "");
const passes: Array<Record<string, Record<string, string>>> = [];
for (let pass = 0; pass < 2; pass++) {
    const answers: Record<string, Record<string, string>> = {};
    for (const binding of config.bindings) {
        const gw = new Gw(config.dataRoot, config.bin);
        const bound = await gw.bind({ sources: ["memory"], operations: ["find", "read"], ...binding.bind, host_session: `${binding.bind.host_session}-reread-${pass}`, versions: binding.versions });
        const mine: Record<string, string> = (answers[binding.name] = {});
        for (const record of readout.bindings[binding.name].records) {
            const { raw } = await gw.call("read", { handle: bound.handle, source: "memory", key: record.key, revision: record.revision, deadline_ms: 5000 });
            mine[record.key] = strip(raw);
        }
        await gw.close();
    }
    passes.push(answers);
    if (pass === 0) await Bun.sleep(Number(waitMs));
}
const report: Record<string, unknown> = { at: new Date().toISOString(), waitMs: Number(waitMs), sameBytes: {}, differing: [] as unknown[] };
for (const [name, first] of Object.entries(passes[0] as Record<string, Record<string, string>>)) {
    let same = 0;
    let differ = 0;
    for (const [key, raw] of Object.entries(first)) {
        if ((passes[1] as Record<string, Record<string, string>>)[name]?.[key] === raw) same += 1;
        else {
            differ += 1;
            (report.differing as unknown[]).push({ name, key, first: raw, second: (passes[1] as Record<string, Record<string, string>>)[name]?.[key] });
        }
    }
    (report.sameBytes as Record<string, unknown>)[name] = { same, differ };
}
const pair = (a: string, b: string) => {
    const left = (passes[1] as Record<string, Record<string, string>>)[a] ?? {};
    const right = (passes[1] as Record<string, Record<string, string>>)[b] ?? {};
    let same = 0;
    const differ: unknown[] = [];
    for (const [key, raw] of Object.entries(left)) raw === right[key] ? (same += 1) : differ.push({ key, a: raw, b: right[key] });
    return { a, b, same, differ: differ.length, examples: differ.slice(0, 3), onlyB: Object.keys(right).filter((key) => !(key in left)).length };
};
const names = Object.keys(passes[0] as object);
report.pairs = [];
for (const a of names) for (const b of names) if (a < b && a.split(".")[0] === b.split(".")[0]) (report.pairs as unknown[]).push(pair(a, b));
writeFileSync(out, JSON.stringify(report, null, 1));
console.log(JSON.stringify({ sameBytes: report.sameBytes, pairs: (report.pairs as any[]).map((p) => `${p.a} vs ${p.b}: same ${p.same}, differ ${p.differ}, onlyB ${p.onlyB}`) }, null, 1));
