// Outside seat h459: stages a payload directory for an `eidnara-host` built from the checkout by
// `cargo build --release -p daemon --bin eidnara-host --locked`, the way `scripts/build-contract-release.ts` stages the
// pinned build's (one file, the launcher, and its manifest), with the repository's own functions. The README names no
// such step: its one road to a payload directory is Install, whose `bun run inputs:fetch` asks huggingface.co.
//
// usage: bun stage.ts <checkout> <built eidnara-host> <out directory>
import { chmodSync, copyFileSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";

const [checkout, built, out] = process.argv.slice(2);
if (!checkout || !built || !out) {
    console.error("usage: bun stage.ts <checkout> <built eidnara-host> <out directory>");
    process.exit(2);
}
const payload = await import(join(checkout, "scripts/build-host-payload.ts"));
const context = payload.loadReleaseContext(checkout);
const launcher = join(out, payload.LAUNCHER_PATH);
mkdirSync(dirname(launcher), { recursive: true });
copyFileSync(built, launcher);
chmodSync(launcher, 0o755);
payload.assertLauncherMatchesRelease(launcher, context);
payload.assertLauncherProfile(launcher, "production");
const bytes = readFileSync(launcher);
const manifest = payload.payloadManifest(context, "production", [
    { path: payload.LAUNCHER_PATH, type: "file", size: bytes.length, mode: "755", sha256: payload.sha256Hex(bytes) },
]);
writeFileSync(join(out, payload.MANIFEST_FILE_NAME), `${payload.canonicalJson(manifest)}\n`);
console.log(payload.payloadManifestDigest(manifest));
