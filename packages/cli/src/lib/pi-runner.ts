import { spawn } from "node:child_process";
import { createHash } from "node:crypto";
import {
    existsSync,
    lstatSync,
    mkdirSync,
    readdirSync,
    readFileSync,
    realpathSync,
    renameSync,
    rmSync,
    statfsSync,
    writeFileSync,
} from "node:fs";
import { basename, dirname, join } from "node:path";
import { daemonJobs } from "@eidnara/opencode/shared/credential-notice";
import { besideItsParent } from "@eidnara/opencode/shared/harness-closure-fit";
import {
    type BootstrapError,
    checkPlatform,
    checkStagingAccess,
} from "@eidnara/opencode/shared/host-lifecycle/bootstrap";
import {
    admitLifecycleFilesystem,
    dataRootFitsSetupSocket,
    fetchedForPath,
    fetchedPiPath,
    fetchedPiRoots,
    isFetchedFor,
    managedSubtreePath,
    type RunningPi,
    resolveLifecycleDataRoot,
} from "@eidnara/opencode/shared/host-lifecycle/paths";
import { refusedRootObstacle, startObstacle } from "@eidnara/opencode/shared/host-lifecycle/policy";
import { sanitizeDiagnosticText } from "@eidnara/opencode/shared/redaction";
import { pinnedReleases } from "@eidnara/opencode/shared/runner-notice";
import npmPackage from "../../../../release/pi-runner/package.json";
import npmLock from "../../../../release/pi-runner/package-lock.json";
import productionInputs from "../../../../release/production-inputs.lock.json";
import { findOnPath, isExecutableFile } from "./find-on-path";
import { getPiNodeProgram, piEntrypoint } from "./pi-helpers";
import type { PromptIO } from "./prompts";
import { printableLine } from "./terminal-text";

/** A release of Pi that the daemon makes its own Pi calls with, as the lock writes it. */
interface PinnedPi {
    readonly version: string;
    readonly closure: {
        readonly sha256: string;
        readonly manifest_path: string;
        readonly platforms: readonly string[];
        readonly anchors: { readonly "pi-install": { readonly source_path: string } };
    };
}

/** Declared, since the type that the compiler reads from the lock has `also_qualified` only while there is one. */
const LOCKED: PinnedPi & { readonly also_qualified?: readonly PinnedPi[] } =
    productionInputs.harnesses.pi;
const RELEASES = [LOCKED, ...(LOCKED.also_qualified ?? [])];

/** The Node.js that runs each of them. */
export const PINNED_NODE: string = productionInputs.harness_runtimes.node;
/** Their releases, the newest last. */
export const PINNED_PI_RELEASES: readonly string[] = pinnedReleases(LOCKED);
const NEWEST = RELEASES.find(({ version }) => version === PINNED_PI_RELEASES.at(-1)) ?? LOCKED;

/** A file of a manifest: where the daemon keeps it, where it copies it from, and what it is. */
interface ManifestFile {
    readonly path: string;
    readonly source_root: string;
    readonly source_path: string;
    readonly size_bytes: number;
    readonly sha256: string;
}

/** The files of `release`. The build lays the manifests beside the program, since each has 0.8 MB that few commands read. */
function filesOf({ closure }: PinnedPi): readonly ManifestFile[] {
    const name = closure.manifest_path.slice(closure.manifest_path.lastIndexOf("/") + 1);
    const places = [`./${name}`, `../../../../${closure.manifest_path}`];
    const file = places.map((place) => new URL(place, import.meta.url)).find(existsSync);
    if (file === undefined) throw new Error(`${name} is not in this installation`);
    return (JSON.parse(readFileSync(file, "utf8")) as { nodes: ManifestFile[] }).nodes;
}

/**
 * The first of `files` that the daemon would not take from the place that `at` names, or `undefined` where it takes all.
 * It asks for a file at the end of no link, with the size and the digest that the manifest has.
 */
function firstOther(
    files: readonly ManifestFile[],
    at: (file: ManifestFile) => string,
): string | undefined {
    return files.find((file) => {
        try {
            const place = at(file);
            const stat = lstatSync(place);
            return (
                !stat.isFile() ||
                stat.size !== file.size_bytes ||
                realpathSync(place) !== place ||
                createHash("sha256").update(readFileSync(place)).digest("hex") !== file.sha256
            );
        } catch {
            return true;
        }
    })?.source_path;
}

