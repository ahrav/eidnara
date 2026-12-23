import { createHash } from "node:crypto";
import {
    closeSync, constants, fstatSync, lstatSync, openSync, readFileSync, readSync, readdirSync, realpathSync,
    writeFileSync,
} from "node:fs";
import { builtinModules, createRequire } from "node:module";
import { isAbsolute, join, posix, resolve } from "node:path";

interface Node {
    path: string;
    source_root: string;
    source_path: string;
    kind: string;
    mode: number;
    size_bytes: number;
    sha256: string;
    dependencies: Array<{ path: string; kind: string }>;
}

interface Manifest extends Record<string, unknown> {
    harness: string;
    package: string;
    version: string;
    entrypoint: string;
    nodes: Node[];
}

/** `directory` is the bundle directory, relative to the entrypoint's npm package root. `externals` are the npm
 * package names the closure pins, each an exact version in the package's `dependencies`. `exclude` names packages
 * the bundle imports and the closure omits, such as an optional native; no directory of an excluded name may stand
 * in the `node_modules` directory of the package root or of any directory above it, where Node looks the name
 * up. */
export interface BundleSpec {
    directory: string;
    externals: string[];
    exclude: string[];
}

const MAX_MEMBER_BYTES = 256 * 1024 * 1024;
const MAX_PACKAGE_JSON_BYTES = 1024 * 1024;
const MAX_NODES = 65536;
const MAX_PATH_BYTES = 4096;
const MAX_PATH_COMPONENTS = 128;
const MAX_COMPONENT_BYTES = 255;
const MODULE = /\.(js|cjs|mjs)$/;
const EXACT_VERSION = /^\d+\.\d+\.\d+(-[0-9A-Za-z.-]+)?$/;
const PACKAGE_SPECIFIER = /^(?<name>(?:@[A-Za-z0-9][\w.~-]*\/)?[A-Za-z0-9][\w.~-]*)(?:\/.*)?$/s;
/** Bun includes `bun`, the `bun:` modules, `undici` and `ws` in `builtinModules`; Node 24 treats all of them as
 * non-builtin. A specifier counts as a builtin only when this set holds the whole specifier. */
export const NODE_BUILTINS: ReadonlySet<string> =
    new Set(builtinModules.filter((name: string) => !/^(bun($|:)|undici$|ws$)/.test(name)));
/** Node 24 registers these builtins only under the `node:` prefix, and Bun's `builtinModules` omits them. */
export const NODE_PREFIX_ONLY_BUILTINS: ReadonlySet<string> =
    new Set(["node:sea", "node:sqlite", "node:test", "node:test/reporters"]);

/** `closurePath` mirrors `validate_relative_path` in `crates/host-runtime/src/harness_closure.rs` so pinned paths
 * satisfy the closure store's path rules. */
function closurePath(path: string): boolean {
    const parts = path.split("/");
    return path.length > 0 && Buffer.byteLength(path) <= MAX_PATH_BYTES && parts.length <= MAX_PATH_COMPONENTS
        && !/[\\\u0000-\u001f\u007f]/.test(path) && !isAbsolute(path)
        && parts.every((part) => part !== "" && part !== "." && part !== ".."
            && Buffer.byteLength(part) <= MAX_COMPONENT_BYTES);
}

/** The Rust validator orders node and edge paths by their UTF-8 bytes. */
function byteOrder(left: { path: string }, right: { path: string }): number {
    return Buffer.compare(Buffer.from(left.path), Buffer.from(right.path));
}

function parseManifest(value: unknown): Manifest {
    if (value === null || typeof value !== "object" || !("nodes" in value) || !Array.isArray(value.nodes)
        || !("entrypoint" in value) || typeof value.entrypoint !== "string") {
        throw new Error("Closure manifest requires an entrypoint and nodes array");
    }
    for (const field of ["harness", "package", "version"]) {
        const text = (value as Record<string, unknown>)[field];
        if (typeof text !== "string" || text === "") {
            throw new Error("Closure manifest requires a harness, package and version");
        }
    }
    for (const node of value.nodes) {
        if (node === null || typeof node !== "object" || !Array.isArray(node.dependencies)
            || ![node.path, node.source_root, node.source_path, node.kind, node.sha256].every((field) => typeof field === "string")
            || !Number.isSafeInteger(node.mode) || !Number.isSafeInteger(node.size_bytes)
            || !node.dependencies.every((edge: unknown) => edge !== null && typeof edge === "object" && "path" in edge && typeof edge.path === "string" && "kind" in edge && typeof edge.kind === "string")) {
            throw new Error("Malformed closure node");
        }
    }
    return value as Manifest;
}

