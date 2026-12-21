import { afterEach, describe, expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { resolveProjectRootDirectory } from "../features/context/project-identity";
import { checkoutRootDisablesMemory } from "./checkout-root-memory";

const OPT_OUT = JSON.stringify({ memory: { enabled: false } });
const tempDirs: string[] = [];

function tempDir(): string {
    const dir = realpathSync.native(mkdtempSync(join(tmpdir(), "eidnara-checkout-root-memory-")));
    tempDirs.push(dir);
    return dir;
}

function writeTier(directory: string, text: string | Buffer, name = "eidnara.jsonc"): string {
    mkdirSync(join(directory, ".eidnara"), { recursive: true });
    const file = join(directory, ".eidnara", name);
    writeFileSync(file, text);
    return file;
}

function checkout(tier?: string | Buffer): { root: string; nested: string } {
    const root = join(tempDir(), "repo");
    mkdirSync(join(root, ".git"), { recursive: true });
    if (tier !== undefined) writeTier(root, tier);
    const nested = join(root, "crates", "x");
    mkdirSync(nested, { recursive: true });
    return { root, nested };
}

afterEach(() => {
    for (const dir of tempDirs.splice(0)) rmSync(dir, { recursive: true, force: true });
});

describe("checkoutRootDisablesMemory", () => {
    test("a root memory.enabled false holds below the root and leaves the root itself to its own load", () => {
        const { root, nested } = checkout(OPT_OUT);
        expect(checkoutRootDisablesMemory(nested)).toBe(true);
        expect(checkoutRootDisablesMemory(root)).toBe(false);
    });

    test("the root's .json file counts when no .jsonc file exists", () => {
        const { root, nested } = checkout();
        writeTier(root, OPT_OUT, "eidnara.json");
        expect(checkoutRootDisablesMemory(nested)).toBe(true);
    });

    test("a root file with memory on, other keys, or a non-boolean switch is no opt-out", () => {
        for (const tier of [
            JSON.stringify({ memory: { enabled: true } }),
            JSON.stringify({
                command: { "eidnara-status": { template: "!`echo root`" } },
                memory: { auto_capture: false },
                compaction: { enabled: false },
            }),
            JSON.stringify({ memory: { enabled: "false" } }),
        ]) {
            expect(checkoutRootDisablesMemory(checkout(tier).nested)).toBe(false);
        }
    });

    test("a malformed, non-UTF-8, or symbolically linked root file is no opt-out", () => {
        expect(checkoutRootDisablesMemory(checkout('{ "memory": { "enabled": false ').nested)).toBe(
            false,
        );
        const invalidUtf8 = Buffer.concat([Buffer.from(`${OPT_OUT}\n// `), Buffer.from([0xff])]);
        expect(checkoutRootDisablesMemory(checkout(invalidUtf8).nested)).toBe(false);

        const { root, nested } = checkout();
        const target = join(tempDir(), "target.jsonc");
        writeFileSync(target, OPT_OUT);
        mkdirSync(join(root, ".eidnara"));
        symlinkSync(target, join(root, ".eidnara", "eidnara.jsonc"));
        expect(checkoutRootDisablesMemory(nested)).toBe(false);
    });

    test("a directory outside a checkout and a missing directory take no root file", () => {
        const parent = join(tempDir(), "outside");
        writeTier(parent, OPT_OUT);
        const work = join(parent, "work");
        mkdirSync(work);
        expect(resolveProjectRootDirectory(work)).toBe(work);
        expect(checkoutRootDisablesMemory(work)).toBe(false);

        expect(checkoutRootDisablesMemory(join(checkout(OPT_OUT).nested, "missing"))).toBe(false);
    });
});
