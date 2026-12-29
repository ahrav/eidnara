// Seat h277's prototype for the finding "the hand that lost is told five sentences": the memory tool's refusal for a
// target that a correction replaced names the newest version, from the mechanism that `get` already uses. Applied to
// the scratch copy of the tip; the change is kept as a patch file, in no tree that lands.
import { readFileSync, writeFileSync } from "node:fs";
const file = "/data/tsw/tmp/h277.Cm7obu/src/packages/opencode-plugin/src/tools/eidnara-memory/execute.ts";
let t = readFileSync(file, "utf8");
const swap = (from: string, to: string): void => {
    if (!t.includes(from)) throw new Error(`not found: ${from.slice(0, 70)}`);
    t = t.replace(from, to);
};
swap(
    `export async function executeEidnaraMemory(input: ExecuteEidnaraMemoryArgs): Promise<string> {`,
    `/**
 * A mutation's target that this project's read does not serve can be an earlier version, which a correction replaced
 * since the caller read it, as another session's \`revise\` does. The refusal then names the newest version, as \`get\`
 * does under the same id, where this project's read serves that version. Every other unserved target, and a target
 * that this call's own earlier delivery retired (the read then serves \`writtenId\`), keeps the refusal that follows.
 */
async function refuseEarlierVersions(
    client: KernelClient,
    served: readonly ReadRow[],
    targets: readonly string[],
    writtenId: string | undefined,
    signal?: AbortSignal,
): Promise<void> {
    const have = new Set(served.map((row) => row.object.object_id));
    if (writtenId !== undefined && have.has(writtenId)) return;
    const unserved = targets.filter((id) => !have.has(id));
    if (unserved.length === 0) return;
    const heads = [...(await newestVersions(client, unserved, { signal }))];
    if (heads.length === 0) return;
    const read = await readMemoryRowsChunked(client, [...new Set(heads.map(([, head]) => head))], signal);
    if (!read.ok) return;
    const live = new Set(read.rows.map((row) => row.object.object_id));
    const named = heads.filter(([, head]) => live.has(head));
    if (named.length === 0) return;
    const newest = [...new Set(named.map(([, head]) => head))].join(", ");
    throw new MemoryInputError(
        \`\${named.map(([id, head]) => \`\${id} is an earlier version of \${head}\`).join("; ")}: a correction replaced it since you read it, and nothing was written. Read \${newest} with eidnara_memory get, then act on the newest version.\`,
    );
}

export async function executeEidnaraMemory(input: ExecuteEidnaraMemoryArgs): Promise<string> {`,
);
swap(
    `            throw new MemoryInputError(
                \`memory not found or not visible from this project: \${target}\`,
            );`,
    `            await refuseEarlierVersions(client, read.rows, [target], undefined, signal);
            throw new MemoryInputError(
                \`memory not found or not visible from this project: \${target}\`,
            );`,
);
swap(
    `        const predecessors = requireVisible(read.rows, [target], derivedId("mem", identity, 0));`,
    `        await refuseEarlierVersions(client, read.rows, [target], derivedId("mem", identity, 0), signal);
        const predecessors = requireVisible(read.rows, [target], derivedId("mem", identity, 0));`,
);
swap(
    `    const predecessors = requireVisible(read.rows, targets, derivedId("mem", identity, 0));`,
    `    await refuseEarlierVersions(client, read.rows, targets, derivedId("mem", identity, 0), signal);
    const predecessors = requireVisible(read.rows, targets, derivedId("mem", identity, 0));`,
);
writeFileSync(file, t);
console.log("execute.ts changed");
