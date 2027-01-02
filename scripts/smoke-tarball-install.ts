import {
    chmodSync,
    existsSync,
    mkdirSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    rmSync,
    statSync,
    writeFileSync,
} from "node:fs";
import { createHash } from "node:crypto";
import { tmpdir } from "node:os";
import { basename, dirname, join, relative } from "node:path";
import { fileURLToPath } from "node:url";

import {
    SEARCH_ADMISSION_RECORDS,
    cargoBuildExampleArgs,
    invalidOverrideMessage,
    prebuiltOverride,
    workspaceExampleBinary,
} from "../packages/e2e-tests/src/rust-runner/daemon-examples";
import { othersCanRename } from "../packages/opencode-plugin/src/shared/safe-ancestor";
import { canonicalJson } from "./build-host-payload";
import { isRecord, lockedInputs } from "./host-inputs";
import { OWN_PLATFORM, packageDir, PLATFORMS } from "./platform-table";

const rootDir = join(dirname(fileURLToPath(import.meta.url)), "..");
const VERSION = "0.1.0";
const PAYLOAD_PACKAGE = OWN_PLATFORM.package;
const PACKAGE_DIRS: Record<string, string> = {
    "@eidnara/shm-native": "packages/shm-native",
    "@eidnara/opencode": "packages/opencode-plugin",
    "@eidnara/pi": "packages/pi-plugin",
    "@eidnara/cli": "packages/cli",
    [PAYLOAD_PACKAGE]: packageDir(OWN_PLATFORM),
};
const ORT_LIBRARY = "payload/ort/libonnxruntime.so";
const BUNDLE_MANIFEST = "payload/model/gte-modernbert-base-f32/manifest.json";
const LOCKED_INPUTS = lockedInputs(rootDir);
const PAYLOAD_FILES = [
    "payload-manifest.json",
    "payload/bin/eidnara-host",
    "payload/native/shm_native.node",
    ...LOCKED_INPUTS.map((input) => input.payload_path),
];
/** Locked inputs fetched from upstream, keyed by their path in the extracted payload tarball. */
const LOCKED_THIRD_PARTY = new Map(
    LOCKED_INPUTS.filter((input) => !input.source.startsWith("repo:")).map((input) => [
        join(PAYLOAD_PACKAGE.slice("@eidnara/".length), "package", input.payload_path),
        input.sha256,
    ]),
);
/** The locked hard budget for embedding certification, which begins when the daemon first needs the model. */
const CERTIFICATION_BUDGET_MS = certificationBudgetMs();
/**
 * What status may lag behind the records at most: the daemon looks for them every 5 seconds, and
 * `host.status` answers from a health poll that is 30 seconds apart while nothing starts.
 */
const LANE_OBSERVATION_LAG_MS = 35_000;
const LANE_BUDGET_MS = CERTIFICATION_BUDGET_MS + LANE_OBSERVATION_LAG_MS;
/** Polling outlasts the budget so a miss reports its elapsed time instead of a bare timeout. */
const LANE_SETTLE_TIMEOUT_MS = 2 * LANE_BUDGET_MS;
/** Packages an operator installs directly. */
const PARENT_PACKAGES = ["@eidnara/opencode", "@eidnara/pi", "@eidnara/cli"];
const PAYLOAD_PACKAGES = PLATFORMS.filter((row) => row.named_by_packages).map((row) => row.package);
/** The `@eidnara/*` edges each packed manifest must declare, all pinned to VERSION. */
const LEAF_EDGES: Record<
    string,
    { dependencies: string[]; optionalDependencies: string[] }
> = {
    "@eidnara/opencode": {
        dependencies: ["@eidnara/shm-native"],
        optionalDependencies: PAYLOAD_PACKAGES,
    },
    "@eidnara/pi": {
        dependencies: ["@eidnara/shm-native"],
        optionalDependencies: PAYLOAD_PACKAGES,
    },
    "@eidnara/cli": {
        dependencies: ["@eidnara/shm-native"],
        optionalDependencies: PAYLOAD_PACKAGES,
    },
    "@eidnara/shm-native": {
        dependencies: [],
        optionalDependencies: PAYLOAD_PACKAGES,
    },
};
const PAYLOAD_TARBALL = [
    "LICENSE",
    "NOTICE",
    "README.md",
    "package.json",
    ...PAYLOAD_FILES,
]
    .map((path) => `package/${path}`)
    .sort();
const LOCKED_PLATFORMS: Record<string, { closures: { pi: Record<string, { manifest_path: string }> } }> = JSON.parse(
    readFileSync(join(rootDir, "release/production-inputs.lock.json"), "utf8"),
).platforms;
/** The files of each pinned Pi, which setup and doctor of the CLI compare a Pi with. */
const PI_MANIFESTS = Object.values(LOCKED_PLATFORMS)
    .flatMap(({ closures }) => Object.values(closures.pi))
    .map(({ manifest_path }) => `package/dist/${basename(manifest_path)}`);
