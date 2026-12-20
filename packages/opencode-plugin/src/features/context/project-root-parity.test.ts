import { afterAll, beforeAll, describe, expect, test } from "bun:test";
import {
    existsSync,
    mkdirSync,
    mkdtempSync,
    readFileSync,
    realpathSync,
    rmSync,
    symlinkSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import fixture from "./__fixtures__/root-parity.json";
import {
    __resetProjectIdentityForTests,
    __setProjectIdentityTestHooks,
    resolveProjectIdentityForSession,
    resolveProjectRootDirectory,
} from "./project-identity";

/**
 * The plugin's side of the root vectors that the portable gateway's `mapped_root` runs too
 * (`crates/portable-gateway/src/identity.rs`). A case with `root` holds the plugin and the gateway together; a
 * case with `plugin` and `crate` holds a named difference in place. The vectors stand in two identical copies, this
 * package's under `__fixtures__` and the gateway crate's under `tests/fixtures`, so a change of either selects the
 * tests of its own side; each side's test holds the two equal.
 */

interface Case {
    name: string;
    directory: string;
    home: string | null;
    root?: string | null;
    plugin?: string | null;
    crate?: string | null;
    why?: string;
}

let base = "";

beforeAll(() => {
    base = realpathSync(mkdtempSync(path.join(tmpdir(), "root-parity-")));
    // A `.git` above the tree would be the root of every case that expects none.
    for (let above = base; above !== path.dirname(above); above = path.dirname(above)) {
        expect(existsSync(path.join(above, ".git"))).toBe(false);
    }
    for (const entry of fixture.tree as Array<{
        dir?: string;
        file?: string;
        link?: string;
        to?: string;
    }>) {
        if (entry.dir !== undefined) mkdirSync(path.join(base, entry.dir), { recursive: true });
        if (entry.file !== undefined)
            writeFileSync(path.join(base, entry.file), "gitdir: elsewhere\n");
        if (entry.link !== undefined) symlinkSync(entry.to as string, path.join(base, entry.link));
    }
});

afterAll(() => {
    __resetProjectIdentityForTests();
    __setProjectIdentityTestHooks({});
    rmSync(base, { recursive: true, force: true });
});

describe("the gateway's root vectors", () => {
    test("the plugin's copy of the vectors equals the gateway crate's", () => {
        const copy = (relative: string) =>
            readFileSync(path.join(import.meta.dir, relative), "utf-8");
        expect(copy("__fixtures__/root-parity.json")).toBe(
            copy("../../../../../crates/portable-gateway/tests/fixtures/root-parity.json"),
        );
    });
    test("the fixture holds its 21 cases", () => {
        expect(fixture.cases.length).toBe(21);
    });
    for (const vector of fixture.cases as Case[]) {
        test(vector.name, () => {
            __resetProjectIdentityForTests();
            __setProjectIdentityTestHooks({
                homeDirectory: () =>
                    vector.home === null
                        ? path.join(base, "no-home")
                        : path.join(base, vector.home),
                // Git answers one root commit, so no case starts a process.
                execFileSync: (() => "0123456789abcdef0123456789abcdef01234567\n") as never,
            });
            // `path.join` would fold a parent component, so the spelling is joined by hand.
            const directory = `${base}/${vector.directory}`;
            const binds = resolveProjectIdentityForSession(directory, false) !== undefined;
            const got = binds ? path.relative(base, resolveProjectRootDirectory(directory)) : null;
            if ("root" in vector) {
                expect(vector.plugin).toBeUndefined();
                expect(vector.crate).toBeUndefined();
                expect(got).toBe(vector.root as string | null);
            } else {
                expect(typeof vector.why).toBe("string");
                expect(vector.plugin).not.toBe(vector.crate);
                expect(got).toBe(vector.plugin as string | null);
            }
        });
    }
});
