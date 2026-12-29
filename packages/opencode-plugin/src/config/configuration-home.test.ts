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
import { loadPluginConfigDetailed, unknownUserKeyRefusal } from "./index";

const OFF = '{ "memory": { "enabled": false } }';
/** Memory on, and a key off its default of 5000 that shows whether the file was read. */
const ON = '{ "memory": { "enabled": true }, "toast_duration_ms": 7777 }';
const notDecoded = (variable: string) =>
    `Eidnara did not read your configuration: the name of the directory that \`${variable}\` gives is not UTF-8. Memory is off until it is.`;
const notResolved = (variable: string) =>
    `Eidnara did not read your configuration: the path that \`${variable}\` gives goes up with \`..\` from a directory that is not there. Memory is off until that directory exists or the \`..\` is gone.`;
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

/** Holds a load to a user's file that was not read: `sentence` stands on one line, and the path of the home on none. */
function expectUnread(sentence: string): void {
    const { config, admission } = loadPluginConfigDetailed(project);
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
    const warnings = config.configWarnings ?? [];
    expect(warnings.filter((warning) => warning.includes(sentence))).toHaveLength(1);
    expect(warnings.join("\n")).not.toContain(dir);
    const file = sentence.includes("`HOME`") ? "$HOME/.config" : "$XDG_CONFIG_HOME";
    expect(warnings).toContain(
        `[config] ${file}/eidnara/eidnara.jsonc gives no JSON object and may turn memory off, so memory is off.`,
    );
    // The daemon keeps no tool's result under such a home, and the session says so once, ahead of its other lines.
    const transient = warnings.filter((warning) =>
        warning.includes("every tool's result is transient"),
    );
    expect(transient).toHaveLength(1);
    expect(transient[0]).toStartWith(`[user config] ${file}/eidnara/eidnara.jsonc: `);
    expect(warnings[0]).toBe(transient[0]);
}

/** The guidance that a user's file names as `path`. A warning throws, unless `warn` takes it. */
function guidance(
    path: string,
    warn = (message: string): void => {
        throw new Error(message);
    },
): string | undefined {
    const config = { default: "full", guidance_override_path: path } as const;
    return createPromptSurfaceRuntime({ warn }).resolveGuidance(config, undefined).primaryOverride;
}

// Bun and Node put U+FFFD in the place of the bytes of a variable that are no UTF-8, and OpenCode makes its own directory
// under that name ahead of the plugins. The daemon that a plugin starts gets that name too. Rejects a loader that warns
// and leaves memory on, one that reads a file under that name, one that says the sentence twice, one that shows the
// value, and one that names the wrong variable. A home that truly spells U+FFFD, as these do on the disk, cannot be told
// from one that was not decoded.
test("a home whose name is no UTF-8 gives one warning that names the variable", () => {
    process.env.HOME = join(dir, "home-\uFFFD");
    process.env.XDG_CONFIG_HOME = "";
    expectUnread(notDecoded("HOME"));
    place(join(process.env.HOME, ".config", "eidnara"), ON);
    expectUnread(notDecoded("HOME"));
    process.env.XDG_CONFIG_HOME = join(dir, "xdg-\uFFFD");
    expectUnread(notDecoded("XDG_CONFIG_HOME"));
    place(join(process.env.XDG_CONFIG_HOME, "eidnara"), ON);
    expectUnread(notDecoded("XDG_CONFIG_HOME"));
    // Nor is a key of that file told of as the reason.
    place(join(process.env.XDG_CONFIG_HOME, "eidnara"), '{ "no_such_key": 1 }');
    expect(unknownUserKeyRefusal()).toBeUndefined();
});

// The value that the tests around this one write out, as the runtime makes it of the byte, under a home whose file turns
// memory off. Rejects a runtime that hands over no value, or another one, and a loader that then takes the defaults.
// Other systems than Linux have no such names.
test.if(process.platform === "linux")("a byte that is no UTF-8 reaches a loader as U+FFFD", () => {
    const home = Buffer.concat([Buffer.from(join(dir, "home-")), Buffer.from([0xff])]);
    const below = Buffer.concat([home, Buffer.from("/eidnara")]);
    mkdirSync(below, { recursive: true });
    writeFileSync(Buffer.concat([below, Buffer.from("/eidnara.jsonc")]), OFF);
    const script = `
        const { loadPluginConfigDetailed } = await import(${JSON.stringify(join(import.meta.dir, "index.ts"))});
        const { memory, configWarnings } = loadPluginConfigDetailed(${JSON.stringify(project)}).config;
        console.log(JSON.stringify({ memory: memory.enabled, warnings: configWarnings ?? [] }));`;
    const started = 'XDG_CONFIG_HOME="$(printf "%s/home-\\377" "$2")" exec "$0" -e "$1"';
    const said = execFileSync("/bin/sh", ["-c", started, process.execPath, script, dir], {
        encoding: "utf8",
    });
    const { memory, warnings } = JSON.parse(said);
    expect(memory).toBe(false);
    expect(warnings.join("\n")).toContain(notDecoded("XDG_CONFIG_HOME"));
    // Pi and the command run under Node, which has to make the same of the byte and of a `..` that leads nowhere.
    const look = `console.log(process.env.XDG_CONFIG_HOME === ${JSON.stringify(join(dir, "home-\uFFFD"))},
        require("node:fs").existsSync(${JSON.stringify(`${dir}/missing/..`)}))`;
    for (const engine of [process.execPath, "node"]) {
        const seen = execFileSync("/bin/sh", ["-c", started, engine, look, dir]);
        expect({ engine, seen: seen.toString() }).toEqual({ engine, seen: "true false\n" });
    }
});

