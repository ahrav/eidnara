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
 * case with `plugin` and `crate` holds a named difference in place. The plugin reads its own copy of the vectors,
 * and each side checks that the two copies are equal (`crates/portable-gateway/tests/root_parity.rs`), so a change
 * of one copy alone fails on the side whose checks the change runs.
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
    if (base) rmSync(base, { recursive: true, force: true });
});

describe("the gateway's root vectors", () => {
    test("the plugin's copy of the root vectors is the gateway's, byte for byte", () => {
        const plugin = readFileSync(path.join(import.meta.dir, "__fixtures__", "root-parity.json"));
        const gateway = readFileSync(
            path.join(
                import.meta.dir,
                "../../../../../crates/portable-gateway/tests/fixtures/root-parity.json",
            ),
        );
        expect(plugin.equals(gateway)).toBe(true);
    });
    test("the fixture holds its 24 cases", () => {
        expect(fixture.cases.length).toBe(24);
    });
    for (const vector of fixture.cases as Case[]) {
        test(vector.name, () => {
            __resetProjectIdentityForTests();
            __setProjectIdentityTestHooks({
                // `path.join` would fold a parent component of the home directory's spelling too.
                homeDirectory: () =>
                    vector.home === null ? path.join(base, "no-home") : `${base}/${vector.home}`,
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
                // The case compares the plugin's answer alone, so a missing `crate`
                // would pass here: both members must stand.
                expect(vector).toHaveProperty("plugin");
                expect(vector).toHaveProperty("crate");
                expect(typeof vector.why).toBe("string");
                expect(vector.plugin).not.toBe(vector.crate);
                expect(got).toBe(vector.plugin as string | null);
            }
        });
    }
});
