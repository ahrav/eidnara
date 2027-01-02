/**
 * What a process offers a daemon for its harness. The plugins name it at a start, and setup and doctor of the CLI ask the same
 * function what a session on a Pi would name.
 */

import { existsSync, readFileSync, realpathSync } from "node:fs";
import { join } from "node:path";
import productionInputs from "../../../../release/production-inputs.lock.json";
import {
    anyRelease,
    installFitsClosure,
    isPinnedFile,
    type PinnedFile,
} from "./harness-closure-fit";
import { fetchedPiPath, fetchedPiRoots, resolveLifecycleDataRoot } from "./host-lifecycle/paths";
import { lockedPlatform } from "./platform";
import type { Withheld } from "./runner-notice";

interface ClosureAnchor<From extends string> {
    readonly from: From;
    readonly source_path: string;
    readonly packages?: Readonly<Record<string, string>>;
}

export interface HarnessClosure {
    /** The release of the harness that the closure pins. */
    readonly version: string;
    /** The file of this repository that lists the closure's files. */
    readonly manifest_path: string;
    readonly manifest_sha256: string;
    readonly source_roots: readonly string[];
    readonly anchors: Readonly<
        Record<string, ClosureAnchor<"executable" | "interpreter" | "entrypoint">>
    >;
}

/** The harnesses the lock qualifies closures for; `lockedHarnessClosures` reads the lock by these names. */
export const CLOSURE_HARNESSES = ["opencode", "pi"] as const;
export type ClosureHarness = (typeof CLOSURE_HARNESSES)[number];

/** A release of a harness as the lock writes it. */
interface LockedRelease {
    readonly version: string;
    readonly closure: {
        readonly source_roots: readonly string[];
        readonly anchors: Readonly<Record<string, ClosureAnchor<string>>>;
    };
}

/** Declared, since the type that the compiler reads from the lock has `also_qualified` only while a harness has one. */
const LOCKED_HARNESSES: Readonly<
    Record<ClosureHarness, LockedRelease & { readonly also_qualified?: readonly LockedRelease[] }>
> = productionInputs.harnesses;

/**
 * The closures the lock qualifies for `harness` on this machine's platform: the one of the release that CI runs, then
 * those of `also_qualified`, and none where the platform is not supported. Each carries the digest the daemon pins, the
 * source roots, and one anchor per root naming which process path
 * (executable, interpreter, or entrypoint) resolves that root and the
 * path the anchor file has inside it. An executable is the root itself,
 * under any name.
 */
export function lockedHarnessClosures(harness: ClosureHarness): HarnessClosure[] {
    const locked = LOCKED_HARNESSES[harness];
    const own = lockedPlatform()?.closures[harness] ?? {};
    return [locked, ...(locked.also_qualified ?? [])].flatMap(({ version, closure }) => {
        const pinned = own[version];
        if (pinned?.qualified !== true) return [];
        const anchors: Record<string, HarnessClosure["anchors"][string]> = {};
        for (const [root, anchor] of Object.entries(closure.anchors)) {
            if (
                anchor.from !== "executable" &&
                anchor.from !== "interpreter" &&
                anchor.from !== "entrypoint"
            ) {
                throw new Error(
                    `locked closure anchor for ${harness}/${root} names an unknown source`,
                );
            }
            anchors[root] = {
                from: anchor.from,
                source_path: anchor.source_path,
                ...(anchor.packages === undefined ? {} : { packages: anchor.packages }),
            };
        }
        return {
            version,
            manifest_path: pinned.manifest_path,
            manifest_sha256: pinned.sha256,
            source_roots: closure.source_roots,
            anchors,
        };
    });
}

/** The lock begins with the release that CI runs, so a place in the list says nothing of an age. */
function newestOf(closures: readonly HarnessClosure[]): HarnessClosure | undefined {
    const newerFirst = (a: HarnessClosure, b: HarnessClosure) =>
        b.version.localeCompare(a.version, "en", { numeric: true });
    return [...closures].sort(newerFirst)[0];
}

function closureCandidate(
    closure: HarnessClosure,
    executable: string,
    entrypoint: string | undefined,
    resolvePath: (path: string) => string,
    interpreterVersion: string,
):
    | { candidate: { manifest_sha256: string; source_roots: Record<string, string> } }
    | { withheld: string; otherRelease?: true } {
    const sourceRoots: Record<string, string> = {};
    for (const root of closure.source_roots) {
        const anchor = closure.anchors[root];
        if (anchor === undefined) return { withheld: `the lock names no anchor for ${root}` };
        if (
            anchor.from === "interpreter" &&
            interpreterVersion !== productionInputs.harness_runtimes.node
        ) {
            return {
                withheld: `Node ${interpreterVersion} is not the pinned Node ${productionInputs.harness_runtimes.node}`,
            };
        }
        const unresolved = anchor.from === "entrypoint" ? entrypoint : executable;
        if (unresolved === undefined || !unresolved.startsWith("/")) {
            return { withheld: `the ${anchor.from} path is not absolute` };
        }
        let actual: string;
        try {
            actual = resolvePath(unresolved);
        } catch {
            return { withheld: `the ${anchor.from} path does not resolve` };
        }
        if (anchor.from === "executable") {
            // npm calls the program opencode.exe, OpenCode's own script and archives opencode, and its bytes decide.
            // The daemon checks them when it copies the program, and takes a copy that it has ahead of that. So each
            // program is offered: behind an upgrade the daemon goes on with its copy of the pinned release.
            sourceRoots[root] = actual;
            continue;
        }
        const suffix = `/${anchor.source_path}`;
        if (!actual.endsWith(suffix)) {
            return { withheld: `the ${anchor.from} is not the pinned ${anchor.source_path}` };
        }
        const sourceRoot = actual.slice(0, -suffix.length) || "/";
        if (anchor.packages !== undefined) {
            const fit = installFitsClosure(sourceRoot, anchor.packages);
            if (!fit.fits) {
                const own = anchor.source_path.startsWith(`${fit.directory}/`);
                const otherRelease = own && fit.reason === "holds another version";
                const withheld = `${fit.directory} ${fit.reason}`;
                return otherRelease ? { withheld, otherRelease } : { withheld };
            }
        }
        sourceRoots[root] = sourceRoot;
    }
    return {
        candidate: { manifest_sha256: closure.manifest_sha256, source_roots: sourceRoots },
    };
}

