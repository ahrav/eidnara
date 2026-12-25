import { afterEach, beforeEach, expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

// The README's install road, walked twice with stand-in packages: the manifest it tells a user to save, the
// tarball names `npm pack` gives the five packages, and `npm install` in the install directory. Every build of
// this repository packs to the same five file names at version 0.1.0, so the second walk is what a user does to
// "install the new tarballs" after a rebuild. The stand-ins hold one file that names their build and depend on
// nothing, so npm reads no registry.

const README = readFileSync(join(import.meta.dir, "..", "README.md"), "utf8");

type Manifest = { dependencies: Record<string, string>; overrides: Record<string, string> };

// The `package.json` of the README's Install section, with `T` replaced as the README says.
function readmeManifest(tarballs: string): Manifest {
    const lead = README.indexOf("Save this as `package.json`");
    const open = README.indexOf("```json\n", lead);
    const close = README.indexOf("\n```", open);
    if (lead < 0 || open < 0 || close < 0) throw new Error("README has no install manifest");
    return JSON.parse(README.slice(open + "```json\n".length, close).replaceAll("file:T/", `file:${tarballs}/`));
}

let root: string;
let tarballs: string;
let install: string;

function npm(args: string[], cwd: string): string {
    const result = spawnSync("npm", args, {
        cwd,
        encoding: "utf8",
        env: {
            PATH: process.env.PATH,
            HOME: join(root, "home"),
            npm_config_cache: join(root, "npm-cache"),
            npm_config_offline: "true",
            npm_config_audit: "false",
            npm_config_fund: "false",
            npm_config_update_notifier: "false",
        },
    });
    if (result.status !== 0) throw new Error(`npm ${args.join(" ")} failed: ${result.stderr}`);
    return result.stdout;
}

function packages(): string[] {
    const manifest = readmeManifest(tarballs);
    return [...Object.keys(manifest.dependencies), ...Object.keys(manifest.overrides)];
}

// Packs one stand-in for each package of the manifest into the tarball directory, as a build of `build`.
function packBuild(build: string): void {
    for (const name of packages()) {
        const source = join(root, "source", build, name);
        mkdirSync(source, { recursive: true });
        writeFileSync(join(source, "package.json"), JSON.stringify({ name, version: "0.1.0", files: ["build.txt"] }));
        writeFileSync(join(source, "build.txt"), build);
        npm(["pack", "--pack-destination", tarballs, "--silent"], source);
    }
    const manifest = readmeManifest(tarballs);
    for (const spec of [...Object.values(manifest.dependencies), ...Object.values(manifest.overrides)]) {
        expect(existsSync(spec.slice("file:".length))).toBe(true);
    }
}

// The build each package of the README's `dependencies` holds in the install directory.
function installedBuilds(): Record<string, string> {
    const manifest = readmeManifest(tarballs);
    return Object.fromEntries(
        Object.keys(manifest.dependencies).map((name) => [
            name,
            readFileSync(join(install, "node_modules", name, "build.txt"), "utf8"),
        ]),
    );
}

function everyPackageAt(build: string): Record<string, string> {
    return Object.fromEntries(Object.keys(readmeManifest(tarballs).dependencies).map((name) => [name, build]));
}

beforeEach(() => {
    root = mkdtempSync(join(tmpdir(), "eidnara-readme-upgrade-"));
    tarballs = join(root, "dist-tarballs");
    install = join(root, "install");
    for (const dir of [tarballs, install, join(root, "home")]) mkdirSync(dir, { recursive: true });
    packBuild("earlier");
    writeFileSync(
        join(install, "package.json"),
        JSON.stringify({ name: "eidnara-install", private: true, ...readmeManifest(tarballs) }),
    );
    npm(["install"], install);
    expect(installedBuilds()).toEqual(everyPackageAt("earlier"));
    packBuild("rebuilt");
});

afterEach(() => {
    rmSync(root, { recursive: true, force: true });
});

test("npm install in the install directory takes the rebuilt tarballs", () => {
    const said = npm(["install"], install);
    expect({ said: said.trim(), installed: installedBuilds() }).toEqual({
        said: expect.any(String),
        installed: everyPackageAt("rebuilt"),
    });
});

test("npm install takes the rebuilt tarballs once node_modules is removed", () => {
    rmSync(join(install, "node_modules"), { recursive: true });
    npm(["install"], install);
    expect(installedBuilds()).toEqual(everyPackageAt("rebuilt"));
});

// The control: the same walk reaches the rebuilt tarballs once the lock file is gone too, so the two failures
// above come from the lock npm wrote at the first install, and not from the stand-ins or this file's npm.
test("npm install takes the rebuilt tarballs once node_modules and package-lock.json are removed", () => {
    rmSync(join(install, "node_modules"), { recursive: true });
    rmSync(join(install, "package-lock.json"));
    npm(["install"], install);
    expect(installedBuilds()).toEqual(everyPackageAt("rebuilt"));
});
