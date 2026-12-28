import { afterEach, describe, expect, it } from "bun:test";
import {
    chmodSync,
    existsSync,
    lstatSync,
    mkdirSync,
    mkdtempSync,
    readFileSync,
    readlinkSync,
    realpathSync,
    renameSync,
    rmSync,
    symlinkSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { trackFiles, type WrittenFiles, writeOverRead } from "./file-snapshot";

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
    const root = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-file-snapshot-")));
    roots.push(root);
    return root;
}

type Texts = [path: string, text: string][];

/** A step of the conflict repair: `run` sees what it wrote by a look ahead of it and one behind it. */
function writeByLooks(files: WrittenFiles, texts: Texts, failure?: Error): void {
    files.run(() => {
        for (const [path, text] of texts) {
            mkdirSync(dirname(path), { recursive: true });
            writeFileSync(path, text);
        }
        if (failure) throw failure;
    });
}

/** Setup's own writers: each hands over what it wrote. */
function writeByRecord(files: WrittenFiles, texts: Texts, failure?: Error): void {
    for (const [path, text] of texts) {
        const read = existsSync(path) ? readFileSync(path, "utf-8") : null;
        files.record(writeOverRead(path, read, text));
    }
    if (failure) throw failure;
}

describe.each([
    ["the looks around a step", writeByLooks],
    ["the records of its writes", writeByRecord],
])("the files that setup writes, by %s", (_form, write) => {
    it("restores modified content and removes files that did not exist", () => {
        const root = tempRoot();
        const existing = join(root, "a.jsonc");
        const created = join(root, "nested", "b.jsonc");
        writeFileSync(existing, "original\n");

        const files = trackFiles([existing, created, existing]);
        write(files, [[existing, "changed\n"]]);
        write(files, [
            [existing, "changed again\n"],
            [created, "new\n"],
        ]);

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
            mkdirSync(join(root, "dotfiles"));
            write(files, [[link, "{}\n"]]);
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
            write(files, [[link, "after\n"]]);
            files.undo();
            expect(lstatSync(link).isSymbolicLink()).toBe(true);
            expect(readFileSync(target, "utf-8")).toBe("before\n");
        },
    );

    it("takes back what a step wrote ahead of its failure, and throws that failure", () => {
        const path = join(tempRoot(), "a.jsonc");
        writeFileSync(path, "original\n");
        const files = trackFiles([path]);
        expect(() => write(files, [[path, "changed\n"]], new Error("half way"))).toThrow(
            "half way",
        );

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
        write(
            files,
            [made, edited, between].map((path) => [path, "setup\n"]),
        );
        for (const path of [untouched, made, edited, between]) writeFileSync(path, "theirs\n");
        // This write is made from the text that the other program saved.
        write(files, [[between, "theirs and setup\n"]]);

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
            write(files, [
                [locked, "changed\n"],
                [free, "changed\n"],
            ]);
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

describe("the files that setup tracks", () => {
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

    it("the_rollback_takes_back_only_what_setup_wrote", () => {
        const root = tempRoot();
        const [behind, between] = [join(root, "behind"), join(root, "between")];
        for (const path of [behind, between]) writeFileSync(path, "original\n");
        const files = trackFiles([behind, between]);

        const write = writeOverRead(behind, "original\n", "original\nsetup\n");
        writeFileSync(behind, "saved behind the write\n");
        files.record(write);
        expect(() => {
            const read = readFileSync(between, "utf-8");
            writeFileSync(between, "saved between\n");
            files.record(writeOverRead(between, read, `${read}setup\n`));
        }).toThrow(`${between} changed while setup was running`);

        expect(() => files.undo()).toThrow(
            new Error(`Changed after setup wrote it, so left as it is: ${behind}`),
        );
        expect(readFileSync(behind, "utf-8")).toBe("saved behind the write\n");
        expect(readFileSync(between, "utf-8")).toBe("saved between\n");
    });

    it.if(process.platform !== "win32")(
        "has one record of a file with two names, whichever way setup wrote it",
        () => {
            const root = tempRoot();
            mkdirSync(join(root, "dotfiles"));
            symlinkSync(join(root, "dotfiles"), join(root, "config"));
            const path = join(root, "config", "a.jsonc");
            writeFileSync(path, "original\n");
            const files = trackFiles([path, join(root, "dotfiles", "a.jsonc")]);
            writeByRecord(files, [[path, "setup\n"]]);
            writeByLooks(files, [[path, "setup and the repair\n"]]);
            writeFileSync(path, "theirs\n");

            expect(() => files.undo()).toThrow(
                new Error(`Changed after setup wrote it, so left as it is: ${path}`),
            );
            writeFileSync(path, "setup and the repair\n");
            files.undo();
            expect(readFileSync(path, "utf-8")).toBe("original\n");
        },
    );

    it.if(process.platform !== "win32")(
        "has one record of a missing file with two names, and removes that file",
        () => {
            const root = tempRoot();
            mkdirSync(join(root, "dotfiles"));
            symlinkSync(join(root, "dotfiles"), join(root, "config"));
            const path = join(root, "config", "new", "a.jsonc");
            const files = trackFiles([path, join(root, "dotfiles", "new", "a.jsonc")]);
            writeByRecord(files, [[path, "setup\n"]]);
            writeByLooks(files, [[path, "setup and the repair\n"]]);

            files.undo();
            expect(existsSync(path)).toBe(false);
        },
    );

    it.if(process.platform !== "win32")(
        "takes a file that it made out of the directory where it made it, though a link leads elsewhere since",
        () => {
            const root = tempRoot();
            for (const profile of ["mine", "other"]) mkdirSync(join(root, profile));
            const link = join(root, "config");
            symlinkSync(join(root, "mine"), link);
            const files = trackFiles([join(link, "a.jsonc")]);
            writeByRecord(files, [[join(link, "a.jsonc"), "setup\n"]]);
            writeFileSync(join(root, "other", "a.jsonc"), "setup\n");
            rmSync(link);
            symlinkSync(join(root, "other"), link);

            files.undo();
            expect(existsSync(join(root, "mine", "a.jsonc"))).toBe(false);
            expect(readFileSync(join(root, "other", "a.jsonc"), "utf-8")).toBe("setup\n");
        },
    );

    it.if(process.platform !== "win32")(
        "leaves a link that took the place of its file, also where it leads to the same text",
        () => {
            const root = tempRoot();
            const [path, other] = [join(root, "a.jsonc"), join(root, "other.jsonc")];
            writeFileSync(path, "original\n");
            const files = trackFiles([path]);
            writeByRecord(files, [[path, "setup\n"]]);
            renameSync(path, other);
            symlinkSync(other, path);

            expect(() => files.undo()).toThrow(
                new Error(`Changed after setup wrote it, so left as it is: ${path}`),
            );
            expect(readFileSync(other, "utf-8")).toBe("setup\n");
        },
    );

    it("counts a file that it made and that is gone already as taken back", () => {
        const root = tempRoot();
        const [deleted, repaired] = [join(root, "a.jsonc"), join(root, "b.jsonc")];
        const files = trackFiles([deleted, repaired]);
        writeByRecord(files, [
            [deleted, "setup\n"],
            [repaired, "setup\n"],
        ]);
        rmSync(deleted);
        files.run(() => rmSync(repaired));
        expect(() => files.undo()).not.toThrow();
    });

    it.if(process.platform !== "win32")(
        "refuses in the words of its caller where the path cannot be looked at any more",
        () => {
            const root = tempRoot();
            const [inside, cycle] = [join(root, "sub", "a.jsonc"), join(root, "b.jsonc")];
            writeFileSync(join(root, "sub"), "a file where the directory was\n");
            symlinkSync(cycle, cycle);
            for (const path of [inside, cycle]) {
                expect(() => writeOverRead(path, null, "setup\n")).toThrow(
                    new Error(
                        `${path} changed while setup was running, so setup wrote nothing there and that edit is kept. Run \`eidnara setup\` again.`,
                    ),
                );
            }
        },
    );

    it("refuses bytes that the writers could not read", () => {
        const path = join(tempRoot(), "a.jsonc");
        writeFileSync(path, Buffer.from([0x7b, 0x7d, 0xff]));
        expect(() => trackFiles([path])).toThrow(`Cannot read ${path}`);
    });

    it.if(process.platform !== "win32" && process.getuid?.() !== 0)(
        "refuses a link to a file that it cannot look at",
        () => {
            const root = tempRoot();
            const closed = join(root, "closed");
            mkdirSync(closed);
            writeFileSync(join(closed, "a.jsonc"), "{}\n");
            symlinkSync(join(closed, "a.jsonc"), join(root, "a.jsonc"));
            chmodSync(closed, 0o000);
            try {
                expect(() => trackFiles([join(root, "a.jsonc")])).toThrow("Cannot read ");
            } finally {
                chmodSync(closed, 0o755);
            }
        },
    );
});
