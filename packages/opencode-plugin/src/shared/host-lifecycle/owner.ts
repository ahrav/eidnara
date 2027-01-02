import { createHash } from "node:crypto";
import {
    closeSync,
    constants as fsConstants,
    fstatSync,
    lstatSync,
    openSync,
    readSync,
    type Stats,
} from "node:fs";
import { join, resolve } from "node:path";
import hostRelease from "../../../../../release/host-release.json";
import { hasParentPathComponent } from "../path-spelling";
import {
    BootstrapError,
    checkStagingAccess,
    openBootstrapDirectory,
    type RetainedBootstrap,
    resolvePayloadPackageDir,
    revalidateRetainedBootstrap,
    stageBootstrap,
} from "./bootstrap";
import { managedSubtreePath } from "./paths";

const SHA256_RE = /^[0-9a-f]{64}$/;
/** serde_json's default recursion limit is 128, counted so the 128th open container fails; 127 nested containers parse. */
const MAX_JSON_DEPTH = 127;
/** A high surrogate not followed by a low one, or a low surrogate not preceded by a high one; `u` flag matching by code point pairs the valid ones. */
const LONE_SURROGATE_RE = /\p{Surrogate}/u;
const MAX_METADATA_BYTES = 1024 * 1024;
/** `MAX_PATH_BYTES` and `MAX_PATH_COMPONENTS` must match the limits enforced by `validate_rel_path` in `crates/host-runtime/src/generation.rs`. */
const MAX_PATH_BYTES = 4096;
const MAX_PATH_COMPONENTS = 128;
const LAUNCHER_REL_PATH = "payload/bin/eidnara-host";
/** The manifest schema `eidnara-host` accepts in trusted mode. */
const PAYLOAD_MANIFEST_SCHEMA = "eidnara.payload-manifest/v1";
/** Key sets `deny_unknown_fields` enforces on `TrustedPayloadManifest` in `crates/daemon/src/bin/eidnara-host.rs`. */
const MANIFEST_KEYS = [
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
];
const RELEASE_KEYS = ["id", "version"];
const PACKAGE_KEYS = ["name", "version", "target"];
const FILE_KEYS = ["path", "type", "size", "mode", "sha256"];
/** `fatal` rejects invalid UTF-8 as `serde_json::from_slice` does; `ignoreBOM` preserves a byte-order mark so `JSON.parse` rejects it. */
const STRICT_UTF8 = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });

export type PayloadTarget = "linux-x64-gnu";

export interface PreparedManagedLaunchTarget {
    kind: "retained-fd";
    fd: number;
    retained: RetainedBootstrap;
    /**
     * The digest the daemon's `--payload-manifest-digest` argument carries.
     * Every installed payload stages through the daemon's trusted path, which
     * accepts `mode: "production"` and, in debug builds, `mode: "development"`.
     */
    payloadManifestDigest: string | undefined;
    payloadDir?: string;
    /** Set where this call has just copied the launcher, whose sync is then the caller's to ask for. */
    isNewCopy?: true;
}

export interface PrepareManagedLaunchTargetOptions {
    dataRoot: string;
    /** Start of the lexical `node_modules` walk; unused once `explicitExternalRoot` is set. */
    declaringParentRoot?: string;
    target: PayloadTarget;
    /** Whether a missing or stale retained bootstrap may be staged from the package; observation never stages. */
    allowStaging: boolean;
    explicitExternalRoot?: string;
}

type ResolveVerifiedPayloadOptions = Omit<
    PrepareManagedLaunchTargetOptions,
    "dataRoot" | "allowStaging"
>;

/** A package whose manifest verified and whose files have the listed type, size, and mode; the digests the daemon and the retained bootstrap are keyed by. */
interface VerifiedPayload {
    payloadDir: string;
    launcherPath: string;
    payloadManifestDigest: string | undefined;
    launcherDigest: string;
}

function fail(message: string): never {
    throw new BootstrapError("native_payload_invalid", message);
}

function sha256(value: Buffer): string {
    return createHash("sha256").update(value).digest("hex");
}

/**
 * UTF-8 byte comparison matches Rust `str` ordering for `trusted_payload_sources`.
 * A JS relational comparison orders UTF-16 code units, which disagrees whenever
 * a BMP character at or above U+E000 meets an astral character.
 */
function compareManifestPaths(a: string, b: string): number {
    return Buffer.compare(Buffer.from(a, "utf8"), Buffer.from(b, "utf8"));
}

