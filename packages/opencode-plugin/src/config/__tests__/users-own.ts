/**
 * What both plugins' loaders take from a project's file whose root, `.eidnara` directory or file another account can
 * write. The daemon's tests of the same names stand in the module `users_own` of `crates/daemon/src/config.rs`.
 */
import * as fs from "node:fs";
import {
    chmodSync,
    mkdirSync,
    mkdtempSync,
    realpathSync,
    renameSync,
    rmSync,
    symlinkSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { type ConfigAdmission, foldAuthorityOf } from "../fold-authority";
import type { EidnaraConfig } from "../schema/eidnara";

/** The part of a plugin loader's result that a reading is taken from. */
interface Loaded {
    config: EidnaraConfig;
    admission: ConfigAdmission;
    warnings: readonly string[];
}

type Load = (root: string) => Loaded;

/** The modes of the project's root, its `.eidnara` directory and its file. */
type Modes = readonly [root: number, directory: number, file: number];

export const OWN: Modes = [0o755, 0o755, 0o644];
export const OPEN_ROOT: Modes = [0o777, 0o755, 0o644];
const OPEN_FILE: Modes = [0o755, 0o755, 0o666];

/**
 * Runs `use` with a root of those modes whose file holds `text`, beside a user's file of the text `user`. What `linked`
 * names stands outside of the root behind a link of the user's, and the mode is that of the target.
 */
export function withProject<T>(
    modes: Modes,
    text: string,
    use: (root: string, file: string) => T,
    user = "{}",
    linked?: "file" | "directory",
): T {
    const base = realpathSync.native(mkdtempSync(join(tmpdir(), "eidnara-users-own-")));
    const configHome = process.env.XDG_CONFIG_HOME;
    try {
        const root = join(base, "project");
        const directory = join(root, ".eidnara");
        const file = join(directory, "eidnara.jsonc");
        mkdirSync(directory, { recursive: true });
        writeFileSync(file, text);
        if (linked !== undefined) {
            const link = linked === "file" ? file : directory;
            renameSync(link, join(base, "target"));
            symlinkSync(join(base, "target"), link);
        }
        const [ofRoot, ofDirectory, ofFile] = modes;
        chmodSync(file, ofFile);
        chmodSync(directory, ofDirectory);
        chmodSync(root, ofRoot);
        mkdirSync(join(base, "config", "eidnara"), { recursive: true });
        writeFileSync(join(base, "config", "eidnara", "eidnara.jsonc"), user);
        process.env.XDG_CONFIG_HOME = join(base, "config");
        return use(root, file);
    } finally {
        if (configHome === undefined) delete process.env.XDG_CONFIG_HOME;
        else process.env.XDG_CONFIG_HOME = configHome;
        chmodSync(join(base, "project"), 0o755);
        rmSync(base, { recursive: true, force: true });
    }
}

/** The one warning on such a file. */
const lookOf = (root: string, file: string) =>
    `[project config] ${file} can only turn a memory switch, the review or the shortening of older text off: ${root}, its .eidnara directory or the file is not yours alone.`;

interface Reading {
    /** `enabled`, `auto_promote`, `auto_capture` and `auto_search.enabled` of `memory`. */
    switches: boolean[];
    temporal: boolean;
    /** Whether older text is shortened, which a project may turn off and not on, and the length from which on. */
    shortens: boolean;
    from: number;
    admission: ConfigAdmission["status"];
    /** The warnings that name the file or speak of the project's: the look's own, and any other. */
    named: Array<"the look" | "the look and the key" | "another">;
}

interface Row {
    modes: Modes;
    text: string;
    /** The key that the schema does not hold, as the line names it. */
    key?: string;
    user?: string;
    linked?: "file" | "directory";
    shouldRead: Reading;
}

/** The rows that `load` reads otherwise than they say. */
function misreadRows(load: Load, rows: readonly Row[]) {
    return rows.flatMap(({ modes, text, key = "no_such_key", user, linked, shouldRead }) =>
        withProject(
            modes,
            text,
            (root, file) => {
                const { config, admission, warnings } = load(root);
                const { enabled, auto_promote, auto_capture, auto_search } = config.memory;
                const look = lookOf(root, file);
                const lines: Record<string, Reading["named"][number]> = {
                    [look]: "the look",
                    [`${look} Eidnara does not know "${key}" in it.`]: "the look and the key",
                };
                const reads: Reading = {
                    switches: [enabled, auto_promote, auto_capture, auto_search.enabled],
                    temporal: config.temporal_awareness,
                    shortens: config.terse_text_compression.enabled,
                    from: config.terse_text_compression.min_chars,
                    admission: admission.status,
                    named: warnings
                        .filter(
                            (line) => line.includes(file) || line.startsWith("[project config]"),
                        )
                        .map((line) => lines[line] ?? "another"),
                };
                if (Bun.deepEquals(reads, shouldRead)) return [];
                const shown = modes.map((mode) => mode.toString(8));
                return [{ modes: shown, text, linked, reads, shouldRead, warnings }];
            },
            user,
            linked,
        ),
    );
}

const OFF = [false, false, false, false];
const ON = [true, true, true, true];
const LOOK: Reading["named"] = ["the look"];
/** Of a file that is not the user's alone and says no to each switch. */
const NOES_ALONE: Reading = {
    switches: OFF,
    temporal: true,
    shortens: false,
    from: 500,
    admission: "admitted",
    named: ["the look"],
};

/** A file with each word that it has against memory, and one word of another kind. */
const EACH_NO =
    '{ "memory": { "enabled": false, "auto_promote": false, "auto_capture": false, "auto_search": { "enabled": false } }, "temporal_awareness": false }';

/**
 * Each of the three in turn open to every account, and a root whose sticky bit protects its entries from a rename alone.
 * Then each switch alone, a wrong form, which is a no as well, a "yes" against the user's own, and a word on the shortening
 * of older text, which counts where it keeps more of it whole.
 */
const KEEPS_ITS_NO: readonly Row[] = [
    { modes: OPEN_ROOT, text: EACH_NO, shouldRead: NOES_ALONE },
    { modes: [0o1777, 0o755, 0o644], text: EACH_NO, shouldRead: NOES_ALONE },
    { modes: [0o755, 0o777, 0o644], text: EACH_NO, shouldRead: NOES_ALONE },
    { modes: OPEN_FILE, text: EACH_NO, shouldRead: NOES_ALONE },
    { modes: OWN, text: EACH_NO, shouldRead: { ...NOES_ALONE, temporal: false, named: [] } },
    { modes: OPEN_ROOT, text: '{ "memory": "off" }', shouldRead: NOES_ALONE },
    {
        // A key that stands twice and one of the user's alone have a warning each in a file that counts.
        modes: OPEN_ROOT,
        text: '{ "smart_drops": true, "smart_drops": true, "cache_ttl": "5m" }',
        shouldRead: { ...NOES_ALONE, switches: ON },
    },
    // A switch in another spelling or place, each as the daemon hears it. A `true` there turns nothing off.
    ...[
        { text: '{ "memory.auto_capture": false }', key: "memory.auto_capture", off: [2] },
        { text: '{ "memory.auto_promote": 0 }', key: "memory.auto_promote", off: [1] },
        { text: '{ "Memory.Enable": false }', key: "Memory.Enable", off: [0] },
        { text: '{ "Enable": false }', key: "Enable", off: [0] },
        { text: '{ "memory": { "enable": false } }', key: "memory.enable", off: [0] },
        { text: '{ "MEMORY": { "enabled": false } }', key: "MEMORY", off: [0] },
        { text: '{ "MEMORY": true }', key: "MEMORY", off: [0] },
        { text: '{ "memory.auto_capture": true }', key: "memory.auto_capture", off: [] },
        { text: '{ "MEMORY": { "auto_capture": false } }', key: "MEMORY", off: [] },
        { text: '{ "memory": { "enabeld": false } }', key: "memory.enabeld", off: [] },
    ].map(({ text, key, off }) => ({
        modes: OPEN_ROOT,
        text,
        key,
        shouldRead: {
            ...NOES_ALONE,
            switches: ON.map((_, at) => !(off as number[]).includes(at)),
            named: ["the look and the key"] satisfies Reading["named"],
        },
    })),
    {
        // A project's file turns Eidnara off in no harness, and the line on the switch says so.
        modes: OPEN_ROOT,
        text: '{ "enabled": false }',
        shouldRead: { ...NOES_ALONE, switches: ON, named: ["the look", "another"] },
    },
    {
        // No name is in force, and the line on the one that stands there says so.
        modes: OPEN_ROOT,
        text: '{ "principal": "alice" }',
        shouldRead: { ...NOES_ALONE, switches: ON, named: ["another", "the look"] },
    },
    ...[
        { says: '"auto_promote": false', switches: [true, false, true, true] },
        { says: '"auto_capture": false', switches: [true, true, false, true] },
        { says: '"auto_search": { "enabled": false }', switches: [true, true, true, false] },
    ].map(({ says, switches }) => ({
        modes: OPEN_ROOT,
        text: `{ "memory": { ${says} } }`,
        shouldRead: { ...NOES_ALONE, switches },
    })),
    {
        modes: OPEN_ROOT,
        user: '{ "memory": { "auto_search": { "enabled": false } } }',
        text: '{ "memory": { "auto_search": { "enabled": true } } }',
        shouldRead: { ...NOES_ALONE, switches: [true, true, true, false] },
    },
    ...[
        { says: '"enabled": false', shortens: false, from: 900, named: LOOK },
        { says: '"min_chars": 1200', shortens: true, from: 1200, named: LOOK },
        // The user's own length tells that this one is lower, so the line on it stands as for a file that counts whole.
        {
            says: '"min_chars": 200',
            shortens: true,
            from: 900,
            named: [...LOOK, "another" as const],
        },
        { says: '"enabled": true', shortens: true, from: 900, named: LOOK },
    ].map(({ says, shortens, from, named }) => ({
        modes: OPEN_ROOT,
        user: '{ "terse_text_compression": { "enabled": true, "min_chars": 900 } }',
        text: `{ "terse_text_compression": { ${says} } }`,
        shouldRead: { ...NOES_ALONE, switches: ON, shortens, from, named },
    })),
];

export const misreadNoes = (load: Load) => misreadRows(load, KEEPS_ITS_NO);

/**
 * What a load takes of a file whose mode is another one at its read than where its name is looked at behind that, as while
 * a save puts a new file in its place: whether it counts whole, first with the read file open to others and then the name.
 * `spyOn` is the runner's, which a module that is no test file may not ask for itself.
 */
export const readsOfReplacedFile = (load: Load, spyOn: typeof import("bun:test").spyOn) =>
    [true, false].map((isReadOpen) =>
        withProject(OWN, '{ "temporal_awareness": false }', (root, file) => {
            const [opened, named] = [fs.fstatSync, fs.statSync];
            const open = <T extends fs.Stats | undefined>(stats: T, is: boolean): T => {
                if (stats && is) stats.mode |= 0o022;
                return stats;
            };
            const mocks = [
                spyOn(fs, "fstatSync").mockImplementation(((fd: number) =>
                    open(opened(fd), isReadOpen)) as typeof fs.fstatSync),
                spyOn(fs, "statSync").mockImplementation(((path: string, options: undefined) =>
                    open(
                        named(path, options),
                        !isReadOpen && path === file,
                    )) as typeof fs.statSync),
            ];
            try {
                return !load(root).config.temporal_awareness;
            } finally {
                for (const mock of mocks) mock.mockRestore();
            }
        }),
    );

/** What a load says of the switches of a file that turns one off and whose name is gone behind its open, as a save takes it aside. */
export const readsOfVanishedFile = (load: Load, spyOn: typeof import("bun:test").spyOn) =>
    withProject(OWN, '{ "memory": { "auto_capture": false } }', (root, file) => {
        const opened = fs.fstatSync;
        const { ino } = fs.statSync(file);
        const mock = spyOn(fs, "fstatSync").mockImplementation(((fd: number) => {
            const stats = opened(fd);
            if (stats.ino === ino) rmSync(file);
            return stats;
        }) as typeof fs.fstatSync);
        try {
            const { config, admission } = load(root);
            const { enabled, auto_capture } = config.memory;
            return { enabled, auto_capture, admission: admission.status };
        } finally {
            mock.mockRestore();
        }
    });

/**
 * Who folds beside a sound file of the user's, one that does not parse below a root that others can write, and the same
 * one below a root of hers alone.
 */
export const foldsBeside = (load: Load) =>
    (
        [
            [OWN, "{}"],
            [OPEN_ROOT, "{"],
            [OWN, "{"],
        ] as const
    ).map(([modes, text]) =>
        withProject(
            modes,
            text,
            (root) => foldAuthorityOf(load(root)).kind,
            '{ "history_summarizer": { "model": "a/b" } }',
        ),
    );

/**
 * With the user's own `eidnara.jsonc` a directory, which cannot be read, and an `eidnara.json` beside it that others can
 * write, by the name or by the file that was `opened`. What a load says of the two: the switches of memory, and the reason
 * of the refusal, which the first alone gives.
 */
export const readsOfUnreadPair = (load: Load, mode = 0o666) =>
    withProject(OWN, "{}", (root, file) => {
        rmSync(file);
        mkdirSync(file);
        const beside = join(root, ".eidnara", "eidnara.json");
        writeFileSync(beside, '{ "no_such_key": 1, "memory": { "auto_promote": false } }');
        chmodSync(beside, mode);
        const { config, admission } = load(root);
        const reason = admission.status === "unresolved" ? admission.reason : "";
        return {
            isPromoting: config.memory.auto_promote,
            isOn: config.memory.enabled,
            namesTheFirst: reason.includes(file),
            namesTheKey: reason.includes("no_such_key"),
        };
    });
export const UNREAD_PAIR = {
    isPromoting: false,
    isOn: false,
    namesTheFirst: true,
    namesTheKey: false,
};

/** With an `eidnara.json` beside the file. The line on it stands whoever can write the two. */
export const misreadPair = (load: Load) =>
    misreadRows(
        (root) => {
            writeFileSync(join(root, ".eidnara", "eidnara.json"), "{}");
            return load(root);
        },
        [
            {
                modes: OPEN_ROOT,
                text: EACH_NO,
                shouldRead: { ...NOES_ALONE, named: ["the look", "another"] },
            },
            {
                modes: OWN,
                text: EACH_NO,
                shouldRead: { ...NOES_ALONE, temporal: false, named: ["another"] },
            },
        ],
    );

/**
 * A linked `.eidnara` counts by its target. So does the text of a linked file, whose refusal stays below any root, since
 * the daemon reads no such link and folds no new session while it stands.
 */
export const misreadLinks = (load: Load) =>
    misreadRows(load, [
        {
            modes: [0o755, 0o777, 0o644],
            linked: "directory",
            text: EACH_NO,
            shouldRead: NOES_ALONE,
        },
        {
            modes: OWN,
            linked: "directory",
            text: EACH_NO,
            shouldRead: { ...NOES_ALONE, temporal: false, named: [] },
        },
        {
            modes: OPEN_FILE,
            linked: "file",
            text: EACH_NO,
            shouldRead: {
                ...NOES_ALONE,
                admission: "unresolved",
                named: ["the look", "another"],
            },
        },
        {
            modes: OPEN_ROOT,
            linked: "file",
            text: EACH_NO,
            shouldRead: {
                ...NOES_ALONE,
                admission: "unresolved",
                named: ["the look", "another"],
            },
        },
    ]);

/** The same file under modes that are the user's alone, where the process has no user id to compare its owner with. */
export function misreadWithoutAnOwner(load: Load) {
    const { geteuid } = process;
    process.geteuid = undefined;
    try {
        return misreadRows(load, [{ modes: OWN, text: EACH_NO, shouldRead: NOES_ALONE }]);
    } finally {
        process.geteuid = geteuid;
    }
}

/**
 * A plain file in the place of `.eidnara`: the project's file can be neither looked at nor read, and has the load's lines.
 * Then a root that nobody may search, which fails the look at `.eidnara`, and a file that nobody may read below an open
 * root. Nobody can tell what such a file says, so each is refused whoever could write it. Root searches and reads both.
 */
export const misreadUnseen = (load: Load) => {
    const unread: Reading = {
        ...NOES_ALONE,
        admission: "unresolved",
        named: ["another", "another", "another"],
    };
    const isRoot = process.geteuid?.() === 0;
    return [
        ...misreadRows(
            (root) => {
                rmSync(join(root, ".eidnara"), { recursive: true });
                writeFileSync(join(root, ".eidnara"), "", { mode: 0o644 });
                return load(root);
            },
            [
                { modes: OWN, text: "", shouldRead: unread },
                { modes: OPEN_ROOT, text: "", shouldRead: unread },
            ],
        ),
        ...misreadRows(
            load,
            isRoot
                ? []
                : [
                      { modes: [0o600, 0o755, 0o644], text: "{}", shouldRead: unread },
                      { modes: [0o777, 0o755, 0o000], text: "{}", shouldRead: unread },
                  ],
        ),
    ];
};

/**
 * Where the look's line stands among the warnings of a load whose user's file has six of its own. The line on that file's
 * tools stands ahead of it, and one on a name that is not in force would, since the doctors print the first four.
 */
export const placeOfTheLook = (load: Load): number =>
    withProject(
        OPEN_ROOT,
        "{}",
        (root, file) => load(root).warnings.indexOf(lookOf(root, file)),
        MANY_WARNINGS,
    );

/** A user's file with a warning on its tools and one on each switch of memory. */
const MANY_WARNINGS =
    '{ "memory": { "enabled": 3, "auto_promote": 3, "auto_capture": 3, "auto_search": { "enabled": 3 } }, "retention": { "transient_tools": 1 } }';

/** A file that does not parse has the load's own two lines, which say why memory is off, and the look adds none. */
export const misreadRefusals = (load: Load) =>
    misreadRows(load, [
        ...[OPEN_ROOT, OPEN_FILE].map((modes) => ({
            modes,
            text: "{",
            shouldRead: { ...NOES_ALONE, named: ["another", "another"] satisfies Reading["named"] },
        })),
        {
            modes: OPEN_ROOT,
            text: '{ "no_such_key": 1 }',
            shouldRead: { ...NOES_ALONE, switches: ON, named: ["the look and the key"] },
        },
    ]);