/** The bytes of the regular file at `source`, read through one no-follow descriptor whose size bounds the read. */
function readMember(source: string, path: string, maxBytes: number): Buffer {
    let fd: number;
    try {
        fd = openSync(source, constants.O_RDONLY | constants.O_NOFOLLOW | constants.O_NONBLOCK);
    } catch (cause) {
        throw new Error(`Runtime member is not a regular file: ${path}`, { cause });
    }
    try {
        const stat = fstatSync(fd);
        if (!stat.isFile()) throw new Error(`Runtime member is not a regular file: ${path}`);
        if (stat.size > maxBytes) throw new Error(`Runtime member exceeds ${maxBytes} bytes: ${path}`);
        const buffer = Buffer.allocUnsafe(stat.size + 1);
        let length = 0;
        while (length < buffer.length) {
            const count = readSync(fd, buffer, length, buffer.length - length, length);
            if (count === 0) break;
            length += count;
        }
        if (length !== stat.size) throw new Error(`Runtime member changed while it was read: ${path}`);
        return buffer.subarray(0, length);
    } finally {
        closeSync(fd);
    }
}

function packageObject(bytes: Buffer, path: string): Record<string, unknown> {
    let value: unknown;
    try { value = JSON.parse(bytes.toString("utf8")); }
    catch (cause) { throw new Error(`Cannot parse ${path}`, { cause }); }
    if (value === null || typeof value !== "object" || Array.isArray(value)) {
        throw new Error(`${path} is not an object`);
    }
    return value as Record<string, unknown>;
}

/** An absent dependency map counts as empty. */
function emptyMap(value: unknown): boolean {
    return value === undefined
        || (value !== null && typeof value === "object" && !Array.isArray(value) && Object.keys(value).length === 0);
}

/** The npm package directory nearest `path`: the path through its last `node_modules/<name>` pair. */
function npmPackageRoot(path: string): string {
    const parts = path.split("/");
    const npm = parts.lastIndexOf("node_modules", parts.length - 2);
    const end = npm + (parts[npm + 1]?.startsWith("@") ? 3 : 2);
    if (npm < 0 || parts.length <= end) throw new Error("Entrypoint is not inside an installed npm package");
    return parts.slice(0, end).join("/");
}

/** `manifest.harness` selects a `bin` entry whose path is relative to the package root. A string `bin` gives the
 * executable path for the command named by the package's unscoped name. */
function harnessBin(owner: Record<string, unknown>, manifest: Manifest): string | undefined {
    const bins = owner.bin;
    const bin = typeof bins === "string"
        ? (posix.basename(manifest.package) === manifest.harness ? bins : undefined)
        : bins !== null && typeof bins === "object" && !Array.isArray(bins) && Object.hasOwn(bins, manifest.harness)
            ? (bins as Record<string, unknown>)[manifest.harness] : undefined;
    if (typeof bin !== "string") return undefined;
    const normalized = posix.normalize(bin);
    return closurePath(normalized) ? normalized : undefined;
}

export type SpecifierClass =
    | { kind: "relative" }
    | { kind: "builtin" }
    | { kind: "package"; name: string };

/** Node resolves a `./` or `../` specifier from the importing module's directory, loads a `node:` specifier whose
 * name it registers and a name in `NODE_BUILTINS` as a builtin, and uses package lookup for bare package specifiers
 * outside `NODE_BUILTINS`. `classifySpecifier` throws `Unknown Node builtin: ${specifier}` for an unknown `node:`
 * specifier. */