/**
 * Checks one manifest entry and its file's type, size, and mode, and reads none of the file's bytes.
 *
 * The bytes are hashed where they are used: the launcher when it is staged and when a process takes
 * the staged one to run it (`bootstrap.ts`), the addon when `@eidnara/shm-native` loads it, and every
 * file when `eidnara-host` copies it into a generation (`GenerationStore::stage`). A process that
 * joins a running daemon uses the addon alone, and the model has 600 MB, which this thread would
 * hash while the harness stands still.
 */
function checkManifestFile(packageDir: string, raw: unknown, previous: string | null): string {
    const entry = exactRecord(raw, FILE_KEYS, "payload manifest file");
    const path = entry.path;
    if (
        typeof path !== "string" ||
        !path.startsWith("payload/") ||
        Buffer.byteLength(path) > MAX_PATH_BYTES ||
        path.split("/").length > MAX_PATH_COMPONENTS ||
        path.split("/").some((part) => part.length === 0 || part === "." || part === "..") ||
        (previous !== null && compareManifestPaths(previous, path) >= 0) ||
        entry.type !== "file" ||
        !Number.isSafeInteger(entry.size) ||
        (entry.size as number) <= 0 ||
        (entry.mode !== "644" && entry.mode !== "755") ||
        typeof entry.sha256 !== "string" ||
        !SHA256_RE.test(entry.sha256)
    ) {
        fail("payload manifest file entry is invalid");
    }
    let stat: Stats;
    try {
        stat = lstatSync(join(packageDir, path));
    } catch {
        fail("payload file is absent or not reachable");
    }
    // npm leaves the permission bits to the installer's umask: 644 lands as 600 under 077 and as 664 under 002. A file may lack declared bits and may have the group's write bit, and no other bit beyond them. Whoever uses the bytes hashes them, as said above.
    const admittedMode = Number.parseInt(entry.mode, 8) | 0o020;
    if (!stat.isFile() || stat.size !== entry.size || (stat.mode & 0o777 & ~admittedMode) !== 0) {
        fail("payload file metadata does not match its manifest");
    }
    return path;
}

function readNoFollowBytes(path: string, label: string): Buffer {
    let fd: number;
    try {
        fd = openSync(path, fsConstants.O_RDONLY | fsConstants.O_NOFOLLOW | fsConstants.O_NONBLOCK);
    } catch {
        fail(`${label} is not an openable regular file`);
    }
    try {
        const stat = fstatSync(fd);
        if (!stat.isFile() || stat.size <= 0 || stat.size > MAX_METADATA_BYTES) {
            fail(`${label} size or type is invalid`);
        }
        // An in-place append can race with `fstatSync`; the extra byte detects growth without an EOF-bounded read.
        const buffer = Buffer.allocUnsafe(stat.size + 1);
        let position = 0;
        for (;;) {
            const count = readSync(fd, buffer, position, buffer.length - position, position);
            if (count === 0) break;
            position += count;
            if (position > stat.size) fail(`${label} grew during verification`);
        }
        if (position !== stat.size) fail(`${label} shrank during verification`);
        return buffer.subarray(0, position);
    } finally {
        closeSync(fd);
    }
}

/**
 * Input `JSON.parse` accepts that `serde_json::from_slice::<TrustedPayloadManifest>` rejects. `text` has already passed `JSON.parse`, so the scan assumes well-formed input.
 *
 * A repeated key: `JSON.parse` keeps the last, serde fails on the duplicate. A number outside f64: `JSON.parse` yields `Infinity`, serde fails. A `size` with a fraction or exponent: `JSON.parse` yields the plain integer, serde's `u64` rejects a float. A lone surrogate escape such as `\ud800`: `JSON.parse` yields an ill-formed string, serde fails because the value is not UTF-8. Nesting past serde's recursion limit: `JSON.parse` has no fixed limit, serde fails.
 */
function serdeRejection(text: string): string | null {
    // One frame per open container: a key set for an object, `null` for an array.
    const frames: (Set<string> | null)[] = [];
    let expectKey = false;
    let lastKey = "";
    for (let i = 0; i < text.length; i++) {
        const ch = text[i];
        if (ch === '"') {
            const start = i;
            for (i++; text[i] !== '"'; i++) if (text[i] === "\\") i++;
            const literal = JSON.parse(text.slice(start, i + 1)) as string;
            if (LONE_SURROGATE_RE.test(literal)) return "holds a lone surrogate escape";
            const frame = frames.at(-1);
            if (expectKey && frame) {
                if (frame.has(literal)) return "repeats a key";
                frame.add(literal);
                lastKey = literal;
                expectKey = false;
            }
        } else if (ch === "-" || (ch >= "0" && ch <= "9")) {
            const start = i;
            while (i + 1 < text.length && /[-+.0-9eE]/.test(text[i + 1] as string)) i++;
            const token = text.slice(start, i + 1);
            if (!Number.isFinite(Number(token))) return "holds a number out of range";
            // `frames` identifies file entries; `platform_floor` remains a free-form serde `Value` and may contain floats.
            const inFileEntry =
                frames.length === 3 && frames[1] === null && frames[2] instanceof Set;
            if (inFileEntry && lastKey === "size" && !/^(0|[1-9][0-9]*)$/.test(token)) {
                return "holds a size that is not an integer literal";
            }
        } else if (ch === "{" || ch === "[") {
            frames.push(ch === "{" ? new Set() : null);
            if (frames.length > MAX_JSON_DEPTH) return "nests deeper than the daemon parses";
            expectKey = ch === "{";
        } else if (ch === "}" || ch === "]") {
            frames.pop();
            expectKey = false;
        } else if (ch === ",") {
            expectKey = frames.at(-1) instanceof Set;
        }
    }
    return null;
}

