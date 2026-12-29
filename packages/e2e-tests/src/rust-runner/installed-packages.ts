/**
 * An install of the built packages, laid out as a package manager does. A plugin starts a daemon only from a payload
 * package that is a real directory in the `node_modules` of its own install; the workspace holds a link there, which
 * the plugin refuses. What the packed tarballs hold is the tarball smoke's to check.
 */
import {
    cpSync,
    existsSync,
    mkdirSync,
    mkdtempSync,
    readFileSync,
    rmSync,
    symlinkSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { REPO_ROOT } from "../pi-runner/spawn";

const PACKAGE_DIRS = ["opencode-plugin", "pi-plugin", "shm-native"];

interface PackageManifest {
    name: string;
    files: string[];
    dependencies?: Record<string, string>;
}

export interface InstalledPackages {
    /** The package directory an `opencode.json` names. */
    openCodeDir: string;
    /** The package directory a Pi `settings.json` names. */
    piDir: string;
    remove(): void;
}

/** Where the workspace holds `dependency` of the package at `source`: beside the package, or hoisted. */
function installedDependency(source: string, dependency: string): string {
    const found = [source, REPO_ROOT]
        .map((root) => join(root, "node_modules", dependency))
        .find((path) => existsSync(path));
    if (found === undefined) throw new Error(`${dependency} is not installed; run bun install`);
    return found;
}

/**
 * Copies the files that the plugins, the native addon's package and the payload package at `payloadDir` publish
 * into one `node_modules`, and links the plugins' third-party dependencies beside them.
 */
export function installPackages(payloadDir: string): InstalledPackages {
    const root = mkdtempSync(join(tmpdir(), "eidnara-install-"));
    const remove = () => rmSync(root, { recursive: true, force: true });
    try {
        return { ...populate(join(root, "node_modules"), payloadDir), remove };
    } catch (error) {
        remove();
        throw error;
    }
}

function populate(nodeModules: string, payloadDir: string): Omit<InstalledPackages, "remove"> {
    const sources = [
        ...PACKAGE_DIRS.map((name) => join(REPO_ROOT, "packages", name)),
        resolve(payloadDir),
    ];
    for (const source of sources) {
        const manifest = JSON.parse(
            readFileSync(join(source, "package.json"), "utf8"),
        ) as PackageManifest;
        const target = join(nodeModules, manifest.name);
        mkdirSync(target, { recursive: true });
        for (const file of ["package.json", ...manifest.files]) {
            // A pattern that leaves files out names tests, which an install may hold as well.
            if (file.startsWith("!") || !existsSync(join(source, file))) continue;
            cpSync(join(source, file), join(target, file), { recursive: true });
        }
        for (const dependency of Object.keys(manifest.dependencies ?? {})) {
            const link = join(nodeModules, dependency);
            if (dependency.startsWith("@eidnara/") || existsSync(link)) continue;
            mkdirSync(dirname(link), { recursive: true });
            symlinkSync(installedDependency(source, dependency), link, "dir");
        }
    }
    return {
        openCodeDir: join(nodeModules, "@eidnara/opencode"),
        piDir: join(nodeModules, "@eidnara/pi"),
    };
}
