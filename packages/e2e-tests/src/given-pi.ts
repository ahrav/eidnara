/** A Pi that somebody has installed in a way of their own. */
import {
    constants,
    cpSync,
    existsSync,
    mkdirSync,
    readdirSync,
    readFileSync,
    realpathSync,
    symlinkSync,
    writeFileSync,
} from "node:fs";
import { basename, dirname, join } from "node:path";
import productionInputs from "../../../release/production-inputs.lock.json";

const PI_PACKAGE = "@earendil-works/pi-coding-agent";

interface LockedRelease {
    readonly version: string;
    readonly closure: { readonly sha256: string };
}

/** Declared, since the type that the compiler reads from the lock has `also_qualified` only while Pi has one. */
const LOCKED: LockedRelease & { readonly also_qualified?: readonly LockedRelease[] } =
    productionInputs.harnesses.pi;

/** The digest by which the daemon keeps its copy of Pi `version`, where the lock names that release. */
export const lockedPiDigest = (version: string): string | undefined =>
    [LOCKED, ...(LOCKED.also_qualified ?? [])].find((release) => release.version === version)
        ?.closure.sha256;

export interface GivenPi {
    /** The directory of its package. */
    readonly own: string;
    /** The file that `node` runs for the command `pi`. The package has another `cli.js` that no command names. */
    readonly cli: string;
    readonly version: string;
}

/** The Pi whose package holds `path`: the target of the `pi` on a PATH, a file of the package, or its directory. */
export function piAt(path: string): GivenPi {
    let own = realpathSync(path);
    while (!existsSync(join(own, "package.json"))) {
        if (own === dirname(own)) throw new Error(`NOT READ: ${path} is in no package`);
        own = dirname(own);
    }
    const { name, version, bin } = JSON.parse(
        readFileSync(join(own, "package.json"), "utf8"),
    ) as Partial<{ name: string; version: string; bin: { pi?: string } }>;
    if (name !== PI_PACKAGE || version === undefined || bin?.pi === undefined)
        throw new Error(`NOT READ: ${path} is in ${name} and not in ${PI_PACKAGE}`);
    return { own, cli: join(own, bin.pi), version };
}

/** `pi` as a release that no lock names, below `into`. The packages beside it are links to those of `pi`. */
export function asAnotherRelease({ own }: GivenPi, into: string): GivenPi {
    const scope = dirname(own);
    const modules = join(into, "node_modules");
    const copiedScope = join(modules, basename(scope));
    mkdirSync(copiedScope, { recursive: true });
    for (const [from, to, apart] of [
        [dirname(scope), modules, scope],
        [scope, copiedScope, own],
    ] as const)
        for (const name of readdirSync(from))
            if (name !== basename(apart)) symlinkSync(join(from, name), join(to, name));
    const copy = join(copiedScope, basename(own));
    cpSync(own, copy, {
        recursive: true,
        verbatimSymlinks: true,
        mode: constants.COPYFILE_FICLONE,
    });
    const manifest = join(copy, "package.json");
    const written = JSON.parse(readFileSync(manifest, "utf8")) as Record<string, unknown>;
    writeFileSync(manifest, JSON.stringify({ ...written, version: "999.0.0" }));
    return piAt(copy);
}
