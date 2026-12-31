import { afterEach, beforeEach, describe, expect, mock, test } from "bun:test";
import {
    mkdirSync,
    mkdtempSync,
    readFileSync,
    realpathSync,
    rmSync,
    symlinkSync,
    writeFileSync,
} from "node:fs";
import os, { tmpdir } from "node:os";
import { join } from "node:path";
import productionInputs from "../../../../release/production-inputs.lock.json";
import {
    detectConflicts,
    omoConfigCandidatePaths,
    openCodeConfigLayerPaths,
    pluginEntriesOutside,
} from "./conflict-detector";
import { fixConflicts } from "./conflict-fixer";
import { getOpenCodeConfigPaths, openCodeConfigDirs } from "./opencode-config-dir";

const KEYS = [
    "HOME",
    "XDG_CONFIG_HOME",
    "OPENCODE_CONFIG_DIR",
    "OPENCODE_CONFIG",
    "OPENCODE_CONFIG_CONTENT",
    "OPENCODE_DISABLE_PROJECT_CONFIG",
    "OPENCODE_DISABLE_AUTOCOMPACT",
    "OPENCODE_DISABLE_PRUNE",
] as const;
/** What the preload gives each test, taken before a test sets its own. */
const PRELOADED = [
    "XDG_CONFIG_HOME",
    "OPENCODE_CONFIG_DIR",
    "OPENCODE_CONFIG",
    "OPENCODE_CONFIG_CONTENT",
] as const;
const PRELOAD = Object.fromEntries(PRELOADED.map((key) => [key, process.env[key]]));

/** Named exports as they are, since a mock of the module replaces what `os` gives. */
const realOs = { ...os };
const saved: Record<string, string | undefined> = {};
let root: string;
let own: string;
let named: string;
let project: string;

beforeEach(() => {
    root = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-config-dirs-")));
    own = join(root, "xdg", "opencode");
    named = join(root, "named");
    project = join(root, "project");
    // The project is a checkout's root, so no directory above it is read.
    for (const dir of [
        own,
        named,
        join(project, ".opencode"),
        join(project, ".git"),
        join(root, "home"),
    ]) {
        mkdirSync(dir, { recursive: true });
    }
    for (const key of KEYS) {
        saved[key] = process.env[key];
        delete process.env[key];
    }
    process.env.HOME = join(root, "home");
    process.env.XDG_CONFIG_HOME = join(root, "xdg");
    process.env.OPENCODE_CONFIG_DIR = named;
    // On Windows the variable does not lead to it, and no test may read or write the developer's own files.
    expect(openCodeConfigDirs()).toEqual({ own, named });
});

afterEach(() => {
    for (const key of KEYS) {
        if (saved[key] === undefined) delete process.env[key];
        else process.env[key] = saved[key];
    }
    rmSync(root, { recursive: true, force: true });
});

function write(path: string, value: unknown): string {
    writeFileSync(path, JSON.stringify(value));
    return path;
}

/** Whether OpenCode's auto-compaction is on, by the files alone. */
const auto = () => detectConflicts(project).nativeCompaction.auto;
const filesOf = (dir: string) => [join(dir, "opencode.json"), join(dir, "opencode.jsonc")];
/** The two files of `~/.opencode/`, which OpenCode reads behind the project's and ahead of the variable's directory. */
const ofHome = () => filesOf(join(root, "home", ".opencode"));

