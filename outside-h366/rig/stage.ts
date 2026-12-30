// Stages a contract-style payload (the launcher alone) from a locally built eidnara-host, as
// scripts/build-contract-release.ts does, and prints the digest of its manifest.
// Usage: bun stage.ts <checkout> <built eidnara-host> <top directory of the staged build>
import { chmodSync, copyFileSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import {
    canonicalJson,
    LAUNCHER_PATH,
    loadReleaseContext,
    MANIFEST_FILE_NAME,
    payloadManifest,
    sha256Hex,
} from "/data/tsw/checkout/scripts/build-host-payload";

const [root, built, top] = process.argv.slice(2);
const context = loadReleaseContext(root);
const launcher = join(top, LAUNCHER_PATH);
mkdirSync(dirname(launcher), { recursive: true });
copyFileSync(built, launcher);
const bytes = readFileSync(launcher);
const manifest = payloadManifest(context, "production", [
    { path: LAUNCHER_PATH, type: "file", size: bytes.length, mode: "755", sha256: sha256Hex(bytes) },
]);
const text = canonicalJson(manifest);
writeFileSync(join(top, MANIFEST_FILE_NAME), `${text}\n`);
for (const path of [top, join(top, "payload"), dirname(launcher), launcher]) chmodSync(path, 0o755);
chmodSync(join(top, MANIFEST_FILE_NAME), 0o644);
console.log(sha256Hex(text));