function parseJson(bytes: Buffer, label: string): unknown {
    let text: string;
    let value: unknown;
    try {
        text = STRICT_UTF8.decode(bytes);
        value = JSON.parse(text) as unknown;
    } catch {
        fail(`${label} is malformed`);
    }
    const rejection = serdeRejection(text);
    if (rejection !== null) fail(`${label} ${rejection}`);
    return value;
}

function readNoFollowJson(path: string, label: string): unknown {
    return parseJson(readNoFollowBytes(path, label), label);
}

function record(value: unknown, label: string): Record<string, unknown> {
    if (value === null || typeof value !== "object" || Array.isArray(value)) {
        fail(`${label} must be an object`);
    }
    return value as Record<string, unknown>;
}

function exactRecord(
    value: unknown,
    keys: readonly string[],
    label: string,
): Record<string, unknown> {
    const entry = record(value, label);
    const present = Object.keys(entry);
    if (present.length !== keys.length || !keys.every((key) => Object.hasOwn(entry, key))) {
        fail(`${label} keys do not match the trusted-mode schema`);
    }
    return entry;
}

function bootstrapDir(dataRoot: string): string {
    // Reject a parent segment before joining the parts, which would erase it.
    if (hasParentPathComponent(dataRoot)) {
        throw new BootstrapError("data_dir_insecure", "the data root contains a parent segment");
    }
    return join(managedSubtreePath(dataRoot), "host-bootstrap", hostRelease.release.version);
}

function retainedTarget(
    retained: RetainedBootstrap,
    payloadManifestDigest: string | undefined,
    payloadDir?: string,
): PreparedManagedLaunchTarget {
    return {
        kind: "retained-fd",
        fd: retained.fd,
        retained,
        payloadManifestDigest,
        ...(payloadDir === undefined ? {} : { payloadDir }),
    };
}

/**
 * The manifest digest is over the file's bytes with one trailing newline
 * stripped, the same bytes `eidnara-host` digests before it trusts a payload,
 * so this is the value the daemon's `--payload-manifest-digest` argument must
 * carry.
 */
function manifestDigest(bytes: Buffer): string {
    return sha256(bytes.subarray(0, bytes.length - (bytes.at(-1) === 0x0a ? 1 : 0)));
}

/** The digest of the manifest that lies in `packageDir` now, of whatever release, or `undefined` where it cannot be read. */
export function currentManifestDigest(packageDir: string): string | undefined {
    try {
        const file = join(packageDir, "payload-manifest.json");
        return manifestDigest(readNoFollowBytes(file, "payload manifest"));
    } catch {
        return undefined;
    }
}

/**
 * `release_contract_sha256` and `production_inputs_lock_sha256` get a shape
 * check only: the daemon holds the release files' bytes via `include_str!`,
 * this module holds the parsed contract, so equality is not computable here.
 */
