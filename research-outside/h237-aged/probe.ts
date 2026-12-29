// Seat h237: a probe of one piece of open work through the gateway: a Find with a wide limit, and a Read of an earlier
// plan's key at its first revision.
import { Gateway, note, shutdown, startDaemon, stopDaemon } from "./rig";

try {
    await startDaemon("probe");
    const gateway = new Gateway();
    await gateway.bind([Number(process.env.H237_VERSION ?? "1")]);
    const subject = process.env.H237_SUBJECT ?? "trezum valve";
    const found = await gateway.find(subject, 32);
    note(`find ${subject} limit 32: ${found.line}`);
    const results = (found.answer.results ?? []) as { source: string; key: string; revision: number; label?: string }[];
    for (const result of results) {
        const first = await gateway.read({ ...result, revision: 1 });
        note(`read ${result.key} at revision 1: ${first.line.slice(0, 400)}`);
        if (result.revision !== 1) note(`read ${result.key} at revision ${result.revision}: ${(await gateway.read(result)).line.slice(0, 400)}`);
    }
    await gateway.close();
} catch (error) {
    note(`probe ended early: ${String((error as Error)?.stack ?? error).slice(0, 2000)}`);
    process.exitCode = 1;
} finally {
    stopDaemon("probe end");
    await shutdown();
}
process.exit(process.exitCode ?? 0);