const TEST_FILE = /\.test\./;
type Pattern = string | RegExp;
interface TarballRule {
    /** Every entry must match one of these; anything else is a stray release artifact. */
    allows: Pattern[];
    /** Each of these must match at least one entry. */
    ships: Pattern[];
    /** None of these may match any entry. */
    omits: RegExp[];
}
// npm adds these from the package root whatever `files` says.
const NPM_ALWAYS = /^package\/(README|LICENSE|LICENCE|NOTICE)[^/]*$/i;
const TARBALL_RULES: Record<string, TarballRule> = {
    "@eidnara/opencode": {
        allows: [
            NPM_ALWAYS,
            "package/package.json",
            /^package\/dist\/[^/]+\.js$/,
            /^package\/dist\/.+\.d\.ts(\.map)?$/,
            /^package\/src\/tui\/./,
            /^package\/src\/tui-compiled\/./,
            "package/src/features/context/defaults.ts",
            "package/src/features/context/project-identity.ts",
            /^package\/src\/shared\/./,
            /^package\/src\/config\/./,
            /^package\/src\/agents\/./,
        ],
        ships: [
            "package/dist/index.js",
            "package/src/tui/entry.mjs",
            /^package\/src\/tui-compiled\/./,
            "package/src/features/context/defaults.ts",
            "package/src/features/context/project-identity.ts",
            /^package\/src\/shared\/./,
            /^package\/src\/config\/./,
            /^package\/src\/agents\/./,
        ],
        omits: [
            /^package\/dist\/tui\//,
            /^package\/dist\/tui-compiled\//,
            /^package\/dist\/testing\//,
            TEST_FILE,
            /\.typecheck\./,
            /^package\/src\/__tests__\//,
            /^package\/test-preload\.ts$/,
        ],
    },
    "@eidnara/pi": {
        allows: [
            NPM_ALWAYS,
            "package/package.json",
            /^package\/dist\/[^/]+\.js$/,
        ],
        ships: ["package/dist/index.js", "package/dist/subagent-entry.js"],
        omits: [TEST_FILE],
    },
    "@eidnara/cli": {
        allows: [
            NPM_ALWAYS,
            "package/package.json",
            "package/dist/index.js",
            "package/dist/dispatch.js",
            ...PI_MANIFESTS,
        ],
        ships: ["package/dist/index.js", "package/dist/dispatch.js", ...PI_MANIFESTS],
        omits: [TEST_FILE],
    },
    "@eidnara/shm-native": {
        allows: [
            NPM_ALWAYS,
            "package/package.json",
            "package/index.js",
            "package/index.ts",
            "package/platforms.ts",
        ],
        ships: ["package/index.js", "package/index.ts", "package/platforms.ts", "package/package.json"],
        omits: [],
    },
};
const FORBIDDEN_EVERYWHERE = [
    /\/features\/context\/memory\//,
    /\/storage/,
    /\/memory_classifier\//,
    /\/embedding/,
];
// Mirrors the `Predecessor tokens` step in `.github/workflows/ci.yml`; the bracketed
// characters keep this file itself from matching that step's `git grep`.
const PREDECESSOR_TOKENS = new RegExp(
    "(^|[^0-9a-z])(c[o]rtex[-_\\s]*kit|magi[c][-_\\s]*context|claustru[m]|m[c]tx|m[c])([^0-9a-z]|$)" +
        "|(^|[^0-9a-z])c[k][-_]" +
        "|(^|[^0-9a-z])(primitives|host)[@][0-9a-f]{7,40}([^0-9a-z]|$)" +
        '|"(source_)?repo"\\s*:\\s*"(primitives|host)"',
    "i",
);
// Exits non-zero unless each package exposes the entry point its host loads.
// OpenCode reads `{ id, server }` from the root export and `{ id, tui }` from `./tui`.
// Pi calls the default export with its extension API.
// The installed payload must expose a tokenizer that returns a positive safe integer.
const IMPORT_PROBE = [
    'const a = await import("@eidnara/opencode");',
    'const t = await import("@eidnara/opencode/tui");',
    'const p = await import("@eidnara/pi");',
    'const n = await import("@eidnara/shm-native");',
    "const problems = [];",
    'if (typeof a.default?.id !== "string" || typeof a.default?.server !== "function")',
    '    problems.push("@eidnara/opencode default lacks { id, server }");',
    'if (typeof t.default?.id !== "string" || typeof t.default?.tui !== "function")',
    '    problems.push("@eidnara/opencode/tui default lacks { id, tui }");',
    'if (typeof p.default !== "function") problems.push("@eidnara/pi default is not callable");',
    "try {",
    '    const count = n.estimateTokens("hello world");',
    "    if (!Number.isSafeInteger(count) || count < 1)",
    '        problems.push(`@eidnara/shm-native estimateTokens returned ${String(count)}`);',
    "} catch (error) {",
    '    problems.push(`@eidnara/shm-native estimateTokens threw: ${error instanceof Error ? error.message : String(error)}`);',
    "}",
    'if (problems.length > 0) { console.error(problems.join("\\n")); process.exit(1); }',
    'console.log("opencode, opencode/tui, pi, shm-native tokenizer");',
].join("\n");
const START_TIMEOUT_MS = 180_000;
const DEFAULT_TIMEOUT_MS = 60_000;
const CARGO_TIMEOUT_MS = 1_200_000;

class SmokeFailure extends Error {}

const failures: string[] = [];

/** Prints one line per check; a failure is recorded and stops the run so later steps do not act on broken state. */
function assert(
    condition: boolean,
    message: string,
    detail?: string,
): asserts condition {
    if (condition) {
        console.log(`  ok  ${message}`);
        return;
    }
    const text =
        detail === undefined || detail === ""
            ? message
            : `${message}: ${detail}`;
    failures.push(text);
    console.log(`FAIL  ${text}`);
    throw new SmokeFailure(text);
}

interface RunOptions {
    cwd?: string;
    env?: Record<string, string>;
    /** The command and all that it starts run under this umask in place of the one of this process. */
    umask?: string;
    inherit?: boolean;
    timeoutMs?: number;
}

interface RunResult {
    code: number;
    stdout: string;
    stderr: string;
    timedOut: boolean;
}

function run(cmd: string[], options: RunOptions = {}): RunResult {
    const { umask } = options;
    const result = Bun.spawnSync({
        cmd: umask === undefined ? cmd : ["sh", "-c", 'umask "$0" && exec "$@"', umask, ...cmd],
        cwd: options.cwd ?? rootDir,
        env: options.env ?? scratchEnv(),
        stdin: "ignore",
        stdout: options.inherit ? "inherit" : "pipe",
        stderr: options.inherit ? "inherit" : "pipe",
        timeout: options.timeoutMs ?? DEFAULT_TIMEOUT_MS,
        killSignal: "SIGKILL",
    });
    const timedOut = result.exitedDueToTimeout === true;
    return {
        // A signal exit reports no exit code, so it is folded into a non-zero status.
        code:
            timedOut || result.signalCode !== undefined ? -1 : result.exitCode,
        stdout: result.stdout?.toString() ?? "",
        stderr: result.stderr?.toString() ?? "",
        timedOut,
    };
}

