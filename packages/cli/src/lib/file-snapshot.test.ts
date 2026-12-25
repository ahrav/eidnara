import { afterEach, describe, expect, it } from "bun:test";
import {
    chmodSync,
    existsSync,
    lstatSync,
    mkdirSync,
    mkdtempSync,
    readFileSync,
    readlinkSync,
    rmSync,
    symlinkSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { trackFiles } from "./file-snapshot";

const roots: string[] = [];
afterEach(() => {
    for (const root of roots.splice(0)) {
        try {
            chmodSync(root, 0o755);
        } catch {}
        rmSync(root, { recursive: true, force: true });
    }
});

function tempRoot(): string {
    const root = mkdtempSync(join(tmpdir(), "eidnara-file-snapshot-"));
    roots.push(root);
    return root;
}

describe("the files that setup writes", () => {
    it("restores modified content and removes files that did not exist", () => {
        const root = tempRoot();
        const existing = join(root, "a.jsonc");
        const created = join(root, "nested", "b.jsonc");
        writeFileSync(existing, "original\n");

        const files = trackFiles([existing, created, existing]);
        files.run(() => writeFileSync(existing, "changed\n"));
        files.run(() => {
            writeFileSync(existing, "changed again\n");
            mkdirSync(join(root, "nested"));
            writeFileSync(created, "new\n");
        });

        files.undo();
        expect(readFileSync(existing, "utf-8")).toBe("original\n");
        expect(existsSync(created)).toBe(false);
    });

    it.if(process.platform !== "win32")(
        "keeps a dangling symlink and removes the target a write created through it",
        () => {
            const root = tempRoot();
            const target = join(root, "dotfiles", "eidnara.jsonc");
            const link = join(root, "eidnara.jsonc");
            symlinkSync(target, link);
            expect(existsSync(link)).toBe(false);

            const files = trackFiles([link]);
            files.run(() => {
                mkdirSync(join(root, "dotfiles"));
                writeFileSync(target, "{}\n");
            });
            expect(readFileSync(link, "utf-8")).toBe("{}\n");

            files.undo();
            expect(lstatSync(link).isSymbolicLink()).toBe(true);
            expect(readlinkSync(link)).toBe(target);
            expect(existsSync(target)).toBe(false);
        },
    );

    it.if(process.platform !== "win32")(
        "writes a restored value through a resolving symlink",
        () => {
            const root = tempRoot();
            const target = join(root, "real.jsonc");
            const link = join(root, "link.jsonc");
            writeFileSync(target, "before\n");
            symlinkSync(target, link);

            const files = trackFiles([link]);
            files.run(() => writeFileSync(link, "after\n"));
            files.undo();
            expect(lstatSync(link).isSymbolicLink()).toBe(true);
            expect(readFileSync(target, "utf-8")).toBe("before\n");
        },
    );

    it.if(process.platform !== "win32" && process.getuid?.() !== 0)(
        "refuses an existing file it cannot read, which it could not put back",
        () => {
            const root = tempRoot();
            const locked = join(root, "locked.json");
            writeFileSync(locked, "{}\n");
            chmodSync(locked, 0o000);
            try {
                expect(() => trackFiles([locked])).toThrow(`Cannot read ${locked}`);
            } finally {
                chmodSync(locked, 0o644);
            }
        },
    );

    it("restores a file that a step deleted with its directory", () => {
        const root = tempRoot();
        const path = join(root, "sub", "c.json");
        mkdirSync(join(root, "sub"));
        writeFileSync(path, "{}\n");
        const files = trackFiles([path]);
        files.run(() => rmSync(join(root, "sub"), { recursive: true }));

        files.undo();
        expect(readFileSync(path, "utf-8")).toBe("{}\n");
    });

    it("takes back what a step wrote ahead of its failure, and throws that failure", () => {
        const path = join(tempRoot(), "a.jsonc");
        writeFileSync(path, "original\n");
        const files = trackFiles([path]);
        expect(() =>
            files.run(() => {
                writeFileSync(path, "changed\n");
                throw new Error("half way");
            }),
        ).toThrow("half way");

        files.undo();
        expect(readFileSync(path, "utf-8")).toBe("original\n");
    });

    it("leaves what another program has saved, and names it where setup had written the file", () => {
        const root = tempRoot();
        const [untouched, made, edited, between] = ["a", "b", "c", "d"].map((name) =>
            join(root, name),
        ) as [string, string, string, string];
        for (const path of [untouched, edited, between]) writeFileSync(path, "original\n");
        const files = trackFiles([untouched, made, edited, between]);
        files.run(() => {
            for (const path of [made, edited, between]) writeFileSync(path, "setup\n");
        });
        for (const path of [untouched, made, edited, between]) writeFileSync(path, "theirs\n");
        // This write is made from the text that the other program saved.
        files.run(() => writeFileSync(between, "theirs and setup\n"));

        expect(() => files.undo()).toThrow(
            `Changed after setup wrote it, so left as it is: ${edited}, ${made}`,
        );
        for (const path of [untouched, made, edited, between])
            expect(readFileSync(path, "utf-8")).toBe("theirs\n");
    });

    it.if(process.platform !== "win32" && process.getuid?.() !== 0)(
        "keeps restoring after one path fails and names the failures",
        () => {
            const root = tempRoot();
            const locked = join(root, "locked", "d.json");
            const free = join(root, "e.json");
            mkdirSync(join(root, "locked"));
            writeFileSync(locked, "keep\n");
            writeFileSync(free, "keep\n");
            const files = trackFiles([free, locked]);
            files.run(() => {
                writeFileSync(locked, "changed\n");
                writeFileSync(free, "changed\n");
            });
            chmodSync(join(root, "locked"), 0o555);

            try {
                expect(() => files.undo()).toThrow(`Could not restore: ${locked}`);
            } finally {
                chmodSync(join(root, "locked"), 0o755);
            }
            expect(readFileSync(free, "utf-8")).toBe("keep\n");
        },
    );
});