/** `directory` with the links above it followed, as the daemon opens it. One that is a link itself is none to it. */
const opened = (directory: string): string =>
    join(realpathSync(dirname(directory)), basename(directory));

/** Where a file lies below the directories of an install. Pi's own installer lays the packages that Pi needs beside it. */
const inInstall =
    (roots: Readonly<Record<string, string>>) =>
    ({ source_root, source_path }: ManifestFile): string => {
        const root = opened(roots[source_root] ?? "");
        const beside = besideItsParent(source_path);
        const place = join(root, source_path);
        return beside === undefined || existsSync(place) ? place : join(root, beside);
    };

/** A Pi as a user has it: where its command stands, and the release that it tells. */
export interface UsersPi {
    readonly path: string;
    readonly version: string | null;
}

const pinnedAs = ({ version }: UsersPi): PinnedPi | undefined =>
    RELEASES.find((known) => known.version === version);

/** What runs that Pi, as a session on it sees itself, or `undefined` where its command does not show it. */
function runningPi({ path }: UsersPi): RunningPi | undefined {
    const [entrypoint, program] = [piEntrypoint(path), getPiNodeProgram(path)];
    if (entrypoint === undefined || program === null) return undefined;
    return { entrypoint, node: realpathSync(program) };
}

/** What keeps `pi` from being one that a session brings the daemon, or `undefined` where it is one. */
export function whyNotPinned(pi: UsersPi, manifest = filesOf): string | undefined {
    const { path: piPath, version } = pi;
    const release = pinnedAs(pi);
    if (release === undefined)
        return `this is Pi ${version ?? "of a release that it does not tell"}`;
    const { source_path } = release.closure.anchors["pi-install"];
    const [entrypoint, program] = [piEntrypoint(piPath), getPiNodeProgram(piPath)];
    if (!entrypoint?.endsWith(`/${source_path}`)) return "its launcher does not show where Pi lies";
    if (program === null) return "it does not say which Node.js runs it";
    const roots = {
        "pi-install": entrypoint.slice(0, -source_path.length - 1) || "/",
        runtime: dirname(realpathSync(program)),
    };
    const other = firstOther(manifest(release), inInstall(roots));
    if (other === undefined) return undefined;
    return other === "node"
        ? `it runs on another Node.js than ${PINNED_NODE} from nodejs.org`
        : `${other} in it is not the file that Pi ${release.version} has`;
}

/**
 * The release of the pinned Pi in `directory` where each file is whole, else `torn`. `undefined` where nothing is there, or
 * where a session on `pi` would not name it: such a session goes by the releases, and by what setup noted as it fetched.
 */
export function fetchedPi(directory: string, pi?: UsersPi): string | undefined {
    if (!existsSync(directory)) return undefined;
    const running = pi && pinnedAs(pi) && runningPi(pi);
    if (running && !isFetchedFor(directory, running)) return undefined;
    const at = inInstall(fetchedPiRoots(directory));
    // An update of Eidnara can pin a newer one than the one that is there.
    return (
        RELEASES.find((release) => firstOther(filesOf(release), at) === undefined)?.version ??
        "torn"
    );
}

/** Whether the daemon's own copy of the newest pinned Pi is whole, as from a session of before. */
function isStored(root: string): boolean {
    const copy = join(managedSubtreePath(root), "harness-closures", NEWEST.closure.sha256);
    return (
        existsSync(copy) &&
        firstOther(filesOf(NEWEST), ({ path }) => join(opened(copy), "files", path)) === undefined
    );
}

/** Whether this machine is one that the pinned Pi and Node.js are for. */
export const isRunnersPlatform = (): boolean =>
    process.platform === "linux" &&
    process.arch === "x64" &&
    NEWEST.closure.platforms.includes("linux-x64-gnu");