describe("OpenCode's configuration in two directories", () => {
    // Rejects a reading of the variable's directory alone, and one that places its files directly behind the person's.
    test("both_directories_are_read_in_the_hosts_order", () => {
        const persons = write(join(own, "opencode.jsonc"), {
            plugin: ["file:///plugin-of-the-person"],
            compaction: { auto: false, prune: false },
        });
        const address = { provider: { local: { options: { baseURL: "http://127.0.0.1:9" } } } };
        const variables = write(join(named, "opencode.json"), address);

        expect(detectConflicts(project).reasons).toEqual([]);
        expect(pluginEntriesOutside(project)).toEqual(["file:///plugin-of-the-person"]);

        // An entry in both directories stands in the list by each file, and is no conflict.
        write(variables, { ...address, plugin: ["file:///plugin-of-the-person"] });
        expect(pluginEntriesOutside(project)).toHaveLength(2);
        expect(detectConflicts(project).reasons).toEqual([]);

        // The variable's value over the person's, and over each file of the project.
        write(variables, { compaction: { auto: true } });
        expect(auto()).toBe(true);
        write(persons, { compaction: { auto: true } });
        for (const file of [...filesOf(project), ...filesOf(join(project, ".opencode"))]) {
            write(file, { compaction: { auto: true } });
        }
        write(variables, { compaction: { auto: false } });
        expect(auto()).toBe(false);

        const custom = join(root, "custom.json");
        process.env.OPENCODE_CONFIG = custom;
        expect(openCodeConfigLayerPaths(project)).toEqual([
            ...filesOf(own),
            custom,
            ...filesOf(project),
            ...filesOf(join(project, ".opencode")),
            ...ofHome(),
            ...filesOf(named),
        ]);
        process.env.OPENCODE_DISABLE_PROJECT_CONFIG = "true";
        expect(openCodeConfigLayerPaths(project)).toEqual([
            ...filesOf(own),
            custom,
            ...ofHome(),
            ...filesOf(named),
        ]);
    });

    // Rejects a new pin whose order nobody has read. Run `opencode debug config` of the new release for the cases of the
    // two tests around this one, with `compaction.auto` set differently in two files, and only then change this number.
    test("the order is that of the OpenCode release that the harness closure pins", () => {
        expect(productionInputs.harnesses.opencode.version).toBe("1.19.6");
    });

    // Rejects a repair of the person's file, or of the project's, whose value OpenCode does not use.
    test("the repair writes the file whose value OpenCode uses", () => {
        const on = { compaction: { auto: true } };
        const others = [join(own, "opencode.json"), join(project, "opencode.json")];
        for (const file of others) write(file, on);
        const variables = write(join(named, "opencode.json"), on);

        expect(fixConflicts(project, detectConflicts(project))).toEqual([
            "Disabled auto-compaction",
        ]);
        expect(JSON.parse(readFileSync(variables, "utf8"))).toEqual({
            compaction: { auto: false },
        });
        for (const file of others) expect(JSON.parse(readFileSync(file, "utf8"))).toEqual(on);
    });

    // Rejects a list that gives one directory twice, and one that keeps it at the person's place. OpenCode 1.19.6 reads
    // it once more: ahead of `.opencode/` under the very path that it builds itself, and last under another spelling.
    test("a variable that names the person's own directory gives it once, where OpenCode reads it again", () => {
        write(join(own, "opencode.json"), { plugin: ["a"], compaction: { auto: true } });
        const link = join(root, "link");
        symlinkSync(own, link);
        const dotOpenCode = join(project, ".opencode");
        for (const [variable, last] of [
            [own, false],
            [`${own}/`, true],
            [link, true],
        ] as const) {
            process.env.OPENCODE_CONFIG_DIR = variable;
            const again = filesOf(variable === link ? link : own);
            expect(openCodeConfigLayerPaths(project)).toEqual([
                ...filesOf(project),
                ...(last ? [] : again),
                ...filesOf(dotOpenCode),
                ...ofHome(),
                ...(last ? again : []),
            ]);
            expect(pluginEntriesOutside(project)).toEqual(["a"]);
            write(join(project, "opencode.json"), { compaction: { auto: false } });
            write(join(dotOpenCode, "opencode.json"), {});
            expect(auto()).toBe(true);
            write(join(dotOpenCode, "opencode.json"), { compaction: { auto: false } });
            expect(auto()).toBe(last);
            process.env.OPENCODE_DISABLE_PROJECT_CONFIG = "true";
            expect(openCodeConfigLayerPaths(project)).toEqual(
                last ? [...ofHome(), ...again] : [...again, ...ofHome()],
            );
            delete process.env.OPENCODE_DISABLE_PROJECT_CONFIG;
        }
    });

    // Rejects a look into the person's directory for another plugin's own configuration, which stays with the variable's.
    test("another plugin's configuration is looked for in the variable's directory alone", () => {
        write(join(own, "oh-my-opencode.json"), {});
        expect(omoConfigCandidatePaths(project)).toEqual([]);
        const path = write(join(named, "oh-my-opencode.json"), {});
        expect(omoConfigCandidatePaths(project)).toEqual([{ path, unified: false }]);
    });

    // Rejects a function that fails a session whose user has no home, where the variable names a directory.
    test("with the variable set and no home nothing throws", () => {
        delete process.env.HOME;
        delete process.env.XDG_CONFIG_HOME;
        const homedir = () => {
            throw new Error("no home");
        };
        mock.module("node:os", () => ({ ...realOs, homedir }));
        try {
            expect(openCodeConfigLayerPaths(project)).toEqual([
                ...filesOf(project),
                ...filesOf(join(project, ".opencode")),
                ...filesOf(named),
            ]);
        } finally {
            mock.module("node:os", () => realOs);
        }
    });

    // Rejects a changed path for whoever sets no variable, and a test run that reads the configuration of its host.
    test("with_the_variable_unset_every_path_is_the_tips", () => {
        delete process.env.OPENCODE_CONFIG_DIR;
        const project_ = [...filesOf(project), ...filesOf(join(project, ".opencode"))];
        expect(openCodeConfigLayerPaths(project)).toEqual([
            ...filesOf(own),
            ...project_,
            ...ofHome(),
        ]);
        expect(getOpenCodeConfigPaths({ binary: "opencode" }).configDir).toBe(own);
        // The place of the project's value over the person's.
        write(join(own, "opencode.json"), { compaction: { auto: true } });
        write(join(project, "opencode.json"), { compaction: { auto: false } });
        expect(auto()).toBe(false);
        delete process.env.XDG_CONFIG_HOME;
        expect(openCodeConfigLayerPaths(project)).toEqual([
            ...filesOf(join(os.homedir(), ".config", "opencode")),
            ...project_,
            ...ofHome(),
        ]);

        // The preload names one place by both variables, and no file beside it.
        for (const key of PRELOADED) {
            if (PRELOAD[key] === undefined) delete process.env[key];
            else process.env[key] = PRELOAD[key];
        }
        const within = join(PRELOAD.XDG_CONFIG_HOME as string, "..");
        // The preload names no home, and a directory in no checkout has the directories above it read: the place is
        // one only for a home within it and a checkout's root.
        process.env.HOME = join(within, "home");
        mkdirSync(join(within, "work", ".git"), { recursive: true });
        const layers = openCodeConfigLayerPaths(join(within, "work"));
        expect(layers.filter((path) => !path.startsWith(`${within}/`))).toEqual([]);
        expect(new Set(layers).size).toBe(layers.length);
        expect(PRELOAD.OPENCODE_CONFIG_CONTENT).toBeUndefined();
    });

    test("the README says which of OpenCode's directories Eidnara reads, and where setup writes", () => {
        const readme = readFileSync(join(import.meta.dir, "../../../../README.md"), "utf8");
        const install = readme.slice(readme.indexOf("\n## Install\n"));
        const setup = install
            .slice(0, install.indexOf("\n## ", 1))
            .split("\n\n")
            .find((paragraph) => paragraph.startsWith("For OpenCode, install release "));
        expect(setup?.replace(/\s+/g, " ")).toContain(
            "With `OPENCODE_CONFIG_DIR` set, Eidnara reads OpenCode's configuration from your own configuration directory and from the directory the variable names, as OpenCode does; `eidnara setup` writes its own entries to the directory the variable names.",
        );
    });
});
