import { afterEach, beforeEach, describe, expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";

import {
    readmeInstall,
    scanPredecessorTokens,
    showsGroupWritableHome,
} from "./smoke-tarball-install";
import { PLATFORMS } from "./platform-table";

const TOKENIZER = "host-linux-x64-gnu/package/payload/model/x/tokenizer.json";
// `TOKEN` is split so this source file passes the CI `Predecessor tokens` gate.
const TOKEN = ["m", "c"].join("");
const VOCABULARY = `{"model": {"vocab": {"Ġ${TOKEN}": 3044, "${TOKEN.toUpperCase()}": 7722}}}\n`;

function sha256(text: string): string {
    return createHash("sha256").update(text).digest("hex");
}

describe("README's install", () => {
    const readme = readFileSync(join(import.meta.dir, "..", "README.md"), "utf8");

    test("names the four packages and each platform's own by the directory that takes the place of T, and keeps npm from its registry for them", () => {
        const { dependencies, optionalDependencies, overrides } = JSON.parse(readmeInstall(readme, "/packs").manifest);
        const payloads = PLATFORMS.map((row) => row.package);
        expect(Object.keys(optionalDependencies)).toEqual(payloads);
        expect(Object.keys(overrides)).toEqual(["@eidnara/shm-native", ...payloads]);
        for (const [name, path] of Object.entries({ ...dependencies, ...optionalDependencies, ...overrides }))
            expect(path).toBe(`file:/packs/${name.slice(1).replace("/", "-")}-0.1.0.tgz`);
    });

    test("takes one package.json and one command, from its own section alone", () => {
        const block = '```bash\nnpm install\nexport PATH="$PATH:$PWD/node_modules/.bin"\n```\n';
        const elsewhere = `# Title\n\n## Before\n\n${block}\n${readme}`;
        expect(readmeInstall(elsewhere, "/packs")).toEqual(readmeInstall(readme, "/packs"));
        const twice = readme.replace("\n## Install\n", `\n## Install\n\n${block}`);
        expect(() => readmeInstall(twice, "/packs")).toThrow("shows 2 of: an install command");
        expect(() => readmeInstall("npm install\n", "/packs")).toThrow("shows 0 of");
    });
});

describe("the account of the case of a home that the group may write", () => {
    test("shows the case where its group is a private one, and fails on GitHub alone where not", () => {
        const runner = { uid: 1001, gid: 1001, group: 1001 };
        for (const onGitHub of [true, false])
            expect(showsGroupWritableHome(runner, onGitHub)).toBe(true);
        for (const ids of [
            { ...runner, gid: 121 },
            { ...runner, group: 121 },
            { uid: 0, gid: 0, group: 0 },
        ]) {
            expect(showsGroupWritableHome(ids, false)).toBe(false);
            expect(() => showsGroupWritableHome(ids, true)).toThrow(
                `uid ${ids.uid}, gid ${ids.gid}, its group ${ids.group}`,
            );
        }
    });
});

describe("predecessor-token scan", () => {
    let root: string;

    beforeEach(() => {
        root = mkdtempSync(join(tmpdir(), "eidnara-token-scan-"));
    });

    afterEach(() => {
        rmSync(root, { recursive: true, force: true });
    });

    function write(rel: string, text: string): void {
        mkdirSync(dirname(join(root, rel)), { recursive: true });
        writeFileSync(join(root, rel), text);
    }

    test("a locked third-party input at its locked bytes is not scanned", () => {
        write(TOKENIZER, VOCABULARY);
        expect(scanPredecessorTokens(root, new Map([[TOKENIZER, sha256(VOCABULARY)]]))).toEqual([]);
    });

    test("bytes at a locked path that differ from the lock are scanned", () => {
        write(TOKENIZER, VOCABULARY);
        const hits = scanPredecessorTokens(root, new Map([[TOKENIZER, "0".repeat(64)]]));
        expect(hits.length).toBeGreaterThan(0);
        expect(hits[0]).toStartWith(`${TOKENIZER}:1:`);
    });

    test("project-authored files are scanned", () => {
        write(TOKENIZER, VOCABULARY);
        write("cli/package/dist/index.js", `// ${TOKEN} bridge\n`);
        expect(scanPredecessorTokens(root, new Map([[TOKENIZER, sha256(VOCABULARY)]]))).toEqual([
            `cli/package/dist/index.js:1: // ${TOKEN} bridge`,
        ]);
    });
});
