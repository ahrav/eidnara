// h228: assemble a production payload directory around an already built release eidnara-host,
// as scripts/build-contract-release.ts stages one (no archive, no zigbuild).
import { chmodSync, copyFileSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import {
    assertLauncherMatchesRelease,
    assertLauncherProfile,
    canonicalJson,
    LAUNCHER_PATH,
    loadReleaseContext,
    MANIFEST_FILE_NAME,
    payloadManifest,
    sha256Hex,
} from "/data/tsw/checkout/scripts/build-host-payload";

const [rootDir, binary, top] = process.argv.slice(2);
const context = loadReleaseContext(rootDir);
const launcher = join(top, LAUNCHER_PATH);
mkdirSync(dirname(launcher), { recursive: true });
copyFileSync(binary, launcher);
chmodSync(launcher, 0o755);
assertLauncherMatchesRelease(launcher, context);
assertLauncherProfile(launcher, "production");
const bytes = readFileSync(launcher);
const manifest = payloadManifest(context, "production", [
    { path: LAUNCHER_PATH, type: "file", size: bytes.length, mode: "755", sha256: sha256Hex(bytes) },
]);
const manifestPath = join(top, MANIFEST_FILE_NAME);
writeFileSync(manifestPath, `${canonicalJson(manifest)}\n`);
for (const path of [top, join(top, "payload"), dirname(launcher)]) chmodSync(path, 0o755);
chmodSync(manifestPath, 0o644);
console.log(sha256Hex(canonicalJson(manifest)));
