// t03-jobs: the capture queue of the data root as its file shows it (read without a write), now and after a wait.
import { Database } from "bun:sqlite";
import { join } from "node:path";

export default async function (ctx: any) {
    const read = () => {
        const store = new Database(join(ctx.dataDir, "eidnara/context/store.db"), { readonly: true });
        const kernel = new Database(join(ctx.dataDir, "eidnara/context/kernel/kernel.sqlite"), { readonly: true });
        const jobs = store.query("select harness, role, count(*) as n, sum(commit_seq is not null) as read, sum(abandoned_at_ms is not null) as abandoned, sum(attempts) as attempts, sum(failures) as failures, max(last_error) as last_error from memory_capture_jobs group by 1,2").all();
        const waiting = (tag: string) => (kernel.query("select count(*) as n from decisions where cast(decision_payload as text) like ?").get(`%${tag}0%`) as any).n;
        const decisions = { piw: waiting("piw"), ocw: waiting("ocw"), all: (kernel.query("select count(*) as n from decisions").get() as any).n };
        store.close();
        kernel.close();
        return { at: new Date().toISOString(), jobs, decisions };
    };
    const out = [read()];
    const waitMs = Number(process.env.H184_JOBS_WAIT_MS ?? 30_000);
    for (let waited = 0; waited < waitMs; waited += 5_000) {
        await Bun.sleep(5_000);
        out.push(read());
    }
    return [out[0], out.at(-1)];
}
