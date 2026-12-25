import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { chmodSync, mkdirSync, mkdtempSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { BootstrapError, stageBootstrap } from "./bootstrap";

// The launcher of an intact package, staged into a directory of the data root that the user cannot write: here a
// directory of the test's own without its write bit, as a read-only volume or a directory another user owns would
// be. The reason of the refusal picks the remedy a user is told, and `native_payload_invalid` tells them to
// reinstall a package that has nothing wrong with it. The user id 0 writes through the mode, so it is left out.
test.skipIf(process.geteuid?.() === 0)(
    "a staging directory that cannot be written is not reported as an invalid payload",
    () => {
        const root = mkdtempSync(path.join(os.tmpdir(), "eidnara-unwritable-staging-"));
        const dest = path.join(root, "host-bootstrap");
        try {
            const bytes = Buffer.from("#!/bin/sh\nexit 0\n");
            const source = path.join(root, "eidnara-host");
            writeFileSync(source, bytes, { mode: 0o755 });
            mkdirSync(dest, { mode: 0o700 });
            chmodSync(dest, 0o500);

            let refusal: unknown;
            try {
                stageBootstrap({
                    sourcePath: source,
                    destDir: dest,
                    expectedSha256: createHash("sha256").update(bytes).digest("hex"),
                    availableBytesOverride: 1n << 40n,
                });
            } catch (error) {
                refusal = error;
            }

            expect(readdirSync(dest)).toEqual([]);
            expect(refusal).toBeInstanceOf(BootstrapError);
            expect((refusal as BootstrapError).reason).not.toBe("native_payload_invalid");
        } finally {
            chmodSync(dest, 0o700);
            rmSync(root, { recursive: true, force: true });
        }
    },
);