let tmpRoot = "";

/** Install and run steps see only PATH plus a scratch HOME so user bunfig, npmrc, and XDG state cannot leak in. */
function scratchEnv(home = join(tmpRoot, "home")): {
    PATH: string;
    HOME: string;
    XDG_DATA_HOME: string;
    XDG_CONFIG_HOME: string;
} {
    return {
        PATH: process.env.PATH ?? "",
        HOME: home,
        XDG_DATA_HOME: join(home, ".local", "share"),
        XDG_CONFIG_HOME: join(home, ".config"),
    };
}

function developerEnv(): Record<string, string> {
    const env: Record<string, string> = {};
    for (const [key, value] of Object.entries(process.env)) {
        if (value !== undefined) env[key] = value;
    }
    return env;
}

function describe(result: RunResult): string {
    if (result.timedOut) return "timed out";
    const tail = `${result.stdout}\n${result.stderr}`
        .trim()
        .split("\n")
        .slice(-12)
        .join("\n");
    return `exit ${result.code}\n${tail}`;
}

function tarballName(name: string): string {
    return `${name.slice(1).replace("/", "-")}-${VERSION}.tgz`;
}

function readJson(path: string): Record<string, unknown> {
    return JSON.parse(readFileSync(path, "utf8")) as Record<string, unknown>;
}

function assertLeafEdges(
    name: string,
    manifest: Record<string, unknown>,
): void {
    const edges = LEAF_EDGES[name];
    if (edges === undefined)
        throw new Error(`no leaf edges declared for ${name}`);
    for (const field of ["dependencies", "optionalDependencies"] as const) {
        const declared = Object.entries(
            (manifest[field] ?? {}) as Record<string, string>,
        )
            .filter(([dep]) => dep.startsWith("@eidnara/"))
            .sort();
        const expected = [...edges[field]].sort().map((dep) => [dep, VERSION]);
        assert(
            JSON.stringify(declared) === JSON.stringify(expected),
            `${name} ${field} pin ${expected.map(([dep]) => dep).join(", ") || "no @eidnara/* package"}`,
            declared.map(([dep, range]) => `${dep}@${range}`).join(", ") ||
                "none declared",
        );
    }
}

function matches(entry: string, pattern: Pattern): boolean {
    return typeof pattern === "string"
        ? entry === pattern
        : pattern.test(entry);
}

function assertEntries(
    name: string,
    entries: string[],
    rule: Partial<TarballRule>,
): void {
    if (rule.allows !== undefined) {
        const allows = rule.allows;
        const strays = entries.filter(
            (entry) => !allows.some((pattern) => matches(entry, pattern)),
        );
        assert(
            strays.length === 0,
            `${name} ships only allowlisted files`,
            strays.slice(0, 5).join(", "),
        );
    }
    for (const pattern of rule.ships ?? []) {
        assert(
            entries.some((entry) => matches(entry, pattern)),
            `${name} ships ${pattern}`,
        );
    }
    for (const pattern of rule.omits ?? []) {
        const hits = entries.filter((entry) => pattern.test(entry));
        assert(
            hits.length === 0,
            `${name} omits ${pattern}`,
            hits.slice(0, 5).join(", "),
        );
    }
}

function walkFiles(dir: string, out: string[] = []): string[] {
    for (const name of readdirSync(dir)) {
        const path = join(dir, name);
        if (statSync(path).isDirectory()) walkFiles(path, out);
        else out.push(path);
    }
    return out;
}

function readPiPeerVersions(rootDir: string): Record<string, string> {
    const manifest = JSON.parse(
        readFileSync(
            join(rootDir, "packages", "pi-plugin", "package.json"),
            "utf8",
        ),
    ) as {
        peerDependencies?: Record<string, string>;
        devDependencies?: Record<string, string>;
    };
    const versions: Record<string, string> = {};
    for (const name of Object.keys(manifest.peerDependencies ?? {})) {
        const pinned = manifest.devDependencies?.[name];
        if (pinned === undefined)
            throw new Error(`pi-plugin pins no dev version for peer ${name}`);
        versions[name] = pinned;
    }
    return versions;
}

/**
 * `lockedThirdParty` maps an extracted path to the sha256 the production-inputs lock pins for it.
 * Among files eligible for scanning, a matching lock-pinned sha256 identifies upstream data, such as a tokenizer vocabulary, that is exempt from predecessor-token checks.
 */
export function scanPredecessorTokens(
    extractedRoot: string,
    lockedThirdParty: ReadonlyMap<string, string>,
): string[] {
    const hits: string[] = [];
    for (const path of walkFiles(extractedRoot)) {
        const rel = relative(extractedRoot, path);
        if (
            rel.endsWith(".node") ||
            rel.endsWith(".tgz") ||
            rel.includes("/payload/bin/")
        )
            continue;
        const bytes = readFileSync(path);
        // A NUL byte within the first 8 KiB marks a binary, matching `grep -I`.
        if (bytes.subarray(0, 8192).includes(0)) continue;
        const locked = lockedThirdParty.get(rel);
        if (
            locked !== undefined &&
            createHash("sha256").update(bytes).digest("hex") === locked
        )
            continue;
        let text = bytes.toString("utf8");
        if (rel.endsWith(".map")) {
            // Source-map mappings encode positions, not source identifiers.
            text = JSON.stringify(JSON.parse(text), (key, value) =>
                key === "mappings" ? undefined : value,
            );
        }
        const before = hits.length;
        for (const [index, line] of text.split("\n").entries()) {
            if (PREDECESSOR_TOKENS.test(line)) {
                hits.push(`${rel}:${index + 1}: ${line.trim().slice(0, 120)}`);
            }
        }
        // The whole-file pass catches a two-word token split across a line break.
        if (hits.length === before && PREDECESSOR_TOKENS.test(text))
            hits.push(`${rel}: token spans lines`);
    }
    return hits;
}

