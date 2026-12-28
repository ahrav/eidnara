import { afterEach, beforeEach, expect, test } from "bun:test";
import { execFileSync } from "node:child_process";
import {
    mkdirSync,
    mkdtempSync,
    readFileSync,
    rmSync,
    statSync,
    symlinkSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createPromptSurfaceRuntime } from "../shared/prompt-surface-runtime";
import { resolveEidnaraUserConfigPath } from "./config-paths";
import { loadPluginConfigDetailed } from "./index";

const OFF = '{ "memory": { "enabled": false } }';
const saved = { XDG_CONFIG_HOME: process.env.XDG_CONFIG_HOME, HOME: process.env.HOME };
let dir: string;
let project: string;

beforeEach(() => {
    dir = mkdtempSync(join(tmpdir(), "eidnara-config-home-"));
    project = join(dir, "project");
    mkdirSync(project);
    delete process.env.XDG_CONFIG_HOME;
    delete process.env.HOME;
});

afterEach(() => {
    for (const [key, value] of Object.entries(saved)) {
        if (value === undefined) delete process.env[key];
        else process.env[key] = value;
    }
    rmSync(dir, { recursive: true, force: true });
});

/** Writes `text` as the configuration file below `directory`, and gives its path. */
function place(directory: string, text: string): string {
    mkdirSync(directory, { recursive: true });
    const file = join(directory, "eidnara.jsonc");
    writeFileSync(file, text);
    return file;
}

function load() {
    const { config, admission } = loadPluginConfigDetailed(project);
    return {
        memory: config.memory.enabled,
        warnings: config.configWarnings ?? [],
        admission: admission.status,
    };
}

/** The guidance that a user's file names as `path`. A warning goes to `warnings`, and throws where none are asked for. */
function guidance(path: string, warnings?: string[]): string | undefined {
    const warn = (message: string) => {
        if (warnings === undefined) throw new Error(message);
        warnings.push(message);
    };
    const config = { default: "full", guidance_override_path: path } as const;
    return createPromptSurfaceRuntime({ warn }).resolveGuidance(config, undefined).primaryOverride;
}

// Bun and Node put U+FFFD in the place of the bytes of a variable that are no UTF-8, and OpenCode makes its own directory
// under that name ahead of the plugins. Rejects a loader that says nothing, one that is silent once that directory
// stands, one that shows the value, and one that names the wrong variable.
test("a home whose name is no UTF-8 gives one warning that names the variable", () => {
    process.env.HOME = join(dir, "home-\uFFFD");
    expect(load()).toEqual({
        memory: true,
        warnings: [
            "[user config] $HOME/.config/eidnara/eidnara.jsonc: failed to read config: HOME cannot be followed here: its name is not UTF-8",
        ],
        admission: "admitted",
    });
    process.env.XDG_CONFIG_HOME = "";
    expect(load().warnings).toEqual([expect.stringContaining("HOME cannot be followed here")]);
    process.env.XDG_CONFIG_HOME = join(dir, "xdg-\uFFFD");
    mkdirSync(join(process.env.XDG_CONFIG_HOME, "opencode"), { recursive: true });
    expect(load().warnings).toEqual([
        "[user config] $XDG_CONFIG_HOME/eidnara/eidnara.jsonc: failed to read config: XDG_CONFIG_HOME cannot be followed here: its name is not UTF-8",
    ]);
});

// The value that the tests around this one write out, as the runtime makes it of the byte. Rejects a runtime that hands
// over no value, or another one.
test("a byte that is no UTF-8 reaches a loader as U+FFFD", () => {
    const script = `
        const { homeFault } = await import(${JSON.stringify(join(import.meta.dir, "config-paths.ts"))});
        console.log(homeFault("read"));`;
    const started = 'XDG_CONFIG_HOME="$(printf "/home-\\377")" exec "$0" -e "$1"';
    const said = execFileSync("/bin/sh", ["-c", started, process.execPath, script], {
        encoding: "utf8",
    });
    expect(said).toContain("XDG_CONFIG_HOME cannot be followed here");
});

