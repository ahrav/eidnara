/**
 * The supported platforms for the scripts of this repository: `platforms.supported` of `release/host-release.json`.
 *
 * `bun scripts/platform-table.ts` writes the part of the table that `@eidnara/shm-native` ships. With `--host` it writes
 * nothing, prints the directory of this machine's payload package, and fails on a machine that is none of them.
 */
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const ROOT = join(import.meta.dir, "..");
export const ADDON_TABLE = "packages/shm-native/platforms.ts";

export interface Platform {
    target: string;
    /** The npm package of the payload; its directory in `packages/` has the same name without the scope. */
    package: string;
    /** The machine in the words of Node.js and of npm's package fields. */
    os: string;
    cpu: string;
    libc: string;
    /**
     * Whether the packages that a user installs have `package` among their optional dependencies. An install that takes
     * them from files makes npm ask its registry for a name that no file is given for, and that name is nobody's there.
     */
    named_by_packages: boolean;
    /** What the addon's `buildTarget()` reports. */
    native_target: string;
    /** The triple that Rust builds for. */
    rust_target: string;
}

export const PLATFORMS: readonly Platform[] = JSON.parse(
    readFileSync(join(ROOT, "release/host-release.json"), "utf8"),
).platforms.supported;

/** The row of the machine that this runs on. An artifact that is built here links its C library, so that counts too. */
export function hostPlatform(): Platform | undefined {
    // `@types/node` types the report as `object`; `header.glibcVersionRuntime` is absent on musl.
    const report = process.report?.getReport?.() as { header?: { glibcVersionRuntime?: unknown } } | undefined;
    const libc = typeof report?.header?.glibcVersionRuntime === "string" ? "glibc" : "";
    return PLATFORMS.find((row) => row.os === process.platform && row.cpu === process.arch && row.libc === libc);
}

/** The row that a script builds and checks here: this machine's, and the first on a machine that can only check. */
export const OWN_PLATFORM: Platform = hostPlatform() ?? (PLATFORMS[0] as Platform);

export const packageDir = (platform: Platform): string => `packages/${platform.package.slice("@eidnara/".length)}`;

/** The text of {@link ADDON_TABLE}. */
export function addonTable(platforms: readonly Platform[] = PLATFORMS): string {
    const rows = platforms.map(
        (row) => `    "${row.os}-${row.cpu}": {
        package: "${row.package}",
        target: "${row.target}",
        nativeTarget: "${row.native_target}",
    },\n`,
    );
    return `// Written by \`bun scripts/platform-table.ts\` from \`platforms.supported\` of \`release/host-release.json\`, which an
// installed package cannot reach. \`scripts/platform-table.test.ts\` fails where the two differ.
export const PLATFORM_PACKAGES = {\n${rows.join("")}} as const;\n`;
}

if (import.meta.main) {
    const host = hostPlatform();
    if (process.argv[2] !== "--host") writeFileSync(join(ROOT, ADDON_TABLE), addonTable());
    else if (host) console.log(packageDir(host));
    else {
        const known = PLATFORMS.map(({ target }) => target).join(", ");
        console.error(`${process.platform} ${process.arch} is no supported platform of Eidnara: ${known}`);
        process.exit(1);
    }
}
