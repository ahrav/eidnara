import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import {
    chmodSync,
    copyFileSync,
    existsSync,
    lstatSync,
    mkdirSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    rmSync,
    writeFileSync,
} from "node:fs";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { dirname, extname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import { buildForFloor } from "./floor-build";
import {
    defaultInputsDir,
    isRecord,
    type LockedInput,
    lockedInputs,
    verifiedCacheEntry,
} from "./host-inputs";
import { hostPlatform, OWN_PLATFORM, packageDir, type Platform, PLATFORMS } from "./platform-table";

function fail(message: string): never {
    throw new Error(`eidnara-host payload: ${message}`);
}

export const LAUNCHER_PATH = "payload/bin/eidnara-host";
export const ADDON_PATH = "payload/native/shm_native.node";
/** Where the daemon loads ONNX Runtime from: `DEFERRED_ORT` in `crates/host-runtime/src/generation.rs`. */
export const ORT_LIBRARY = "payload/ort/libonnxruntime.so";
export const MANIFEST_SCHEMA = "eidnara.payload-manifest/v1";

const RELEASE_CONTRACT_PATH = "release/host-release.json";
const PRODUCTION_INPUTS_LOCK_PATH = "release/production-inputs.lock.json";
export const MANIFEST_FILE_NAME = "payload-manifest.json";
const PACKAGE_DOCS = ["README.md", "LICENSE", "NOTICE"] as const;
const PACKAGE_FILES = ["payload", MANIFEST_FILE_NAME, ...PACKAGE_DOCS] as const;
/** Every payload has the same libraries of others in it, so one file serves each package, and a build lays it there. */
export const NOTICE_PATH = `${packageDir(PLATFORMS[0] as Platform)}/NOTICE`;
const FORBIDDEN_PACKAGE_FIELDS = [
    "scripts",
    "dependencies",
    "devDependencies",
    "optionalDependencies",
    "peerDependencies",
    "bin",
] as const;

/** The payload whose files are checked here. */
export const PAYLOAD_TARGET = { ...OWN_PLATFORM, dir: packageDir(OWN_PLATFORM) };

const PATH_SEGMENT_RE = /^[A-Za-z0-9][A-Za-z0-9._-]*$/;
const SHA256_RE = /^[0-9a-f]{64}$/;
/** Extensions the CLI accepts for `--addon`; `buildPayload` also accepts a CommonJS module so tests can run without a compiled addon. */
const NATIVE_ADDON_EXTENSIONS = new Set([".so", ".node"]);

export interface PayloadFileEntry {
    path: string;
    type: "file";
    size: number;
    mode: "644" | "755";
    sha256: string;
}

/** A development payload carries the debug launcher and stages through debug builds only; a production payload carries the release launcher. */
export type PayloadMode = "development" | "production";

export interface PlatformFloor {
    kernel_min: string;
    glibc_min: string;
    procfs_self_fd_exec: boolean;
}

export interface PayloadManifest {
    schema: string;
    release: { id: string; version: string };
    release_contract_sha256: string;
    production_inputs_lock_sha256: string;
    mode: PayloadMode;
    package: { name: string; version: string; target: string };
    platform_floor: PlatformFloor;
    local_embeddings: string;
    launcher: string;
    files: PayloadFileEntry[];
}

export interface ReleasePlatform {
    target: string;
    package: string;
    kernel_min: string;
    glibc_min: string;
    local_embeddings: string;
    capabilities: { procfs_self_fd_exec: boolean };
}

export interface ReleaseContract {
    release: { id: string; version: string };
    platforms: { supported: ReleasePlatform[] };
    packages: { payloads: string[] };
}

export interface ReleaseContext {
    contract: ReleaseContract;
    contractSha256: string;
    lockSha256: string;
    /** The platform that the payload is for. */
    platform: Platform;
    /** Inputs the payload stages at their locked paths, sizes, and digests. */
    inputs: LockedInput[];
}

export interface PayloadResult {
    outDir: string;
    manifestPath: string;
    manifest: PayloadManifest;
    digest: string;
    launcherSha256: string;
    addonSha256: string;
}

type JsonValue =
    | null
    | boolean
    | number
    | string
    | JsonValue[]
    | { [key: string]: JsonValue };

/** The daemon hashes exact manifest bytes, so canonicalJson recursively sorts object keys, preserves array order, and emits no whitespace. */
export function canonicalJson(value: unknown): string {
    return JSON.stringify(sortKeys(value as JsonValue));
}

function sortKeys(value: JsonValue): JsonValue {
    if (Array.isArray(value)) return value.map(sortKeys);
    if (value !== null && typeof value === "object") {
        const out: { [key: string]: JsonValue } = {};
        // Default string ordering keeps the output independent of locale.
        for (const key of Object.keys(value).sort()) {
            out[key] = sortKeys(value[key] as JsonValue);
        }
        return out;
    }
    return value;
}

export function sha256Hex(bytes: Uint8Array | string): string {
    return createHash("sha256").update(bytes).digest("hex");
}

/** The daemon strips one trailing newline from the manifest file before digesting it (`trusted_payload_sources`). */
export function payloadManifestDigest(manifest: PayloadManifest): string {
    return sha256Hex(canonicalJson(manifest));
}

function readJson(rootDir: string, relative: string): unknown {
    const path = join(rootDir, relative);
    if (!existsSync(path)) fail(`missing ${relative}`);
    try {
        return JSON.parse(readFileSync(path, "utf8"));
    } catch (error) {
        fail(
            `${relative} is not valid JSON: ${error instanceof Error ? error.message : error}`,
        );
    }
}

function asContract(value: unknown): ReleaseContract {
    const where = RELEASE_CONTRACT_PATH;
    if (!isRecord(value)) fail(`${where} must be an object`);
    const release = value.release;
    if (
        !isRecord(release) ||
        typeof release.id !== "string" ||
        typeof release.version !== "string"
    ) {
        fail(`${where}: release.id and release.version must be strings`);
    }
    const platforms = value.platforms;
    if (!isRecord(platforms) || !Array.isArray(platforms.supported)) {
        fail(`${where}: platforms.supported must be an array`);
    }
    for (const platform of platforms.supported) {
        if (
            !isRecord(platform) ||
            typeof platform.target !== "string" ||
            typeof platform.package !== "string" ||
            typeof platform.kernel_min !== "string" ||
            typeof platform.glibc_min !== "string" ||
            typeof platform.local_embeddings !== "string" ||
            !isRecord(platform.capabilities) ||
            typeof platform.capabilities.procfs_self_fd_exec !== "boolean"
        ) {
            fail(`${where}: malformed platforms.supported entry`);
        }
    }
    const packages = value.packages;
    if (
        !isRecord(packages) ||
        !Array.isArray(packages.payloads) ||
        !packages.payloads.every((name) => typeof name === "string")
    ) {
        fail(`${where}: packages.payloads must be an array of strings`);
    }
    // SAFETY: every field `ReleaseContract` declares was type-checked above.
    return value as unknown as ReleaseContract;
}

/** Digests match `release_contract_sha256` (contract, one trailing newline stripped) and `production_inputs_lock_sha256` (lock, full bytes). */
export function loadReleaseContext(rootDir: string, platform: Platform = OWN_PLATFORM): ReleaseContext {
    const contract = asContract(readJson(rootDir, RELEASE_CONTRACT_PATH));
    const contractBytes = readFileSync(join(rootDir, RELEASE_CONTRACT_PATH));
    const trimmed =
        contractBytes.at(-1) === 0x0a
            ? contractBytes.subarray(0, -1)
            : contractBytes;
    const contractSha256 = sha256Hex(trimmed);
    const lockBytes = readFileSync(join(rootDir, PRODUCTION_INPUTS_LOCK_PATH));
    if (lockBytes.length === 0) fail(`${PRODUCTION_INPUTS_LOCK_PATH} is empty`);
    const lockSha256 = sha256Hex(lockBytes);
    if (platformRow(contract, platform.target).package !== platform.package) {
        fail(`${RELEASE_CONTRACT_PATH}: the package of ${platform.target} must be ${platform.package}`);
    }
    if (!contract.packages.payloads.includes(platform.package)) {
        fail(`${RELEASE_CONTRACT_PATH}: packages.payloads must include ${platform.package}`);
    }
    const packageJsonPath = `${packageDir(platform)}/package.json`;
    const pkg = readJson(rootDir, packageJsonPath);
    if (!isRecord(pkg) || pkg.version !== contract.release.version) {
        fail(
            `${packageJsonPath}: version must be the release version ${contract.release.version}`,
        );
    }
    const inputs = lockedInputs(rootDir, platform.target);
    const { local_embeddings } = platformRow(contract, platform.target);
    if (local_embeddings === "certified_cpu" && !inputs.some((input) => input.payload_path === ORT_LIBRARY)) {
        fail(`${PRODUCTION_INPUTS_LOCK_PATH}: ${platform.target} has ${local_embeddings} embeddings and no ${ORT_LIBRARY}`);
    }
    return { contract, contractSha256, lockSha256, platform, inputs };
}

function platformRow(contract: ReleaseContract, target: string): ReleasePlatform {
    return contract.platforms.supported.find((row) => row.target === target) ?? fail(`unknown target ${target}`);
}

export function platformFloorFor(
    contract: ReleaseContract,
    target: string,
): PlatformFloor {
    const platform = platformRow(contract, target);
    return {
        kernel_min: platform.kernel_min,
        glibc_min: platform.glibc_min,
        procfs_self_fd_exec: platform.capabilities.procfs_self_fd_exec,
    };
}

function assertExactKeys(
    value: unknown,
    keys: readonly string[],
    where: string,
): asserts value is Record<string, unknown> {
    if (!isRecord(value)) fail(`${where} must be an object`);
    for (const key of Object.keys(value)) {
        if (!keys.includes(key)) fail(`${where}: unknown key ${key}`);
    }
    for (const key of keys) {
        if (!(key in value)) fail(`${where}: missing key ${key}`);
    }
}

export function assertSafePayloadPath(path: unknown): asserts path is string {
    if (typeof path !== "string" || path.length === 0 || path.length > 512) {
        fail(`unsafe payload path ${JSON.stringify(path)}`);
    }
    if (path.includes("\\") || path.includes("\0")) {
        fail(`unsafe payload path ${JSON.stringify(path)}`);
    }
    const segments = path.split("/");
    if (segments[0] !== "payload" || segments.length < 2) {
        fail(`payload path must be payload-rooted: ${JSON.stringify(path)}`);
    }
    for (const segment of segments) {
        if (
            segment === "" ||
            segment === "." ||
            segment === ".." ||
            !PATH_SEGMENT_RE.test(segment)
        ) {
            fail(`unsafe payload path segment in ${JSON.stringify(path)}`);
        }
    }
}

/** The packager requires exact key sets at every level and an addon entry. */
export function validatePayloadManifest(
    manifest: unknown,
    context: ReleaseContext,
): PayloadManifest {
    assertExactKeys(
        manifest,
        [
            "schema",
            "release",
            "release_contract_sha256",
            "production_inputs_lock_sha256",
            "mode",
            "package",
            "platform_floor",
            "local_embeddings",
            "launcher",
            "files",
        ],
        "payload manifest",
    );
    const { contract, platform } = context;
    if (manifest.schema !== MANIFEST_SCHEMA)
        fail("unknown payload-manifest schema");
    assertExactKeys(manifest.release, ["id", "version"], "release");
    if (
        manifest.release.id !== contract.release.id ||
        manifest.release.version !== contract.release.version
    ) {
        fail("payload manifest must bind the current release identity");
    }
    if (manifest.release_contract_sha256 !== context.contractSha256) {
        fail("payload manifest cites a stale release contract digest");
    }
    if (manifest.production_inputs_lock_sha256 !== context.lockSha256) {
        fail("payload manifest cites a stale production-inputs lock digest");
    }
    if (manifest.mode !== "development" && manifest.mode !== "production")
        fail("payload manifest mode must be development or production");
    assertExactKeys(manifest.package, ["name", "version", "target"], "package");
    if (
        manifest.package.name !== platform.package ||
        manifest.package.version !== contract.release.version ||
        manifest.package.target !== platform.target
    ) {
        fail(
            `payload manifest package identity mismatch for ${platform.package}`,
        );
    }
    assertExactKeys(
        manifest.platform_floor,
        ["kernel_min", "glibc_min", "procfs_self_fd_exec"],
        "platform_floor",
    );
    const floor = platformFloorFor(contract, platform.target);
    if (canonicalJson(manifest.platform_floor) !== canonicalJson(floor)) {
        fail(`payload manifest platform floor drift for ${platform.target}`);
    }
    if (manifest.local_embeddings !== platformRow(contract, platform.target).local_embeddings) {
        fail(`payload manifest local_embeddings claim mismatch for ${platform.target}`);
    }
    if (manifest.launcher !== LAUNCHER_PATH) {
        fail(`payload manifest launcher must be ${LAUNCHER_PATH}`);
    }
    const files = manifest.files;
    if (!Array.isArray(files) || files.length === 0) {
        fail("payload manifest must list at least the launcher");
    }
    let previous: string | undefined;
    let launcherSeen = false;
    let addonSeen = false;
    for (const [index, entry] of files.entries()) {
        const where = `files[${index}]`;
        assertExactKeys(
            entry,
            ["path", "type", "size", "mode", "sha256"],
            where,
        );
        assertSafePayloadPath(entry.path);
        if (previous !== undefined && previous >= entry.path) {
            fail("payload files must be strictly ascending by path");
        }
        previous = entry.path;
        if (entry.type !== "file")
            fail(`${where}: only regular files are allowed`);
        if (!Number.isSafeInteger(entry.size) || (entry.size as number) <= 0) {
            fail(`${where}: size must be a positive integer`);
        }
        const expectedMode = entry.path === LAUNCHER_PATH ? "755" : "644";
        if (entry.mode !== expectedMode)
            fail(`${where}: mode must be ${expectedMode}`);
        if (typeof entry.sha256 !== "string" || !SHA256_RE.test(entry.sha256)) {
            fail(`${where}: sha256 must be a lowercase 64-hex digest`);
        }
        if (entry.path === LAUNCHER_PATH) launcherSeen = true;
        if (entry.path === ADDON_PATH) addonSeen = true;
    }
    if (!launcherSeen)
        fail(`payload manifest must list the launcher ${LAUNCHER_PATH}`);
    if (!addonSeen) fail(`payload manifest must list the addon ${ADDON_PATH}`);
    // A payload missing a locked input would launch without its embedding lane, so every locked input is required at its locked bytes.
    for (const input of context.inputs) {
        const entry = files.find((candidate) => isRecord(candidate) && candidate.path === input.payload_path);
        if (
            !isRecord(entry) ||
            entry.mode !== "644" ||
            entry.size !== input.size_bytes ||
            entry.sha256 !== input.sha256
        ) {
            fail(`payload manifest must list locked input ${input.key} at ${input.payload_path} with its locked size and sha256`);
        }
    }
    // SAFETY: `assertExactKeys` and the checks above proved every `PayloadManifest` field.
    return manifest as unknown as PayloadManifest;
}

function lstatIfPresent(
    path: string,
): ReturnType<typeof lstatSync> | undefined {
    try {
        return lstatSync(path);
    } catch {
        return undefined;
    }
}

/** Whether a payload root exists at `dir/payload`. A symlink or non-directory there is rejected because every per-file stat below would follow it. */
function payloadRootPresent(dir: string): boolean {
    const stat = lstatIfPresent(join(dir, "payload"));
    if (stat === undefined) return false;
    if (stat.isSymbolicLink()) fail("payload root must not be a symlink");
    if (!stat.isDirectory()) fail("payload root must be a directory");
    return true;
}

/** Whether a package file exists at `path`. npm omits symlinks from the tarball, so anything other than a regular file there ships as absent. */
function regularFilePresent(path: string, what: string): boolean {
    const stat = lstatIfPresent(path);
    if (stat === undefined) return false;
    if (!stat.isFile()) fail(`${what} must be a regular file`);
    return true;
}

export function verifyPayloadDir(dir: string, manifest: PayloadManifest): void {
    if (!payloadRootPresent(dir)) fail("missing payload directory");
    const listed = new Set(manifest.files.map((entry) => entry.path));
    for (const entry of manifest.files) {
        const path = join(dir, entry.path);
        let stat: ReturnType<typeof lstatSync>;
        try {
            stat = lstatSync(path);
        } catch {
            fail(`missing payload file ${entry.path}`);
        }
        if (!stat.isFile()) fail(`${entry.path} is not a regular file`);
        const bytes = readFileSync(path);
        if (bytes.length !== entry.size) {
            fail(
                `${entry.path}: size drift (${bytes.length} != ${entry.size})`,
            );
        }
        if (sha256Hex(bytes) !== entry.sha256)
            fail(`${entry.path}: digest drift`);
        const actualMode = stat.mode & 0o777;
        const expectedMode = Number.parseInt(entry.mode, 8);
        if (actualMode !== expectedMode) {
            fail(
                `${entry.path}: mode drift (${actualMode.toString(8)} != ${entry.mode})`,
            );
        }
    }
    const walk = (relative: string): void => {
        for (const name of readdirSync(join(dir, relative))) {
            const rel = `${relative}/${name}`;
            const stat = lstatSync(join(dir, rel));
            if (stat.isSymbolicLink())
                fail(`symlink ${rel} is rejected in a payload`);
            if (stat.isDirectory()) {
                walk(rel);
            } else if (!listed.has(rel)) {
                fail(`unlisted payload file ${rel}`);
            }
        }
    };
    walk("payload");
}

const TOKENIZER_PROBE_TEXT = "hello world";

/** The probe invokes `estimateTokens` while loading the addon so an unavailable or invalid tokenizer fails here rather than at the plugins' first token count. `addonPath` must be absolute because `require` resolves relative paths from this module's directory. */
export function probeAddon(addonPath: string): {
    profile: string;
    target: string;
} {
    const module: unknown = createRequire(import.meta.url)(addonPath);
    if (
        !isRecord(module) ||
        typeof module.buildProfile !== "function" ||
        typeof module.buildTarget !== "function"
    ) {
        fail(
            `addon ${addonPath} exports no buildProfile and buildTarget functions`,
        );
    }
    if (typeof module.estimateTokens !== "function") {
        fail(`addon ${addonPath} exports no estimateTokens function`);
    }
    let count: unknown;
    try {
        count = (module.estimateTokens as (text: string) => unknown)(
            TOKENIZER_PROBE_TEXT,
        );
    } catch (error) {
        fail(
            `addon ${addonPath} estimateTokens threw for ${JSON.stringify(TOKENIZER_PROBE_TEXT)}: ${error instanceof Error ? error.message : String(error)}`,
        );
    }
    if (typeof count !== "number" || !Number.isSafeInteger(count) || count < 1) {
        fail(
            `addon ${addonPath} estimateTokens returned ${String(count)} for ${JSON.stringify(TOKENIZER_PROBE_TEXT)}; expected a positive integer`,
        );
    }
    return {
        profile: String((module.buildProfile as () => unknown)()),
        target: String((module.buildTarget as () => unknown)()),
    };
}

function readSourceFile(path: string, what: string): Buffer {
    // A FIFO or device would block the read; a symlink would hide the real source.
    if (!lstatSync(path).isFile())
        fail(`${what} source must be a regular file`);
    const bytes = readFileSync(path);
    if (bytes.length === 0) fail(`${what} source is empty`);
    return bytes;
}

/** A development payload launches through the daemon's development path, which only debug builds accept (`trusted_payload_sources` in `eidnara-host.rs`), so its default launcher is the debug build; a production payload carries the release build. */
function defaultLauncherPath(rootDir: string, mode: PayloadMode): string {
    const profile = mode === "development" ? "debug" : "release";
    const candidate = join(rootDir, "target", profile, "eidnara-host");
    if (existsSync(candidate)) return candidate;
    return fail(
        `no locally compiled ${profile} eidnara-host binary found; run ` +
            `\`cargo build -p daemon --bin eidnara-host --locked${mode === "development" ? "" : " --release"}\` first`,
    );
}

function launcherOutput(launcherPath: string, subcommand: string): string {
    const run = spawnSync(launcherPath, [subcommand], {
        encoding: "utf8",
        timeout: 10_000,
    });
    if (run.error !== undefined || run.status !== 0) {
        const detail =
            run.error?.message ?? (run.stderr.trim() || `exit ${run.status}`);
        fail(`launcher ${launcherPath} failed \`${subcommand}\`: ${detail}`);
    }
    return run.stdout.endsWith("\n") ? run.stdout.slice(0, -1) : run.stdout;
}

/** The launcher's compiled release contract and production-inputs lock must be the ones the manifest cites; a stale or foreign executable fails here rather than at first launch. */
export function assertLauncherMatchesRelease(
    launcherPath: string,
    context: ReleaseContext,
): void {
    // `release-info` prints the contract file, whose own trailing newline `release_contract_sha256` excludes.
    const contract = launcherOutput(launcherPath, "release-info").replace(
        /\n$/,
        "",
    );
    if (sha256Hex(contract) !== context.contractSha256) {
        fail(
            `launcher ${launcherPath} was built from a different ${RELEASE_CONTRACT_PATH}`,
        );
    }
    if (
        launcherOutput(launcherPath, "input-lock-digest") !== context.lockSha256
    ) {
        fail(
            `launcher ${launcherPath} was built from a different ${PRODUCTION_INPUTS_LOCK_PATH}`,
        );
    }
}

export function assertLauncherProfile(launcherPath: string, mode: PayloadMode): void {
    const expected = mode === "development" ? "debug" : "release";
    const profile = launcherOutput(launcherPath, "build-profile");
    if (profile !== expected) {
        fail(
            `${mode} payload requires a ${expected} eidnara-host; ${launcherPath} reports ${profile}`,
        );
    }
}

function defaultAddonPath(rootDir: string): string {
    const candidate = join(rootDir, "target", "release", "libshm_native.so");
    if (existsSync(candidate)) return candidate;
    return fail(
        "no locally compiled release shm_native addon found; run " +
            "`bun run --cwd packages/shm-native build:native` first",
    );
}

function stageFile(source: string, destination: string, mode: number): void {
    mkdirSync(dirname(destination), { recursive: true });
    copyFileSync(source, destination);
    chmodSync(destination, mode);
}

/** Binds `files` to the release files of `context`; it checks nothing of either. */
export function payloadManifest(
    context: ReleaseContext,
    mode: PayloadMode,
    files: PayloadFileEntry[],
): PayloadManifest {
    return {
        schema: MANIFEST_SCHEMA,
        release: {
            id: context.contract.release.id,
            version: context.contract.release.version,
        },
        release_contract_sha256: context.contractSha256,
        production_inputs_lock_sha256: context.lockSha256,
        mode,
        package: {
            name: context.platform.package,
            version: context.contract.release.version,
            target: context.platform.target,
        },
        platform_floor: platformFloorFor(context.contract, context.platform.target),
        local_embeddings: platformRow(context.contract, context.platform.target).local_embeddings,
        launcher: LAUNCHER_PATH,
        files,
    };
}

export interface BuildPayloadOptions {
    /** Defaults to the directory of the platform's package. */
    outDir?: string;
    launcherPath?: string;
    addonPath?: string;
    /** Content-addressed input cache `bun run inputs:fetch` fills; defaults to `target/host-inputs`. */
    inputsDir?: string;
}

/** The row of this machine. A build stops here without one, ahead of what it compiles and writes. */
function buildPlatform(): Platform {
    const { target, os, cpu, libc } = PAYLOAD_TARGET;
    return hostPlatform() ?? fail(`a ${target} payload must be built on ${os} ${cpu} with ${libc}`);
}

/** Builds a payload whose manifest names `mode`; development and production builds stage the same verified locked inputs. */
export async function buildPayload(
    rootDir: string,
    mode: PayloadMode,
    options: BuildPayloadOptions,
): Promise<PayloadResult> {
    // Locally built artifacts share the builder host's libc, which the addon's `buildTarget()` (`OS-ARCH` only) cannot report, and the manifest labels them with the row's target.
    const platform = buildPlatform();
    const context = loadReleaseContext(rootDir, platform);
    // Absolute paths keep `readSourceFile` (working-directory relative) and `probeAddon` (`require`, module-directory relative) reading the same file.
    const launcherPath = resolve(
        options.launcherPath ?? defaultLauncherPath(rootDir, mode),
    );
    const addonPath = resolve(options.addonPath ?? defaultAddonPath(rootDir));
    if (!existsSync(launcherPath))
        fail(`launcher ${launcherPath} does not exist`);
    if (!existsSync(addonPath)) fail(`addon ${addonPath} does not exist`);
    const launcherBytes = readSourceFile(launcherPath, "launcher");
    const addonBytes = readSourceFile(addonPath, "addon");
    assertLauncherMatchesRelease(launcherPath, context);
    assertLauncherProfile(launcherPath, mode);
    // Every cached input is proven before the output tree is touched, so a wrong or partial cache leaves the previous payload in place.
    const inputsDir = options.inputsDir ?? defaultInputsDir(rootDir);
    const inputSources: { input: LockedInput; source: string }[] = [];
    for (const input of context.inputs) {
        assertSafePayloadPath(input.payload_path);
        inputSources.push({ input, source: await verifiedCacheEntry(inputsDir, input, input.key) });
    }

    const outDir = resolve(options.outDir ?? join(rootDir, packageDir(platform)));
    const payloadDir = join(outDir, "payload");
    const manifestPath = join(outDir, MANIFEST_FILE_NAME);
    // Removing the output tree prevents files absent from the manifest from surviving.
    rmSync(payloadDir, { recursive: true, force: true });
    rmSync(manifestPath, { force: true });
    mkdirSync(outDir, { recursive: true });
    if (NOTICE_PATH !== `${packageDir(platform)}/NOTICE`) copyFileSync(join(rootDir, NOTICE_PATH), join(outDir, "NOTICE"));

    const launcherDest = join(outDir, LAUNCHER_PATH);
    const addonDest = join(outDir, ADDON_PATH);
    const entries: PayloadFileEntry[] = [];
    try {
        stageFile(launcherPath, launcherDest, 0o755);
        stageFile(addonPath, addonDest, 0o644);
        // Bun's `require` dispatches to the native-addon loader only for a `.node` extension, so a native source is probed through its staged copy, the file consumers load.
        const probePath = NATIVE_ADDON_EXTENSIONS.has(extname(addonPath))
            ? addonDest
            : addonPath;
        const { profile, target } = probeAddon(probePath);
        if (profile !== "release") {
            fail(
                `payload requires a release-profile addon; ${addonPath} reports ${profile}`,
            );
        }
        // `packages/shm-native/index.ts` refuses any other value with `wrong_platform_binary`.
        if (target !== platform.native_target) {
            fail(
                `payload requires a ${platform.native_target} addon; ` +
                    `${addonPath} reports ${target}`,
            );
        }
        for (const { input, source } of inputSources) {
            stageFile(source, join(outDir, input.payload_path), 0o644);
            entries.push({
                path: input.payload_path,
                type: "file",
                size: input.size_bytes,
                mode: "644",
                sha256: input.sha256,
            });
        }
    } catch (error) {
        rmSync(payloadDir, { recursive: true, force: true });
        throw error;
    }

    const launcherSha256 = sha256Hex(launcherBytes);
    const addonSha256 = sha256Hex(addonBytes);
    entries.push(
        {
            path: LAUNCHER_PATH,
            type: "file",
            size: launcherBytes.length,
            mode: "755",
            sha256: launcherSha256,
        },
        {
            path: ADDON_PATH,
            type: "file",
            size: addonBytes.length,
            mode: "644",
            sha256: addonSha256,
        },
    );
    const files = entries.sort((a, b) =>
        a.path < b.path ? -1 : a.path > b.path ? 1 : 0,
    );
    const manifest = validatePayloadManifest(payloadManifest(context, mode, files), context);
    verifyPayloadDir(outDir, manifest);
    writeFileSync(manifestPath, `${canonicalJson(manifest)}\n`);
    return {
        outDir,
        manifestPath,
        manifest,
        digest: payloadManifestDigest(manifest),
        launcherSha256,
        addonSha256,
    };
}

function sameStringSet(actual: unknown, expected: readonly string[]): boolean {
    return (
        Array.isArray(actual) &&
        actual.length === expected.length &&
        canonicalJson([...actual].sort()) ===
            canonicalJson([...expected].sort())
    );
}

export function validatePayloadPackageDir(rootDir: string, platform: Platform = OWN_PLATFORM): void {
    const context = loadReleaseContext(rootDir, platform);
    const dir = packageDir(platform);
    const packagePath = join(rootDir, dir);
    const where = `${dir}/package.json`;
    regularFilePresent(join(packagePath, "package.json"), where);
    const pkg = readJson(rootDir, where);
    if (!isRecord(pkg)) fail(`${where} must be an object`);
    if (pkg.name !== platform.package)
        fail(`${where}: name must be ${platform.package}`);
    if (pkg.version !== context.contract.release.version) {
        fail(
            `${where}: version must be the release version ${context.contract.release.version}`,
        );
    }
    for (const field of ["os", "cpu", "libc"] as const) {
        const expected = JSON.stringify([platform[field]]);
        if (canonicalJson(pkg[field]) !== expected) {
            fail(`${where}: ${field} must be ${expected}`);
        }
    }
    if (!sameStringSet(pkg.files, PACKAGE_FILES)) {
        fail(
            `${where}: files must be exactly ${JSON.stringify(PACKAGE_FILES)}`,
        );
    }
    // Install filtering only: a payload package carries no lifecycle scripts and pulls nothing.
    for (const field of FORBIDDEN_PACKAGE_FIELDS) {
        if (field in pkg) fail(`${where}: ${field} is not allowed`);
    }
    const manifestPresent = regularFilePresent(
        join(packagePath, MANIFEST_FILE_NAME),
        `${dir}/${MANIFEST_FILE_NAME}`,
    );
    for (const doc of PACKAGE_DOCS) {
        const at = doc === "NOTICE" && !manifestPresent ? NOTICE_PATH : `${dir}/${doc}`;
        if (lstatIfPresent(join(rootDir, at))?.isFile() !== true) fail(`missing ${at}`);
    }
    // npm packs `payload/` whether or not a manifest sits beside it, and `packages/shm-native/index.ts` refuses a package without one, so both must be present or both absent.
    if (payloadRootPresent(packagePath) && !manifestPresent) {
        fail(
            `${MANIFEST_FILE_NAME} is missing but a payload directory is staged`,
        );
    }
    if (manifestPresent) {
        const manifest = validatePayloadManifest(
            readJson(rootDir, `${dir}/${MANIFEST_FILE_NAME}`),
            context,
        );
        verifyPayloadDir(packagePath, manifest);
    }
}

/** Gives `build` a launcher and an addon that stand on the platform's oldest glibc, whatever the one of this machine is. */
async function withFloorPrograms<T>(
    rootDir: string,
    build: (paths: { launcherPath: string; addonPath: string }) => Promise<T>,
): Promise<T> {
    const platform = buildPlatform();
    const floor = platformFloorFor(loadReleaseContext(rootDir, platform).contract, platform.target).glibc_min;
    const programs = mkdtempSync(join(tmpdir(), "floor-programs-"));
    const launcherPath = join(programs, "eidnara-host");
    const addonPath = join(programs, "libshm_native.so");
    const products = [
        { cargo: ["-p", "daemon", "--bin", "eidnara-host"], path: "eidnara-host" },
        { cargo: ["-p", "shm-native"], path: "libshm_native.so" },
    ];
    try {
        buildForFloor(rootDir, process.env, { rustTarget: platform.rust_target, floor }, products, (built) => {
            for (const [name, { file, glibc }] of Object.entries(built.products)) {
                copyFileSync(file, join(programs, name));
                console.log(`${name}: highest glibc symbol version ${glibc}`);
            }
        });
        return await build({ launcherPath, addonPath });
    } finally {
        rmSync(programs, { recursive: true, force: true });
    }
}

const USAGE =
    "usage: bun scripts/build-host-payload.ts (--dev | --release) [--out <dir>] [--launcher <path>] [--addon <path>] [--inputs-dir <dir>]\n" +
    "       bun scripts/build-host-payload.ts --floor [--out <dir>] [--inputs-dir <dir>]\n" +
    "       bun scripts/build-host-payload.ts --check";

const PATH_OPTIONS = ["--out", "--launcher", "--addon", "--inputs-dir"] as const;
type PathOption = (typeof PATH_OPTIONS)[number];

function usageError(message: string): never {
    console.error(message);
    console.error(USAGE);
    process.exit(2);
}

async function main(): Promise<void> {
    const args = process.argv.slice(2);
    const flags = new Set<string>();
    const values: Partial<Record<PathOption, string>> = {};
    for (let i = 0; i < args.length; i += 1) {
        const arg = args[i];
        if (PATH_OPTIONS.includes(arg as PathOption)) {
            const value = args[i + 1];
            // A path that begins with `--` is passed as `./--name`.
            if (value === undefined || value.startsWith("--")) {
                usageError(`${arg} requires a path`);
            }
            values[arg as PathOption] = value;
            i += 1;
        } else if (arg === "--check" || arg === "--dev" || arg === "--release" || arg === "--floor") {
            flags.add(arg);
        } else {
            usageError(`unknown argument: ${arg}`);
        }
    }
    if (flags.size !== 1)
        usageError("exactly one of --dev, --release, --floor, or --check is required");
    if (flags.has("--check") && Object.keys(values).length > 0) {
        usageError("--out, --launcher, --addon, and --inputs-dir apply to --dev, --release, and --floor only");
    }
    if (flags.has("--floor") && (values["--launcher"] ?? values["--addon"]) !== undefined) {
        usageError("--floor builds the launcher and the addon itself");
    }
    const addon = values["--addon"];
    if (addon !== undefined && !NATIVE_ADDON_EXTENSIONS.has(extname(addon))) {
        usageError(
            `--addon must name a ${[...NATIVE_ADDON_EXTENSIONS].join(" or ")} file`,
        );
    }
    const rootDir = join(dirname(fileURLToPath(import.meta.url)), "..");
    try {
        if (flags.has("--check")) {
            for (const platform of PLATFORMS) {
                validatePayloadPackageDir(rootDir, platform);
                console.log(
                    `checked ${packageDir(platform)} against the release contract ` +
                        `(${RELEASE_CONTRACT_PATH}, ${PRODUCTION_INPUTS_LOCK_PATH})`,
                );
            }
            return;
        }
        const mode: PayloadMode = flags.has("--dev") ? "development" : "production";
        const out = values["--out"];
        const launcher = values["--launcher"];
        const inputsDir = values["--inputs-dir"];
        const build = (paths: Pick<BuildPayloadOptions, "launcherPath" | "addonPath">) =>
            buildPayload(rootDir, mode, {
                ...(out === undefined ? {} : { outDir: out }),
                ...paths,
                ...(inputsDir === undefined ? {} : { inputsDir }),
            });
        const result = flags.has("--floor")
            ? await withFloorPrograms(rootDir, build)
            : await build({
                  ...(launcher === undefined ? {} : { launcherPath: launcher }),
                  ...(addon === undefined ? {} : { addonPath: addon }),
              });
        console.log(
            `built ${mode} payload at ${result.outDir} ` +
                `(payload-manifest digest ${result.digest}, launcher sha256 ${result.launcherSha256})`,
        );
    } catch (error) {
        console.error(error instanceof Error ? error.message : String(error));
        process.exit(1);
    }
}

if (import.meta.main) await main();
