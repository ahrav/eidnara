import { afterEach, beforeEach, expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { loadPiConfig } from ".";

const OFF = '{ "memory": { "enabled": false } }';
/** Memory on, and a key off its default of 5000 that shows whether the file was read. */
const ON = '{ "memory": { "enabled": true }, "toast_duration_ms": 7777 }';
const notDecoded = (variable: string) =>
    `Eidnara did not read your configuration: the name of the directory that \`${variable}\` gives is not UTF-8. Memory is off until it is.`;
const NOT_RESOLVED =
    "Eidnara did not read your configuration: the path that `XDG_CONFIG_HOME` gives goes up with `..` from a directory that is not there. Memory is off until that directory exists or the `..` is gone.";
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

/** Holds a load to a user's file that was not read: `sentence` stands on one line, and the path of the home on none. */
function expectUnread(sentence: string): void {
    const { config, warnings, admission, loadedFromPaths } = loadPiConfig({ cwd: project });
    const { enabled, auto_promote, auto_capture, auto_search } = config.memory;
    const switches = { enabled, auto_promote, auto_capture, auto_search: auto_search.enabled };
    expect(switches).toEqual({
        enabled: false,
        auto_promote: false,
        auto_capture: false,
        auto_search: false,
    });
    expect(admission.status).toBe("unresolved");
    expect(config.toast_duration_ms).toBe(5000);
    expect(warnings.filter((warning) => warning.includes(sentence))).toHaveLength(1);
    expect(warnings.join("\n")).not.toContain(dir);
    const file = sentence.includes("`HOME`") ? "$HOME/.config" : "$XDG_CONFIG_HOME";
    expect(warnings).toContain(
        `[merged config] ${file}/eidnara/eidnara.jsonc gives no JSON object and may turn memory off, so memory is off.`,
    );
    // The daemon keeps no tool's result under such a home, and the session says so once, ahead of its other lines.
    const transient = warnings.filter((warning) =>
        warning.includes("every tool's result is transient"),
    );
    expect(transient).toHaveLength(1);
    expect(transient[0]).toStartWith(`[user config] ${file}/eidnara/eidnara.jsonc: `);
    expect(warnings[0]).toBe(transient[0]);
    expect(loadedFromPaths).toEqual([]);
}

// Bun and Node put U+FFFD in the place of the bytes of a variable that are no UTF-8, and the daemon that Pi starts gets
// that name too. Rejects a loader that warns and leaves memory on, one that reads a file under that name, one that says
// the sentence twice, one that shows the value, and one that names the wrong variable. A home that truly spells U+FFFD, as
// these do on the disk, cannot be told from one that was not decoded.
test("a home whose name is no UTF-8 gives one warning that names the variable", () => {
    process.env.HOME = join(dir, "home-\uFFFD");
    expectUnread(notDecoded("HOME"));
    place(join(process.env.HOME, ".config", "eidnara"), ON);
    expectUnread(notDecoded("HOME"));
    process.env.XDG_CONFIG_HOME = join(dir, "xdg-\uFFFD");
    expectUnread(notDecoded("XDG_CONFIG_HOME"));
    place(join(process.env.XDG_CONFIG_HOME, "eidnara"), ON);
    expectUnread(notDecoded("XDG_CONFIG_HOME"));
});

// Rejects a warning wherever no user's file is found, and one for a `HOME` that is not used.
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

// Rejects a loader that reads the file at the folded place, which the daemon does not find.
test("a `..` from a directory that is not there leaves the file unread, and any other leads to it", () => {
    mkdirSync(join(dir, "real"));
    symlinkSync("gone", join(dir, "dead"));
    place(join(dir, "cfg", "eidnara"), ON);
    for (const home of ["missing/../cfg", "dead/../cfg"]) {
        process.env.XDG_CONFIG_HOME = `${dir}/${home}`;
        expectUnread(NOT_RESOLVED);
    }
    process.env.XDG_CONFIG_HOME = `${dir}/real/../cfg`;
    expect(load()).toEqual({ memory: true, warnings: [], admission: "admitted" });
    expect(loadPiConfig({ cwd: project }).config.toast_duration_ms).toBe(7777);
});

// The second read of the variable stands for the moment between two looks of a load at the home. Rejects a loader that looks
// for the fault on one side alone of the path that it makes, and then reads the file at the folded place.
test.each([
    "goes away",
    "comes",
])("a link that %s while the home is looked at leaves the file unread", (what) => {
    const link = () => symlinkSync(join("real", "deep"), join(dir, "link"));
    mkdirSync(join(dir, "real", "deep"), { recursive: true });
    if (what === "goes away") link();
    place(join(dir, "real", "cfg", "eidnara"), ON);
    place(join(dir, "cfg", "eidnara"), ON);
    process.env.XDG_CONFIG_HOME = `${dir}/link/../cfg`;
    const given = process.env;
    let reads = 0;
    process.env = new Proxy(given, {
        get(env, name) {
            if (name === "XDG_CONFIG_HOME" && ++reads === 2) {
                if (what === "comes") link();
                else rmSync(join(dir, "link"));
            }
            return env[name as string];
        },
    });
    try {
        expectUnread(NOT_RESOLVED);
    } finally {
        process.env = given;
    }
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
