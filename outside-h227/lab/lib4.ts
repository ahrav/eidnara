// lib4.ts: the copy of a data root with its search directories, as the README says a backup is made (the daemon
// stopped; `eidnara` with `search-families` and `search-lifecycle` beside it), and the stop, copy and start around it.
import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync } from "node:fs";
import { join } from "node:path";
import { S } from "/data/tsw/tmp/h227.VVhLF8/lab/lib.ts";
import { startAgain } from "/data/tsw/tmp/h227.VVhLF8/lab/lib3.ts";

const PARTS = ["eidnara", ".eidnara-coordination", "search-families", "search-lifecycle", "search-admission"];

export function copyRoot4(ctx: any, tag: string): string {
    const target = join(S, "obs", `${ctx.root}-${tag}`, "d");
    mkdirSync(target, { recursive: true });
    const parts = PARTS.map((part) => join(ctx.dataDir, part)).filter((path) => existsSync(path));
    const copied = spawnSync("cp", ["-a", ...parts, target], { encoding: "utf8" });
    return `cp -a ${PARTS.join(" ")} -> ${target}: exit ${copied.status} ${copied.stderr.slice(0, 200)}`;
}

export async function observe4(ctx: any, tag: string, restart = true): Promise<any> {
    const out: Record<string, unknown> = {};
    const host = ctx.host as any;
    const started = Date.now();
    await host.terminateHost();
    out.stopMs = Date.now() - started;
    out.copy = copyRoot4(ctx, tag);
    if (restart) out.startMs = await startAgain(ctx);
    return out;
}