function parseBunLock(path: string): Record<string, unknown[]> {
    const text = readFileSync(path, "utf8").replace(/,(\s*[}\]])/g, "$1");
    const lock = JSON.parse(text) as { packages?: Record<string, unknown[]> };
    return lock.packages ?? {};
}

/** Runs the installed bin as a user would: through its mode bits and `#!/usr/bin/env node`. */
function daemon(
    cli: string,
    project: string,
    action: string,
    timeoutMs = DEFAULT_TIMEOUT_MS,
    env = scratchEnv(),
    umask?: string,
) {
    const result = run([cli, "daemon", action, "--json"], {
        cwd: project,
        env,
        umask,
        timeoutMs,
    });
    return { result, parsed: parseJson(result.stdout) };
}

function parseJson(text: string): Record<string, unknown> {
    try {
        const parsed: unknown = JSON.parse(text.trim());
        return typeof parsed === "object" && parsed !== null
            ? (parsed as Record<string, unknown>)
            : {};
    } catch {
        return {};
    }
}

function assertDaemon(
    action: string,
    got: ReturnType<typeof daemon>,
    code: number,
    expected: Record<string, unknown>,
): void {
    const summary = Object.entries(expected)
        .map(([key, value]) => `${key}=${JSON.stringify(value)}`)
        .join(" ");
    assert(
        got.result.code === code &&
            Object.entries(expected).every(
                ([key, value]) => got.parsed[key] === value,
            ),
        `eidnara daemon ${action} --json exits ${code} with ${summary}`,
        describe(got.result),
    );
}

/**
 * The `package.json` and the install command that README's Install section shows, with `T` replaced by `packsDir`. A
 * section that shows two of either is refused, since nothing says which one a user takes.
 */
export function readmeInstall(
    readme: string,
    packsDir: string,
): { manifest: string; command: string } {
    const section = /^## Install\n([\s\S]*?)^## /m.exec(readme)?.[1] ?? "";
    const only = (what: string, pattern: RegExp): string => {
        const found = [...section.matchAll(pattern)].map((match) => match[1] ?? "");
        const [first] = found;
        if (first === undefined || found.length > 1)
            throw new Error(`README's Install shows ${found.length} of: ${what}`);
        return first;
    };
    const manifest = only("a package.json", /^```json\n([\s\S]*?)^```$/gm);
    const command = only("an install command", /^(.*\bnpm install\b.*)\nexport PATH=/gm);
    return { manifest: manifest.replaceAll("file:T/", `file:${packsDir}/`), command };
}

/**
 * README's `package.json` as it was while the packages' own platforms were all that there were. A user who updates keeps
 * the one that she has, so the packages may name no platform that it does not.
 */
function manifestFromBefore(manifest: string): string {
    const { optionalDependencies: _, overrides, ...rest } = JSON.parse(manifest);
    for (const row of PLATFORMS) if (!row.named_by_packages) delete overrides[row.package];
    return JSON.stringify({ ...rest, overrides });
}

const REGISTRY = join(rootDir, "packages/e2e-tests/src/prove-install/registry-process.ts");

/**
 * Installs `manifest` by `command` in `project`, with a registry of this check's in the place of npm's. Whoever published
 * a name of Eidnara's in the public one would have a package of his installed, so npm may ask for none.
 */
function installAskingNoOwnName(
    what: string,
    command: string,
    options: { project: string; manifest: string; env: Record<string, string>; umask?: string },
): void {
    const { project, manifest, env, umask } = options;
    const file = join(tmpRoot, "asked-names");
    rmSync(file, { force: true });
    const registry = Bun.spawn(["bun", REGISTRY, file], { stdout: "inherit", stderr: "inherit" });
    try {
        const started = Date.now();
        while (!existsSync(file) && Date.now() - started < DEFAULT_TIMEOUT_MS) Bun.sleepSync(50);
        writeFileSync(join(project, "package.json"), manifest);
        const [url = ""] = readFileSync(file, "utf8").split("\n");
        const install = run(["sh", "-c", command], {
            cwd: project,
            env: { ...env, NPM_CONFIG_REGISTRY: url },
            umask,
            timeoutMs: 600_000,
        });
        assert(install.code === 0, what, describe(install));
        const names = readFileSync(file, "utf8").split("\n").slice(1, -1);
        const own = names.filter((name) => name.startsWith("@eidnara"));
        assert(
            names.length > 0 && own.length === 0,
            `${what} asks the registry for ${names.length} names and for none of Eidnara's`,
            own.join(", "),
        );
    } finally {
        registry.kill();
    }
}

/** A daemon whose stop nobody confirmed can still use its files, so the scratch root stays then. */
let keepRoot = process.argv.includes("--keep");

/** Whether `daemon stop` says that the daemon is gone. An exit of 0 alone does not. */
function saysStopped({ result, parsed }: ReturnType<typeof daemon>): boolean {
    return result.code === 0 && parsed.ok === true && parsed.state === "stopped";
}

/** Stops what a failed step may have left running. */
function stopLeftover(cli: string, project: string, env = scratchEnv(), umask?: string): void {
    const asked = keepRoot;
    // Until the answer is read, and where asking for it throws, the root stays.
    keepRoot = true;
    const stop = daemon(cli, project, "stop", DEFAULT_TIMEOUT_MS, env, umask);
    if (saysStopped(stop)) {
        keepRoot = asked;
        return;
    }
    const answer = describe(stop.result);
    console.error(`no confirmed stop of a daemon started from ${project}: ${answer}`);
}

/** Each store checks the directories above it by itself, so a running daemon alone does not show that they opened. */
function assertStoresOpen(
    cli: string,
    project: string,
    env: ReturnType<typeof scratchEnv>,
    umask: string,
): void {
    const started = Date.now();
    for (;;) {
        const { parsed } = daemon(cli, project, "status", DEFAULT_TIMEOUT_MS, env, umask);
        const readiness = record(parsed.readiness);
        const states = ["storage", "kernel"].map((store) => record(readiness?.[store])?.state);
        const pending = states.some((state) => state === undefined || state === "starting");
        if (!pending || Date.now() - started > START_TIMEOUT_MS) {
            assert(
                states.every((state) => state === "ready"),
                `the memory store and the Kernel store open after an install under umask ${umask}`,
                JSON.stringify(parsed),
            );
            return;
        }
        Bun.sleepSync(250);
    }
}

