import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

/** What a daemon of `release` leaves under the data root at its start, with the members that one of 29 December 2026 has. */
export function daemonHasRun(root: string, release = "a"): void {
    const copy = join(root, "eidnara/lifecycle/generations", release.repeat(64));
    mkdirSync(copy, { recursive: true });
    const manifest = {
        schema: 1,
        target: "linux-x64-gnu",
        source_payload_manifest_sha256: release,
    };
    writeFileSync(join(copy, "manifest.json"), JSON.stringify(manifest));
}
