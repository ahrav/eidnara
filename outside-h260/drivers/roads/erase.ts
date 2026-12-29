// erase.ts <short> <pa|pb>: on a copy of the delivered root of m1000 (out/m1000 copied to <R>/<short>/d with cp -a),
// 20 erase_decision commits (7.16), stop, copy; then one erase_project (7.17) of the named workspace, stop, copy.
import { spawnSync } from "node:child_process";
import { readFileSync, realpathSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { deriveOperationKey, deriveRequestDigest } from "/data/tsw/checkout/packages/opencode-plugin/src/shared/kernel-client/client";
import { deliver, log, mkRoot, OUT, openWire, start, stop, type Wire } from "./lib";

const [short = "er", projectName = "pa"] = process.argv.slice(2);
const root = mkRoot(short);
const copied = spawnSync("cp", ["-a", `${join(OUT, "m1000")}/.`, `${root.dataDir}/`], { encoding: "utf8" });
if (copied.status !== 0) throw new Error(`copy of out/m1000 failed: ${copied.stderr}`);
const manifest = JSON.parse(readFileSync(join(OUT, "m1000.manifest.json"), "utf8"));
type Row = { i: number; workspace: string; session: string; id: string; corrected?: string; retired?: boolean };
const rows: Row[] = manifest.written;
const OPERATOR = "h260-operator";

/** One kernel.commit that holds `operation` alone, with no token, as the launcher's erase sends it. */
async function commit(wire: Wire, operation: Record<string, unknown>, operationId: string, deadlineMs?: number): Promise<any> {
    const operations = [operation];
    return wire.raw(
        {
            method: "kernel.commit",
            project_root: wire.projectRoot,
            intent: {
                producer: "h260-driver",
                operation_key: deriveOperationKey({ producer: "h260-driver", actor: "operator", operationId }),
                request_digest: deriveRequestDigest({ operations: operations as any, sourceKind: "assistant" }),
                actor: "operator",
                cause: "h260_driver_erase",
            },
            tokens: [],
            operations,
            source_kind: "assistant",
            ...(deadlineMs === undefined ? {} : { deadline_ms: deadlineMs }),
        },
        120_000,
    ).catch((error: unknown) => ({ thrown: String(error).slice(0, 300) }));
}
const brief = (answer: any) => ({ state: answer?.state, erase: answer?.erase, commit_seq: answer?.receipt?.commit_seq, replayed: answer?.receipt?.replayed, thrown: answer?.thrown });

start(root);
const pa = rows.filter((row) => row.workspace.endsWith("/pa"));
const pb = rows.filter((row) => row.workspace.endsWith("/pb"));
const named = (list: Row[], kind: string, bySuccessor = false) => list.map((row) => ({ ...row, named: bySuccessor ? (row.corrected as string) : row.id, kind }));
// The corrected memories (even i) stand in pa and the retired ones (odd i) in pb.
const targets = [
    ...named(pa.filter((row) => !row.corrected).slice(10, 14), "live"),
    ...named(pa.filter((row) => row.corrected).slice(2, 7), "corrected, named by its first revision"),
    ...named(pa.filter((row) => row.corrected).slice(9, 11), "corrected, named by its successor", true),
    ...named(pb.filter((row) => !row.retired).slice(10, 15), "live"),
    ...named(pb.filter((row) => row.retired).slice(1, 5), "retired"),
];
if (targets.length !== 20) throw new Error(`picked ${targets.length} targets`);
const erased: unknown[] = [];
for (const workspace of [pa[0]?.workspace as string, pb[0]?.workspace as string]) {
    const wire = await openWire(root, workspace, `h260-erase-${workspace.slice(-2)}`);
    for (const target of targets.filter((row) => row.workspace === workspace)) {
        const operation = { op: "erase_decision", object_id: target.named, operator_id: OPERATOR };
        let answer = await commit(wire, operation, `erase-${target.named}`);
        for (let again = 0; again < 3 && answer?.erase?.state === "pending"; again += 1) {
            await Bun.sleep(1_000);
            answer = await commit(wire, operation, `erase-${target.named}`);
        }
        log(`erase_decision ${target.i}`, { kind: target.kind, ...brief(answer) });
        erased.push({ i: target.i, workspace: target.workspace, named: target.named, kind: target.kind, answer: brief(answer) });
    }
    await wire.close();
}
await stop(root);
const applied = erased.filter((row: any) => row.answer.state?.kind === "available").length;
writeFileSync(join(OUT, "erase-decision.manifest.json"), JSON.stringify({ operator: OPERATOR, erased }));
deliver(root, "erase-decision", "a cp -a copy of out/m1000 started as a root of its own; 20 records' text erased with kernel.commit erase_decision (pa: 4 live, 5 corrected named by the first revision, 2 corrected named by the successor; pb: 5 live, 4 retired), a pending answer repeated under its key up to 3 times; stopped", { erased: erased.length, applied, manifest: join(OUT, "erase-decision.manifest.json") });

start(root);
const projectRoot = realpathSync((projectName === "pa" ? pa : pb)[0]?.workspace as string);
const wire = await openWire(root, projectRoot, `h260-erase-project-${projectName}`);
const answers: unknown[] = [];
for (let again = 0; again < 8; again += 1) {
    const answer = await commit(wire, { op: "erase_project", operator_id: OPERATOR }, `erase-project-${projectName}`, 60_000);
    log("erase_project", brief(answer));
    answers.push(brief(answer));
    if (answer?.erase?.state !== "pending") break;
    await Bun.sleep(2_000);
}
await wire.close();
await stop(root);
writeFileSync(join(OUT, "erase-project.manifest.json"), JSON.stringify({ operator: OPERATOR, project_root: projectRoot, answers }));
deliver(root, "erase-project", `the root of erase-decision started again; workspace ${projectName}'s memory deleted with kernel.commit erase_project, the request repeated under its key while it answered pending (at most 8 sends); stopped`, { project_root: projectRoot, answers, manifest: join(OUT, "erase-project.manifest.json") });
process.exit(0);
