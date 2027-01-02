import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import {
    existsSync,
    lstatSync,
    mkdirSync,
    mkdtempSync,
    readFileSync,
    realpathSync,
    renameSync,
    rmSync,
    writeFileSync,
} from "node:fs";
import { homedir } from "node:os";
import { dirname, join } from "node:path";
import { lockedHarnessClosures } from "@eidnara/opencode/shared/runner-offer";
import { realDirectory, requireOwnedPath, requireTrustedAncestors } from "../atomic-publish";
import type { BedrockCredentials } from "./sigv4";

const REPO_ROOT = join(import.meta.dir, "../../../..");
/** The release lock names each closure's manifest, so a moved pin needs no edit here. */
const [OPENCODE] = lockedHarnessClosures("opencode");
const [PI] = lockedHarnessClosures("pi");
const OPENCODE_MANIFEST = join(REPO_ROOT, OPENCODE?.manifest_path ?? "");
const PI_MANIFEST = join(REPO_ROOT, PI?.manifest_path ?? "");
const REDIRECT_EXTENSION = "extensions/bedrock-redirect.mjs";

interface ClosureNode {
    path: string;
    source_root: string;
    source_path: string;
    kind: string;
    mode: number;
    size_bytes: number;
    sha256: string;
    dependencies: Array<{ path: string; kind: string }>;
}

interface ClosureManifest {
    source_roots: string[];
    executable: string | null;
    interpreter: string | null;
    entrypoint: string | null;
    extensions: string[];
    nodes: ClosureNode[];
    version: string;
    package: string;
    [field: string]: unknown;
}

export interface HarnessRuntimeSources {
    /** The directory holding the pinned OpenCode binary as `opencode.exe`. */
    opencodeRoot: string;
    /** The directory holding the pinned Node binary as `node`. */
    nodeRoot: string;
}

const readManifest = (path: string): ClosureManifest =>
    JSON.parse(readFileSync(path, "utf8")) as ClosureManifest;

const sha256File = (path: string): string =>
    createHash("sha256").update(readFileSync(path)).digest("hex");

/**
 * The command's resolved file by Bun's lookup: on the PATH the process started with, where an
 * empty component names no directory. A start by name that passes no `env` looks it up the same.
 */
function onPath(command: string): string | undefined {
    const path = Bun.which(command);
    return path ? realpathSync(path) : undefined;
}

function pinnedNode(manifest: ClosureManifest, path: string): ClosureNode {
    const node = manifest.nodes.find((candidate) => candidate.path === path);
    if (!node) throw new Error(`release manifest lacks ${path}`);
    return node;
}

/**
 * Finds the pinned OpenCode and Node binaries on PATH, each checked against the hash its
 * release manifest pins. A missing or different binary is a skip reason.
 */
export function detectHarnessRuntimeSources():
    | { ok: true; sources: HarnessRuntimeSources }
    | { ok: false; reason: string } {
    if (!onPath("npm")) return { ok: false, reason: "npm is not on PATH" };
    const opencode = pinnedOpencodeOnPath();
    if (!opencode.ok) return opencode;
    const node = pinnedNodeOnPath();
    if (!node.ok) return node;
    return { ok: true, sources: { opencodeRoot: opencode.root, nodeRoot: node.root } };
}

/**
 * The `opencode` on PATH is the release the OpenCode closure pins. `binary` is the file the
 * check hashed and `root` its directory.
 */
export function pinnedOpencodeOnPath():
    | { ok: true; root: string; binary: string }
    | { ok: false; reason: string } {
    if (!OPENCODE) return { ok: false, reason: "no OpenCode is pinned for this machine" };
    const opencode = readManifest(OPENCODE_MANIFEST);
    const opencodePath = onPath("opencode");
    if (!opencodePath) return { ok: false, reason: "opencode is not on PATH" };
    const opencodeNode = pinnedNode(opencode, opencode.executable as string);
    const opencodeBinary = join(dirname(opencodePath), opencodeNode.source_path);
    if (!existsSync(opencodeBinary) || sha256File(opencodeBinary) !== opencodeNode.sha256) {
        return { ok: false, reason: `opencode on PATH is not the pinned ${opencode.version}` };
    }
    return { ok: true, root: dirname(opencodeBinary), binary: opencodeBinary };
}

/** Throws where `opencode` on PATH starts another file than the one beside it that the check hashed. */
export function requireStartedOpencode(
    started = onPath("opencode"),
    pinned = pinnedOpencodeOnPath(),
): void {
    if (!pinned.ok) throw new Error(pinned.reason);
    if (started !== realpathSync(pinned.binary))
        throw new Error(`${started} is not the pinned OpenCode beside it`);
}

