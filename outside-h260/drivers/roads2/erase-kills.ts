// erase-kills.ts (seat h260): `erase_decision` cut by a SIGKILL of the daemon, on a root with an admitted search.
// Root: a copy of helper R's `search-rebuild` root (240 memories, search caught up). For each of N live memories:
// the erase is sent, the daemon killed some milliseconds later, the stopped root read by the checker and scanned for
// the memory's own words; then a start, 3 s, a clean stop, the same reading; then the erase is sent again until it
// answers done. At the end the root is read once more. No text of a memory is printed, only counts of files that hold it.
import { spawnSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { deriveOperationKey, deriveRequestDigest } from "/data/tsw/checkout/packages/opencode-plugin/src/shared/kernel-client/client";
import { log, mkRoot, openWire, R, start, stop, text, type Wire } from "../roads/lib";

const N = Number(process.argv[2] ?? "16");
const root = mkRoot("ek");
const OUT = join(R, "out");
log("copy", `exit ${spawnSync("cp", ["-a", `${join(OUT, "search-rebuild")}/.`, `${root.dataDir}/`]).status}`);
const manifest = JSON.parse(readFileSync(join(OUT, "search-rebuild.manifest.json"), "utf8"));
type Row = { i: number; workspace: string; id: string; corrected?: string; retired?: boolean };
const targets: Row[] = (manifest.rows as Row[]).filter((row) => !row.corrected && !row.retired).slice(20, 20 + N);
const CHECKER = "/home/tsw/research/outside/h260/rootcheck/rootcheck.ts";
const check = (): { broken: string[]; residue: string[] } => {
    const ran = spawnSync("bun", [CHECKER, root.dataDir, "--json"], { encoding: "utf8", maxBuffer: 64 * 1024 * 1024, env: { ...process.env, TMPDIR: join(root.base, "tmp") } });
    const summary = JSON.parse(ran.stdout.trim().split("\n").pop() ?? "{}").summary ?? {};
    return { broken: summary.broken ?? [], residue: summary.residue ?? [] };
};
/** In how many files of each kind the memory's own words stand. */
const scan = (needle: string): Record<string, number> => {
    const found: Record<string, number> = {};
    const bytes = Buffer.from(needle);
    const look = (path: string, kind: string): void => {
        if (!existsSync(path)) return;
        if (statSync(path).isDirectory()) {
            for (const name of readdirSync(path)) look(join(path, name), kind);
            return;
        }
        if (readFileSync(path).includes(bytes)) found[kind] = (found[kind] ?? 0) + 1;
    };
    const context = join(root.dataDir, "eidnara/context");
    for (const suffix of ["", "-wal"]) look(join(context, `kernel/kernel.sqlite${suffix}`), `kernel${suffix}`);
    for (const suffix of ["", "-wal"]) look(join(context, `store.db${suffix}`), `store${suffix}`);
    look(join(context, "kernel/artifacts"), "object");
    look(join(root.dataDir, "search-families"), "search");
    return found;
};
const daemonPid = (): number | undefined => {
    try {
        const record = JSON.parse(readFileSync(join(root.dataDir, "eidnara/run/host-lifecycle.json"), "utf8"));
        return typeof record.pid === "number" && record.phase === "running" ? record.pid : undefined;
    } catch {
        return undefined;
    }
};
const commit = (wire: Wire, objectId: string): Promise<any> => {
    const operations = [{ op: "erase_decision", object_id: objectId, operator_id: "h260-operator" }];
    return wire
        .raw(
            {
                method: "kernel.commit",
                project_root: wire.projectRoot,
                intent: {
                    producer: "h260-driver",
                    operation_key: deriveOperationKey({ producer: "h260-driver", actor: "operator", operationId: `erase-${objectId}` }),
                    request_digest: deriveRequestDigest({ operations: operations as any, sourceKind: "assistant" }),
                    actor: "operator",
                    cause: "h260_driver_erase",
                },
                tokens: [],
                operations,
                source_kind: "assistant",
            },
            30_000,
        )
        .catch((error: unknown) => ({ thrown: String(error).slice(0, 120) }));
};
const brief = (answer: any): string => JSON.stringify({ state: answer?.state?.kind ?? answer?.state, erase: answer?.erase, commit_seq: answer?.receipt?.commit_seq, thrown: answer?.thrown }).slice(0, 200);
const serving = async (workspace: string, session: string): Promise<Wire> => {
    for (let i = 0; ; i += 1) {
        try {
            const wire = await openWire(root, workspace, session);
            const status = await wire.raw({ method: "session.status" }, 5_000).catch(() => undefined);
            if (status && typeof status === "object") return wire;
            await wire.close();
        } catch (error) {
            if (i > 120) throw error;
        }
        await Bun.sleep(250);
    }
};
const delays = [0, 2, 4, 6, 8, 12, 16, 20, 30, 50, 80, 120];
start(root);
for (const [index, target] of targets.entries()) {
    const needle = text("srch", target.i).split(":")[0] as string;
    const session = `h260-ek-${target.workspace.slice(-2)}`;
    const wire = await serving(target.workspace, session);
    const pid = daemonPid();
    if (pid === undefined) throw new Error("no running daemon in the root's lifecycle record");
    const delay = delays[index % delays.length] as number;
    const pending = commit(wire, target.id);
    await Bun.sleep(delay);
    process.kill(pid, "SIGKILL");
    for (let i = 0; i < 200 && existsSync(`/proc/${pid}`); i += 1) await Bun.sleep(25);
    const first = brief(await pending);
    await wire.close().catch(() => undefined);
    const before = { check: check(), words: scan(needle) };
    start(root);
    const idle = await serving(target.workspace, session);
    await idle.close();
    await Bun.sleep(3_000);
    await stop(root);
    const after = { check: check(), words: scan(needle) };
    start(root);
    const again = await serving(target.workspace, session);
    let answer = await commit(again, target.id);
    for (let tries = 0; tries < 8 && (answer?.erase?.state === "pending" || answer?.thrown); tries += 1) {
        await Bun.sleep(1_000);
        answer = await commit(again, target.id);
    }
    await again.close();
    console.log(JSON.stringify({ i: target.i, delay, first, before, after, second: brief(answer) }));
}
await stop(root);
const end = check();
const left = targets.map((target) => ({ i: target.i, words: scan(text("srch", target.i).split(":")[0] as string) })).filter((row) => Object.keys(row.words).length > 0);
log("at the end", { check: end, memories_whose_words_still_stand: left.length, where: left.slice(0, 5) });
spawnSync("cp", ["-a", `${root.dataDir}/.`, "/data/tsw/tmp/h260.FVfAD5/x/ek-final/"]);
process.exit(0);
