/**
 * The plugins' side of `__fixtures__/memory-switch-cases.json`, the table of configuration file states that each
 * reader's tests read. The daemon's loader owns the rule that reads memory from these files. What it reads of each state
 * stands in `__fixtures__/memory-switch-daemon.json`, which the daemon's own test writes (`memory_switch_cases` in
 * `crates/daemon/src/config.rs`). A plugin's loader is held to that record, but for the rows of `PLUGIN_DIFFERS`.
 */
import {
    chmodSync,
    lstatSync,
    mkdirSync,
    mkdtempSync,
    readFileSync,
    rmSync,
    symlinkSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { parseConfigJsonc } from "../../shared/jsonc-parser";
import type { ConfigAdmission } from "../fold-authority";
import type { LoadedOffSources, MemoryOffSource } from "../project-security";
import { type EidnaraConfig, UnknownConfigKeyError } from "../schema/eidnara";

type FileSpec =
    | { text: string; mode?: string }
    | { hex: string }
    | { link: string }
    | { dir: true };

interface State {
    user: Record<string, FileSpec>;
    project: Record<string, FileSpec>;
}

/** What a reader makes of a state. */
interface Reading {
    memory: "on" | "off";
    auto_promote: "on" | "off";
    auto_search: "on" | "off";
    auto_capture: "on" | "off";
    admission: "admitted" | "unresolved";
    user_keys: boolean;
    project_keys: boolean;
}

/** The part of a plugin loader's result that a reading is taken from. */
interface Loaded {
    config: EidnaraConfig & LoadedOffSources;
    admission: ConfigAdmission;
}

const fixture = (name: string) =>
    JSON.parse(readFileSync(join(import.meta.dir, "..", "__fixtures__", name), "utf8"));

const table: { rows: Array<State & { name: string; then?: State }> } = fixture(
    "memory-switch-cases.json",
);

/** Every state of the table under its name in the record. A plugin keeps nothing between two loads, so it reads a row's `then` as any other state. */
export const states = table.rows.flatMap((row) =>
    row.then ? [row, { name: `${row.name}, second load`, ...row.then }] : [row],
);

const record: Array<Reading & { name: string }> = fixture("memory-switch-daemon.json");

/** What the daemon reads of each state, by the state's name. */
export const daemonReads = new Map<string, Reading>(
    record.map(({ name, ...reading }) => [name, reading]),
);

/**
 * Where both plugins' loaders read a state otherwise than the daemon: what they read there in place of the record's
 * members, or `refused` where they throw for an unknown key and start nothing, and why that stands. A row that differs
 * and is not named here fails a plugin's test, and so does a named member that no longer differs.
 */
export const PLUGIN_DIFFERS: ReadonlyArray<{
    why: string;
    reads: Partial<Reading> | "refused";
    rows: readonly string[];
}> = [
    {
        why: "Written to turn something off, by a name or in a place that no schema holds. The daemon reads it as off and names the key in its log; a plugin refuses the file (D22).",
        reads: "refused",
        rows: [
            "user: a switch spelled Enabled",
            "user: memory.enabled false as one key at the top",
            "user: a switch spelled enable",
            "user: a section spelled Memory",
            "user: memory.auto_promote false as one key at the top",
            "project: a switch spelled Enabled",
            "project: memory.enabled false as one key at the top",
            "project: a switch spelled enable",
            "project: a section spelled Memory",
            "project: memory.auto_promote false as one key at the top",
            "user: Enabled false at the top",
            "user: memory.Enabled false as one key at the top",
            "user: Memory false at the top",
            "project: Enabled false at the top",
            "project: memory.Enabled false as one key at the top",
            "project: Memory false at the top",
        ],
    },
    {
        why: "Written to turn Eidnara off in one project. The daemon keeps that project's memory off; a plugin follows the user's `enabled` alone, and ignores a project's with a warning.",
        reads: { memory: "on" },
        rows: ["project: enabled false at the top"],
    },
    {
        why: "An unknown key beside keys that are read. The daemon reads the switches as they are written, and where the key stands under `compaction` it withdraws the admission, so that behind an earlier version that one stands in and the file's own noes hold; a plugin refuses the file (D22).",
        reads: "refused",
        rows: [
            "user: a false beside an unknown key",
            "user: an unknown key and no switch",
            "user: a false beside an unknown key of compaction",
            "project: a false beside an unknown key",
            "project: an unknown key and no switch",
            "project: a false beside an unknown key of compaction",
            "user: an object that names no switch, then a false beside an unknown key of compaction, second load",
            "project: an object that names no switch, then a false beside an unknown key of compaction, second load",
        ],
    },
    {
        why: "The private marker of the daemon's JSON crate as a key. The daemon refuses the file as one that it cannot read, so memory is off; a plugin refuses it for the unknown key (D22).",
        reads: "refused",
        rows: [
            "user: the JSON crate's marker as the first key at the top",
            "user: the JSON crate's marker as the first key of memory",
            "project: the JSON crate's marker as the first key at the top",
            "project: the JSON crate's marker as the first key of memory",
        ],
    },
    {
        why: "A user's file with a byte that is no UTF-8. The daemon takes from it a no to memory.enabled alone (D38); a plugin decodes it with a replacement character and keeps its settings.",
        reads: { auto_promote: "on", auto_search: "on", auto_capture: "on", user_keys: true },
        rows: ["user: a false beside a byte that is no UTF-8"],
    },
    {
        why: "A project's file with such a byte, or a link in its place. The daemon takes such a no alone from the first and does not open the second (D38); a plugin reads both.",
        reads: { auto_promote: "on", auto_search: "on", auto_capture: "on", project_keys: true },
        rows: ["project: a false beside a byte that is no UTF-8", "project: a link to a false"],
    },
    {
        why: "A project's link to a file that turns nothing off. The daemon refuses the link, so memory is off (D38); a plugin reads the file.",
        reads: {
            memory: "on",
            auto_promote: "on",
            auto_search: "on",
            auto_capture: "on",
            project_keys: true,
        },
        rows: ["project: a link to an object that names no switch"],
    },
    {
        why: "A user's false, and then no file. In the daemon the document it holds stands in for the file; a plugin that loads then holds none and takes the defaults. A route's open waits, loads once more and takes a file that is still gone for removed; the table holds no such third load.",
        reads: { memory: "on", user_keys: false },
        rows: ["user: a false, then no file, second load"],
    },
    {
        why: "The same in a project.",
        reads: { memory: "on", project_keys: false },
        rows: ["project: a false, then no file, second load"],
    },
    {
        why: "A user's false, and then a file that gives no object. In the daemon the document it holds stands in for the file, with its other switches and its keys; a plugin that loads then holds none, so each switch is off.",
        reads: { auto_promote: "off", auto_search: "off", auto_capture: "off", user_keys: false },
        rows: [
            "user: a false, then an empty file, second load",
            "user: a false, then the false cut short, second load",
        ],
    },
    {
        why: "The same in a project.",
        reads: {
            auto_promote: "off",
            auto_search: "off",
            auto_capture: "off",
            project_keys: false,
        },
        rows: [
            "project: a false, then an empty file, second load",
            "project: a false, then the false cut short, second load",
        ],
    },
    {
        why: "A user's document that names no switch, and then an empty file. In the daemon the held document stands in, with its keys, and leaves memory on; a plugin that loads then holds none, so each switch is off.",
        reads: {
            memory: "off",
            auto_promote: "off",
            auto_search: "off",
            auto_capture: "off",
            user_keys: false,
        },
        rows: ["user: an object that names no switch, then an empty file, second load"],
    },
    {
        why: "The same in a project.",
        reads: {
            memory: "off",
            auto_promote: "off",
            auto_search: "off",
            auto_capture: "off",
            project_keys: false,
        },
        rows: ["project: an object that names no switch, then an empty file, second load"],
    },
    {
        why: "A user's document that names no switch, and then a self-linked eidnara.jsonc beside a false eidnara.json. In the daemon the held document stands in, with its other switches and its keys, and the false of the eidnara.json turns memory off; a plugin that loads then holds none, so each switch is off.",
        reads: { auto_promote: "off", auto_search: "off", auto_capture: "off", user_keys: false },
        rows: [
            "user: an object that names no switch, then a self-linked eidnara.jsonc beside a false eidnara.json, second load",
        ],
    },
    {
        why: "The same in a project.",
        reads: {
            auto_promote: "off",
            auto_search: "off",
            auto_capture: "off",
            project_keys: false,
        },
        rows: [
            "project: an object that names no switch, then a self-linked eidnara.jsonc beside a false eidnara.json, second load",
        ],
    },
];

/** What the plugins are held to for the state of that name: the daemon's reading, or the named difference from it. */
function pluginShouldRead(name: string): Reading | "refused" | undefined {
    const differs = PLUGIN_DIFFERS.find(({ rows }) => rows.includes(name));
    if (differs?.reads === "refused") return "refused";
    const daemon = daemonReads.get(name);
    return daemon && { ...daemon, ...differs?.reads };
}

function place(dir: string, files: Record<string, FileSpec>): void {
    for (const [name, spec] of Object.entries(files)) {
        mkdirSync(dir, { recursive: true });
        const path = join(dir, name);
        if ("link" in spec) symlinkSync(spec.link, path);
        else if ("dir" in spec) mkdirSync(path);
        else if ("hex" in spec) writeFileSync(path, Buffer.from(spec.hex, "hex"));
        else {
            writeFileSync(path, spec.text);
            if (spec.mode !== undefined) chmodSync(path, Number.parseInt(spec.mode, 8));
        }
    }
}

/**
 * The files of the state that turn memory, or capture alone, off in a plugin: of each tier the `eidnara.jsonc` where anything
 * stands at that path, else the `eidnara.json`, if it holds a `false` at `memory.<key>` or, as an unread one, gives no
 * object. It opens each file itself.
 */
function filesTurningOff(
    dirs: Record<MemoryOffSource["tier"], string>,
    key: "enabled" | "auto_capture",
): MemoryOffSource[] {
    return (["user", "project"] as const).flatMap((tier): MemoryOffSource[] => {
        const shownPath = ["eidnara.jsonc", "eidnara.json"]
            .map((name) => join(dirs[tier], name))
            .find((path) => lstatSync(path, { throwIfNoEntry: false }) !== undefined);
        if (shownPath === undefined) return [];
        try {
            const written: unknown = parseConfigJsonc(readFileSync(shownPath, "utf8"));
            if (typeof written !== "object" || written === null || Array.isArray(written))
                return [{ tier, shownPath, unread: true }];
            const { memory } = written as { memory?: Record<string, unknown> };
            return memory?.[key] === false ? [{ tier, shownPath }] : [];
        } catch {
            return [{ tier, shownPath, unread: true }];
        }
    });
}

/** What `load` reads, `refused` where it throws for an unknown key, or the text of any other error, which no state should read as. */
function readingOf(load: () => Loaded): Reading | string {
    try {
        const { config, admission } = load();
        return {
            memory: config.enabled && config.memory.enabled ? "on" : "off",
            auto_promote: config.memory.auto_promote ? "on" : "off",
            auto_search: config.memory.auto_search.enabled ? "on" : "off",
            auto_capture: config.memory.auto_capture ? "on" : "off",
            admission: admission.status,
            user_keys: config.smart_drops === true,
            project_keys: config.temporal_awareness === false,
        };
    } catch (error) {
        return error instanceof UnknownConfigKeyError ? "refused" : String(error);
    }
}

/** Reads every state through `load`, a plugin's loader for a project's directory, and returns the states it reads otherwise than it should. */
export function misread(load: (project: string) => Loaded) {
    const configHome = process.env.XDG_CONFIG_HOME;
    const misread = [];
    for (const state of states) {
        // Root reads a file of mode 000.
        const files = [...Object.values(state.user), ...Object.values(state.project)];
        const unreadable = files.some((spec) => "mode" in spec && spec.mode === "000");
        if (process.geteuid?.() === 0 && unreadable) continue;
        const root = mkdtempSync(join(tmpdir(), "eidnara-memory-switch-"));
        try {
            const project = join(root, "project");
            mkdirSync(project);
            mkdirSync(join(root, "config"));
            place(join(root, "config", "eidnara"), state.user);
            place(join(project, ".eidnara"), state.project);
            process.env.XDG_CONFIG_HOME = join(root, "config");
            let named: Array<readonly MemoryOffSource[]> | undefined;
            const reads = readingOf(() => {
                const loaded = load(project);
                const { memoryOffSources = [], captureOffSources = [] } = loaded.config;
                named = [memoryOffSources, captureOffSources];
                return loaded;
            });
            const shouldRead = pluginShouldRead(state.name);
            if (!Bun.deepEquals(reads, shouldRead))
                misread.push({ name: state.name, reads, shouldRead });
            const dirs = {
                user: join(root, "config", "eidnara"),
                project: join(project, ".eidnara"),
            };
            const shouldName = (["enabled", "auto_capture"] as const).map((key) =>
                filesTurningOff(dirs, key),
            );
            // A loader that refuses a file for an unknown key returns no configuration.
            if (named !== undefined && !Bun.deepEquals(named, shouldName))
                misread.push({ name: state.name, named, shouldName });
        } finally {
            if (configHome === undefined) delete process.env.XDG_CONFIG_HOME;
            else process.env.XDG_CONFIG_HOME = configHome;
            rmSync(root, { recursive: true, force: true });
        }
    }
    return misread;
}
