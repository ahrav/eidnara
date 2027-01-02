/**
 * The supported platforms for the scripts of this repository: `platforms.supported` of `release/host-release.json`.
 *
 * `bun scripts/platform-table.ts` writes what is made from the table: the part that `@eidnara/shm-native` ships, and the two
 * lists that the contract's schema promises beside it. With `--host` it writes nothing, and fails on a machine that is none
 * of them.
 */
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const ROOT = join(import.meta.dir, "..");
export const CONTRACT = "release/host-release.json";
export const ADDON_SOURCE = "packages/shm-native/index.ts";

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
    local_embeddings: string;
    /** What the addon's `buildTarget()` reports. */
    native_target: string;
    /** The triple that Rust builds for. */
    rust_target: string;
}

export const PLATFORMS: readonly Platform[] = JSON.parse(
    readFileSync(join(ROOT, CONTRACT), "utf8"),
).platforms.supported;

/** The row of the machine that this runs on. An artifact that is built here links its C library, so that counts too. */
export function hostPlatform(): Platform | undefined {
    // `@types/node` types the report as `object`; `header.glibcVersionRuntime` is absent on musl.
    const report = process.report?.getReport?.() as { header?: { glibcVersionRuntime?: unknown } } | undefined;
    const libc = typeof report?.header?.glibcVersionRuntime === "string" ? "glibc" : "";
    return PLATFORMS.find((row) => row.os === process.platform && row.cpu === process.arch && row.libc === libc);
}

/**
 * The row whose files a script reads and checks here: by system and processor alone, and the first on another machine. It is
 * no leave to build: {@link hostPlatform} gives that, and asks for the C library.
 */
export const OWN_PLATFORM: Platform =
    PLATFORMS.find((row) => row.os === process.platform && row.cpu === process.arch) ?? (PLATFORMS[0] as Platform);

export const packageDir = (platform: Platform): string => `packages/${platform.package.slice("@eidnara/".length)}`;

/** The part of {@link ADDON_SOURCE} that is written from the table, which an installed package cannot reach. */
export function addonTable(platforms: readonly Platform[] = PLATFORMS): string {
    const rows = platforms.map(
        (row) => `    "${row.os}-${row.cpu}": {
        package: "${row.package}",
        target: "${row.target}",
        nativeTarget: "${row.native_target}",
    },\n`,
    );
    return `const PLATFORM_PACKAGES = {\n${rows.join("")}} as const;\n`;
}

/** The payload packages and the targets with local embeddings, which `release-info` has under these names. */
export const contractLists = () => ({
    payloads: PLATFORMS.map((row) => row.package),
    embeddings: PLATFORMS.filter((row) => row.local_embeddings === "certified_cpu").map(({ target }) => target),
});

function rewrite(path: string, change: (text: string) => string): void {
    const file = join(ROOT, path);
    writeFileSync(file, change(readFileSync(file, "utf8")));
}

if (import.meta.main) {
    if (process.argv[2] !== "--host") {
        const { payloads, embeddings } = contractLists();
        rewrite(CONTRACT, (text) => {
            const contract = JSON.parse(text);
            contract.packages.payloads = payloads;
            contract.model_lane.platforms = embeddings;
            return `${JSON.stringify(contract, null, 2)}\n`;
        });
        rewrite(ADDON_SOURCE, (text) => text.replace(/^const PLATFORM_PACKAGES = \{[\s\S]*?\} as const;\n/m, () => addonTable()));
    } else if (hostPlatform() === undefined) {
        const known = PLATFORMS.map(({ target }) => target).join(", ");
        console.error(`${process.platform} ${process.arch} is no supported platform of Eidnara: ${known}`);
        process.exit(1);
    }
}