// Rejects a warning wherever no user's file is found, one for a `HOME` that is not used, and one for a file that is read.
test("no absolute home, a home without a file and one that is not there yet give no warning", () => {
    const silent = { memory: true, warnings: [], admission: "admitted" };
    expect(load()).toEqual(silent);
    for (const home of ["", "relative/\uFFFD", dir, join(dir, "not-there-yet")]) {
        process.env.HOME = home;
        expect({ home, ...load() }).toEqual({ home, ...silent });
    }
    process.env.HOME = dir;
    process.env.XDG_CONFIG_HOME = "relative/\uFFFD";
    expect(load()).toEqual(silent);
    process.env.HOME = join(dir, "unused-\uFFFD");
    process.env.XDG_CONFIG_HOME = dir;
    expect(load()).toEqual(silent);
    const spelled = join(dir, "spelled-\uFFFD");
    place(join(spelled, "eidnara"), OFF);
    process.env.XDG_CONFIG_HOME = spelled;
    expect(load()).toEqual({ ...silent, memory: false });
});

// Rejects a path that `join` made of the home as it is spelled: it folds `link/..` to the directory of the link, where the
// other file stands. A path that keeps the `..` is rejected too: what reads or writes beside it would fold it.
test("a `..` behind a link in the home leads where the operating system takes it", () => {
    mkdirSync(join(dir, "real", "deep", "plain"), { recursive: true });
    symlinkSync(join("real", "deep"), join(dir, "link"));
    for (const [variable, home, below] of [
        ["HOME", `${dir}/link/..`, ".config/eidnara"],
        ["XDG_CONFIG_HOME", `${dir}/link/../cfg`, "cfg/eidnara"],
        ["XDG_CONFIG_HOME", `${dir}/link/plain/../../cfg`, "cfg/eidnara"],
        ["XDG_CONFIG_HOME", `${dir}/link/plain/..//./../cfg`, "cfg/eidnara"],
    ] as const) {
        const real = place(join(dir, "real", below), OFF);
        place(join(dir, below), "{}");
        process.env[variable] = home;
        const path = resolveEidnaraUserConfigPath() ?? "";
        expect(path).not.toContain("..");
        expect(statSync(path).ino).toBe(statSync(real).ino);
        expect(load().memory).toBe(false);
    }
});

// Rejects a path in which a link further up is followed as well: the file is the same, and a comparison of paths or a
// `{file:}` that climbs out of the home would take another directory.
test("a `..` that stands behind no link keeps the spelling of the home", () => {
    mkdirSync(join(dir, "store", "plain"), { recursive: true });
    symlinkSync("store", join(dir, "alias"));
    const file = place(join(dir, "alias", "cfg", "eidnara"), OFF);
    writeFileSync(join(dir, "alias", "cfg", "eidnara", "guide.md"), "## Eidnara\n\nIts own.\n");
    process.env.XDG_CONFIG_HOME = `${dir}/alias/plain/../cfg`;
    expect(resolveEidnaraUserConfigPath()).toBe(file);
    expect(guidance("guide.md")).toContain("Its own.");
    // The system follows the configured path, as for the daemon (`guidance_override_invalid_and_missing_files_warn_and_fall_back`
    // in `crates/daemon/src/config.rs`), so a directory in it that is not there ends it.
    const warnings: string[] = [];
    expect(guidance("missing/../guide.md", warnings)).toBeUndefined();
    expect(warnings).toEqual([expect.stringContaining("could not be read (ENOENT")]);
});

// Setup makes the directory of the file it writes. Were the path left as it is spelled, it would find no file, make
// `missing` and write over the one that the path leads to by then. Rejects a path that keeps a `..` it cannot follow, and
// one that holds U+FFFD for a byte of a link's target.
test("a `..` that cannot be followed is folded, so the file that was read before is still read", () => {
    const file = place(join(dir, "cfg", "eidnara"), OFF);
    const target = Buffer.from(join(dir, "real-?", "deep"));
    target[target.indexOf("?")] = 0xff;
    mkdirSync(target, { recursive: true });
    symlinkSync(target, join(dir, "link"));
    for (const home of ["missing/../cfg", "link/../cfg"]) {
        process.env.XDG_CONFIG_HOME = `${dir}/${home}`;
        expect({ home, path: resolveEidnaraUserConfigPath() }).toEqual({ home, path: file });
        expect(load().memory).toBe(false);
    }
});