export function classifySpecifier(specifier: string): SpecifierClass {
    if (specifier.startsWith("./") || specifier.startsWith("../") || specifier === "." || specifier === "..") {
        return { kind: "relative" };
    }
    if (specifier.startsWith("node:")) {
        if (NODE_BUILTINS.has(specifier.slice("node:".length)) || NODE_PREFIX_ONLY_BUILTINS.has(specifier)) {
            return { kind: "builtin" };
        }
        throw new Error(`Unknown Node builtin: ${specifier}`);
    }
    if (NODE_BUILTINS.has(specifier)) return { kind: "builtin" };
    const name = PACKAGE_SPECIFIER.exec(specifier)?.groups?.name;
    if (name === undefined) throw new Error(`Unrecognized import specifier: ${JSON.stringify(specifier)}`);
    return { kind: "package", name };
}

const transpiler = new Bun.Transpiler({ loader: "js" });

/** The import specifiers Bun's transpiler finds in one module's parsed syntax: static imports and re-exports,
 * `require` calls, and `import()` with a string argument. */
export function scanSpecifiers(source: string, path = "module"): string[] {
    const text = source.startsWith("#!") ? `//${source.slice(2)}` : source;
    try {
        return transpiler.scanImports(text).map((entry) => entry.path);
    } catch (cause) {
        throw new Error(`Cannot parse ${path}`, { cause });
    }
}

