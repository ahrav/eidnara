/**
 * The supported platforms. `platforms.supported` of `release/host-release.json` is the one list of them, and
 * `release/production-inputs.lock.json` holds below `platforms`, by the same target, what each has of its own.
 */

import hostRelease from "../../../../release/host-release.json";
import productionInputs from "../../../../release/production-inputs.lock.json";

export type SupportedPlatform = (typeof hostRelease.platforms.supported)[number];

interface LockedPlatform {
    /** The pinned files of each release of a harness, by the harness and the release. */
    readonly closures: Readonly<
        Record<
            string,
            Readonly<
                Record<
                    string,
                    {
                        readonly manifest_path: string;
                        readonly qualified: boolean;
                        readonly sha256: string;
                    }
                >
            >
        >
    >;
    /** The npm package with the Node.js of the Pi that setup fetches. */
    readonly node_package: string;
    /** That Pi with its Node.js: npm's archives, what they hold, and the files of it that the daemon copies. */
    readonly pi_runner_bytes: {
        readonly archives: number;
        readonly unpacked: number;
        readonly copied: number;
    };
}

/** Declared, since the type that the compiler reads from the lock has the platforms of today as its only keys. */
const LOCKED: Readonly<Record<string, LockedPlatform>> = productionInputs.platforms;

/** The row of a machine by its system and processor as Node.js names them. */
export function platformOf(os: string, cpu: string): SupportedPlatform | undefined {
    return hostRelease.platforms.supported.find((row) => row.os === os && row.cpu === cpu);
}

let glibc: string | undefined;

/** The glibc that this process runs on, e.g. `2.34`, or `null` where it names none, as with musl. It is asked until it answers. */
export function glibcVersion(): string | null {
    if (glibc !== undefined) return glibc;
    try {
        const report: unknown = process.report?.getReport?.();
        if (typeof report === "object" && report !== null) {
            const header = (report as { header?: { glibcVersionRuntime?: unknown } }).header;
            const version = header?.glibcVersionRuntime;
            if (typeof version === "string" && version.length > 0) glibc = version;
        }
    } catch {
        // The conservative null stands until the next call.
    }
    return glibc ?? null;
}

/** The row of this machine. A row is of one C library too, so a machine without glibc has none of glibc's. */
export function ownPlatform(): SupportedPlatform | undefined {
    const row = platformOf(process.platform, process.arch);
    return row?.libc === "glibc" && glibcVersion() === null ? undefined : row;
}

/** What the lock holds for this machine's platform alone. */
export function lockedPlatform(): LockedPlatform | undefined {
    return LOCKED[ownPlatform()?.target ?? ""];
}
