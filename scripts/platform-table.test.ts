import { describe, expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

import { ADDON_TABLE, addonTable, packageDir, PLATFORMS } from "./platform-table";

const ROOT = join(import.meta.dir, "..");
const read = (path: string): string => readFileSync(join(ROOT, path), "utf8");
const json = (path: string) => JSON.parse(read(path));
const LOCK = "release/production-inputs.lock.json";

/** Each way to name a platform: of npm, of the addon, of Rust, and a processor of Node.js's alone in quotes. */
const PLATFORM_NAME =
    /(?:linux|node)-(?:x64|arm64|x86_64|aarch64)|(?:x86_64|aarch64)-unknown|\b[Ll]inux[ -]x64\b|["'`](?:x64|arm64)["'`]|target_arch = "(?:x86_64|aarch64)"/;

/** The files that name a platform beside the table, each with its reason. */
const NAMED: Record<string, string> = {
    "release/host-release.json": "the table",
    [ADDON_TABLE]: "its generated part",
    "release/contract-release.json": "the pinned build of one release, which is one file for one platform",
    "crates/shm-transport/src/lease.rs": "instructions of a processor and not a support of it",
    "crates/eval-core/src/qualification.rs": "the one runner that the evaluator's figures are measured on",
    "packages/cli/src/lib/public-report.ts": "the processors that Node.js documents",
    "packages/opencode-plugin/src/testing/updated-package.ts": "a fixture's machine",
};
/** A package's own files, and those of the Pi that setup fetches, which npm reads. The tests below hold the packages' to the table. */
const isNpms = (path: string): boolean => /^(?:packages\/[^/]+|release\/pi-runner)\/package(?:-lock)?\.json$/.test(path);
/** What proves the product and is no part of it. */
const isTest = (path: string): boolean => /\.test\.tsx?$|^packages\/(?:shm-native|e2e-tests)\/tests\/|^crates\/[^/]+\/(?:tests|testdata)\/|\/__fixtures__\//.test(path);

/** `text` of a Rust file without its test modules, each of which ends at a brace in the first column. */
const withoutTests = (text: string): string =>
    text.replace(/^#\[cfg\((?:test|all\(test\b.*)\)\]\n(?:#\[.*\]\n)*(?:pub(?:\(.*\))? )?mod \w+ \{\n[\s\S]*?^\}$/gm, "");

/** The lines of the product's code, build scripts, install checks, workflows and release files that name a platform outside the table. */
function strays(files: readonly string[], textOf: (path: string) => string): string[] {
    return files
        .filter((path) => /^(?:(?:crates|packages|scripts|release)\/.*\.(?:rs|tsx?|mjs|cjs|js|sh|json|toml)|\.github\/workflows\/.*\.yml)$/.test(path))
        .filter((path) => !(path in NAMED) && !isNpms(path) && !isTest(path) && !path.startsWith("release/harness-closures/"))
        .flatMap((path) => {
            let text = textOf(path);
            if (path.endsWith(".rs")) text = withoutTests(text);
            // What the lock holds below `platforms` is each platform's own.
            if (path === LOCK) text = JSON.stringify({ ...JSON.parse(text), platforms: undefined }, null, 2);
            return text.split("\n").flatMap((line) => (PLATFORM_NAME.test(line) ? [`${path}: ${line.trim()}`] : []));
        });
}

describe("platforms.supported is the one list of platforms", () => {
    const files = spawnSync("git", ["ls-files", "-co", "--exclude-standard"], { cwd: ROOT, encoding: "utf8", maxBuffer: 1 << 26 })
        .stdout.split("\n")
        .filter((path) => path !== "" && existsSync(join(ROOT, path)));

    test("no other file of the product names a platform", () => {
        expect(files.length).toBeGreaterThan(1_000);
        expect(strays(files, read)).toEqual([]);
    });

    test("the search finds each way to write one, also behind a test module, and each named exception is still one", () => {
        for (const line of [
            'process.arch === "x64"',
            'if (target === "linux-arm64-gnu")',
            '"node-linux-x64"',
            '#[cfg(target_arch = "x86_64")]',
            'const T: &str = "aarch64-unknown-linux-gnu";',
            "`linux-x86_64`",
            "// runs on Linux x64 alone",
        ])
            expect(strays(["scripts/new.ts"], () => `const a = 1;\n${line}\n`), line).toHaveLength(1);
        const module = '#[cfg(test)]\nmod tests {\n    const T: &str = "linux-x64-gnu";\n}\n';
        expect(strays(["crates/a/src/lib.rs"], () => module)).toEqual([]);
        expect(strays(["crates/a/src/lib.rs"], () => `${module}const T: &str = "linux-x64-gnu";\n`)).toHaveLength(1);
        expect(strays([LOCK], () => '{"inputs":{"a":"linux-x64"},"platforms":{"linux-x64-gnu":{}}}')).toHaveLength(1);
        for (const path of Object.keys(NAMED)) expect(read(path), path).toMatch(PLATFORM_NAME);
    });

    test("the addon's package ships the table of today", () => {
        expect(read(ADDON_TABLE)).toBe(addonTable());
    });

    test("a row stands for one machine, and its package, its pinned files and README's install are in this repository", () => {
        for (const key of ["target", "package", "native_target", "rust_target"] as const)
            expect(new Set(PLATFORMS.map((row) => row[key])).size, key).toBe(PLATFORMS.length);
        const lock = json(LOCK);
        for (const row of PLATFORMS) {
            expect(row.package).toBe(`@eidnara/host-${row.target}`);
            expect(row.target.startsWith(`${row.os}-${row.cpu}-`), row.target).toBe(true);
            const { name, os, cpu, libc } = json(`${packageDir(row)}/package.json`);
            expect({ name, os, cpu, libc }).toEqual({ name: row.package, os: [row.os], cpu: [row.cpu], libc: [row.libc] });
            const own = lock.platforms[row.target];
            for (const [harness, { version, also_qualified = [] }] of Object.entries<any>(lock.harnesses)) {
                const releases = [version, ...also_qualified.map((also: { version: string }) => also.version)];
                expect(Object.keys(own.closures[harness] ?? {}).sort(), `${row.target} ${harness}`).toEqual(releases.sort());
            }
            expect(json("release/pi-runner/package.json").dependencies[own.node_package]).toBe(lock.harness_runtimes.node);
            expect(read("README.md")).toContain(`"${row.package}": "file:T/eidnara-host-${row.target}-0.1.0.tgz"`);
        }
    });

    test("the packages that a user installs name the payload packages of the rows that say so, and no other", () => {
        const named = PLATFORMS.filter((row) => row.named_by_packages).map((row): [string, unknown] => [row.package, "0.1.0"]);
        const packages = readdirSync(join(ROOT, "packages")).filter((name) => existsSync(join(ROOT, "packages", name, "package.json")));
        const naming = packages.filter((name) => {
            const { dependencies, optionalDependencies, peerDependencies } = json(`packages/${name}/package.json`);
            const optional = Object.entries(optionalDependencies ?? {}).filter(([key]) => key.startsWith("@eidnara/host-"));
            expect(Object.keys({ ...dependencies, ...peerDependencies }).filter((key) => key.startsWith("@eidnara/host-")), name).toEqual([]);
            if (optional.length > 0) expect(optional, name).toEqual(named);
            return optional.length > 0;
        });
        expect(naming.sort()).toEqual(["cli", "opencode-plugin", "pi-plugin", "shm-native"]);
    });
});
