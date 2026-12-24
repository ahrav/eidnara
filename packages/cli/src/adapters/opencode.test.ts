import { afterEach, describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import {
    installedPluginEntry,
    isDevPathPluginEntry,
    isLocalPathPluginEntry,
    matchesPluginEntry,
} from "./opencode";

const roots: string[] = [];

afterEach(() => {
    for (const root of roots.splice(0)) rmSync(root, { recursive: true, force: true });
});

function tempRoot(): string {
    const root = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-opencode-adapter-")));
    roots.push(root);
    return root;
}

function pluginAt(dir: string, name = "@eidnara/opencode"): string {
    mkdirSync(dir, { recursive: true });
    writeFileSync(join(dir, "package.json"), JSON.stringify({ name }));
    return dir;
}

describe("isDevPathPluginEntry", () => {
    it("looks for a relative entry beside its config and not in the working directory", () => {
        const root = tempRoot();
        const config = join(root, "config");
        const cwd = join(root, "project");
        pluginAt(join(config, "beside"));
        pluginAt(join(cwd, "decoy"));
        const before = process.cwd();
        process.chdir(cwd);
        try {
            expect(isDevPathPluginEntry("./beside", config)).toBe(true);
            expect(isDevPathPluginEntry(["./beside", { option: 1 }], config)).toBe(true);
            expect(isDevPathPluginEntry("./decoy", config)).toBe(false);
            expect(isDevPathPluginEntry("./decoy", cwd)).toBe(true);
        } finally {
            process.chdir(before);
        }
    });

    it("goes by the manifest's name, for a file URL, a file in the package and a home path", () => {
        const root = tempRoot();
        const plugin = pluginAt(join(root, "src", "opencode-plugin"));
        const theme = pluginAt(join(root, "eidnara-theme"), "eidnara-theme");
        writeFileSync(join(plugin, "index.js"), "");
        const home = process.env.HOME;
        process.env.HOME = root;
        try {
            expect(isDevPathPluginEntry(pathToFileURL(plugin).href, "/")).toBe(true);
            expect(isDevPathPluginEntry(join(plugin, "index.js"), "/")).toBe(true);
            expect(isDevPathPluginEntry("~/src/opencode-plugin", "/")).toBe(true);
            expect(isDevPathPluginEntry(theme, "/")).toBe(false);
            expect(isDevPathPluginEntry(join(root, "gone"), "/")).toBe(false);
        } finally {
            if (home === undefined) delete process.env.HOME;
            else process.env.HOME = home;
        }
    });
});

describe("matchesPluginEntry", () => {
    it("takes the name with or without a version, and no path or other package for it", () => {
        const matches = (entry: unknown) => matchesPluginEntry(entry, "@eidnara/opencode");
        for (const entry of ["@eidnara/opencode", "@eidnara/opencode@0.1.0"]) {
            expect(matches(entry)).toBe(true);
            expect(matches([entry, { option: 1 }])).toBe(true);
        }
        for (const entry of [
            "@eidnara/opencode-theme",
            "file:///opt/@eidnara/opencode",
            "/work/tools@npm:@eidnara/opencode",
            "./plugins/preview@npm:@eidnara/opencode",
            42,
        ]) {
            expect(matches(entry)).toBe(false);
        }
    });
});

describe("installedPluginEntry", () => {
    function writePackage(dir: string, name: string): void {
        mkdirSync(dir, { recursive: true });
        writeFileSync(join(dir, "package.json"), JSON.stringify({ name }));
    }

    it("names the plugin package installed beside the CLI package", () => {
        const root = tempRoot();
        const scope = join(root, "node_modules", "@eidnara");
        writePackage(join(scope, "cli"), "@eidnara/cli");
        writePackage(join(scope, "opencode"), "@eidnara/opencode");
        mkdirSync(join(scope, "cli", "dist"));
        const cliModule = pathToFileURL(join(scope, "cli", "dist", "index.js")).href;

        expect(installedPluginEntry(cliModule)).toBe(pathToFileURL(join(scope, "opencode")).href);
    });

    it("refuses when no plugin package sits beside the CLI package", () => {
        const root = tempRoot();
        const scope = join(root, "node_modules", "@eidnara");
        writePackage(join(scope, "cli"), "@eidnara/cli");
        writePackage(join(scope, "opencode"), "eidnara-theme");
        const cliModule = pathToFileURL(join(scope, "cli", "index.js")).href;

        expect(() => installedPluginEntry(cliModule)).toThrow(
            "@eidnara/opencode is not installed beside @eidnara/cli",
        );
    });
});

describe("isLocalPathPluginEntry", () => {
    it("recognizes file URLs, absolute, relative, and home-relative paths with either separator", () => {
        expect(isLocalPathPluginEntry("file:///opt/eidnara/opencode-plugin")).toBe(true);
        expect(isLocalPathPluginEntry("FILE:///opt/eidnara/opencode-plugin")).toBe(true);
        expect(isLocalPathPluginEntry("/opt/eidnara/opencode-plugin")).toBe(true);
        expect(isLocalPathPluginEntry("./packages/opencode-plugin")).toBe(true);
        expect(isLocalPathPluginEntry("../opencode-plugin")).toBe(true);
        expect(isLocalPathPluginEntry(".\\packages\\opencode-plugin")).toBe(true);
        expect(isLocalPathPluginEntry("..\\opencode-plugin")).toBe(true);
        expect(isLocalPathPluginEntry("~/src/eidnara/packages/opencode-plugin")).toBe(true);
        expect(isLocalPathPluginEntry("~\\src\\opencode-plugin")).toBe(true);
        expect(isLocalPathPluginEntry([".\\packages\\opencode-plugin", {}])).toBe(true);
    });

    it("does not treat package names or dot- or tilde-prefixed names as paths", () => {
        expect(isLocalPathPluginEntry("@eidnara/opencode")).toBe(false);
        expect(isLocalPathPluginEntry("@eidnara/opencode@0.1.0")).toBe(false);
        expect(isLocalPathPluginEntry(".eidnara")).toBe(false);
        expect(isLocalPathPluginEntry("..eidnara")).toBe(false);
        expect(isLocalPathPluginEntry("~eidnara")).toBe(false);
        expect(isLocalPathPluginEntry(42)).toBe(false);
    });
});
