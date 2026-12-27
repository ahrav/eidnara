// The daemon's own phase times of a first and a second pass, the phases above 0.5 ms.
import { firstPass, now, open } from "./lib";
const harness = process.argv[2] ?? "pi";
const s = await open(harness, `h156-timing-${harness}-${Date.now()}`);
for (const tag of ["a", "b", "c"]) {
    const t0 = now();
    const r = await s.call(firstPass(s, "Please list the open tasks of this week.", tag));
    const ms = now() - t0;
    const big = Object.entries(r.timings).filter(([, v]) => typeof v === "number" && (v as number) >= 0.5)
        .sort((a, b) => (b[1] as number) - (a[1] as number)).map(([k, v]) => `${k}=${(v as number).toFixed(1)}`);
    console.log(tag, r.action, "client_ms", ms.toFixed(1), big.join(" "), "ledger", JSON.stringify(r.timings.ledger));
}
await s.close();
process.exit(0);
