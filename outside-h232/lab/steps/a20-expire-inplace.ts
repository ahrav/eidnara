// a20-expire-inplace: the store of sources at day 31, on one data root in place. The daemon is ended (SIGTERM), the
// stopped root's captured sources are made 31 days old (`evidence_meta.retain_until` of class `harness_capture` and
// the expiry of every source hold set back 31 days; no clock of the machine is changed), and the same daemon build is
// started again on the same root. Then the count of captured sources that the daemon's own sweep has retired is read
// every 15 s for H232_EXPIRE_WAIT_MS.
import { Database } from "bun:sqlite";
import { join } from "node:path";
import { waitForSearchCaughtUp } from "/data/tsw/checkout/packages/e2e-tests/src/rust-runner/payload-host";

const DAY = 24 * 60 * 60 * 1000;

function counts(root: string): Record<string, unknown> {
    const db = new Database(join(root, "eidnara/context/kernel/kernel.sqlite"), { readonly: true });
    try {
        const now = Date.now();
        const row = db
            .query(
                `select count(*) captures, sum(e.retain_until <= ${now}) due, sum(r.invalidated_commit_seq is not null) retired,
                 (select count(*) from capture_pins where released_at is null and purge_degraded_at is null and (expires_at is null or expires_at > ${now})) live_holds,
                 (select count(distinct f.evidence_id) from capture_pin_refs f join capture_pins p on p.capture_pin_id = f.capture_pin_id
                   where f.released_at is null and p.released_at is null and p.purge_degraded_at is null and (p.expires_at is null or p.expires_at > ${now})) pinned
                 from evidence_meta e join object_registry r on r.object_id = e.object_id where e.retention_class = 'harness_capture'`,
            )
            .get() as Record<string, unknown>;
        return row;
    } finally {
        db.close();
    }
}

export default async function (ctx: any) {
    const out: Record<string, unknown> = {};
    const days = Number(process.env.H232_INPLACE_DAYS ?? 31);
    if (process.env.H232_SEARCH_MANIFEST) {
        try {
            out.searchBefore = (await waitForSearchCaughtUp(ctx.host, ctx.pa, "h232-inplace", 240_000)).record;
        } catch (error) {
            out.searchBefore = String(error).slice(0, 300);
        }
    } else await Bun.sleep(8000);
    out.running = counts(ctx.dataDir);
    await ctx.host.terminateHost();
    out.stopped = counts(ctx.dataDir);
    const kernel = new Database(join(ctx.dataDir, "eidnara/context/kernel/kernel.sqlite"));
    const moved: Record<string, number> = {};
    moved.retain_until = kernel.run(`update evidence_meta set retain_until = retain_until - ${days * DAY} where retention_class = 'harness_capture' and retain_until is not null`).changes;
    moved.pins = kernel.run(`update capture_pins set expires_at = expires_at - ${days * DAY} where expires_at is not null`).changes;
    moved.pin_refs = kernel.run(`update capture_pin_refs set expires_at = expires_at - ${days * DAY} where expires_at is not null`).changes;
    kernel.exec("pragma wal_checkpoint(truncate)");
    kernel.close();
    out.moved = moved;
    out.aged = counts(ctx.dataDir);
    const started = Date.now();
    await ctx.host.startHost();
    out.startMs = Date.now() - started;
    const series: string[] = [];
    const waitMs = Number(process.env.H232_EXPIRE_WAIT_MS ?? 240_000);
    while (Date.now() - started < waitMs) {
        series.push(`${Math.round((Date.now() - started) / 1000)}s ${JSON.stringify(counts(ctx.dataDir))}`);
        await Bun.sleep(15_000);
    }
    out.series = series;
    out.hostLog = ctx.host
        .hostLog()
        .split("\n")
        .filter((line: string) => /search lifecycle|capture|retir|expir|sweep/i.test(line) && !/change detection|source capture memory/.test(line))
        .slice(-30);
    out.at = new Date().toISOString();
    return out;
}
