// A timing by the outside seat h456: the digest of one file read whole, as the command's `binaryDigest` reads it,
// and read in blocks of 1 MiB into one buffer. Eight repetitions of each, in turn, in one process.
import { createHash } from "node:crypto";
import { closeSync, openSync, readFileSync, readSync } from "node:fs";
const path = process.argv[2] as string;
const whole = () => createHash("sha256").update(readFileSync(path)).digest("hex");
const block = Buffer.allocUnsafe(1 << 20);
function streamed(): string {
    const hash = createHash("sha256");
    const file = openSync(path, "r");
    try {
        for (let read = readSync(file, block); read > 0; read = readSync(file, block))
            hash.update(read === block.length ? block : block.subarray(0, read));
    } finally {
        closeSync(file);
    }
    return hash.digest("hex");
}
const times: Record<string, number[]> = { whole: [], streamed: [] };
const digests = new Set<string>();
for (let round = 0; round < 8; round++)
    for (const [name, digest] of [["whole", whole], ["streamed", streamed]] as const) {
        const began = performance.now();
        digests.add(digest());
        times[name]?.push(Math.round(performance.now() - began));
    }
for (const [name, of] of Object.entries(times)) {
    const sorted = [...of].sort((a, b) => a - b);
    console.log(name, "median", ((sorted[3] as number) + (sorted[4] as number)) / 2, "min", sorted[0], "max", sorted[7], "all", of.join(" "));
}
console.log("digests equal:", digests.size === 1, "rss MB:", Math.round(process.memoryUsage().rss / 1e6));