/** Where setup lays a Pi for the daemon, or `undefined` where the data root cannot be used. */
function fetchedDirectory(): string | undefined {
    const root = resolveLifecycleDataRoot();
    return root.ok ? fetchedPiPath(root.root) : undefined;
}

/** What setup fetched, where the packages of a pinned release are there. The daemon compares each file as it copies it. */
function fetchedCandidate(
    closures: readonly HarnessClosure[],
    directory: string,
): RunnerOffer["candidate"] {
    const roots: Record<string, string> = fetchedPiRoots(directory);
    const isThere = (name: string, anchor: HarnessClosure["anchors"][string] | undefined) => {
        const root = roots[name];
        return (
            root !== undefined &&
            anchor !== undefined &&
            existsSync(join(root, anchor.source_path)) &&
            (anchor.packages === undefined || installFitsClosure(root, anchor.packages).fits)
        );
    };
    const found = closures.find(({ source_roots, anchors }) =>
        source_roots.every((name) => isThere(name, anchors[name])),
    );
    return found && { manifest_sha256: found.manifest_sha256, source_roots: roots };
}

/** What a process offers a daemon for its harness: the files of a pinned release, or without them the digest of one and the reason. */
export interface RunnerOffer {
    candidate?: { manifest_sha256: string; source_roots: Record<string, string> };
    withheld?: Withheld;
    /** Where `candidate` is what setup fetched: why the harness's own files are passed over. */
    passedOver?: string;
}

/** A Pi by what runs it: its script and the program of its Node.js, each with no link on the way. */
export interface RunningPi {
    readonly entrypoint: string;
    readonly node: string;
}

/** Such a Pi of a pinned release with the first file of it that is another one, and what the release has in its place. */
export interface UnfitPi extends RunningPi, PinnedFile {
    readonly file: string;
}

/**
 * Where setup notes an {@link UnfitPi} beside what it fetched. A session cannot see that by itself: it asks for the
 * releases alone, and the daemon refuses the files.
 */
export const unfitPiPath = (directory: string): string => join(directory, "in-place-of.json");

/** What setup noted there, for as long as that file is still another one. `pi` asks for the note on that Pi alone. */
export function unfitPi(directory: string, pi?: RunningPi): UnfitPi | undefined {
    try {
        const noted = JSON.parse(readFileSync(unfitPiPath(directory), "utf8")) as UnfitPi;
        if (pi && (noted.entrypoint !== pi.entrypoint || noted.node !== pi.node)) return undefined;
        return isPinnedFile(noted.file, noted) ? undefined : noted;
    } catch {
        return undefined;
    }
}

export function runnerOffer(
    closures: readonly HarnessClosure[],
    executable: string,
    entrypoint: string | undefined,
    resolvePath: (path: string) => string,
    interpreterVersion: string,
    fetchedAt: () => string | undefined = fetchedDirectory,
): RunnerOffer {
    if (closures.length === 0)
        return { withheld: { reason: "no release is pinned for this machine's platform" } };
    // The offer follows the install on the disk at this moment. Behind an upgrade in place that can be another
    // release than the one that runs here.
    const attempts = closures.map((closure) =>
        closureCandidate(closure, executable, entrypoint, resolvePath, interpreterVersion),
    );
    // Where no closure fits, the reason that counts is that of the one whose release is installed.
    const installed = attempts.findIndex((attempt) => !("otherRelease" in attempt));
    const result = attempts.find((attempt) => "candidate" in attempt) ??
        attempts[installed] ?? {
            withheld: `the installed release is not ${anyRelease(closures.map(({ version }) => version))}`,
        };
    const directory = fetchedAt();
    const fetched = directory === undefined ? undefined : fetchedCandidate(closures, directory);
    if ("candidate" in result) {
        // This Pi goes first, but for one of which setup has seen that a file of it is another one.
        const isUnfit =
            fetched !== undefined &&
            directory !== undefined &&
            entrypoint !== undefined &&
            unfitPi(directory, {
                entrypoint: resolvePath(entrypoint),
                node: resolvePath(executable),
            }) !== undefined;
        if (!isUnfit) return { candidate: result.candidate };
        return {
            candidate: fetched,
            passedOver: "setup found a file in it that is another one than its release has",
        };
    }
    if (fetched !== undefined) return { candidate: fetched, passedOver: result.withheld };
    const named = newestOf(closures);
    // The daemon can have a copy from before an upgrade. It takes the one of this digest, or the newest other that it pins
    // for the harness. So the newest is named, whichever release is installed.
    return {
        withheld: { reason: result.withheld },
        ...(named === undefined
            ? {}
            : { candidate: { manifest_sha256: named.manifest_sha256, source_roots: {} } }),
    };
}

/** Whether a session on `pi`, under that `version` of Node.js, names its own files where setup fetches to `directory`. */
export function namesItself(pi: RunningPi, version: string, directory: string): boolean {
    const { withheld, passedOver } = runnerOffer(
        lockedHarnessClosures("pi"),
        pi.node,
        pi.entrypoint,
        realpathSync.native,
        version,
        () => directory,
    );
    return withheld === undefined && passedOver === undefined;
}
