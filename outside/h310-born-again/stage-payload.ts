// Stages a payload directory that holds the launcher and its manifest alone, as the contract release's build does.
// usage: bun stage-payload.ts <checkout> <launcher> <out>
import { chmodSync, copyFileSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";

const [rootDir, built, top] = process.argv.slice(2);
if (rootDir === undefined || built === undefined || top === undefined) {
    throw new Error("usage: stage-payload <checkout> <launcher> <out>");
}
const {
    assertLauncherMatchesRelease,
    assertLauncherProfile,
    canonicalJson,
    LAUNCHER_PATH,
    loadReleaseContext,
    MANIFEST_FILE_NAME,
    payloadManifest,
    sha256Hex,
} = await import(join(rootDir, "scripts/build-host-payload.ts"));

const context = loadReleaseContext(rootDir);
const launcher = join(top, LAUNCHER_PATH);
mkdirSync(dirname(launcher), { recursive: true });
copyFileSync(built, launcher);
chmodSync(launcher, 0o755);
assertLauncherMatchesRelease(launcher, context);
assertLauncherProfile(launcher, "production");
const bytes = readFileSync(launcher);
const manifest = payloadManifest(context, "production", [
    { path: LAUNCHER_PATH, type: "file", size: bytes.length, mode: "755", sha256: sha256Hex(bytes) },
]);
writeFileSync(join(top, MANIFEST_FILE_NAME), `${canonicalJson(manifest)}\n`);
chmodSync(join(top, MANIFEST_FILE_NAME), 0o644);
console.log(top);