// Rejects a `{file:}` that is resolved in the folded directory, where another file of that name stands.
test("a `..` behind a link in the home parts no file from one that it names by {file:}", () => {
    mkdirSync(join(dir, "real", "deep"), { recursive: true });
    symlinkSync(join("real", "deep"), join(dir, "link"));
    const real = join(dir, "real", "cfg", "eidnara");
    place(real, '{ "context_researcher": { "model": "{file:./model.txt}" } }');
    writeFileSync(join(real, "model.txt"), "the/real-one");
    place(join(dir, "cfg", "eidnara"), "{}");
    writeFileSync(join(dir, "cfg", "eidnara", "model.txt"), "the/other-one");
    process.env.XDG_CONFIG_HOME = `${dir}/link/../cfg`;
    const model = () => loadPluginConfigDetailed(project).config.context_researcher?.model;
    expect(model()).toBe("the/real-one");

    process.env.HOME = `${dir}/link/..`;
    writeFileSync(join(dir, "real", "model.txt"), "the/real-home");
    writeFileSync(join(dir, "model.txt"), "the/other-home");
    place(real, '{ "context_researcher": { "model": "{file:~/model.txt}" } }');
    expect(model()).toBe("the/real-home");
});

// Rejects a cut of the path that takes `..//cfg` for `/cfg`, and an empty name ahead of a `..` at the root, which is the
// working directory.
test("a {file:} is found however the home spells its `..`", () => {
    place(
        join(dir, "cfg", "eidnara"),
        '{ "context_researcher": { "model": "{file:./model.txt}" } }',
    );
    writeFileSync(join(dir, "cfg", "eidnara", "model.txt"), "the/right-one");
    mkdirSync(join(dir, "a", "b"), { recursive: true });
    for (const home of ["a/..//cfg", "a/b/../../cfg", "a/b/.././../cfg", "a//../cfg"]) {
        process.env.XDG_CONFIG_HOME = `${dir}/${home}`;
        const model = loadPluginConfigDetailed(project).config.context_researcher?.model;
        expect({ home, model }).toEqual({ home, model: "the/right-one" });
    }
    process.env.XDG_CONFIG_HOME = `/..${dir}/cfg`;
    expect(loadPluginConfigDetailed(project).config.context_researcher?.model).toBe(
        "the/right-one",
    );
});

// The operating system takes `..cfg` and `...` for names. Rejects a cut at every `/..`, which takes each for a parent and
// looks for the file one directory up.
test("a directory whose name begins with `..` is no `..`", () => {
    for (const home of ["..cfg", "...", "plain/..cfg"]) {
        const file = place(join(dir, home, "eidnara"), OFF);
        process.env.XDG_CONFIG_HOME = `${dir}/${home}`;
        expect({ home, path: resolveEidnaraUserConfigPath() }).toEqual({ home, path: file });
        expect(load().memory).toBe(false);
    }
});

// The credential directory is the one of `HOME`. Rejects a path that is looked at in another directory than it is read from.
test("a sensitive file that a {file:} reaches through such a home is named as one", () => {
    mkdirSync(join(dir, "real", "deep"), { recursive: true });
    symlinkSync(join("real", "deep"), join(dir, "link"));
    mkdirSync(join(dir, "real", ".ssh"));
    writeFileSync(join(dir, "real", ".ssh", "note.txt"), "inlined/model");
    const real = join(dir, "real", "cfg", "eidnara");
    mkdirSync(real, { recursive: true });
    symlinkSync(join(dir, "real", ".ssh", "note.txt"), join(real, "linked.txt"));
    process.env.XDG_CONFIG_HOME = `${dir}/link/../cfg`;
    for (const [home, token] of [
        [join(dir, "real"), "../../.ssh/note.txt"],
        [join(dir, "real"), "./linked.txt"],
        [`${dir}/link/..`, "../../.ssh/note.txt"],
        [`${dir}/link/..`, "~/.ssh/note.txt"],
    ] as const) {
        process.env.HOME = home;
        place(real, JSON.stringify({ context_researcher: { model: `{file:${token}}` } }));
        const { config } = loadPluginConfigDetailed(project);
        expect(config.context_researcher?.model).toBe("inlined/model");
        expect(config.configWarnings).toEqual([
            expect.stringContaining(`{file:${token}} resolves to a sensitive path (SSH keys`),
        ]);
    }
});

