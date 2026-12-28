// t09-wait-long: gives the daemon's queue 200 s behind the sessions' requests, and reads the capture queue's file at the end.
import { Database } from "bun:sqlite";
import { join } from "node:path";

export default async function (ctx: any) {
    await Bun.sleep(200_000);
    const store = new Database(join(ctx.dataDir, "eidnara/context/store.db"), { readonly: true });
    const jobs = store.query("select harness, role, count(*) as n, sum(commit_seq is not null) as read, sum(abandoned_at_ms is not null) as abandoned, sum(attempts) as attempts, sum(failures) as failures, max(last_error) as last_error from memory_capture_jobs group by 1,2").all();
    store.close();
    return jobs;
}
