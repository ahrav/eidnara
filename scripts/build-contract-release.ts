import { spawnSync } from "node:child_process";
import {
    chmodSync,
    copyFileSync,
    existsSync,
    mkdirSync,
    mkdtempSync,
    readFileSync,
    realpathSync,
    renameSync,
    rmSync,
    statSync,
    truncateSync,
    writeFileSync,
} from "node:fs";
import { homedir, tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import {
    assertLauncherMatchesRelease,
    assertLauncherProfile,
    canonicalJson,
    LAUNCHER_PATH,
    loadReleaseContext,
    MANIFEST_FILE_NAME,
    PAYLOAD_TARGET,
    payloadManifest,
    platformFloorFor,
    sha256Hex,
} from "./build-host-payload";
import { isRecord } from "./host-inputs";

/**
 * The manifest of the portable contract's release. This script writes `path`, `sha256`, `launcher` and `payload_dir` of its
 * `build`. Every other member is kept by hand, `build.contract_versions` and `build.program_sha256` among them, for which
 * the release check in `crates/portable-conformance/tests/release.rs` names the right value where one is stale, as it
 * does for its own constant `PROGRAM`. The program's digest stands once more in `crates/portable-conformance/tests/through_program.rs`.
 */
export const RELEASE_MANIFEST = "release/contract-release.json";
export const BUILD_FILE = "release/contract-build-linux-x64-gnu.tar.xz.b32";
const RELEASE_CHECK = "crates/portable-conformance/tests/release.rs";
const RUST_TARGET = "x86_64-unknown-linux-gnu";
const WORKFLOW = ".github/workflows/ci.yml";
const SCAN = 'grep -I -i -z -E -e "$TOKENS" >/dev/null; then';
/** The archive's one top directory, which is the payload directory the launcher starts with. */
const TOP = "build";
const MAX_ARCHIVE_BYTES = 16_000_000;
const MAX_TEXT_BYTES = 25_600_000;

type Env = Record<string, string | undefined>;

export interface ContractBuild {
    text: string;
    archiveBytes: number;
    /** The highest glibc symbol version of each program, by its file name. */
    glibc: Record<string, string>;
    /** The versions of the tools that the script does not hold to one version and that can change the bytes. */
    tools: string[];
}

function fail(message: string): never {
    throw new Error(`contract release: ${message}`);
}

function run(env: Env, cwd: string, command: string, args: string[], stderr: "pipe" | "inherit" = "pipe"): string {
    const ran = spawnSync(command, args, {
        cwd,
        env,
        encoding: "utf8",
        maxBuffer: 2 * MAX_TEXT_BYTES,
        stdio: ["ignore", "pipe", stderr],
    });
    if (ran.error !== undefined || ran.status !== 0) {
        fail(`\`${command} ${args.join(" ")}\` failed: ${ran.error?.message ?? (ran.stderr?.trim() || `status ${ran.status}`)}`);
    }
    return ran.stdout;
}

/** Stops where a whole-file pass of the `gates` job, with the patterns its step defines, would find a token in `file`. */
export function proveAgainstGates(rootDir: string, file: string): void {
    const workflow: unknown = Bun.YAML.parse(readFileSync(join(rootDir, WORKFLOW), "utf8"));
    const jobs = isRecord(workflow) ? workflow.jobs : undefined;
    const gates = isRecord(jobs) ? jobs.gates : undefined;
    const steps: unknown[] = isRecord(gates) && Array.isArray(gates.steps) ? gates.steps : [];
    const scans = steps.filter(isRecord).flatMap(({ name, run: body }) =>
        typeof body === "string" && body.includes('git show ":$file"') ? [{ name: String(name), body }] : [],
    );
    if (scans.length < 2) fail(`${WORKFLOW}: the gates job holds ${scans.length} whole-file scans, not two or more`);
    for (const { name, body } of scans) {
        const end = Math.max(body.indexOf("status=0\n"), 0);
        const patterns = body.slice(0, end);
        if (!patterns.includes("TOKENS=") || /TOKENS\+?=/.test(body.slice(end)) || body.split(SCAN).length !== 2) {
            fail(`${WORKFLOW}: the gates step "${name}" no longer has the form this proof reads`);
        }
        // The statuses 10 and 11 tell grep's own answers from a failure of the lines that define the patterns.
        const pass = `${patterns}\nstatus=0; grep -I -i -z -E -o -e "$TOKENS" -- "$1" || status=$?; exit $((status + 10))`;
        const ran = spawnSync("bash", ["-c", pass, "gates", file], { encoding: "utf8" });
        if (ran.status === 10) {
            const token = ran.stdout.split("\0", 1)[0]?.trim().slice(0, 80);
            fail(`the gates step "${name}" finds the token ${JSON.stringify(token)} in the encoded build`);
        }
        if (ran.status !== 11) {
            fail(`the pass of "${name}" failed: ${ran.error?.message ?? (ran.stderr.trim() || `status ${ran.status}`)}`);
        }
    }
}

/** Stops on another version of either tool: the build's bytes, and the glibc it links against, follow both. */
function assertTools(env: Env, rootDir: string): void {
    const expected: [string, string, string][] = [
        ["zig", "version", "0.15.2"],
        ["cargo-zigbuild", "--version", "cargo-zigbuild 0.24.1"],
    ];
    for (const [tool, flag, version] of expected) {
        const found = run(env, rootDir, tool, [flag]).trim();
        if (found !== version) fail(`${tool} must report ${version}; this one reports ${found}`);
    }
}

function assertOwnCargoConfig(rootDir: string, cargoHome: string): void {
    const dirs = [resolve(rootDir, cargoHome)];
    for (let dir = realpathSync(rootDir); dir !== dirname(dir); dir = dirname(dir)) dirs.push(join(dirname(dir), ".cargo"));
    const found = dirs.flatMap((dir) => [join(dir, "config.toml"), join(dir, "config")]).find((file) => existsSync(file));
    if (found !== undefined) fail(`cargo would read ${found}, which is no part of the checkout`);
}

/** The highest glibc symbol version `program` needs; stops above `floor` and at a version that is no number. */
function highestGlibc(env: Env, rootDir: string, program: string, floor: string): string {
    const said = run(env, rootDir, "readelf", ["-W", "--version-info", program]);
    const versions = [...new Set([...said.matchAll(/\bGLIBC_([^\s()]+)/g)].map((match) => match[1] ?? ""))];
    const order = (a: string, b: string) => a.localeCompare(b, "en", { numeric: true });
    const above = versions.filter((version) => !/^\d+(\.\d+)*$/.test(version) || order(version, floor) > 0);
    if (above.length > 0) fail(`${program} needs glibc symbols above ${floor}: ${above.map((version) => `GLIBC_${version}`).join(", ")}`);
    return versions.sort(order).at(-1) ?? fail(`${program} names no glibc symbol version`);
}

export function buildContract(rootDir: string, ambient: Env = process.env): ContractBuild {
    const context = loadReleaseContext(rootDir);
    const floor = platformFloorFor(context.contract, PAYLOAD_TARGET.target).glibc_min;
    const home = ambient.HOME ?? homedir();
    const cargoHome = ambient.CARGO_HOME ?? join(home, ".cargo");
    const scratch = mkdtempSync(join(tmpdir(), "contract-release-"));
    // This allowlist limits which environment variables can affect the output of cargo, tar and xz.
    const env: Env = { PATH: ambient.PATH, HOME: home, CARGO_HOME: cargoHome, RUSTUP_HOME: ambient.RUSTUP_HOME, TMPDIR: scratch, LC_ALL: "C" };
    const buildEnv: Env = {
        ...env,
        CARGO_INCREMENTAL: "0",
        // A new target directory: cargo does not rebuild a cached C object for another `SOURCE_DATE_EPOCH`.
        CARGO_TARGET_DIR: join(scratch, "target"),
        CARGO_ENCODED_RUSTFLAGS: `--remap-path-prefix=${cargoHome}=/cargo`,
        // The allocator's C source holds the date and time of its compilation, which clang takes from here.
        SOURCE_DATE_EPOCH: "0",
        // zig keeps compiled C objects in its cache, so an old cache would bring back an object of another epoch.
        XDG_CACHE_HOME: join(scratch, "cache"),
        // Empty, it keeps cargo-zigbuild from the zig of an interpreter's package, which it asks for ahead of `zig`.
        CARGO_ZIGBUILD_PYTHON_PATH: "",
    };
    try {
        assertTools(env, rootDir);
        assertOwnCargoConfig(rootDir, cargoHome);
        const named = ["rustc", "strip", "readelf", "tar", "xz", "base32"];
        const tools = named.map((tool) => run(env, rootDir, tool, ["--version"]).split("\n", 1)[0] ?? "");
        const zigbuild = ["zigbuild", "--release", "--locked", "--target", `${RUST_TARGET}.${floor}`];
        run(buildEnv, rootDir, "cargo-zigbuild", [...zigbuild, "-p", "daemon", "--bin", "eidnara-host"], "inherit");
        run(buildEnv, rootDir, "cargo-zigbuild", [...zigbuild, "-p", "portable-conformance", "--example", "reference_client"], "inherit");

        const built = join(scratch, "target", RUST_TARGET, "release");
        const top = join(scratch, "stage", TOP);
        const launcher = join(top, LAUNCHER_PATH);
        const client = join(top, "reference_client");
        mkdirSync(dirname(launcher), { recursive: true });
        copyFileSync(join(built, "eidnara-host"), launcher);
        copyFileSync(join(built, "examples", "reference_client"), client);
        run(env, rootDir, "strip", [launcher, client]);
        const glibc = {
            "eidnara-host": highestGlibc(env, rootDir, launcher, floor),
            reference_client: highestGlibc(env, rootDir, client, floor),
        };
        assertLauncherMatchesRelease(launcher, context);
        assertLauncherProfile(launcher, "production");
        const bytes = readFileSync(launcher);
        const manifest = payloadManifest(context, "production", [
            { path: LAUNCHER_PATH, type: "file", size: bytes.length, mode: "755", sha256: sha256Hex(bytes) },
        ]);
        const manifestPath = join(top, MANIFEST_FILE_NAME);
        writeFileSync(manifestPath, `${canonicalJson(manifest)}\n`);

        for (const path of [top, join(top, "payload"), dirname(launcher), launcher, client]) chmodSync(path, 0o755);
        chmodSync(manifestPath, 0o644);
        const tar = join(scratch, "build.tar");
        const form = ["--sort=name", "--mtime=@0", "--owner=0", "--group=0", "--numeric-owner", "--format=ustar"];
        run(env, scratch, "tar", ["-cf", tar, ...form, "-C", dirname(top), TOP]);
        run(env, scratch, "xz", ["-T1", tar]);
        const archive = `${tar}.xz`;
        // Stream padding is a multiple of four zero bytes, and a length that is a multiple of five needs no `=` in base32.
        const { size } = statSync(archive);
        const archiveBytes = size + 4 * (size % 5);
        truncateSync(archive, archiveBytes);
        run(env, scratch, "xz", ["-t", archive]);
        const text = run(env, scratch, "base32", ["-w0", archive]);
        if (!/^[A-Z2-7]+$/.test(text)) fail("the encoded build is no single line of base32 without padding");
        if (archiveBytes > MAX_ARCHIVE_BYTES) fail(`the archive holds ${archiveBytes} bytes, over ${MAX_ARCHIVE_BYTES}`);
        if (text.length > MAX_TEXT_BYTES) fail(`the encoded build holds ${text.length} bytes, over ${MAX_TEXT_BYTES}`);
        return { text, archiveBytes, glibc, tools };
    } finally {
        rmSync(scratch, { recursive: true, force: true });
    }
}

export function writeRelease(rootDir: string, text: string): void {
    const path = join(rootDir, BUILD_FILE);
    const manifestPath = join(rootDir, RELEASE_MANIFEST);
    const manifest: unknown = JSON.parse(readFileSync(manifestPath, "utf8"));
    if (!isRecord(manifest)) fail(`${RELEASE_MANIFEST} must be an object`);
    const { build = {} } = manifest;
    if (!isRecord(build)) fail(`build in ${RELEASE_MANIFEST} must be an object`);
    manifest.build = {
        ...build,
        path: BUILD_FILE,
        sha256: sha256Hex(text),
        launcher: `${TOP}/${LAUNCHER_PATH}`,
        payload_dir: TOP,
    };
    const stage = mkdtempSync(join(rootDir, "release", ".contract-release-"));
    const [newBuild, newManifest] = [join(stage, "build"), join(stage, "manifest")];
    try {
        writeFileSync(newBuild, text);
        proveAgainstGates(rootDir, newBuild);
        writeFileSync(newManifest, `${JSON.stringify(manifest, null, 2)}\n`);
        renameSync(newBuild, path);
        renameSync(newManifest, manifestPath);
    } finally {
        rmSync(stage, { recursive: true, force: true });
    }
}

const USAGE = "usage: bun scripts/build-contract-release.ts [--check]";

function main(): void {
    const args = process.argv.slice(2);
    if (args.length > 1 || (args[0] !== undefined && args[0] !== "--check")) {
        console.error(USAGE);
        process.exit(2);
    }
    const rootDir = join(dirname(fileURLToPath(import.meta.url)), "..");
    try {
        const tracked = args[0] === "--check" ? sha256Hex(readFileSync(join(rootDir, BUILD_FILE))) : undefined;
        const { text, archiveBytes, glibc, tools } = buildContract(rootDir);
        const sum = sha256Hex(text);
        console.log(`tools: ${tools.join("; ")}`);
        console.log(`archive: ${archiveBytes} bytes of at most ${MAX_ARCHIVE_BYTES}`);
        console.log(`encoded build: ${text.length} bytes of at most ${MAX_TEXT_BYTES}, sha256 ${sum}`);
        for (const [program, version] of Object.entries(glibc)) console.log(`${program}: highest glibc symbol version ${version}`);
        if (tracked !== undefined) {
            if (sum !== tracked) fail(`${BUILD_FILE} has the sha256 ${tracked}: another build`);
            console.log(`equal to ${BUILD_FILE}`);
            return;
        }
        writeRelease(rootDir, text);
        console.log(`wrote ${BUILD_FILE} and its pin in ${RELEASE_MANIFEST}`);
        console.log("build again and compare, with the same tool versions: bun scripts/build-contract-release.ts --check");
        console.log("kept by hand, each named with its right value by the check below where it is stale: contract_version,");
        console.log(`build.contract_versions, build.program_sha256 and not_served of ${RELEASE_MANIFEST}, and PROGRAM of ${RELEASE_CHECK};`);
        console.log("the program's digest stands once more as PROGRAM in crates/portable-conformance/tests/through_program.rs");
        console.log("check the release: cargo test --locked -p portable-conformance --test release");
    } catch (error) {
        console.error(error instanceof Error ? error.message : String(error));
        process.exit(1);
    }
}

if (import.meta.main) main();