/**
 * Whether an account can show the case of a home that its group may write: Eidnara takes one from a user whose group is a
 * private one, with the user's own number. On GitHub nobody reads that a case was left out, so there an account that
 * cannot show it fails the run.
 */
export function showsGroupWritableHome(
    { uid, gid, group }: { uid: number | undefined; gid: number | undefined; group: number },
    onGitHub: boolean,
): boolean {
    if (!othersCanRename({ mode: 0o775, gid: group }, { uid, gid }, false)) return true;
    const left = `a home that the group may write (uid ${uid}, gid ${gid}, its group ${group})`;
    if (onGitHub) assert(false, "this account can show the case under umask 002", left);
    console.log(`  --  not shown: ${left}`);
    return false;
}

/**
 * Installs as README says and starts the daemon from there, with every command and the home under `umask`. npm leaves
 * the permission bits to the umask, and so do the programs that make `~/.local/share`: under 002 the group may write both.
 */
function checkReadmeInstall(packsDir: string, umask: "022" | "002"): void {
    const project = join(tmpRoot, "readme-project");
    const env = scratchEnv(join(tmpRoot, "readme-home"));
    // The home and all below it get their modes from the umask, as they do from the programs of a user who has it.
    const made = run(["mkdir", "-p", project, env.XDG_DATA_HOME], { cwd: tmpRoot, env, umask });
    const home = [env.HOME, dirname(env.XDG_DATA_HOME), env.XDG_DATA_HOME];
    const modes = made.code === 0 ? home.map((dir) => statSync(dir).mode & 0o777) : [];
    const wanted = 0o777 & ~Number.parseInt(umask, 8);
    assert(
        made.code === 0 && modes.every((mode) => mode === wanted),
        `a home made under umask ${umask} has the mode ${wanted.toString(8)} down to its data directory`,
        `${modes.map((mode) => mode.toString(8)).join(", ")} ${describe(made)}`,
    );
    if (umask === "002") {
        const { gid: group } = statSync(env.XDG_DATA_HOME);
        const ids = { uid: process.geteuid?.(), gid: process.getegid?.(), group };
        if (!showsGroupWritableHome(ids, process.env.GITHUB_ACTIONS === "true"))
            for (const dir of home) chmodSync(dir, 0o755);
    }
    const { manifest, command } = readmeInstall(
        readFileSync(join(rootDir, "README.md"), "utf8"),
        packsDir,
    );
    installAskingNoOwnName(`README's install under umask ${umask}`, command, { project, manifest, env, umask });
    const cli = join(project, "node_modules", ".bin", "eidnara");
    let stopped = false;
    try {
        const start = daemon(cli, project, "start", START_TIMEOUT_MS, env, umask);
        assertDaemon(`start from README's install under umask ${umask}`, start, 0, {
            ok: true,
            state: "running",
        });
        assertStoresOpen(cli, project, env, umask);
        const stop = daemon(cli, project, "stop", DEFAULT_TIMEOUT_MS, env, umask);
        stopped = saysStopped(stop);
        assertDaemon("stop from README's install", stop, 0, { ok: true, state: "stopped" });
    } finally {
        // A start that timed out can have left a daemon behind.
        if (!stopped) stopLeftover(cli, project, env, umask);
    }
    // Both hold a copy of the payload, and the install that follows needs the room.
    for (const dir of [project, env.HOME]) rmSync(dir, { recursive: true, force: true });
}

function certificationBudgetMs(): number {
    const lock = JSON.parse(
        readFileSync(join(rootDir, "release/production-inputs.lock.json"), "utf8"),
    ) as {
        cold_start_budgets_ms?: Record<string, { hard?: unknown }>;
    };
    const hard =
        lock.cold_start_budgets_ms?.linux_local_embeddings_certification_post_publication?.hard;
    if (typeof hard !== "number" || !Number.isSafeInteger(hard) || hard <= 0)
        throw new Error("the lock names no local-embeddings certification hard budget");
    return hard;
}

interface LaneObservation {
    status: ReturnType<typeof daemon>;
    state: unknown;
    reason: unknown;
    check: Record<string, unknown> | undefined;
    /** Milliseconds from the first status read to this one. */
    elapsedMs: number;
}

function record(value: unknown): Record<string, unknown> | undefined {
    return isRecord(value) ? value : undefined;
}

/** Polls `daemon status` while the embedding lane reads one of `transient`, then reads `daemon doctor` once. */
function observedLane(cli: string, project: string, transient: readonly unknown[]): LaneObservation {
    const started = Date.now();
    for (;;) {
        const status = daemon(cli, project, "status");
        const lane = record(record(status.parsed.readiness)?.local_embeddings);
        const elapsedMs = Date.now() - started;
        if (!transient.includes(lane?.state) || elapsedMs > LANE_SETTLE_TIMEOUT_MS) {
            const doctor = daemon(cli, project, "doctor").parsed;
            const checks = Array.isArray(doctor.checks) ? doctor.checks : [];
            const check = checks
                .map(record)
                .find((candidate) => candidate?.id === "readiness.local_embeddings");
            return { status, state: lane?.state, reason: lane?.reason, check, elapsedMs };
        }
        Bun.sleepSync(250);
    }
}

/** The lane behind installed search admission records, which make the daemon load its model. */
function settledLane(cli: string, project: string): LaneObservation {
    const lane = observedLane(cli, project, ["idle", "starting"]);
    assert(
        lane.elapsedMs <= LANE_BUDGET_MS,
        `the embedding lane settles within the locked ${CERTIFICATION_BUDGET_MS} ms certification budget and ${LANE_OBSERVATION_LAG_MS} ms of status lag`,
        `${lane.elapsedMs} ms`,
    );
    return lane;
}