function verifyPackage(packageDir: string, target: PayloadTarget): VerifiedPayload {
    const packageJson = record(
        readNoFollowJson(join(packageDir, "package.json"), "package.json"),
        "package.json",
    );
    const payloads: readonly string[] = hostRelease.packages.payloads;
    if (
        typeof packageJson.name !== "string" ||
        !payloads.includes(packageJson.name) ||
        packageJson.version !== hostRelease.release.version
    ) {
        fail("payload package identity does not match the release contract");
    }
    const manifestBytes = readNoFollowBytes(
        join(packageDir, "payload-manifest.json"),
        "payload manifest",
    );
    const manifest = exactRecord(
        parseJson(manifestBytes, "payload manifest"),
        MANIFEST_KEYS,
        "payload manifest",
    );
    if (manifest.schema !== PAYLOAD_MANIFEST_SCHEMA) {
        fail("payload manifest schema is not the trusted-mode schema");
    }
    const release = exactRecord(manifest.release, RELEASE_KEYS, "payload manifest release");
    if (
        release.id !== hostRelease.release.id ||
        release.version !== hostRelease.release.version ||
        typeof manifest.release_contract_sha256 !== "string" ||
        !SHA256_RE.test(manifest.release_contract_sha256) ||
        typeof manifest.production_inputs_lock_sha256 !== "string" ||
        !SHA256_RE.test(manifest.production_inputs_lock_sha256) ||
        typeof manifest.local_embeddings !== "string"
    ) {
        fail("payload manifest release identity does not match the release contract");
    }
    const identity = exactRecord(manifest.package, PACKAGE_KEYS, "payload manifest package");
    if (
        identity.name !== packageJson.name ||
        identity.version !== hostRelease.release.version ||
        identity.target !== target ||
        manifest.launcher !== LAUNCHER_REL_PATH
    ) {
        fail("payload manifest identity does not match its package");
    }
    if (!Array.isArray(manifest.files)) fail("payload manifest files must be an array");
    let previous: string | null = null;
    for (const raw of manifest.files) {
        previous = checkManifestFile(packageDir, raw, previous);
    }
    const launcher = manifest.files.find(
        (raw) =>
            raw !== null &&
            typeof raw === "object" &&
            (raw as Record<string, unknown>).path === LAUNCHER_REL_PATH,
    ) as Record<string, unknown> | undefined;
    if (typeof launcher?.sha256 !== "string" || launcher.mode !== "755") {
        fail("payload manifest names no executable launcher file");
    }
    if (manifest.mode !== "production" && manifest.mode !== "development") {
        fail("payload manifest mode is neither production nor development");
    }
    return {
        payloadDir: packageDir,
        launcherPath: join(packageDir, LAUNCHER_REL_PATH),
        payloadManifestDigest: manifestDigest(manifestBytes),
        launcherDigest: launcher.sha256,
    };
}

/** The contract's payload package for a target; package names end in the target triple. */
export function payloadPackageFor(target: PayloadTarget): string {
    const payloads: readonly string[] = hostRelease.packages.payloads;
    const name = payloads.find((candidate) => candidate.endsWith(`-${target}`));
    if (name === undefined) fail(`release contract names no payload package for ${target}`);
    return name;
}

/** `runNativeLifecycle` rejects a relative `--payload-dir`; the daemon it spawns runs with `cwd: "/"`. */
export function resolveVerifiedPayload(options: ResolveVerifiedPayloadOptions): VerifiedPayload {
    const resolution = resolvePayloadPackageDir({
        packageName: payloadPackageFor(options.target),
        ...(options.declaringParentRoot === undefined
            ? {}
            : { declaringParentRoot: resolve(options.declaringParentRoot) }),
        ...(options.explicitExternalRoot === undefined
            ? {}
            : { explicitExternalRoot: resolve(options.explicitExternalRoot) }),
    });
    if (!resolution.ok) throw new BootstrapError(resolution.reason, resolution.detail);
    return verifyPackage(resolution.packageDir, options.target);
}

/**
 * Resolves the launch target for the installed payload: the retained bootstrap
 * staged from its launcher when one exists, or a fresh staging when the caller
 * allows it. The manifest is read to learn the digests either way; only staging
 * writes.
 */
export function prepareManagedLaunchTarget(
    options: PrepareManagedLaunchTargetOptions,
): PreparedManagedLaunchTarget | null {
    const destDir = bootstrapDir(options.dataRoot);
    const existing = openBootstrapDirectory(destDir, "lookup", options.dataRoot);
    let payload: VerifiedPayload;
    try {
        payload = resolveVerifiedPayload(options);
        if (existing !== null) {
            try {
                return retainedTarget(
                    revalidateRetainedBootstrap(
                        join(destDir, payload.launcherDigest),
                        payload.launcherDigest,
                        existing,
                    ),
                    payload.payloadManifestDigest,
                    payload.payloadDir,
                );
            } catch (error) {
                if (!(error instanceof BootstrapError)) throw error;
            }
        }
    } finally {
        if (existing !== null) closeSync(existing);
    }
    if (!options.allowStaging) {
        checkStagingAccess(destDir, options.dataRoot);
        return null;
    }
    const staged = stageBootstrap({
        sourcePath: payload.launcherPath,
        destDir,
        dataRoot: options.dataRoot,
        expectedSha256: payload.launcherDigest,
    });
    return {
        ...retainedTarget(staged, payload.payloadManifestDigest, payload.payloadDir),
        isNewCopy: true,
    };
}