// Rejects a warning wherever no user's file is found, and one for a `HOME` that is not used.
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
    const warn = (message: string) => void warnings.push(message);
    // A path that ends in `/` names a directory, and each warning shows the path as it is configured.
    const refused = ["missing/../guide.md", "guide.md/"];
    for (const path of refused) expect(guidance(path, warn)).toBeUndefined();
    expect(warnings).toEqual(
        ["ENOENT", "ENOTDIR"].map((code, at) =>
            expect.stringContaining(`/eidnara/${refused[at]}) could not be read (${code}`),
        ),
    );
});

// The system finds nothing behind such a `..`, and so no file for the daemon. Rejects a loader that reads the file at the
// folded place, which the daemon does not, also where the look ends otherwise than at a missing name, one that takes any
// `..` for the sign, and a path that holds U+FFFD for a byte of a link's target.
test("a `..` from a directory that is not there leaves the file unread, and any other leads to it", () => {
    mkdirSync(join(dir, "real", "deep"), { recursive: true });
    symlinkSync(join("real", "deep"), join(dir, "link"));
    symlinkSync("gone", join(dir, "dead"));
    place(join(dir, "cfg", "eidnara"), ON);
    place(join(dir, "real", "cfg", "eidnara"), ON);
    writeFileSync(join(dir, "plain"), "");
    for (const home of [
        "missing/../cfg",
        "dead/../cfg",
        "plain/../cfg",
        "real/../missing/../cfg",
    ]) {
        process.env.XDG_CONFIG_HOME = `${dir}/${home}`;
        expectUnread(notResolved("XDG_CONFIG_HOME"));
    }
    for (const home of ["real/../cfg", "link/../cfg"]) {
        process.env.XDG_CONFIG_HOME = `${dir}/${home}`;
        const { config } = loadPluginConfigDetailed(project);
        expect({ home, read: config.toast_duration_ms, ...load() }).toEqual({
            home,
            read: 7777,
            memory: true,
            warnings: [],
            admission: "admitted",
        });
    }
    delete process.env.XDG_CONFIG_HOME;
    process.env.HOME = `${dir}/missing/..`;
    place(join(dir, ".config", "eidnara"), ON);
    expectUnread(notResolved("HOME"));
    // The name is looked at ahead of the fold, which takes it out of the path.
    mkdirSync(join(dir, "bad-\uFFFD"));
    process.env.XDG_CONFIG_HOME = `${dir}/bad-\uFFFD/../cfg`;
    expectUnread(notDecoded("XDG_CONFIG_HOME"));
    // The system follows this link too, and a string cannot name its target.
    const target = Buffer.from(join(dir, "real-?", "deep"));
    target[target.lastIndexOf("?")] = 0xff;
    mkdirSync(target, { recursive: true });
    symlinkSync(target, join(dir, "unnamed"));
    process.env.XDG_CONFIG_HOME = `${dir}/unnamed/../cfg`;
    expect(resolveEidnaraUserConfigPath()).toBe(join(dir, "cfg", "eidnara", "eidnara.jsonc"));
    expect(loadPluginConfigDetailed(project).config.toast_duration_ms).toBe(7777);
    // A target that truly spells U+FFFD has a name, and the daemon reads the file beside it.
    const spelled = join(dir, "store-\uFFFD");
    mkdirSync(join(spelled, "deep"), { recursive: true });
    symlinkSync(join(spelled, "deep"), join(dir, "named"));
    const file = place(join(spelled, "cfg", "eidnara"), OFF);
    process.env.XDG_CONFIG_HOME = `${dir}/named/../cfg`;
    expect(statSync(resolveEidnaraUserConfigPath() ?? "").ino).toBe(statSync(file).ino);
    expect(load()).toEqual({ memory: false, warnings: [], admission: "admitted" });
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
        expectUnread(notResolved("XDG_CONFIG_HOME"));
    } finally {
        process.env = given;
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
        `{ "context_researcher": { "model": "{file:../model.txt}" },
            "prompt_surface": { "guidance_override_path": "../guide.md" } }`,
    );
    symlinkSync(join("..", "dotfiles", "eidnara"), join(dir, "home", "eidnara"));
    writeFileSync(join(dir, "home", "model.txt"), "the/one-beside-the-link");
    writeFileSync(join(dir, "dotfiles", "model.txt"), "the/other-one");
    writeFileSync(join(dir, "home", "guide.md"), "## Eidnara\n\nThe one beside the link.\n");
    writeFileSync(join(dir, "dotfiles", "guide.md"), "## Eidnara\n\nThe one beside the target.\n");
    process.env.XDG_CONFIG_HOME = join(dir, "home");
    const { config } = loadPluginConfigDetailed(project);
    expect(config.context_researcher?.model).toBe("the/one-beside-the-link");
    const configured = config.prompt_surface.guidance_override_path ?? "";
    expect(guidance(configured)).toContain("The one beside the target.");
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
