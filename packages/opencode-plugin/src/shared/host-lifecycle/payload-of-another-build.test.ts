import { afterEach, expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { BootstrapError } from "./bootstrap";
import { resolveManagedPayloadDir } from "./owner";

// A payload package beside a parent package of another build: what stands in an install directory after
// `npm install` was given the three parents' tarballs of a rebuild by name, since npm leaves the payload package
// of the first install in place. Every build is at version 0.1.0, so the version checks pass, and the manifest's
// `release_contract_sha256` is the one field that says which release contract the payload was built against. A
// payload built against this checkout's contract carries the digest of `release/host-release.json` with its one
// trailing newline stripped, which is how the launcher and the release tooling take it.

const roots: string[] = [];

afterEach(() => {
    for (const root of roots.splice(0)) rmSync(root, { recursive: true, force: true });
});

function sha256(bytes: Buffer | string): string {
    return createHash("sha256").update(bytes).digest("hex");
}

function thisCheckoutsContractDigest(): string {
    const text = readFileSync(
        join(import.meta.dir, "../../../../../release/host-release.json"),
        "utf8",
    );
    return sha256(text.endsWith("\n") ? text.slice(0, -1) : text);
}

// An install directory whose payload package was built against the release contract of digest `contract`.
function installWithPayloadOf(contract: string): string {
    const root = mkdtempSync(join(tmpdir(), "eidnara-other-build-payload-"));
    roots.push(root);
    const packageDir = join(root, "node_modules", "@eidnara", "host-linux-x64-gnu");
    const launcher = Buffer.from("\x7fELF launcher\n");
    mkdirSync(join(packageDir, "payload", "bin"), { recursive: true, mode: 0o700 });
    writeFileSync(
        join(packageDir, "package.json"),
        JSON.stringify({ name: "@eidnara/host-linux-x64-gnu", version: "0.1.0" }),
    );
    writeFileSync(join(packageDir, "payload", "bin", "eidnara-host"), launcher, { mode: 0o755 });
    const manifest = {
        schema: "eidnara.payload-manifest/v1",
        release: { id: "eidnara-host-release", version: "0.1.0" },
        release_contract_sha256: contract,
        production_inputs_lock_sha256: "2".repeat(64),
        mode: "production",
        package: { name: "@eidnara/host-linux-x64-gnu", version: "0.1.0", target: "linux-x64-gnu" },
        platform_floor: { glibc: "2.34" },
        local_embeddings: "qualified",
        launcher: "payload/bin/eidnara-host",
        files: [
            {
                path: "payload/bin/eidnara-host",
                type: "file",
                size: launcher.length,
                mode: "755",
                sha256: sha256(launcher),
            },
        ],
    };
    writeFileSync(
        join(packageDir, "payload-manifest.json"),
        `${JSON.stringify(manifest, null, 2)}\n`,
    );
    return root;
}

function resolve(root: string): string {
    return resolveManagedPayloadDir({ declaringParentRoot: root, target: "linux-x64-gnu" });
}

test("a payload built against this checkout's release contract resolves", () => {
    const root = installWithPayloadOf(thisCheckoutsContractDigest());
    expect(resolve(root)).toBe(join(root, "node_modules", "@eidnara", "host-linux-x64-gnu"));
});

test("a payload built against another release contract is refused", () => {
    const root = installWithPayloadOf("e".repeat(64));
    let refusal: unknown;
    try {
        resolve(root);
    } catch (error) {
        refusal = error;
    }
    expect(refusal).toBeInstanceOf(BootstrapError);
    expect((refusal as BootstrapError).reason).toBe("native_payload_invalid");
});
