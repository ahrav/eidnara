import { afterEach, beforeEach, expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { loadPiConfig } from ".";

const OFF = '{ "memory": { "enabled": false } }';
const saved = { XDG_CONFIG_HOME: process.env.XDG_CONFIG_HOME, HOME: process.env.HOME };
let dir: string;
let project: string;

beforeEach(() => {
    dir = mkdtempSync(join(tmpdir(), "eidnara-pi-config-home-"));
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

/** Writes `text` as the configuration file below `directory`. */
function place(directory: string, text: string): void {
    mkdirSync(directory, { recursive: true });
    writeFileSync(join(directory, "eidnara.jsonc"), text);
}

function load() {
    const { config, warnings, admission } = loadPiConfig({ cwd: project });
    return { memory: config.memory.enabled, warnings, admission: admission.status };
}

// Bun and Node put U+FFFD in the place of the bytes of a variable that are no UTF-8, and OpenCode makes its own directory
// under that name ahead of the plugins. Rejects a loader that says nothing, one that is silent once that directory
// stands, one that shows the value, and one that names the wrong variable.
test("a home whose name is no UTF-8 gives one warning that names the variable", () => {
    process.env.HOME = join(dir, "home-\uFFFD");
    expect(load()).toEqual({
        memory: true,
        warnings: [
            "[user config] $HOME/.config/eidnara/eidnara.jsonc: failed to load config: HOME cannot be followed here: its name is not UTF-8; using defaults for this file.",
        ],
        admission: "admitted",
    });
    process.env.XDG_CONFIG_HOME = join(dir, "xdg-\uFFFD");
    mkdirSync(join(process.env.XDG_CONFIG_HOME, "opencode"), { recursive: true });
    expect(load().warnings).toEqual([
        "[user config] $XDG_CONFIG_HOME/eidnara/eidnara.jsonc: failed to load config: XDG_CONFIG_HOME cannot be followed here: its name is not UTF-8; using defaults for this file.",
    ]);
});

// Rejects a warning wherever no user's file is found, one for a `HOME` that is not used, and one for a file that is read.
test("no absolute home, a home without a file and one that is not there yet give no warning", () => {
    const silent = { memory: true, warnings: [], admission: "admitted" };
    expect(load()).toEqual(silent);
    for (const home of ["", "relative/\uFFFD", dir, join(dir, "not-there-yet")]) {
        process.env.HOME = home;
        expect({ home, ...load() }).toEqual({ home, ...silent });
    }
    process.env.HOME = join(dir, "unused-\uFFFD");
    process.env.XDG_CONFIG_HOME = dir;
    expect(load()).toEqual(silent);
    const spelled = join(dir, "spelled-\uFFFD");
    place(join(spelled, "eidnara"), OFF);
    process.env.XDG_CONFIG_HOME = spelled;
    expect(load()).toEqual({ ...silent, memory: false });
});

// The path itself is held by `configuration-home.test.ts` of the OpenCode plugin. Rejects a loader that folds it.
test("a `..` behind a link in the home leads to the file that the daemon reads", () => {
    mkdirSync(join(dir, "real", "deep"), { recursive: true });
    symlinkSync(join("real", "deep"), join(dir, "link"));
    place(join(dir, "real", "cfg", "eidnara"), OFF);
    place(join(dir, "cfg", "eidnara"), "{}");
    process.env.XDG_CONFIG_HOME = `${dir}/link/../cfg`;
    const { config, loadedFromPaths } = loadPiConfig({ cwd: project });
    expect(config.memory.enabled).toBe(false);
    expect(loadedFromPaths).toEqual([join(realpathSync(dir), "real/cfg/eidnara/eidnara.jsonc")]);
});

// Rejects a path that keeps a `..` it cannot follow.
test("a `..` behind a directory that is not there is folded, so the file that was read before is still read", () => {
    place(join(dir, "cfg", "eidnara"), OFF);
    process.env.XDG_CONFIG_HOME = `${dir}/missing/../cfg`;
    expect(load().memory).toBe(false);
});

// The refused file stands in "refuses a link in the place of a project's file alone" of `index.test.ts`. For the daemon,
// `a_file_below_a_directory_link_to_nothing_turns_memory_off_until_it_is_back` and
// `a_project_file_that_is_a_link_turns_memory_off` in `crates/daemon/src/config.rs` hold both. Rejects a loader that
// refuses a link anywhere on the way to the file, or that takes the linked directory for none.
test("a_linked_eidnara_directory_is_followed_and_a_linked_file_is_not", () => {
    place(join(dir, "settings"), OFF);
    symlinkSync(join("..", "settings"), join(project, ".eidnara"));
    expect(load()).toMatchObject({ memory: false, admission: "admitted" });
});
