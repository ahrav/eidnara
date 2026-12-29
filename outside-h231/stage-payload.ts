// Seat h231: stage a production-mode payload directory around a release launcher built from this checkout,
// the way scripts/build-contract-release.ts stages the pinned build (launcher alone, no embeddings, no model).
// usage: bun stage-payload.ts <checkout root> <launcher> <out dir>
import { chmodSync, copyFileSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";

const [root, launcherSource, out] = process.argv.slice(2);
if (!root || !launcherSource || !out) throw new Error("usage: <checkout root> <launcher> <out dir>");
const lib = await import(join(root, "scripts/build-host-payload.ts"));
const context = lib.loadReleaseContext(root);
const launcher = join(out, lib.LAUNCHER_PATH);
mkdirSync(dirname(launcher), { recursive: true });
copyFileSync(launcherSource, launcher);
chmodSync(launcher, 0o755);
lib.assertLauncherMatchesRelease(launcher, context);
lib.assertLauncherProfile(launcher, "production");
const bytes = readFileSync(launcher);
const manifest = lib.payloadManifest(context, "production", [
    { path: lib.LAUNCHER_PATH, type: "file", size: bytes.length, mode: "755", sha256: lib.sha256Hex(bytes) },
]);
const text = lib.canonicalJson(manifest);
writeFileSync(join(out, lib.MANIFEST_FILE_NAME), `${text}\n`);
chmodSync(join(out, lib.MANIFEST_FILE_NAME), 0o644);
console.log(lib.sha256Hex(text));
