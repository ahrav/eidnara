// Assembles a launcher-only payload directory for a release build of this checkout,
// the way scripts/build-contract-release.ts does for the pinned build (launcher + manifest, no model).
// usage: bun make-payload.ts <checkout> <launcher> <out-dir>
import { chmodSync, copyFileSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";

const [rootDir, launcherSrc, outDir] = process.argv.slice(2);
const lib = await import(join(rootDir, "scripts/build-host-payload.ts"));
const context = lib.loadReleaseContext(rootDir);
const launcher = join(outDir, lib.LAUNCHER_PATH);
mkdirSync(dirname(launcher), { recursive: true });
copyFileSync(launcherSrc, launcher);
chmodSync(launcher, 0o755);
lib.assertLauncherMatchesRelease(launcher, context);
lib.assertLauncherProfile(launcher, "production");
const bytes = readFileSync(launcher);
const manifest = lib.payloadManifest(context, "production", [
    { path: lib.LAUNCHER_PATH, type: "file", size: bytes.length, mode: "755", sha256: lib.sha256Hex(bytes) },
]);
const manifestPath = join(outDir, lib.MANIFEST_FILE_NAME);
writeFileSync(manifestPath, `${lib.canonicalJson(manifest)}\n`);
chmodSync(manifestPath, 0o644);
console.log(lib.payloadManifestDigest(manifest));
