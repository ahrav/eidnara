/**
 * Prototype of the outside seat h131: a plugin's side of `__fixtures__/memory-switch-cases.json`, the table of
 * configuration files that every reader's tests read. The table states no reading. The daemon's loader owns the rule,
 * and `__fixtures__/memory-switch-daemon.json` is the record of what it reads of each row, which the daemon's own test
 * writes and holds to its loader (`memory_switch_cases` in `crates/daemon/src/config.rs`). A plugin's test compares its
 * loader with that record; where a plugin reads a row otherwise, `PLUGIN_DIFFERS` names the row and the reason.
 */
import {
    chmodSync,
    mkdirSync,
    mkdtempSync,
    readFileSync,
    rmSync,
    symlinkSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import type { ConfigAdmission } from "../fold-authority";

interface FileSpec {
    text?: string;
    hex?: string;
    mode?: string;
    link?: string;
    dir?: true;
}

export interface MemorySwitchRow {
    name: string;
    user: Record<string, FileSpec>;
    project: Record<string, FileSpec>;
    /** A second state of the files, which a reader that keeps something between two loads reads behind the first. */
    then?: { user: Record<string, FileSpec>; project: Record<string, FileSpec> };
}

/** What a reader makes of a row. */
export interface Reading {
    memory: "on" | "off";
    auto_promote: "on" | "off";
    admission: "admitted" | "unresolved";
    user_keys: boolean;
    project_keys: boolean;
}

const fixtures = join(import.meta.dir, "..", "__fixtures__");
const json = (name: string): unknown => JSON.parse(readFileSync(join(fixtures, name), "utf8"));

/** Every state of the table: each row, and behind a row its `then` state under the row's name with ", second load". A plugin keeps nothing between two loads, so it reads each state as a plugin that loads at that moment. */
export const rows = (json("memory-switch-cases.json") as { rows: MemorySwitchRow[] }).rows.flatMap(
    (row) =>
        row.then === undefined ? [row] : [row, { name: `${row.name}, second load`, ...row.then }],
);

const record = json("memory-switch-daemon.json") as Array<Reading & { name: string }>;
/** The daemon's reading of each row, by the row's name. */
export const daemonReads = new Map(
    record.map(({ name, ...reading }) => [name, reading as Reading]),
);

function writeTier(dir: string, files: Record<string, FileSpec>): void {
    if (Object.keys(files).length > 0) mkdirSync(dir, { recursive: true });
    for (const [name, spec] of Object.entries(files)) {
        const path = join(dir, name);
        if (spec.link !== undefined) symlinkSync(spec.link, path);
        else if (spec.dir) mkdirSync(path);
        else
            writeFileSync(
                path,
                spec.hex === undefined ? (spec.text ?? "") : Buffer.from(spec.hex, "hex"),
            );
        if (spec.mode !== undefined) chmodSync(path, Number.parseInt(spec.mode, 8));
    }
}

/** Writes a row's files below a fresh directory. `configHome` is the row's `XDG_CONFIG_HOME`. */
export function materialize(row: MemorySwitchRow): {
    configHome: string;
    project: string;
    remove(): void;
} {
    const root = mkdtempSync(join(tmpdir(), "eidnara-memory-switch-"));
    const configHome = join(root, "config");
    const project = join(root, "project");
    mkdirSync(configHome);
    mkdirSync(project);
    writeTier(join(configHome, "eidnara"), row.user);
    writeTier(join(project, ".eidnara"), row.project);
    return { configHome, project, remove: () => rmSync(root, { recursive: true, force: true }) };
}

/** Root reads a file of mode 000, so such a row says nothing there. */
export function needsAnUnprivilegedReader(row: MemorySwitchRow): boolean {
    return [...Object.values(row.user), ...Object.values(row.project)].some(
        (spec) => spec.mode !== undefined,
    );
}

interface Loaded {
    config: {
        enabled?: boolean;
        memory: { enabled: boolean; auto_promote: boolean };
        smart_drops?: boolean;
        temporal_awareness?: boolean;
    };
    admission: ConfigAdmission;
}

/** A plugin's reading of the files in place, or `refused` where its loader throws and the plugin starts nothing. */
export function pluginReading(load: () => Loaded): Reading | "refused" {
    let loaded: Loaded;
    try {
        loaded = load();
    } catch {
        return "refused";
    }
    const { config, admission } = loaded;
    return {
        memory: config.enabled !== false && config.memory.enabled ? "on" : "off",
        auto_promote: config.memory.auto_promote ? "on" : "off",
        admission: admission.status,
        user_keys: config.smart_drops === true,
        project_keys: config.temporal_awareness === false,
    };
}

/**
 * Where the plugins' loaders read a row otherwise than the daemon's record, what they read in its place, and why
 * that stands. A plugin's test fails on a row that differs and is not named here, and on a named row that no longer
 * differs, so the list shrinks or grows only in the change that moves a reader.
 */
export const PLUGIN_DIFFERS: ReadonlyArray<{
    why: string;
    reads: Partial<Reading> | "refused";
    rows: readonly string[];
}> = [
    {
        why: "A switch that is no boolean: the daemon reads it as off (#1660), a plugin drops the value and reads the default. The daemon's verdict holds at its routes (#1696).",
        reads: { memory: "on" },
        rows: [
            "user: memory.enabled the string false",
            "user: memory.enabled null",
            "user: memory that is no object",
            "project: memory.enabled the string false",
            "project: memory.enabled null",
            "project: memory that is no object",
            "user the string false, project true",
        ],
    },
    {
        why: "A file that gives no object: the daemon turns both switches off where it holds no earlier document of the file (D38, #1690), a plugin takes the defaults for the file.",
        reads: { memory: "on", auto_promote: "on" },
        rows: [
            "user: an empty file",
            "user: a false cut short",
            "user: an array at the top",
            "user: a false nobody may read",
            "user: a link to itself",
            "user: a directory in the file's place",
            "user: an empty eidnara.jsonc beside a false eidnara.json",
            "project: an empty file",
            "project: a false cut short",
            "project: an array at the top",
            "project: a false nobody may read",
            "project: a link to itself",
            "project: a directory in the file's place",
            "project: an empty eidnara.jsonc beside a false eidnara.json",
        ],
    },
    {
        why: "The same, where the other tier's false keeps memory off for both readers: the daemon turns auto_promote off too.",
        reads: { auto_promote: "on" },
        rows: ["user false, project empty", "user empty, project false"],
    },
    {
        why: "Bytes that are no UTF-8: the daemon uses nothing of the file, a plugin decodes it with replacement characters and keeps its settings (the contract of fold-authority-parity.json).",
        reads: { auto_promote: "on", user_keys: true },
        rows: ["user: a false beside a byte that is no UTF-8"],
    },
    {
        why: "The same in a project's file, and a project's file that is a link, which the daemon refuses (`FinalLink`) and a plugin reads.",
        reads: { auto_promote: "on", project_keys: true },
        rows: ["project: a false beside a byte that is no UTF-8", "project: a link to a false"],
    },
    {
        why: "A project's link to a file that turns nothing off: refused by the daemon, so memory is off there, and read by a plugin.",
        reads: { memory: "on", auto_promote: "on", project_keys: true },
        rows: ["project: a link to an object that names no switch"],
    },
    {
        why: "An eidnara.jsonc that cannot be looked up beside an eidnara.json: the daemon keeps the opt-out of the eidnara.json alone and stays unresolved (`read_discovered`), `findTierFile` hands a plugin the eidnara.json whole.",
        reads: { auto_promote: "on", admission: "admitted", user_keys: true },
        rows: ["user: a self-linked eidnara.jsonc beside a false eidnara.json"],
    },
    {
        why: "The same in a project.",
        reads: { auto_promote: "on", admission: "admitted", project_keys: true },
        rows: ["project: a self-linked eidnara.jsonc beside a false eidnara.json"],
    },
    {
        why: "An unknown key: a plugin refuses the configuration and starts nothing (D22), the daemon passes over a key that it does not read.",
        reads: "refused",
        rows: [
            "user: a false beside an unknown key",
            "user: an unknown key and no switch",
            "user: a false beside an unknown key of compaction",
            "user: a switch spelled Enabled",
            "project: a false beside an unknown key",
            "project: an unknown key and no switch",
            "project: a false beside an unknown key of compaction",
            "project: a switch spelled Enabled",
        ],
    },
    {
        why: "`enabled: false` is the plugins' own switch; the daemon does not read it.",
        reads: { memory: "off" },
        rows: ["user: enabled false at the top"],
    },
    {
        why: "Second loads. A held document that turned memory off stands in for its file while the file is missing or gives no object (#1690); a plugin that loads then holds nothing and reads the defaults.",
        reads: { memory: "on", user_keys: false },
        rows: [
            "user: a false, then no file, second load",
            "user: a false, then an empty file, second load",
            "user: a false, then the false cut short, second load",
        ],
    },
    {
        why: "The same in a project.",
        reads: { memory: "on", project_keys: false },
        rows: [
            "project: a false, then no file, second load",
            "project: a false, then an empty file, second load",
            "project: a false, then the false cut short, second load",
        ],
    },
    {
        why: "A held document that names no switch stands in for a file that gives no object: the daemon keeps its keys, a plugin that loads then reads the defaults.",
        reads: { user_keys: false },
        rows: ["user: an object that names no switch, then an empty file, second load"],
    },
    {
        why: "The same in a project.",
        reads: { project_keys: false },
        rows: ["project: an object that names no switch, then an empty file, second load"],
    },
    {
        why: "That held document also stands in for a file that says false beside a byte that is no UTF-8: the daemon reads memory on, a limit that #1690 states, and a plugin reads the false. #1718 holds a session there.",
        reads: { memory: "off" },
        rows: [
            "user: an object that names no switch, then a false beside a byte that is no UTF-8, second load",
            "project: an object that names no switch, then a false beside a byte that is no UTF-8, second load",
        ],
    },
];

/** What a plugin's loader is held to for the row of that name: the daemon's record, or the named difference from it. */
export function pluginShouldRead(name: string): Reading | "refused" {
    const daemon = daemonReads.get(name);
    if (daemon === undefined) throw new Error(`the daemon's record holds no row "${name}"`);
    const differs = PLUGIN_DIFFERS.find((entry) => entry.rows.includes(name));
    if (differs === undefined) return daemon;
    return differs.reads === "refused" ? "refused" : { ...daemon, ...differs.reads };
}