/** The data root, looked at as a start does ahead of its first write, or why a daemon could not use it. */
export function runnerRoot(): { readonly root: string } | { readonly refused: string } {
    const settled = resolveLifecycleDataRoot();
    if (!settled.ok)
        return {
            refused:
                refusedRootObstacle(settled) ?? `The data root cannot be used (${settled.reason}).`,
        };
    const { root } = settled;
    const platform = checkPlatform();
    if (!platform.ok) return { refused: `This machine cannot run it (${platform.reason}).` };
    const admission = admitLifecycleFilesystem(root);
    if (!admission.ok) {
        const fault = "refused" in admission ? admission.refused : undefined;
        const obstacle = startObstacle(admission.reason, root, fault);
        return { refused: obstacle ?? `The data root cannot be used: ${admission.detail}.` };
    }
    try {
        // As the launcher looks ahead of its first write: a link or an owner that it refuses in the directory of Eidnara's
        // own would take what setup fetches to another place, or in vain.
        checkStagingAccess(managedSubtreePath(root), root);
    } catch (error) {
        const { reason, staging } = error as BootstrapError;
        return {
            refused:
                startObstacle(reason, root, staging) ?? `It cannot be used: ${reasonOf(error)}.`,
        };
    }
    const tooLong = startObstacle("data_dir_too_long", root) ?? "The data root is too long.";
    return dataRootFitsSetupSocket(root) ? { root } : { refused: tooLong };
}

/** What setup asks of the machine. A test takes others. */
export interface RunnerSteps {
    root: typeof runnerRoot;
    /** Whether the daemon has or gets a whole Pi without a fetch: from this Pi, from its own copy, or from an earlier fetch. */
    hasPi(root: string, pi: UsersPi): boolean;
    freeBytes(root: string): number | undefined;
    /** Resolves with the reason where the files did not come, or are others than the manifest's. */
    fetch(root: string, pi: UsersPi): Promise<string | undefined>;
}

type Settings = Parameters<typeof daemonJobs>[0] & {
    readonly enabled?: boolean;
    readonly host?: { readonly connection_file?: string };
};

const MB = 1_000_000;
/** The archives, which npm keeps in its cache; what they hold; and the files of it that the daemon copies. */
const [LOADED, FETCHED, COPIED] = [62_552_414, 220_388_430, 142_875_120];
const megabytes = (bytes: number): string => `${Math.ceil(bytes / MB)} MB`;
const AGAIN = "run `eidnara setup --harness pi` again";

/**
 * Asks once whether npm may fetch the pinned Pi and its Node.js for the daemon, where the daemon has something to do for the
 * sessions of this Pi and neither has a whole one nor gets it from here. Nothing is written ahead of the yes, and nothing
 * else of Eidnara fetches them. A no and a fetch that fails end setup as well as before.
 */
export async function offerPi(
    prompts: PromptIO,
    settings: Settings,
    pi: UsersPi,
    steps: RunnerSteps,
    isDry = false,
): Promise<void> {
    if (settings.enabled === false || settings.host?.connection_file !== undefined) return;
    const jobs = daemonJobs(settings);
    if (jobs.length === 0 || !isRunnersPlatform()) return;
    const place = steps.root();
    if ("root" in place && steps.hasPi(place.root, pi)) return;
    const without = `Without a Pi of its own Eidnara does not ${jobs.join(" or ")} for your Pi sessions. Stored memories stay available.`;
    const both = `Pi ${NEWEST.version} and Node.js ${PINNED_NODE}`;
    if ("refused" in place) {
        prompts.log.warn(
            `Setup fetches no Pi for Eidnara's own calls, since its daemon could not take it. ${place.refused} ${without}`,
        );
        return;
    }
    const [free, needed] = [steps.freeBytes(place.root), LOADED + FETCHED + COPIED];
    if (free !== undefined && free < needed) {
        prompts.log.warn(
            `Eidnara can fetch a Pi for its own calls, which needs ${megabytes(needed)} free below ${place.root}, and ${Math.floor(free / MB)} MB are. ${without} Once there is room, ${AGAIN}.`,
        );
        return;
    }
    if (isDry) {
        prompts.log.message("[dry-run] would ask whether to fetch a Pi for Eidnara's own calls");
        return;
    }
    const goesOn = await prompts.confirm(
        `To ${jobs.join(" and ")} for your Pi sessions, Eidnara runs a Pi of its own, so an update of yours does not stop that. ` +
            `Fetch ${both} from the registry of your npm? ${megabytes(LOADED)} to load, and ${megabytes(FETCHED + COPIED)} of the disk for good: ` +
            `${megabytes(FETCHED)} as fetched and ${megabytes(COPIED)} for the daemon's copy, beside what npm keeps in its cache. ` +
            "Your own Pi, your Node.js and your PATH stay as they are.",
        false,
    );
    if (!goesOn) {
        prompts.log.warn(`${without} To fetch them later, ${AGAIN}.`);
        return;
    }
    const spinner = prompts.spinner();
    spinner.start(`Fetching ${both}`);
    const failed = await steps.fetch(place.root, pi).catch(reasonOf);
    if (failed !== undefined) {
        spinner.stop(`${both} did not come`);
        prompts.log.warn(`${both} did not come: ${failed}. ${without} To try once more, ${AGAIN}.`);
        return;
    }
    spinner.stop(`${both} are there for Eidnara's own calls`);
    prompts.log.info(
        "The next Pi session gives them to the daemon. One that runs with another Pi goes on with that until you run `eidnara daemon stop`.",
    );
}

