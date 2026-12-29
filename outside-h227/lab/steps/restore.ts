// restore: ends the daemon (SIGTERM), puts the copy <S>/obs/<root>-@1@/d back in the place of the daemon's
// directories of the data root, as the README says a copy is put back (every harness's daemon stopped), starts the
// daemon again, and counts the live descriptors of the victim of the state @2@.
import { spawnSync } from "node:child_process";
import { existsSync, rmSync } from "node:fs";
import { join } from "node:path";
import { S } from "/data/tsw/tmp/h227.VVhLF8/lab/lib.ts";
import { liveOf } from "/data/tsw/tmp/h227.VVhLF8/lab/lib2.ts";
import { startAgain } from "/data/tsw/tmp/h227.VVhLF8/lab/lib3.ts";

export default async function (ctx: any) {
    const copy = join(S, "obs", `${ctx.root}-@1@`, "d");
    const session = ctx.sessions["@2@"].victim as string;
    const out: Record<string, unknown> = { copy, session };
    await (ctx.host as any).terminateHost();
    for (const part of ["eidnara", ".eidnara-coordination", "search-families", "search-lifecycle", "search-admission"]) {
        if (!existsSync(join(copy, part))) continue;
        rmSync(join(ctx.dataDir, part), { recursive: true, force: true });
        const copied = spawnSync("cp", ["-a", join(copy, part), join(ctx.dataDir, part)], { encoding: "utf8" });
        out[part] = `exit ${copied.status} ${copied.stderr.slice(0, 120)}`;
    }
    out.startMs = await startAgain(ctx);
    out.liveAfterRestore = await liveOf(ctx, session);
    return out;
}