export function completeRuntimeClosure(input: unknown, sourceRoots: Record<string, string>, bundle: BundleSpec): {
    manifest: Manifest;
    added: string[];
    scanned: string[];
    relativeRequests: number;
    externals: string[];
    excluded: string[];
} {
    const manifest = structuredClone(parseManifest(input));
    const nodes = new Map(manifest.nodes.map((node) => [node.path, node]));
    if (nodes.size !== manifest.nodes.length) throw new Error("Duplicate closure node");
    const entrypoint = nodes.get(manifest.entrypoint);
    if (!entrypoint || !closurePath(entrypoint.source_path) || entrypoint.path !== entrypoint.source_path) {
        throw new Error("Runtime completion requires an unchanged relative entrypoint path");
    }
    const packageRoot = npmPackageRoot(entrypoint.path);
    if (!closurePath(bundle.directory)
        || bundle.directory.split("/").some((part) => part.toLowerCase() === "node_modules")) {
        throw new Error("Bundle directory must be a relative path without node_modules");
    }
    const bundleRoot = posix.join(packageRoot, bundle.directory);
    if (!entrypoint.path.startsWith(`${bundleRoot}/`)) {
        throw new Error("Bundle completion requires the entrypoint inside the bundle directory");
    }
    const externals = new Set(bundle.externals);
    const exclude = new Set(bundle.exclude);
    if (externals.size !== bundle.externals.length || exclude.size !== bundle.exclude.length
        || bundle.externals.some((name) => exclude.has(name))) {
        throw new Error("Each --external and --exclude name must be given once");
    }
    const root = sourceRoots[entrypoint.source_root];
    if (!root || !isAbsolute(root)) throw new Error(`Missing absolute source root: ${entrypoint.source_root}`);
    const rootEnd = root.length > 1 ? root.replace(/\/+$/, "") : root;
    if (!lstatSync(rootEnd, { throwIfNoEntry: false })?.isDirectory()) {
        throw new Error(`Source root is not a real directory: ${root}`);
    }
    const realRoot = realpathSync(rootEnd);
    const added: string[] = [];
    const visited = new Set<string>();
    const edges = new Set(entrypoint.dependencies.map((edge) => edge.path));

    const assertRealDirectory = (directory: string): void => {
        let current = realRoot;
        for (const part of directory.split("/")) {
            current = join(current, part);
            if (!lstatSync(current, { throwIfNoEntry: false })?.isDirectory()) {
                throw new Error(`Runtime directory is not a real in-tree directory: ${directory}`);
            }
        }
    };
    const pinFile = (path: string, inspect?: (bytes: Buffer) => void, maxBytes = MAX_MEMBER_BYTES): void => {
        if (!closurePath(path)) throw new Error(`Runtime member path is not a closure path: ${JSON.stringify(path)}`);
        const bytes = readMember(join(realRoot, path), path, maxBytes);
        const sha256 = createHash("sha256").update(bytes).digest("hex");
        const name = posix.basename(path);
        const kind = name.endsWith(".node") ? "native_addon" : MODULE.test(name) ? "module" : "data";
        const previous = nodes.get(path);
        if (previous) {
            if (previous.source_path !== path || previous.source_root !== entrypoint.source_root
                || previous.kind !== kind
                || previous.mode !== 0o600 || previous.sha256 !== sha256 || previous.size_bytes !== bytes.length) {
                throw new Error(`Existing runtime pin differs: ${path}`);
            }
        } else {
            if (nodes.size >= MAX_NODES) throw new Error("Runtime closure exceeds 65536 nodes");
            nodes.set(path, { path, source_path:path, source_root:entrypoint.source_root, kind, mode:0o600,
                size_bytes:bytes.length, sha256, dependencies:[] });
            added.push(path);
        }
        if (path !== entrypoint.path && !edges.has(path)) {
            entrypoint.dependencies.push({ path, kind:kind === "native_addon" ? "native" : "finite_dynamic" });
            edges.add(path);
        }
        visited.add(path);
        inspect?.(bytes);
    };
    const readPackage = (directory: string): Record<string, unknown> => {
        assertRealDirectory(directory);
        const path = posix.join(directory, "package.json");
        let value: Record<string, unknown> = {};
        pinFile(path, (bytes) => { value = packageObject(bytes, path); }, MAX_PACKAGE_JSON_BYTES);
        return value;
    };
    const pinTree = (top: string, onModule?: (path: string, source: string) => void): void => {
        assertRealDirectory(top);
        const pending = [top];
        for (let directory = pending.pop(); directory !== undefined; directory = pending.pop()) {
            for (const entry of readdirSync(join(realRoot, directory), { withFileTypes: true })) {
                const path = posix.join(directory, entry.name);
                if (entry.isDirectory()) {
                    if (entry.name.toLowerCase() === "node_modules") {
                        throw new Error(`Nested node_modules directory: ${path}`);
                    }
                    pending.push(path);
                } else if (entry.isFile()) {
                    pinFile(path, onModule && MODULE.test(entry.name)
                        ? (bytes) => onModule(path, bytes.toString("utf8")) : undefined,
                    entry.name === "package.json" ? MAX_PACKAGE_JSON_BYTES : MAX_MEMBER_BYTES);
                } else {
                    throw new Error(`Runtime member is not a regular file or directory: ${path}`);
                }
            }
        }
    };

    const owner = readPackage(packageRoot);
    if (owner.name !== manifest.package || owner.version !== manifest.version) {
        throw new Error(`Installed ${String(owner.name)}@${String(owner.version)} is not the manifest's `
            + `${manifest.package}@${manifest.version}`);
    }
    const bin = harnessBin(owner, manifest);
    if (bin === undefined || posix.join(packageRoot, bin) !== entrypoint.path) {
        throw new Error(`Entrypoint is not the ${manifest.harness} bin of ${manifest.package}`);
    }
    const declared = owner.dependencies;
    if (!emptyMap(declared) && (declared === null || typeof declared !== "object" || Array.isArray(declared))) {
        throw new Error(`${manifest.package} declares malformed dependencies`);
    }
    const pins = (declared ?? {}) as Record<string, unknown>;
    // An intervening node_modules would take lookup precedence over the package root's node_modules, and an
    // intervening package.json would introduce a closer package scope. The bundle directory is checked as a real
    // directory first, so the listing reads directories inside the source root.
    assertRealDirectory(bundleRoot);
    for (let directory = posix.dirname(bundleRoot); directory !== packageRoot; directory = posix.dirname(directory)) {
        const names: string[] = readdirSync(join(realRoot, directory));
        if (names.some((name) => name.toLowerCase() === "node_modules")) {
            throw new Error(`node_modules directory between the bundle and the package root: ${directory}`);
        }
        if (names.includes("package.json")) {
            throw new Error(`package.json between the bundle and the package root: ${directory}`);
        }
    }

    const specifiers = new Map<string, Set<string>>();
    const relatives: Array<{ path: string; specifier: string; target: string }> = [];
    pinTree(bundleRoot, (path, source) => {
        for (const specifier of scanSpecifiers(source, path)) {
            const found = classifySpecifier(specifier);
            if (found.kind === "relative") {
                // An ES module import decodes a percent escape in its URL and a CommonJS require reads it as written,
                // so a request that holds a percent sign names no one file for both.
                if (specifier.includes("%")) {
                    throw new Error(`${path} imports ${specifier}, which holds a percent sign`);
                }
                const target = posix.join(posix.dirname(path), specifier);
                if (target !== bundleRoot && !target.startsWith(`${bundleRoot}/`)) {
                    throw new Error(`${path} imports ${specifier}, which leaves the bundle directory`);
                }
                relatives.push({ path, specifier, target });
                continue;
            }
            if (found.kind !== "package") continue;
            if (!specifiers.has(found.name)) specifiers.set(found.name, new Set());
            specifiers.get(found.name)?.add(specifier);
        }
    });
    // For a relative request without a percent sign, a CommonJS require loads the exact existing file it spells before
    // it tries an extension, a directory index or a directory's package.json, and an ES module import loads that
    // file alone, so a scanned relative request that names a pinned bundle file loads that file in the copy.
    for (const { path, specifier, target } of relatives) {
        if (!visited.has(target)) {
            throw new Error(`${path} imports ${specifier}, which names no file of the bundle`);
        }
    }
    const scanned = [...specifiers.keys()].sort();
    const fromRoot = createRequire(join(realRoot, packageRoot, "package.json"));
    const resolved = (specifier: string): string | undefined => {
        try { return fromRoot.resolve(specifier); }
        catch { return undefined; }
    };
    /** `lookupDirectory` returns the first `node_modules/<name>` entry on Node's lookup path from the package root,
     * even when that entry is a dangling symlink. */
    const lookupDirectory = (name: string): string | undefined => {
        for (let directory = packageRoot; ; directory = posix.dirname(directory)) {
            if (posix.basename(directory) !== "node_modules") {
                const candidate = directory === "." ? `node_modules/${name}` : `${directory}/node_modules/${name}`;
                if (lstatSync(join(realRoot, candidate), { throwIfNoEntry: false }) !== undefined) return candidate;
            }
            if (directory === ".") return undefined;
        }
    };
    for (const name of scanned) {
        if (!externals.has(name) && !exclude.has(name)) {
            throw new Error(`The import scan found ${name}, which is neither a pinned external nor excluded`);
        }
    }
    for (const name of [...exclude].sort()) {
        if (!specifiers.has(name)) throw new Error(`The import scan did not find excluded ${name}`);
        for (let directory = join(realRoot, packageRoot); ; directory = posix.dirname(directory)) {
            const candidate = join(directory, "node_modules", name);
            if (posix.basename(directory) !== "node_modules"
                && lstatSync(candidate, { throwIfNoEntry: false }) !== undefined) {
                throw new Error(`Excluded ${name} is installed at ${candidate}`);
            }
            if (directory === posix.dirname(directory)) break;
        }
    }
    const pinnedExternals: string[] = [];
    for (const name of [...externals].sort()) {
        const pin = pins[name];
        if (typeof pin !== "string" || !EXACT_VERSION.test(pin)) {
            throw new Error(`External ${name} is not an exact version in the package's dependencies`);
        }
        const directory = lookupDirectory(name);
        if (directory === undefined) throw new Error(`External ${name} does not resolve from ${packageRoot}`);
        // The package's metadata and members pass the link, type and size checks before the resolver reads them.
        const installed = readPackage(directory);
        if (installed.name !== name || installed.version !== pin) {
            throw new Error(`External ${name} at ${directory} is ${String(installed.name)}@`
                + `${String(installed.version)}, not its pin ${pin}`);
        }
        for (const field of ["dependencies", "optionalDependencies", "peerDependencies"]) {
            if (!emptyMap(installed[field])) throw new Error(`External ${name} declares ${field}`);
        }
        pinTree(directory);
        const inside = `${join(realRoot, directory)}/`;
        for (const specifier of new Set([name, ...specifiers.get(name) ?? []])) {
            const target = resolved(specifier);
            if (target === undefined) throw new Error(`External ${specifier} does not resolve from ${packageRoot}`);
            if (!target.startsWith(inside)) {
                throw new Error(`External ${specifier} resolves outside ${directory}: ${target}`);
            }
        }
        pinnedExternals.push(`${name}@${pin}`);
    }
    const roots = new Map<string, string>();
    if (typeof manifest.interpreter === "string") roots.set(manifest.interpreter, "interpreter");
    if (typeof manifest.executable === "string") roots.set(manifest.executable, "executable");
    for (const extension of Array.isArray(manifest.extensions) ? manifest.extensions : []) {
        if (typeof extension === "string") roots.set(extension, "extension");
    }
    for (const node of nodes.values()) {
        if (!visited.has(node.path) && roots.get(node.path) !== node.kind) {
            throw new Error(`Existing runtime pin is outside the walked inventory: ${node.path}`);
        }
    }
    entrypoint.dependencies.sort(byteOrder);
    manifest.nodes = [...nodes.values()].sort(byteOrder);
    return { manifest, added:added.sort(), scanned, relativeRequests:relatives.length, externals:pinnedExternals,
        excluded:[...exclude].sort() };
}