/** The reason of a step that failed, for one line on a terminal. */
function reasonOf(error: unknown): string {
    const text = error instanceof Error ? error.message : String(error);
    // Ahead of the cut, which could take away the part by which an address is known.
    return printableLine(sanitizeDiagnosticText(text), 400);
}

/**
 * The user's npm: the one beside the Node.js that runs this command, and else what PATH finds. The npm of a version manager
 * on PATH goes by the directory that it runs in, and can find no Node.js in the one of the fetch.
 */
function npmCommand(): string[] | undefined {
    const beside = join(dirname(process.execPath), "npm");
    // Bun can run this command too, and npm wants a Node.js.
    if (process.versions.bun === undefined && isExecutableFile(beside)) {
        const script = realpathSync(beside);
        return script.endsWith(".js") ? [process.execPath, script] : [beside];
    }
    const onPath = findOnPath("npm");
    return onPath === null ? undefined : [onPath];
}

/** The reason in what npm wrote: its lines on the error, without the one that names its log. */
function npmReason(said: string): string {
    const lines = said.split("\n").map((line) => line.replace(/^npm (?:error|ERR!)\s*/, "").trim());
    return lines.filter((line) => line && !/debug-\d+\.log/.test(line)).join(" ");
}

/** What a fetch that was killed left: directories with the number of a process that does not run any more. */
function abandoned(root: string): string[] {
    const managed = managedSubtreePath(root);
    const names = existsSync(managed) ? readdirSync(managed) : [];
    return names
        .filter((name) => {
            const pid = /^pi-runner\.(\d+)\.(?:part|before)$/.exec(name)?.[1];
            return pid !== undefined && !isRunning(Number(pid));
        })
        .map((name) => join(managed, name));
}

function isRunning(pid: number): boolean {
    try {
        return process.kill(pid, 0);
    } catch (error) {
        // One of another user cannot be asked, and runs.
        return (error as NodeJS.ErrnoException).code === "EPERM";
    }
}

/**
 * The environment of npm. An outer npm, as under `npx`, hands on what the settings of the project say in which it was
 * started. There only the words count that lead to the user's own settings; without one, all are the user's.
 */
function npmEnvironment(env: NodeJS.ProcessEnv): NodeJS.ProcessEnv {
    if (env.npm_execpath === undefined && env.npm_command === undefined) return env;
    const isOthers = /^npm_config_(?!(?:userconfig|globalconfig|cache)$)/i;
    return Object.fromEntries(Object.entries(env).filter(([name]) => !isOthers.test(name)));
}

/**
 * What decides the form that npm lays, whatever the user's settings say of it: the words of a command win over them. No
 * script of a package runs. Without `--no-workspaces` a project above that counts this directory among its own takes the
 * place of ours. The daemon follows no link, which another strategy can lay.
 */
const FORM = [
    "--ignore-scripts",
    "--no-workspaces",
    "--no-global",
    "--install-strategy=hoisted",
    "--no-dry-run",
    "--no-package-lock-only",
];

/** Gives `part` the name `directory`. What stood there goes once the new one stands, and comes back where it cannot. */
export function publish(
    part: string,
    directory: string,
    rename: (from: string, to: string) => void = renameSync,
): void {
    const before = part.replace(/\.part$/, ".before");
    const had = existsSync(directory);
    if (had) rename(directory, before);
    try {
        rename(part, directory);
    } catch (error) {
        if (had) rename(before, directory);
        throw error;
    }
    try {
        clear(before);
    } catch {
        // The next fetch removes it.
    }
}

const clear = (path: string): void => rmSync(path, { recursive: true, force: true, maxRetries: 3 });

