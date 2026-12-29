import { expect, test } from "bun:test";
import { existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const SRC = join(import.meta.dir, "..");
/** The files whose cleanup removes a directory that their setup hook makes and that starts as "". */
const FILES = [
    "hooks/context/kernel-transport.test.ts",
    "features/context/project-root-parity.test.ts",
];

// A cleanup that resolves an unset directory to "." empties the directory the suite runs in. The
// child therefore runs in a scratch directory, and a file there stands for the package.
test("a setup whose mkdtemp fails leaves the working directory alone", () => {
    const scratch = mkdtempSync(join(tmpdir(), "failed-setup-cleanup-"));
    try {
        const cwd = join(scratch, "package");
        mkdirSync(cwd);
        writeFileSync(join(cwd, "tracked.txt"), "work");
        const preload = join(scratch, "preload.ts");
        const isolation = JSON.stringify(join(SRC, "../test-preload.ts"));
        const missing = JSON.stringify(join(scratch, "missing"));
        writeFileSync(preload, `import ${isolation};\nprocess.env.TMPDIR = ${missing};\n`);

        const child = Bun.spawnSync(
            [process.execPath, "test", "--preload", preload, ...FILES.map((f) => join(SRC, f))],
            { cwd, env: process.env, stdout: "pipe", stderr: "pipe" },
        );

        // Both setups failed; a child that ran nothing would leave the file alone too.
        const output = child.stderr.toString();
        expect(output).toContain("kernel-transport-identity-");
        expect(output).toContain("root-parity-");
        expect(existsSync(join(cwd, "tracked.txt"))).toBe(true);
    } finally {
        rmSync(scratch, { recursive: true, force: true });
    }
}, 60_000);