/** Space=2 matches Rust's serde_json::to_value followed by to_vec_pretty for
 * these string/integer-only manifests; space=0 keeps release files compact.
 * The Rust manifest_digest test remains the digest authority. */
export function canonicalManifest(manifest: Manifest, space: 0 | 2 = 2): string {
    const keys = new Set<string>();
    const collectKeys = (value: unknown): void => {
        if (Array.isArray(value)) {
            for (const child of value) collectKeys(child);
        } else if (value !== null && typeof value === "object") {
            for (const [key, child] of Object.entries(value)) { keys.add(key); collectKeys(child); }
        }
    };
    collectKeys(manifest);
    return JSON.stringify(manifest, [...keys].sort(), space);
}

if (import.meta.main) {
    const [file, ...args] = process.argv.slice(2);
    const usage = "Usage: bun scripts/complete-harness-runtime.ts <manifest> <source-root=absolute-path>..."
        + " --bundle=<dir> [--external=<name>]... [--exclude=<name>]... [--write]";
    if (!file) throw new Error(usage);
    const roots: Record<string, string> = Object.create(null);
    const externals: string[] = [];
    const exclude: string[] = [];
    let directory: string | undefined;
    for (const arg of args) {
        if (arg === "--write") continue;
        if (arg.startsWith("--bundle=")) {
            if (directory !== undefined) throw new Error("Expected one --bundle");
            directory = arg.slice("--bundle=".length);
            continue;
        }
        if (arg.startsWith("--external=")) { externals.push(arg.slice("--external=".length)); continue; }
        if (arg.startsWith("--exclude=")) { exclude.push(arg.slice("--exclude=".length)); continue; }
        const equals = arg.indexOf("=");
        if (arg.startsWith("-") || equals <= 0 || roots[arg.slice(0, equals)] !== undefined) {
            throw new Error("Expected distinct source-root=absolute-path arguments");
        }
        roots[arg.slice(0, equals)] = arg.slice(equals + 1);
    }
    if (directory === undefined) throw new Error(`--bundle=<dir> is required. ${usage}`);
    let input: unknown;
    try { input = JSON.parse(readFileSync(resolve(file), "utf8")); }
    catch (cause) { throw new Error("Cannot read closure manifest JSON", { cause }); }
    const result = completeRuntimeClosure(input, roots, { directory, externals, exclude });
    const canonical = canonicalManifest(result.manifest);
    if (Buffer.byteLength(canonical) > 16 * 1024 * 1024) throw new Error("Canonical manifest exceeds 16 MiB");
    if (args.includes("--write")) writeFileSync(resolve(file), `${canonicalManifest(result.manifest, 0)}\n`);
    console.log(JSON.stringify({ addedCount:result.added.length, added:result.added.slice(0,40),
        omittedFromDisplay:Math.max(0,result.added.length-40), scanned:result.scanned,
        relativeRequests:result.relativeRequests, externals:result.externals, excluded:result.excluded,
        nodes:result.manifest.nodes.length,
        sha256:createHash("sha256").update(canonical).digest("hex"), written:args.includes("--write") }, null, 2));
}