/** The `node` on PATH is the runtime the Pi closure pins; `root` holds its binary. */
export function pinnedNodeOnPath(): { ok: true; root: string } | { ok: false; reason: string } {
    if (!PI) return { ok: false, reason: "no Pi is pinned for this machine" };
    const pi = readManifest(PI_MANIFEST);
    const nodePath = onPath("node");
    if (!nodePath) return { ok: false, reason: "node is not on PATH" };
    const nodeNode = pinnedNode(pi, pi.interpreter as string);
    if (sha256File(nodePath) !== nodeNode.sha256) {
        return { ok: false, reason: "node on PATH is not the Node runtime the Pi closure pins" };
    }
    return { ok: true, root: dirname(nodePath) };
}

/** The release of a harness that its closure pins. */
export function pinnedVersion(harness: "opencode" | "pi"): string {
    return readManifest(harness === "pi" ? PI_MANIFEST : OPENCODE_MANIFEST).version;
}

export interface PiInstallOptions {
    cacheRoot?: string;
    manifest?: ClosureManifest;
    install?: (prefix: string, manifest: ClosureManifest) => void;
}

function defaultPiInstallCache(): string {
    const cache = process.env.XDG_CACHE_HOME;
    return join(
        cache !== undefined && cache.startsWith("/") ? cache : join(homedir(), ".cache"),
        "eidnara",
        "e2e",
    );
}

function npmGlobalInstall(prefix: string, manifest: ClosureManifest): void {
    const installed = spawnSync(
        "npm",
        [
            "install",
            "--global",
            "--ignore-scripts",
            "--no-audit",
            "--no-fund",
            "--omit=dev",
            "--prefix",
            prefix,
            `${manifest.package}@${manifest.version}`,
        ],
        { encoding: "utf8", timeout: 300_000, killSignal: "SIGKILL" },
    );
    if (installed.status !== 0) {
        throw new Error(
            `npm install of ${manifest.package}@${manifest.version} failed: ${installed.stderr}`,
        );
    }
}

function ownerPrivateDirectory(path: string): boolean {
    const stat = lstatSync(path, { throwIfNoEntry: false });
    return (
        stat?.isDirectory() === true && stat.uid === process.getuid?.() && (stat.mode & 0o022) === 0
    );
}

/** Where `ensurePiInstall` leaves the pinned Pi, installed or not. */
export function piInstallRoot(cacheRoot = defaultPiInstallCache()): string {
    return join(realDirectory(cacheRoot), `pi-${PI?.manifest_sha256}`, "lib");
}

/**
 * `options.cacheRoot` defaults to `eidnara/e2e` under an absolute `XDG_CACHE_HOME` or under `~/.cache`.
 * `ensurePiInstall` canonicalizes the cache path, checks its ancestors before and after creating the cache directory,
 * and requires each component it created to be this user's directory. The cache must be this user's directory with
 * mode 0700, which grants traversal to the owner alone. The closure digest names the install prefix. When the
 * prefix is absent, `ensurePiInstall` installs into a staging directory, checks the staged files against the
 * `pi-install` pins, and renames the staging directory to the prefix when the pins match. The rename also replaces an
 * empty directory that appears at the prefix during the install. `ensurePiInstall` reuses an existing prefix, or one
 * another run renamed into place first, when it is this user's directory closed to other users' writes and its pins
 * match; otherwise the error names the prefix to delete before retrying. The returned `lib` directory is the
 * closure's `pi-install` source root.
 */
export function ensurePiInstall(options: PiInstallOptions = {}): string {
    const pi = options.manifest ?? readManifest(PI_MANIFEST);
    const root = piInstallRoot(options.cacheRoot);
    const prefix = dirname(root);
    const cache = dirname(prefix);
    let existing = cache;
    while (lstatSync(existing, { throwIfNoEntry: false }) === undefined)
        existing = dirname(existing);
    if (lstatSync(existing).isSymbolicLink()) throw new Error(`${existing} is a symbolic link`);
    requireTrustedAncestors(cache);
    mkdirSync(cache, { recursive: true, mode: 0o700 });
    requireTrustedAncestors(cache);
    requireOwnedPath(cache, existing);
    const owned = lstatSync(cache);
    if (owned.uid !== process.getuid?.() || (owned.mode & 0o777) !== 0o700) {
        throw new Error(
            `Pi install cache ${cache} must be a directory this user owns with mode 0700`,
        );
    }
    const standing = (): string => {
        let mismatch: string | undefined;
        try {
            mismatch = ownerPrivateDirectory(prefix)
                ? piInstallMismatch(pi, root)
                : "a prefix another user can write or a link";
        } catch (error) {
            mismatch = error instanceof Error ? error.message : String(error);
        }
        if (mismatch === undefined) return root;
        throw new Error(`Pi install ${prefix} is not whole (${mismatch}); delete it and run again`);
    };
    if (lstatSync(prefix, { throwIfNoEntry: false }) !== undefined) return standing();
    const stage = mkdtempSync(`${prefix}.stage-`);
    try {
        (options.install ?? npmGlobalInstall)(stage, pi);
        const mismatch = piInstallMismatch(pi, join(stage, "lib"));
        if (mismatch !== undefined) {
            throw new Error(`${pi.package}@${pi.version} installed with ${mismatch}`);
        }
        try {
            renameSync(stage, prefix);
        } catch (error) {
            const code = (error as NodeJS.ErrnoException).code;
            if (code !== "ENOTEMPTY" && code !== "EEXIST") throw error;
            return standing();
        }
        return root;
    } finally {
        rmSync(stage, { recursive: true, force: true });
    }
}

