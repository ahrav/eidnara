import { describe, expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

import { BUILD_FILE } from "./build-contract-release";
import { lockedInputs } from "./host-inputs";
import { ADDON_SOURCE, addonTable, CONTRACT, contractLists, packageDir, PLATFORMS } from "./platform-table";

const ROOT = join(import.meta.dir, "..");
const read = (path: string): string => readFileSync(join(ROOT, path), "utf8");
const json = (path: string) => JSON.parse(read(path));
const LOCK = "release/production-inputs.lock.json";

/** Each way to name a platform: of npm, of the addon, of Rust, and a processor of Node.js's alone in quotes. */
const PLATFORM_NAME =
    /(?:[Ll]inux|node)-(?:x64|arm64|x86_64|aarch64)|(?:x86_64|aarch64)-unknown|\b[Ll]inux[ -]x64\b|["'`](?:x64|arm64)["'`]|target_arch = "(?:x86_64|aarch64)"/;

/** The files that name a platform beside the table, each with its reason. */
const NAMED: Record<string, string> = {
    [CONTRACT]: "the table",
    ".github/workflows/ci.yml": "the directory of the payload that the hosted runners build, which are x64",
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

/** The lines of the product's code, build scripts, install checks and release files that name a platform outside the table. */
function strays(files: readonly string[], textOf: (path: string) => string): string[] {
    return files
        .filter((path) => /^(?:\.github|crates|packages|scripts|release)\/.*\.(?:rs|tsx?|mjs|cjs|js|sh|json|toml|ya?ml)$/.test(path))
        .filter((path) => !(path in NAMED) && !isNpms(path) && !isTest(path) && !path.startsWith("release/harness-closures/"))
        .flatMap((path) => {
            let text = textOf(path);
            if (path.endsWith(".rs")) text = withoutTests(text);
            if (path === ADDON_SOURCE) text = text.replace(addonTable(), "");
            // What the lock holds below `platforms` is each platform's own.
            if (path === LOCK) text = JSON.stringify({ ...JSON.parse(text), platforms: undefined }, null, 2);
            return text.split("\n").flatMap((line) => (PLATFORM_NAME.test(line) ? [`${path}: ${line.trim()}`] : []));
        });
}

describe("platforms.supported is the one list of platforms", () => {
    // Names come as they are and not quoted, and from this checkout's own index.
    const env = { PATH: process.env.PATH };
    const files = spawnSync("git", ["ls-files", "-z"], { cwd: ROOT, env, encoding: "utf8", maxBuffer: 1 << 26 })
        .stdout.split("\0")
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
            "test $(uname -s)-$(uname -m) = Linux-aarch64",
            "// runs on Linux x64 alone",
        ])
            expect(strays(["scripts/new.ts"], () => `const a = 1;\n${line}\n`), line).toHaveLength(1);
        const module = '#[cfg(test)]\nmod tests {\n    const T: &str = "linux-x64-gnu";\n}\n';
        expect(strays(["crates/a/src/lib.rs"], () => module)).toEqual([]);
        expect(strays(["crates/a/src/lib.rs"], () => `${module}const T: &str = "linux-x64-gnu";\n`)).toHaveLength(1);
        expect(strays([LOCK], () => '{"inputs":{"a":"linux-x64"},"platforms":{"linux-x64-gnu":{}}}')).toHaveLength(1);
        for (const path of Object.keys(NAMED)) expect(read(path), path).toMatch(PLATFORM_NAME);
    });

    test("what is written from the table is that of today: the addon's part and the contract's two lists", () => {
        const { packages, model_lane } = json(CONTRACT);
        expect({ payloads: packages.payloads, embeddings: model_lane.platforms }).toEqual(contractLists());
        expect(packages.payloads).toContain("@eidnara/host-linux-x64-gnu");
        expect(model_lane.platforms).toContain("linux-x64-gnu");
        expect(read(ADDON_SOURCE)).toContain(`\n${addonTable()}`);
    });

    test("a row stands for one machine, and its package, its pinned files and README's install are in this repository", () => {
        for (const key of ["target", "package", "native_target", "rust_target"] as const)
            expect(new Set(PLATFORMS.map((row) => row[key])).size, key).toBe(PLATFORMS.length);
        const lock = json(LOCK);
        for (const row of PLATFORMS) {
            expect(row.package).toBe(`@eidnara/host-${row.target}`);
            expect(row.target.startsWith(`${row.os}-${row.cpu}`), row.target).toBe(true);
            const { name, os, cpu, libc } = json(`${packageDir(row)}/package.json`);
            expect({ name, os, cpu, libc }).toEqual({ name: row.package, os: [row.os], cpu: [row.cpu], libc: [row.libc] });
            const own = lock.platforms[row.target];
            // The one input that is a program of the platform. Without it a payload builds whole and embeds nothing.
            expect(Object.keys(own.inputs), row.target).toEqual(["ort_runtime"]);
            for (const [harness, { version, also_qualified = [] }] of Object.entries<any>(lock.harnesses)) {
                const releases = [version, ...also_qualified.map((also: { version: string }) => also.version)];
                expect(Object.keys(own.closures[harness] ?? {}).sort(), `${row.target} ${harness}`).toEqual(releases.sort());
            }
            expect(json("release/pi-runner/package.json").dependencies[own.node_package]).toBe(lock.harness_runtimes.node);
            expect(read("README.md")).toContain(`"${row.package}": "file:T/eidnara-host-${row.target}-0.1.0.tgz"`);
        }
    });

    test("the packages that a user installs name the payload packages of the rows that say so, and no other", () => {
        const named = Object.fromEntries(PLATFORMS.filter((row) => row.named_by_packages).map((row) => [row.package, "0.1.0"]));
        const packages = readdirSync(join(ROOT, "packages")).filter((name) => existsSync(join(ROOT, "packages", name, "package.json")));
        const naming = packages.filter((name) => {
            const { dependencies, optionalDependencies, peerDependencies } = json(`packages/${name}/package.json`);
            const payloads = Object.entries(optionalDependencies ?? {}).filter(([key]) => key.startsWith("@eidnara/host-"));
            expect(Object.keys({ ...dependencies, ...peerDependencies }).filter((key) => key.startsWith("@eidnara/host-")), name).toEqual([]);
            if (payloads.length > 0) expect(Object.fromEntries(payloads), name).toEqual(named);
            return payloads.length > 0;
        });
        expect(naming.sort()).toEqual(["cli", "opencode-plugin", "pi-plugin", "shm-native"]);
    });
});