/** The generator of test-only search admission records; no release file holds such records. */
function admissionRecordGenerator(): string {
    const example = SEARCH_ADMISSION_RECORDS;
    const override = prebuiltOverride(process.env, example);
    if (override.kind === "invalid")
        throw new SmokeFailure(invalidOverrideMessage(example, override.path));
    if (override.kind === "file") return override.path;
    const build = run(["cargo", ...cargoBuildExampleArgs(example)], {
        env: developerEnv(),
        timeoutMs: CARGO_TIMEOUT_MS,
    });
    assert(build.code === 0, `cargo builds ${example.example}`, describe(build));
    const binary = workspaceExampleBinary(rootDir, example);
    assert(existsSync(binary), `${relative(rootDir, binary)} exists`);
    return binary;
}

/** Admits the search index in the scratch data home, as an operator would, with the installed launcher. */
function installSearchAdmission(generator: string, installedPayload: string): void {
    const out = join(tmpRoot, "admission");
    const written = run([generator, join(installedPayload, BUNDLE_MANIFEST), out]);
    assert(written.code === 0, "the search admission records are written", describe(written));
    const installed = run([
        join(installedPayload, "payload/bin/eidnara-host"),
        "install-search-admission",
        join(out, "runtime-manifest.json"),
        join(out, "campaign-evidence.json"),
    ]);
    assert(
        installed.code === 0 && installed.stdout.trim() === "installed",
        "the installed launcher admits the search records",
        describe(installed),
    );
}

/** Replaces the installed ORT library with other ELF bytes and rewrites the payload manifest to match, so payload validation passes and component initialization fails. */
function breakInstalledRuntime(installedPayload: string): void {
    const broken = readFileSync(join(installedPayload, "payload/native/shm_native.node"));
    writeFileSync(join(installedPayload, ORT_LIBRARY), broken);
    const manifestPath = join(installedPayload, "payload-manifest.json");
    const manifest = JSON.parse(readFileSync(manifestPath, "utf8")) as {
        files: { path: string; size: number; sha256: string }[];
    };
    for (const entry of manifest.files) {
        if (entry.path === ORT_LIBRARY) {
            entry.size = broken.length;
            entry.sha256 = createHash("sha256").update(broken).digest("hex");
        }
    }
    writeFileSync(manifestPath, `${canonicalJson(manifest)}\n`);
}