export function piClosureEntrypoint(
    root: string,
    manifest: ClosureManifest = readManifest(PI_MANIFEST),
): string {
    return join(root, pinnedNode(manifest, manifest.entrypoint as string).source_path);
}

/**
 * The first way the install at `root` differs from the closure's `pi-install` pins: `root` and every directory
 * below it on a pinned path must be a real directory, and each pinned file a regular file of its pinned size and
 * SHA-256. `undefined` when every pin matches.
 */
function piInstallMismatch(pi: ClosureManifest, root: string): string | undefined {
    const checked = new Set<string>();
    const isRealDirectory = (path: string): boolean => {
        if (checked.has(path)) return true;
        const real = lstatSync(path, { throwIfNoEntry: false })?.isDirectory() === true;
        if (real) checked.add(path);
        return real;
    };
    if (!isRealDirectory(root)) return "no real install directory";
    for (const node of pi.nodes.filter((candidate) => candidate.source_root === "pi-install")) {
        let directory = root;
        for (const part of node.source_path.split("/").slice(0, -1)) {
            directory = join(directory, part);
            if (!isRealDirectory(directory))
                return `${node.source_path} below a missing or linked directory`;
        }
        const path = join(root, node.source_path);
        const stat = lstatSync(path, { throwIfNoEntry: false });
        if (
            stat?.isFile() !== true ||
            stat.size !== node.size_bytes ||
            sha256File(path) !== node.sha256
        ) {
            return `${node.source_path} unlike its pin`;
        }
    }
    return undefined;
}

/**
 * Writes a `--harness-runtime` file for `direct_host_fixture`: both release closures verbatim,
 * except that the Pi closure gains one provider extension pointing `amazon-bedrock` at the
 * peer's HTTP/2 listener and `anthropic` at the sentinel. OpenCode's inline config names the
 * same two endpoints. The backends see only `credentials` as envelope rows.
 */
export function writeHarnessRuntime(args: {
    dir: string;
    sources: HarnessRuntimeSources;
    piInstall: string;
    opencodeBaseUrl: string;
    piBaseUrl: string;
    /** `anthropicSentinelUrl` receives any Anthropic request either closure makes. */
    anthropicSentinelUrl: string;
    credentials: BedrockCredentials;
}): string {
    const redirectRoot = join(args.dir, "redirect");
    mkdirSync(redirectRoot, { recursive: true, mode: 0o700 });
    const extensionFile = join(redirectRoot, "bedrock-redirect.mjs");
    writeFileSync(
        extensionFile,
        `export default function (pi) {\n    pi.registerProvider("amazon-bedrock", { baseUrl: ${JSON.stringify(args.piBaseUrl)} });\n    pi.registerProvider("anthropic", { baseUrl: ${JSON.stringify(args.anthropicSentinelUrl)} });\n}\n`,
        { mode: 0o600 },
    );
    const extensionBytes = readFileSync(extensionFile);
    const pi = readManifest(PI_MANIFEST);
    pi.source_roots = [...pi.source_roots, "redirect"].sort();
    pi.extensions = [REDIRECT_EXTENSION];
    pi.nodes = [
        ...pi.nodes,
        {
            path: REDIRECT_EXTENSION,
            source_root: "redirect",
            source_path: "bedrock-redirect.mjs",
            kind: "extension",
            mode: 0o600,
            size_bytes: extensionBytes.length,
            sha256: createHash("sha256").update(extensionBytes).digest("hex"),
            dependencies: [],
        },
    ].sort((left, right) => (left.path < right.path ? -1 : left.path > right.path ? 1 : 0));
    const credentials: Array<[string, string]> = [
        ["AWS_ACCESS_KEY_ID", args.credentials.accessKeyId],
        ["AWS_SECRET_ACCESS_KEY", args.credentials.secretAccessKey],
        ["AWS_REGION", args.credentials.region],
    ];
    if (args.credentials.sessionToken !== undefined) {
        credentials.push(["AWS_SESSION_TOKEN", args.credentials.sessionToken]);
    }
    const path = join(args.dir, "harness-runtime.json");
    writeFileSync(
        path,
        JSON.stringify({
            opencode: {
                manifest: readManifest(OPENCODE_MANIFEST),
                source_roots: { runtime: args.sources.opencodeRoot },
            },
            pi: {
                manifest: pi,
                source_roots: {
                    "pi-install": args.piInstall,
                    redirect: redirectRoot,
                    runtime: args.sources.nodeRoot,
                },
            },
            opencode_provider_base_urls: {
                "amazon-bedrock": args.opencodeBaseUrl,
                anthropic: args.anthropicSentinelUrl,
            },
            credentials,
        }),
        { mode: 0o600 },
    );
    return path;
}
