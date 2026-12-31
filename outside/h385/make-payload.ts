// Outside seat h385: stages a production-mode payload directory for a plain `cargo build --release`
// launcher of this checkout, the way scripts/build-contract-release.ts stages the contract build
// (one file, the launcher, and its manifest), without the zig cross build and the archive.
// Usage: bun make-payload.ts <checkout> <launcher> <top>
// Prints the digest that `eidnara-host start --payload-manifest-digest` takes.
import { chmodSync, copyFileSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";

const [checkout, source, top] = process.argv.slice(2);
if (checkout === undefined || source === undefined || top === undefined) {
    console.error("usage: bun make-payload.ts <checkout> <launcher> <top>");
    process.exit(2);
}
const lib = await import(join(checkout, "scripts/build-host-payload.ts"));
const context = lib.loadReleaseContext(checkout);
const launcher = join(top, lib.LAUNCHER_PATH);
mkdirSync(dirname(launcher), { recursive: true });
copyFileSync(source, launcher);
chmodSync(launcher, 0o755);
lib.assertLauncherMatchesRelease(launcher, context);
lib.assertLauncherProfile(launcher, "production");
const bytes = readFileSync(launcher);
const manifest = lib.payloadManifest(context, "production", [
    { path: lib.LAUNCHER_PATH, type: "file", size: bytes.length, mode: "755", sha256: lib.sha256Hex(bytes) },
]);
const manifestPath = join(top, lib.MANIFEST_FILE_NAME);
writeFileSync(manifestPath, `${lib.canonicalJson(manifest)}\n`);
chmodSync(manifestPath, 0o644);
console.log(lib.sha256Hex(lib.canonicalJson(manifest)));