// Rejects a look at the C library ahead of the first use of the table, and a build that goes on without an answer to it.
test("where the machine cannot name its C library, the scripts read the table, the lock and the pinned build, and build no payload", () => {
    const code = `
        const reports = [() => { throw new Error("no report at this moment"); }, () => ({ header: {} })];
        process.report.getReport = reports[0];
        const { BUILD_FILE } = await import("./build-contract-release");
        const { buildPayload, loadReleaseContext, validatePayloadPackageDir } = await import("./build-host-payload");
        validatePayloadPackageDir("..");
        const read = [BUILD_FILE, loadReleaseContext("..").inputs.length];
        const refused = [];
        for (const report of reports) {
            process.report.getReport = report;
            refused.push(await buildPayload("..", "development", { outDir: "/dev/null/none" }).then(() => "built", String));
        }
        console.log(JSON.stringify([read, refused]));`;
    const ran = spawnSync(process.execPath, ["-e", code], { cwd: import.meta.dir, encoding: "utf8" });
    const [read, refused] = JSON.parse(ran.stdout || JSON.stringify([ran.stderr]));
    expect(read).toEqual([BUILD_FILE, lockedInputs(ROOT).length]);
    expect(refused).toEqual([
        "Error: no report at this moment",
        expect.stringMatching(/a \S+ payload must be built on \w+ \w+ with glibc$/),
    ]);
});