function main(): void {
    const payloadDir = join(rootDir, PACKAGE_DIRS[PAYLOAD_PACKAGE] ?? "");
    for (const rel of PAYLOAD_FILES) {
        if (!existsSync(join(payloadDir, rel))) {
            throw new SmokeFailure(
                `missing ${relative(rootDir, join(payloadDir, rel))}; run \`bun run payload:dev\``,
            );
        }
    }
    for (const tool of ["node", "npm"]) {
        if (Bun.which(tool) === null)
            throw new SmokeFailure(`${tool} is not on PATH`);
    }

    tmpRoot = mkdtempSync(join(tmpdir(), "eidnara-tarball-smoke-"));
    const packsDir = join(tmpRoot, "packs");
    const extractedDir = join(tmpRoot, "extracted");
    const project = join(tmpRoot, "project");
    for (const dir of [packsDir, extractedDir, project, scratchEnv().HOME]) {
        mkdirSync(dir, { recursive: true });
    }
    const cli = join(project, "node_modules", ".bin", "eidnara");
    // A start that times out after `eidnara-host` has spawned leaves a daemon
    // behind with no result to report, so cleanup keys off the attempt, not the outcome.
    let startAttempted = false;
    let stopped = false;
    try {
        const build = run(["bun", "run", "build"], {
            env: developerEnv(),
            inherit: true,
            timeoutMs: 600_000,
        });
        assert(build.code === 0, "bun run build", describe(build));
        const generator = admissionRecordGenerator();

        const tarballs: Record<string, string> = {};
        for (const [name, dir] of Object.entries(PACKAGE_DIRS)) {
            const version = readJson(
                join(rootDir, dir, "package.json"),
            ).version;
            assert(
                version === VERSION,
                `${name} is version ${VERSION}`,
                String(version),
            );
            const pack = run(
                ["npm", "pack", "--pack-destination", packsDir, "--silent"],
                {
                    cwd: join(rootDir, dir),
                    timeoutMs: 300_000,
                },
            );
            assert(pack.code === 0, `npm pack ${name}`, describe(pack));
            tarballs[name] = join(packsDir, tarballName(name));
        }
        const produced = readdirSync(packsDir).sort();
        const expected = Object.keys(PACKAGE_DIRS).map(tarballName).sort();
        assert(
            JSON.stringify(produced) === JSON.stringify(expected),
            "exactly five tarballs",
            produced.join(", "),
        );

        const listings: Record<string, string[]> = {};
        for (const [name, path] of Object.entries(tarballs)) {
            const listed = run(["tar", "-tzf", path]);
            assert(
                listed.code === 0,
                `tar lists ${tarballName(name)}`,
                describe(listed),
            );
            listings[name] = listed.stdout
                .split("\n")
                .filter((line) => line.length > 0);
        }
        for (const [name, rule] of Object.entries(TARBALL_RULES)) {
            assertEntries(name, listings[name] ?? [], rule);
        }
        const payloadEntries = [...(listings[PAYLOAD_PACKAGE] ?? [])].sort();
        assert(
            JSON.stringify(payloadEntries) === JSON.stringify(PAYLOAD_TARBALL),
            `${PAYLOAD_PACKAGE} ships exactly the payload files`,
            payloadEntries.join(", "),
        );
        assertEntries("all tarballs", Object.values(listings).flat(), {
            omits: FORBIDDEN_EVERYWHERE,
        });

        for (const [name, path] of Object.entries(tarballs)) {
            const dest = join(extractedDir, name.slice("@eidnara/".length));
            mkdirSync(dest, { recursive: true });
            const extract = run(["tar", "-xzf", path, "-C", dest], {
                timeoutMs: 300_000,
            });
            assert(extract.code === 0, `extract ${name}`, describe(extract));
        }
        for (const name of Object.keys(LEAF_EDGES)) {
            const packed = join(
                extractedDir,
                name.slice("@eidnara/".length),
                "package",
            );
            assertLeafEdges(name, readJson(join(packed, "package.json")));
        }
        const cliEntry = readFileSync(
            join(extractedDir, "cli", "package", "dist", "index.js"),
            "utf8",
        );
        assert(
            cliEntry.startsWith("#!/usr/bin/env node"),
            "@eidnara/cli dist/index.js starts with a node shebang",
        );
        const notice = readFileSync(
            join(extractedDir, PAYLOAD_PACKAGE.slice("@eidnara/".length), "package", "NOTICE"),
            "utf8",
        );
        for (const text of [
            "Copyright (c) Microsoft Corporation",
            "The above copyright notice and this permission notice shall be included in all",
            "Apache License",
            "TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION",
        ]) {
            assert(notice.includes(text), `packed NOTICE holds the license text: ${text}`);
        }
        const tokenHits = scanPredecessorTokens(extractedDir, LOCKED_THIRD_PARTY);
        assert(
            tokenHits.length === 0,
            "no predecessor tokens in extracted tarballs",
            `\n${tokenHits.join("\n")}`,
        );

        console.log(
            `      uid ${process.getuid?.()}, gid ${process.getgid?.()}, umask ${process.umask().toString(8)}`,
        );
        for (const umask of ["022", "002"] as const) checkReadmeInstall(packsDir, umask);
        if (OWN_PLATFORM.named_by_packages) {
            const project = join(tmpRoot, "update-project");
            mkdirSync(project);
            const { manifest, command } = readmeInstall(readFileSync(join(rootDir, "README.md"), "utf8"), packsDir);
            installAskingNoOwnName("an update over the package.json from before", command, {
                project,
                manifest: manifestFromBefore(manifest),
                env: scratchEnv(),
            });
            rmSync(project, { recursive: true, force: true });
        }

        const fileDeps = Object.fromEntries(
            Object.entries(tarballs).map(([name, path]) => [
                name,
                `file:${path}`,
            ]),
        );
        // README's install file names the payload package of every platform. Those of the others stand here without a payload.
        const payloadDeps: Record<string, string | undefined> = { [PAYLOAD_PACKAGE]: fileDeps[PAYLOAD_PACKAGE] };
        const otherPacks = join(tmpRoot, "other-packs");
        mkdirSync(otherPacks);
        for (const other of PLATFORMS.filter(({ target }) => target !== OWN_PLATFORM.target)) {
            const pack = run(["npm", "pack", "--pack-destination", otherPacks, "--silent"], { cwd: join(rootDir, packageDir(other)) });
            assert(pack.code === 0, `npm pack ${other.package}`, describe(pack));
            payloadDeps[other.package] = `file:${join(otherPacks, tarballName(other.package))}`;
        }
        // The Pi extension declares its host packages as optional peers because Pi provides them at load time; the smoke project stands in for Pi, so it installs the pinned versions the package develops against.
        const piPeers = readPiPeerVersions(rootDir);
        // The leaves are absent from `dependencies` so a parent that forgets to declare one fails here.
        const manifest = {
            name: "eidnara-smoke",
            private: true,
            type: "module",
            dependencies: {
                ...Object.fromEntries(
                    PARENT_PACKAGES.map((name) => [name, fileDeps[name]]),
                ),
                ...piPeers,
            },
            optionalDependencies: payloadDeps,
            overrides: {
                "@eidnara/shm-native": fileDeps["@eidnara/shm-native"],
                ...payloadDeps,
            },
        };
        writeFileSync(
            join(project, "package.json"),
            `${JSON.stringify(manifest, null, 2)}\n`,
        );
        const install = run(["bun", "install"], {
            cwd: project,
            timeoutMs: 600_000,
        });
        assert(
            install.code === 0,
            "bun install from tarballs",
            describe(install),
        );
        const noisy = `${install.stdout}\n${install.stderr}`
            .split("\n")
            .filter((line) => line.includes("@eidnara/"))
            .filter(
                (line) =>
                    /warn/i.test(line) || line.includes("registry.npmjs.org"),
            );
        assert(
            noisy.length === 0,
            "bun install neither warns about nor fetches @eidnara/* from the registry",
            noisy.join("\n"),
        );
        const lockPackages = parseBunLock(join(project, "bun.lock"));
        for (const name of Object.keys(PACKAGE_DIRS)) {
            const resolution = String(lockPackages[name]?.[0] ?? "");
            console.log(`      ${name} -> ${resolution}`);
            assert(
                resolution.includes(".tgz"),
                `${name} resolves to a tarball in bun.lock`,
                resolution,
            );
        }
        const installedPayload = join(project, "node_modules", PAYLOAD_PACKAGE);
        for (const rel of PAYLOAD_FILES) {
            assert(
                existsSync(join(installedPayload, rel)),
                `installed ${PAYLOAD_PACKAGE}/${rel}`,
            );
        }
        const launcherMode =
            statSync(join(installedPayload, "payload/bin/eidnara-host")).mode &
            0o777;
        assert(
            (launcherMode & ~0o020) === 0o755,
            "installed launcher mode is 0755, or 0775 under a umask that lets the group write",
            launcherMode.toString(8),
        );

        const imports = run(["bun", "-e", IMPORT_PROBE], { cwd: project });
        assert(
            imports.code === 0,
            `bun imports the installed plugins with usable entry points (${imports.stdout.trim()})`,
            describe(imports),
        );

        // statSync follows the .bin symlink, so this is the mode of the shipped dist/index.js.
        const cliMode = statSync(cli).mode & 0o777;
        assert(
            (cliMode & 0o111) !== 0,
            "installed eidnara bin is executable",
            cliMode.toString(8),
        );
        const version = run([cli, "--version"], { cwd: project });
        assert(
            version.code === 0 && version.stdout.trim() === VERSION,
            `eidnara --version prints ${VERSION}`,
            describe(version),
        );
        startAttempted = true;
        const start = daemon(cli, project, "start", START_TIMEOUT_MS);
        assertDaemon("start", start, 0, {
            schema: "eidnara.daemon/v1",
            command: "start",
            ok: true,
            state: "running",
        });
        const connection = join(
            scratchEnv().XDG_DATA_HOME,
            "eidnara",
            "run",
            "connection.json",
        );
        assert(
            existsSync(connection),
            `${relative(tmpRoot, connection)} exists`,
        );
        const idle = observedLane(cli, project, []);
        assert(
            idle.state === "idle" &&
                idle.reason === "healthy" &&
                idle.check?.status === "pass",
            "a stock installation leaves the embedding model unloaded, and daemon doctor passes it",
            JSON.stringify({ status: idle.status.parsed.readiness, check: idle.check }),
        );
        // The records make the daemon need the model, so its load proves that the shipped runtime works on this machine.
        installSearchAdmission(generator, installedPayload);
        const ready = settledLane(cli, project);
        assertDaemon("status", ready.status, 0, {
            ok: true,
            state: "running",
            command: "status",
        });
        assert(
            ready.state === "ready" &&
                ready.reason === "healthy" &&
                ready.check?.status === "pass",
            "the installed payload's embedding lane reports ready in daemon status and passes daemon doctor",
            JSON.stringify({ status: ready.status.parsed.readiness, check: ready.check }),
        );
        // A read that a busy machine held past its second leaves the block out until the daemon's next health report.
        const queueDeadline = performance.now() + 2 * LANE_OBSERVATION_LAG_MS;
        let queued = ready.status;
        while (queued.parsed.memory_capture === undefined && performance.now() < queueDeadline) {
            Bun.sleepSync(250);
            queued = daemon(cli, project, "status");
        }
        assertDaemon("status", queued, 0, { ok: true, state: "running", command: "status" });
        const { sampled_at_ms, ...counts } = record(queued.parsed.memory_capture) ?? {};
        const empty = {
            waiting: 0,
            leased: 0,
            retrying: 0,
            paused: 0,
            prepared: 0,
            oldest_pending_age_ms: 0,
            next_pause_end_in_ms: 0,
            stored: 0,
            given_up: 0,
            ended: 0,
            refused: 0,
        };
        assert(
            Number(sampled_at_ms) > 0 && Bun.deepEquals(counts, empty),
            "daemon status holds the twelve counts of the daemon's capture queue",
            describe(queued.result),
        );
        // The shipped review commands reach the running daemon through the
        // installed transport.
        const reviewStatus = run([cli, "review", "status", "--json"], {
            cwd: project,
        });
        const reviewStatusJson = parseJson(reviewStatus.stdout);
        const reviewCounters = reviewStatusJson.counters;
        const reviewState = reviewStatusJson.memory_reviewer_state;
        assert(
            reviewStatus.code === 0 &&
                reviewStatusJson.kind === "status" &&
                typeof reviewState === "string" &&
                ["ready", "starting", "unavailable"].includes(reviewState) &&
                typeof reviewCounters === "object" &&
                reviewCounters !== null,
            "eidnara review status --json exits 0 with kind=status and a reported store state",
            describe(reviewStatus),
        );
        assert(
            reviewState !== "ready" ||
                Object.values(reviewCounters as Record<string, unknown>).some(
                    (value) => typeof value === "number",
                ),
            "eidnara review status --json reports at least one counter for a ready store",
            describe(reviewStatus),
        );
        for (const [action, argv] of [
            ["list", ["review", "list", "--project", project, "--json"]],
            [
                "show",
                ["review", "show", "e".repeat(64), "--project", project, "--json"],
            ],
        ] as const) {
            const result = run([cli, ...argv], { cwd: project });
            const parsed = parseJson(result.stdout);
            assert(
                result.code === 1 &&
                    (parsed.kind === "terminal" || parsed.kind === "state"),
                `eidnara review ${action} --json on an unbound project exits 1 with a decoded refusal`,
                describe(result),
            );
        }
        const stop = daemon(cli, project, "stop");
        stopped = saysStopped(stop);
        assertDaemon("stop", stop, 0, {
            ok: true,
            state: "stopped",
            command: "stop",
        });
        assertDaemon("status", daemon(cli, project, "status"), 1, {
            ok: false,
            state: "stopped",
            reason: "not_running",
        });

        breakInstalledRuntime(installedPayload);
        stopped = false;
        const restart = daemon(cli, project, "start", START_TIMEOUT_MS);
        assertDaemon("start with an ORT library that fails to initialize", restart, 0, {
            ok: true,
            state: "running",
        });
        const degraded = settledLane(cli, project);
        assert(
            degraded.state === "degraded" &&
                degraded.reason === "local_embeddings_degraded" &&
                degraded.check?.status === "fail" &&
                degraded.check?.reason === "local_embeddings_degraded",
            "a validated payload whose embedding component fails reports degraded in daemon status and daemon doctor",
            JSON.stringify({ status: degraded.status.parsed.readiness, check: degraded.check }),
        );
        stopped = saysStopped(daemon(cli, project, "stop"));
    } finally {
        if (startAttempted && !stopped) stopLeftover(cli, project);
        if (keepRoot) console.log(`kept ${tmpRoot}`);
        else rmSync(tmpRoot, { recursive: true, force: true });
    }
}

if (import.meta.main) {
    try {
        main();
        console.log("tarball smoke: ok");
    } catch (error) {
        if (!(error instanceof SmokeFailure)) {
            failures.push(
                error instanceof Error
                    ? (error.stack ?? error.message)
                    : String(error),
            );
        }
        console.error(`tarball smoke: ${failures.length} check(s) failed`);
        for (const failure of failures) console.error(`  - ${failure}`);
        process.exit(1);
    }
}
