import { afterAll, describe, expect, it } from "bun:test";
import {
    closeSync,
    mkdtempSync,
    openSync,
    rmSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { nativeArtifactIdentity, tryLockFile } from "../index";

const claimed = process.env.EIDNARA_SHM_NATIVE_CLAIMED_TARGET === "1";

describe.skipIf(!claimed && nativeArtifactIdentity() === null)(
    "the lock on an open file",
    () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-file-lock-"));
        const file = join(root, "session.jsonl");
        writeFileSync(file, "");
        afterAll(() => rmSync(root, { recursive: true, force: true }));

        // Rejects a shared lock, one that waits, and one of the process in the place of the opening.
        it("is held by one opening at a time, until that is closed", () => {
            const [first, second] = [openSync(file, "r+"), openSync(file, "r+")];
            expect([tryLockFile(first), tryLockFile(first)]).toEqual([true, true]);
            expect(tryLockFile(second)).toBe(false);
            closeSync(first);
            expect(tryLockFile(second)).toBe(true);
            closeSync(second);
        });

        // The plugin locks the directory of a session's file.
        it("is held on a directory as well", () => {
            const [first, second] = [openSync(root, "r"), openSync(root, "r")];
            expect([tryLockFile(first), tryLockFile(second)]).toEqual([true, false]);
            closeSync(first);
            expect(tryLockFile(second)).toBe(true);
            closeSync(second);
        });

        it("refuses what is no open file", () => {
            const closed = openSync(file, "r+");
            closeSync(closed);
            for (const fd of [-1, closed]) expect(() => tryLockFile(fd)).toThrow();
        });

        // Rejects a lock that outlives the process that took it.
        it("ends with a process that is killed", async () => {
            const script = `
            const { openSync } = require("node:fs");
            const { tryLockFile } = await import(${JSON.stringify(join(import.meta.dir, "../index.ts"))});
            console.log(tryLockFile(openSync(${JSON.stringify(file)}, "r+")));
            setInterval(() => {}, 1_000);
        `;
            const other = Bun.spawn([process.execPath, "-e", script], {
                stdout: "pipe",
            });
            try {
                const { value } = await other.stdout.getReader().read();
                expect(new TextDecoder().decode(value).trim()).toBe("true");
                const fd = openSync(file, "r+");
                expect(tryLockFile(fd)).toBe(false);
                other.kill("SIGKILL");
                await other.exited;
                expect(tryLockFile(fd)).toBe(true);
                closeSync(fd);
            } finally {
                other.kill("SIGKILL");
            }
        });
    },
);
