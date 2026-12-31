// Stages a payload directory in the form of the contract release's pinned build (one launcher and its manifest)
// around a release build of this checkout, with the repository's own manifest functions. Research rig of the
// outside seat h397; prints the payload directory and the manifest digest that `start` takes.
import { chmodSync, copyFileSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { spawnSync } from "node:child_process";

const [checkout, built, top] = process.argv.slice(2);
if (!checkout || !built || !top) {
    console.error("usage: bun stage-payload.ts <checkout> <built eidnara-host> <payload dir to make>");
    process.exit(2);
}
const lib = await import(join(checkout, "scripts/build-host-payload.ts"));
const context = lib.loadReleaseContext(checkout);
const launcher = join(top, lib.LAUNCHER_PATH);
mkdirSync(dirname(launcher), { recursive: true });
copyFileSync(built, launcher);
const stripped = spawnSync("strip", [launcher]);
if (stripped.status !== 0) throw new Error(`strip failed: ${stripped.stderr}`);
lib.assertLauncherMatchesRelease(launcher, context);
lib.assertLauncherProfile(launcher, "production");
const bytes = readFileSync(launcher);
const manifest = lib.payloadManifest(context, "production", [
    { path: lib.LAUNCHER_PATH, type: "file", size: bytes.length, mode: "755", sha256: lib.sha256Hex(bytes) },
]);
writeFileSync(join(top, lib.MANIFEST_FILE_NAME), `${lib.canonicalJson(manifest)}\n`);
for (const path of [top, join(top, "payload"), dirname(launcher), launcher]) chmodSync(path, 0o755);
console.log(JSON.stringify({ payload_dir: top, digest: lib.payloadManifestDigest(manifest), launcher, size: bytes.length }));
