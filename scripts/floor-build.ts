import { spawnSync } from "node:child_process";
import { copyFileSync, existsSync, mkdtempSync, realpathSync, rmSync } from "node:fs";
import { homedir, tmpdir } from "node:os";
import { basename, dirname, join, resolve } from "node:path";

/** Release builds that zig links for the oldest glibc that a platform promises, and the look at what they ask of it. */

export type Env = Record<string, string | undefined>;

function fail(message: string): never {
    throw new Error(`floor build: ${message}`);
}

/** No output of a tool is larger. The longest is a build in base32. */
const MAX_OUTPUT_BYTES = 64_000_000;

export function run(env: Env, cwd: string, command: string, args: string[], stderr: "pipe" | "inherit" = "pipe"): string {
    const ran = spawnSync(command, args, {
        cwd,
        env,
        encoding: "utf8",
        maxBuffer: MAX_OUTPUT_BYTES,
        stdio: ["ignore", "pipe", stderr],
    });
    if (ran.error !== undefined || ran.status !== 0) {
        fail(`\`${command} ${args.join(" ")}\` failed: ${ran.error?.message ?? (ran.stderr?.trim() || `status ${ran.status}`)}`);
    }
    return ran.stdout;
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

/** One program or library of a build: the words that name it to cargo, and where cargo lays it below `release`. */
export interface Product {
    readonly cargo: string[];
    readonly path: string;
}

export interface FloorBuild {
    /** A directory of this build's own, which goes with it. */
    readonly scratch: string;
    /** The environment for each further tool of this build. */
    readonly env: Env;
    /** Each product by its file name, stripped, with the highest glibc symbol version that it asks for. */
    readonly products: Record<string, { readonly file: string; readonly glibc: string }>;
}

/**
 * Builds `products` for `rustTarget` in a directory of its own, strips each, and hands them to `use`. Each has to stand
 * on glibc `floor`: a symbol of a newer one stops the build. Nothing is left behind `use`.
 */
export function buildForFloor<T>(
    rootDir: string,
    ambient: Env,
    { rustTarget, floor }: { rustTarget: string; floor: string },
    products: readonly Product[],
    use: (built: FloorBuild) => T,
): T {
    const home = ambient.HOME ?? homedir();
    const cargoHome = ambient.CARGO_HOME ?? join(home, ".cargo");
    const scratch = mkdtempSync(join(tmpdir(), "floor-build-"));
    // This allowlist limits which environment variables can affect the output of cargo and of the tools behind it.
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
        const zigbuild = ["zigbuild", "--release", "--locked", "--target", `${rustTarget}.${floor}`];
        for (const { cargo } of products) run(buildEnv, rootDir, "cargo-zigbuild", [...zigbuild, ...cargo], "inherit");
        const built: FloorBuild["products"] = {};
        for (const { path } of products) {
            const file = join(scratch, basename(path));
            copyFileSync(join(scratch, "target", rustTarget, "release", path), file);
            run(env, rootDir, "strip", [file]);
            built[basename(path)] = { file, glibc: highestGlibc(env, rootDir, file, floor) };
        }
        return use({ scratch, env, products: built });
    } finally {
        rmSync(scratch, { recursive: true, force: true });
    }
}
