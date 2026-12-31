/**
 * What both plugins' loaders take from a project's file whose root, `.eidnara` directory or file another account can
 * write. The daemon's tests of the same names stand in the module `users_own` of `crates/daemon/src/config.rs`.
 */
import { chmodSync, mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import type { ConfigAdmission } from "../fold-authority";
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

/** Runs `use` with a root of those modes whose file holds `text`, beside a user's file of the text `user`. */
export function withProject<T>(
    modes: Modes,
    text: string,
    use: (root: string, file: string) => T,
    user = "{}",
): T {
    const base = realpathSync.native(mkdtempSync(join(tmpdir(), "eidnara-users-own-")));
    const configHome = process.env.XDG_CONFIG_HOME;
    try {
        const root = join(base, "project");
        const directory = join(root, ".eidnara");
        const file = join(directory, "eidnara.jsonc");
        mkdirSync(directory, { recursive: true });
        writeFileSync(file, text);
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
        rmSync(base, { recursive: true, force: true });
    }
}

/** The one warning on such a file. */
export const lookOf = (root: string, file: string) =>
    `[project config] ${file} can only turn a memory switch or the review off: ${root}, its .eidnara directory or the file is not yours alone.`;

interface Reading {
    /** `enabled`, `auto_promote`, `auto_capture` and `auto_search.enabled` of `memory`. */
    switches: boolean[];
    temporal: boolean;
    /** Whether older text is shortened, which a project may turn off and not on. */
    shortens: boolean;
    admission: ConfigAdmission["status"];
    /** The warnings that name the file: the look's own, and any other. */
    named: Array<"the look" | "another">;
}

interface Row {
    modes: Modes;
    text: string;
    user?: string;
    shouldRead: Reading;
}

/** The rows that `load` reads otherwise than they say. */
function misreadRows(load: Load, rows: readonly Row[]) {
    return rows.flatMap(({ modes, text, user, shouldRead }) =>
        withProject(
            modes,
            text,
            (root, file) => {
                const { config, admission, warnings } = load(root);
                const { enabled, auto_promote, auto_capture, auto_search } = config.memory;
                const reads: Reading = {
                    switches: [enabled, auto_promote, auto_capture, auto_search.enabled],
                    temporal: config.temporal_awareness,
                    shortens: config.terse_text_compression.enabled,
                    admission: admission.status,
                    named: warnings
                        .filter((line) => line.includes(file))
                        .map((line) => (line === lookOf(root, file) ? "the look" : "another")),
                };
                if (Bun.deepEquals(reads, shouldRead)) return [];
                const shown = modes.map((mode) => mode.toString(8));
                return [{ modes: shown, text, reads, shouldRead, warnings }];
            },
            user,
        ),
    );
}

const OFF = [false, false, false, false];
const ON = [true, true, true, true];
/** Of a file that is not the user's alone and says no to each switch. */
const NOES_ALONE: Reading = {
    switches: OFF,
    temporal: true,
    shortens: false,
    admission: "admitted",
    named: ["the look"],
};

/** A file with each word that it has against memory, and one word of another kind. */
const EACH_NO =
    '{ "memory": { "enabled": false, "auto_promote": false, "auto_capture": false, "auto_search": { "enabled": false } }, "temporal_awareness": false }';

/**
 * Each of the three in turn open to every account, and a root whose sticky bit protects its entries from a rename alone.
 * Then a wrong form, which is a no as well, and a file with a "yes" and an "off" of another kind against the user's own.
 */
const KEEPS_ITS_NO: readonly Row[] = [
    { modes: OPEN_ROOT, text: EACH_NO, shouldRead: NOES_ALONE },
    { modes: [0o1777, 0o755, 0o644], text: EACH_NO, shouldRead: NOES_ALONE },
    { modes: [0o755, 0o777, 0o644], text: EACH_NO, shouldRead: NOES_ALONE },
    { modes: [0o755, 0o755, 0o666], text: EACH_NO, shouldRead: NOES_ALONE },
    { modes: OWN, text: EACH_NO, shouldRead: { ...NOES_ALONE, temporal: false, named: [] } },
    { modes: OPEN_ROOT, text: '{ "memory": "off" }', shouldRead: NOES_ALONE },
    {
        modes: OPEN_ROOT,
        user: '{ "memory": { "auto_search": { "enabled": false } }, "terse_text_compression": { "enabled": true } }',
        text: '{ "memory": { "auto_search": { "enabled": true } }, "terse_text_compression": { "enabled": false } }',
        shouldRead: { ...NOES_ALONE, switches: [true, true, true, false], shortens: true },
    },
];

export const misreadNoes = (load: Load) => misreadRows(load, KEEPS_ITS_NO);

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

/** A file that does not parse has the load's own two lines, which say why memory is off, and the look adds none. */
export const misreadRefusals = (load: Load) =>
    misreadRows(load, [
        {
            modes: OPEN_ROOT,
            text: "{",
            shouldRead: { ...NOES_ALONE, named: ["another", "another"] },
        },
        {
            modes: OPEN_ROOT,
            text: '{ "no_such_key": 1 }',
            shouldRead: { ...NOES_ALONE, switches: ON },
        },
    ]);