/**
 * Has npm lay the packages of our lock, which refuses each archive that is another one than npm's own registry has. The
 * registry, the proxy and the certificates are those of the user's and the machine's settings. The directory gets its name
 * once each file is whole, so a session never finds a part of it, and a fetch that fails leaves what was there.
 */
export async function fetchPi(
    root: string,
    pi: UsersPi,
    command = npmCommand(),
    stands: typeof fetchedPi = fetchedPi,
): Promise<string | undefined> {
    const [npm, ...script] = command ?? [];
    if (npm === undefined) return "npm is not on PATH";
    const directory = fetchedPiPath(root);
    const part = `${directory}.${process.pid}.part`;
    for (const path of [part, ...abandoned(root)]) clear(path);
    try {
        mkdirSync(part, { recursive: true, mode: 0o700 });
        writeFileSync(join(part, "package.json"), JSON.stringify(npmPackage));
        writeFileSync(join(part, "package-lock.json"), JSON.stringify(npmLock));
        const running = pinnedAs(pi) && runningPi(pi);
        if (running) writeFileSync(fetchedForPath(part), JSON.stringify(running));
        const { status, said } = await npmCi([npm, ...script], part);
        if (status === 0 && stands(part) === NEWEST.version) {
            publish(part, directory);
            return undefined;
        }
        if (status === 0) return "npm laid other files than the daemon takes";
        if (said.includes("EINTEGRITY"))
            return "the registry of your npm handed out another archive than npm's own registry has, as one does that repacks. npm kept nothing of it";
        if (/\bE404\b/.test(said) && said.includes("node-linux-x64"))
            return `the registry of your npm has no package node-linux-x64. A session on Pi ${NEWEST.version} under Node.js ${PINNED_NODE} from nodejs.org brings the daemon both as well`;
        return reasonOf(npmReason(said) || status);
    } finally {
        clear(part);
    }
}

/** Runs one `npm ci` in `part`, and answers with how it ended and what it wrote on its errors. */
async function npmCi(
    [npm = "", ...script]: string[],
    part: string,
): Promise<{ status: unknown; said: string }> {
    const quiet = ["--no-audit", "--no-fund", "--loglevel=error"];
    const child = spawn(npm, [...script, "ci", ...FORM, ...quiet], {
        cwd: part,
        env: npmEnvironment(process.env),
        stdio: ["ignore", "ignore", "pipe"],
        // A group of its own, since `npm` can be a script of a version manager that has npm as its child.
        detached: true,
    });
    const endGroup = () => {
        try {
            if (child.pid !== undefined) process.kill(-child.pid, "SIGKILL");
        } catch {
            // None of it runs any more.
        }
    };
    // A Ctrl-C under the spinner ends this process, and npm does not hear of it.
    const end = () => {
        endGroup();
        clear(part);
    };
    process.on("exit", end);
    let said = "";
    child.stderr.setEncoding("utf8").on("data", (text: string) => {
        said += text;
    });
    const status = await new Promise((settle) => {
        child.on("error", settle);
        // What npm left running would hold the pipe open.
        child.on("exit", endGroup);
        child.on("close", (code, signal) => settle(code ?? signal));
    }).finally(() => process.off("exit", end));
    return { status, said };
}

/** What is free below `root` once the parts of killed fetches are gone, which a fetch removes first. */
function freeBytes(root: string): number | undefined {
    let place = root;
    while (!existsSync(place) && dirname(place) !== place) place = dirname(place);
    try {
        const { bavail, bsize } = statfsSync(place);
        const files = abandoned(root).flatMap((part) =>
            readdirSync(part, { recursive: true, encoding: "utf8" }).map((at) => join(part, at)),
        );
        // Each block that a file takes has 512 bytes in this count, whatever the file system.
        const held = files.reduce((sum, file) => sum + lstatSync(file).blocks * 512, 0);
        return bavail * bsize + held;
    } catch {
        return undefined;
    }
}

/** The steps as setup takes them. */
export const RUNNER_STEPS: RunnerSteps = {
    root: runnerRoot,
    hasPi: (root, pi) =>
        whyNotPinned(pi) === undefined ||
        fetchedPi(fetchedPiPath(root), pi) === NEWEST.version ||
        isStored(root),
    freeBytes,
    fetch: fetchPi,
};