// Rejects a guidance file that is resolved in the folded directory. The daemon reads the real one (`guidance_override_path`
// in `crates/daemon/src/config.rs`).
test("a `..` behind a link in the home parts no file from the guidance that it names", () => {
    mkdirSync(join(dir, "real", "deep"), { recursive: true });
    symlinkSync(join("real", "deep"), join(dir, "link"));
    for (const [side, directory] of [
        ["real", join(dir, "real", "cfg", "eidnara")],
        ["other", join(dir, "cfg", "eidnara")],
    ] as const) {
        place(directory, "{}");
        writeFileSync(join(directory, "guide.md"), `## Eidnara\n\nThe ${side} one.\n`);
    }
    process.env.XDG_CONFIG_HOME = `${dir}/link/../cfg`;
    expect(guidance("guide.md")).toContain("The real one.");
});

// A linked `eidnara` directory in a home without `..` keeps the reading it had: `{file:../x}` stands beside the link.
// Rejects a path in which the `..` of the token is followed too. The system follows the one of a guidance path, as for the
// daemon (`guidance_override_path_resolves_relative_to_user_config_directory` in `crates/daemon/src/config.rs`). Rejects a
// guidance path that is folded by its text.
test("a {file:} that a linked eidnara directory names upwards stands beside the link, and a guidance beside its target", () => {
    mkdirSync(join(dir, "home"));
    place(
        join(dir, "dotfiles", "eidnara"),
        '{ "context_researcher": { "model": "{file:../model.txt}" } }',
    );
    symlinkSync(join("..", "dotfiles", "eidnara"), join(dir, "home", "eidnara"));
    writeFileSync(join(dir, "home", "model.txt"), "the/one-beside-the-link");
    writeFileSync(join(dir, "dotfiles", "model.txt"), "the/other-one");
    writeFileSync(join(dir, "home", "guide.md"), "## Eidnara\n\nThe one beside the link.\n");
    writeFileSync(join(dir, "dotfiles", "guide.md"), "## Eidnara\n\nThe other one.\n");
    process.env.XDG_CONFIG_HOME = join(dir, "home");
    expect(loadPluginConfigDetailed(project).config.context_researcher?.model).toBe(
        "the/one-beside-the-link",
    );
    expect(guidance("../guide.md")).toContain("The other one.");
});

// The refused file stands in "a link is refused in the place of a project's file alone" of `index.test.ts`. For the daemon,
// `a_file_below_a_directory_link_to_nothing_turns_memory_off_until_it_is_back` and
// `a_project_file_that_is_a_link_turns_memory_off` in `crates/daemon/src/config.rs` hold both. Rejects a loader that
// refuses a link anywhere on the way to the file, or that takes the linked directory for none.
test("a_linked_eidnara_directory_is_followed_and_a_linked_file_is_not", () => {
    place(join(dir, "settings"), OFF);
    symlinkSync(join("..", "settings"), join(project, ".eidnara"));
    expect(load()).toMatchObject({ memory: false, admission: "admitted" });
});

test("the README says that a linked .eidnara directory is followed", () => {
    const readme = readFileSync(join(import.meta.dir, "../../../../README.md"), "utf8");
    expect(readme.replace(/\s+/g, " ")).toContain(
        "A project's `.eidnara` directory can itself be a symbolic link and is followed; a link in the place of the file inside it is still refused.",
    );
});
