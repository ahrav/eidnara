/**
 * Each switch that turns memory, capture or summaries off, in each place that it can stand in, and what the status of both
 * harnesses says then. The files are real. The daemon's answer is made up of what its code gives for the file that it
 * reads: `capture` is off for a switch of memory and for `enabled`, and a stall has its cause once a summary was due.
 */
import { mkdirSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { COMPACTION_ENABLED_PATH } from "../config/agent-disable";

type Settings = Record<string, unknown>;
type Switch = [Settings, string?];
const CHAIN = { model: "provider/m" };
/** The settings of each switch, and the cause that the daemon gives for a summary that it does not make by it. */
const SWITCHES = {
    "enabled: false": [{ enabled: false }, "Eidnara off"],
    "memory.enabled: false": [{ memory: { enabled: false } }],
    "memory.auto_promote: false": [{ memory: { auto_promote: false } }],
    "memory.auto_capture: false": [{ memory: { auto_capture: false } }],
    [`${COMPACTION_ENABLED_PATH}: false`]: [{ compaction: { enabled: false } }, "compaction off"],
    "history_summarizer.disable: true": [
        { history_summarizer: { ...CHAIN, disable: true } },
        "no models",
    ],
} satisfies Record<string, Switch>;

const PLACES = [
    "the user's file as the harness starts",
    "the user's file under an open session",
    "the project's file",
    "the daemon's other file alone",
    "the harness's other file alone",
] as const;

interface Paths {
    user: string;
    project: string;
    /** The name of the harness in a text. */
    harness: string;
}

export interface SwitchedOffRow {
    name: string;
    /** Writes the files as they stand at the start, and gives the edit that follows under the open session, if any. It can be made again. */
    write: (paths: Omit<Paths, "harness">) => (() => void) | undefined;
    /** What the daemon answers, which reads `user` or a file of its own. */
    status: (user: string) => { capture: string; summary: string };
    /** The words that the status has, and those that it has not. A text that is stored names no directory. */
    said: (paths: Paths, isStored?: boolean) => string[];
    unsaid: string[];
}

const DAEMON_FILE = "/srv/daemon/eidnara/eidnara.jsonc";
const SUMMARIZED = "is still summarized";
const LATER = "can still be read into memory later";

const inOwn = ({ user }: Paths, says: string): string =>
    `Switched off in your own file ${user}: ${says}.`;
const inProject = ({ project, harness }: Paths, says: string): string =>
    `Switched off in the project's file ${project}, as the file stood when ${harness} loaded it: ${says}.`;

function save(file: string, settings: Settings | string): void {
    mkdirSync(dirname(file), { recursive: true });
    writeFileSync(file, typeof settings === "string" ? settings : JSON.stringify(settings));
}

/** The path as the daemon writes it into its summary (`status_path` in `crates/daemon/src/lib.rs`). */
export const encodedPath = (file: string) =>
    `encoded:${file.replace(/[%;\s]/g, encodeURIComponent)}`;

const answer = (capture: string, file: string, stall = "") => ({
    capture,
    summary: `fold authority eidnara${stall}; user config ${encodedPath(file)}; session ses (last active 0s ago)`,
});

/**
 * A row whose files stand as `user` and `project` at the start, and whose user's file becomes `edit` under the open session.
 * Each user's file that is an object names the one summarizer. The daemon reads that file and takes it for a no.
 */
function row(
    name: string,
    { user = {}, project, edit }: { user?: Settings; project?: Settings; edit?: Settings | string },
    said: SwitchedOffRow["said"],
    unsaid: string[] = [SUMMARIZED, LATER],
    status: SwitchedOffRow["status"] = (file) => answer("off", file),
): SwitchedOffRow {
    return {
        name,
        write: (paths) => {
            save(paths.user, { history_summarizer: CHAIN, ...user });
            if (project) save(paths.project, project);
            if (edit === undefined) return undefined;
            return () =>
                save(
                    paths.user,
                    typeof edit === "string" ? edit : { history_summarizer: CHAIN, ...edit },
                );
        },
        status,
        said,
        unsaid,
    };
}

/** The row of one switch in one place; none where the place is none for it. */
function rowOf(
    key: string,
    [settings, stall]: Switch,
    place: (typeof PLACES)[number],
    isDue: boolean,
): SwitchedOffRow[] {
    const isOfCapture = key.startsWith("memory.") || key === "enabled: false";
    const isOfProject = place === "the project's file";
    const isOfStart = place === "the user's file as the harness starts";
    // No status stands in a harness that starts with `enabled` off, and a project's file has no say on summaries.
    if (key === "enabled: false" && isOfStart) return [];
    if (isOfProject && !isOfCapture) return [];
    if (isDue && (stall === undefined || isOfProject)) return [];
    const isInDaemons = place === "the daemon's other file alone";
    const isInHarnesses = place === "the harness's other file alone";
    // A switch of summaries alone leaves capture on, and no status speaks of summaries then. So the project turns capture off.
    const project = isOfCapture ? undefined : { memory: { auto_capture: false } };
    const cause = isDue && !isInHarnesses ? `, summarizer stalled (${stall} at the last pass)` : "";
    const isOn = isInHarnesses && isOfCapture;
    const files = {
        ...(isOfStart && { user: settings }),
        ...(isOfProject ? { project: settings } : project && { project }),
        ...((isInHarnesses || place === "the user's file under an open session") && {
            edit: settings,
        }),
    };
    // A project's no to memory or to capture, and no no of the user's own to them.
    const isLater =
        (isOfStart && !isOfCapture) || (isOfProject && /^memory\.(enabled|auto_capture)/.test(key));
    const isSummarized = isOfProject || (isOfStart && isOfCapture);
    const said: SwitchedOffRow["said"] = (paths, isStored = false) => [
        ...(isOfProject || isInDaemons ? [] : [inOwn(paths, `\`${key}\``)]),
        ...(isOfProject ? [inProject(paths, `\`${key}\``)] : []),
        ...(project ? [inProject(paths, "`memory.auto_capture: false`")] : []),
        ...(isSummarized ? [SUMMARIZED] : []),
        ...(isLater ? [LATER] : []),
        ...(isInDaemons || isInHarnesses ? ["reads another file as your own"] : []),
        ...((isInDaemons || isInHarnesses) && !isStored ? [paths.user, DAEMON_FILE] : []),
        // The daemon names no switch for a summary that it does not make for want of a model.
        ...(isInDaemons && isDue && !key.startsWith("history")
            ? [
                  `At the daemon's last try at a summary, ${key.split(":")[0]} is off in the user's file`,
              ]
            : []),
    ];
    const unsaid = [
        ...(isSummarized ? [] : [SUMMARIZED]),
        ...(isLater ? [] : [LATER]),
        ...(isOfProject || isInDaemons ? ["Switched off in your own file"] : []),
    ];
    const name = `${key} in ${place}${isDue ? ", a summary due" : ""}`;
    const daemons = isInDaemons || isInHarnesses ? () => DAEMON_FILE : (user: string) => user;
    const status = (user: string) => answer(isOn ? "on" : "off", daemons(user), cause);
    return [row(name, files, said, unsaid, status)];
}

const wrong = (...names: string[]) =>
    names.map((name) => `\`${name}\` (in a wrong form)`).join(", ");
const OFF_IN_PROJECT = { memory: { auto_capture: false } };
/** An edit that leaves open what the daemon takes of the file: the project's switch is named and nothing beside it. */
const inDoubt = (name: string, edit: Settings | string): SwitchedOffRow =>
    row(name, { project: OFF_IN_PROJECT, edit }, (paths) => [
        inProject(paths, "`memory.auto_capture: false`"),
        "Automatic capture is off",
    ]);

export const SWITCHED_OFF_ROWS: readonly SwitchedOffRow[] = [
    ...Object.entries<Switch>(SWITCHES).flatMap(([key, by]) =>
        PLACES.flatMap((place) => [false, true].flatMap((isDue) => rowOf(key, by, place, isDue))),
    ),
    row(
        "every switch in the user's file, and two in the project's",
        {
            project: { memory: { enabled: false, auto_capture: false } },
            edit: {
                enabled: false,
                memory: { enabled: false, auto_promote: false, auto_capture: "no" },
                compaction: { enabled: false },
                history_summarizer: { ...CHAIN, disable: true },
            },
        },
        (paths) => [
            inOwn(
                paths,
                `\`enabled: false\`, \`memory.enabled: false\`, \`memory.auto_promote: false\`, ${wrong("memory.auto_capture")}, \`${COMPACTION_ENABLED_PATH}: false\`, \`history_summarizer.disable: true\``,
            ),
            inProject(paths, "`memory.enabled: false`, `memory.auto_capture: false`"),
        ],
    ),
    row("a word for the false of enabled", { edit: { enabled: "false" } }, (paths) => [
        inOwn(paths, wrong("enabled")),
    ]),
    row("no object at two blocks", { edit: { memory: false, compaction: "off" } }, (paths) => [
        inOwn(paths, wrong("memory", "compaction")),
    ]),
    row(
        "a word for the true of disable",
        { edit: { history_summarizer: { ...CHAIN, disable: "yes" } } },
        (paths) => [inOwn(paths, wrong("history_summarizer.disable"))],
    ),
    row(
        "a word for the false of enabled from the start, which the harness passes over",
        { user: { enabled: "false" } },
        (paths) => [inOwn(paths, wrong("enabled")), "Automatic capture is off"],
    ),
    row(
        "a word for the false of a memory switch from the start",
        { user: { memory: { auto_capture: "no" } } },
        (paths) => [inOwn(paths, wrong("memory.auto_capture")), SUMMARIZED],
        [LATER],
    ),
    row(
        "a daemon whose user's file has a path that cannot be read",
        { project: OFF_IN_PROJECT },
        (paths) => [inProject(paths, "`memory.auto_capture: false`"), "Automatic capture is off"],
        [SUMMARIZED, LATER, "another file as your own"],
        () => answer("off", "/srv/a\ttab/eidnara.jsonc"),
    ),
    row(
        "a daemon that says that it has no user's file",
        { project: OFF_IN_PROJECT },
        (paths) => [inProject(paths, "`memory.auto_capture: false`"), LATER, SUMMARIZED],
        ["another file as your own"],
        () => ({
            capture: "off",
            summary:
                "fold authority eidnara; user config none; session ses: failed; user config gone",
        }),
    ),
    row(
        "a user's file that is refused in part from the start",
        { user: { compaction: { edits: "bad" } }, project: OFF_IN_PROJECT },
        (paths) => [inProject(paths, "`memory.auto_capture: false`")],
    ),
    inDoubt("a user's file that is no JSON any more", "{"),
    inDoubt("a user's file with an unknown key by now", { nope: 1 }),
    inDoubt("a user's file with another summarizer by now", {
        history_summarizer: { model: "p/n" },
    }),
    row(
        "a word for the false of enabled in the project's file, and two switches that no project has",
        {
            project: {
                enabled: "no",
                compaction: { enabled: false },
                history_summarizer: { disable: true },
            },
        },
        (paths) => [inProject(paths, wrong("enabled")), SUMMARIZED],
        [LATER, "history_summarizer.disable: true"],
    ),
    {
        ...row(
            "a token for the name of a switch, which the daemon does not know for one",
            { user: { memory: { "{env:EIDNARA_TEST_SWITCH}": false } } },
            (paths) => [inOwn(paths, "`memory.auto_capture: false`")],
        ),
        write: ({ user }) => {
            process.env.EIDNARA_TEST_SWITCH = "auto_capture";
            save(
                user,
                `{ "history_summarizer": { "model": "provider/m" }, "memory": { "{env:EIDNARA_TEST_SWITCH}": false } }`,
            );
            return undefined;
        },
    },
    {
        ...row(
            "a link that leads nowhere in the place of no file",
            { project: OFF_IN_PROJECT },
            (paths) => [inProject(paths, "`memory.auto_capture: false`")],
        ),
        write: ({ user, project }) => {
            save(project, OFF_IN_PROJECT);
            mkdirSync(dirname(user), { recursive: true });
            rmSync(user, { force: true });
            return () => {
                rmSync(user, { force: true });
                symlinkSync(join(dirname(user), "gone"), user);
            };
        },
    },
    {
        ...row(
            "a switch in the user's file, which the daemon reads by another path",
            { user: { memory: { auto_capture: false } } },
            (paths) => [inOwn(paths, "`memory.auto_capture: false`"), SUMMARIZED],
            [LATER, "Eidnara's daemon reads"],
            (user) => answer("off", join(dirname(dirname(user)), "linked", "eidnara.jsonc")),
        ),
        write: ({ user }) => {
            save(user, { history_summarizer: CHAIN, memory: { auto_capture: false } });
            symlinkSync(dirname(user), join(dirname(dirname(user)), "linked"));
            return undefined;
        },
    },
    {
        ...row(
            "a switch that is taken out of the project's file behind the start",
            { project: OFF_IN_PROJECT },
            (paths) => [inProject(paths, "`memory.auto_capture: false`"), LATER, SUMMARIZED],
            [],
        ),
        write: ({ user, project }) => {
            save(user, { history_summarizer: CHAIN });
            save(project, OFF_IN_PROJECT);
            return () => save(project, {});
        },
    },
    row(
        "a switch that is taken out of the user's file behind the start",
        { user: { memory: { auto_capture: false } }, edit: {} },
        () => ["Automatic capture is off"],
        ["Switched off in", SUMMARIZED, LATER],
    ),
    row(
        "nothing",
        {
            user: {
                enabled: true,
                memory: { enabled: true, auto_promote: true, auto_capture: true },
                compaction: { enabled: true },
                history_summarizer: { ...CHAIN, disable: false },
            },
        },
        () => ["Capture is on"],
        ["Switched off in", "Eidnara's daemon reads"],
        (user) => answer("on", user),
    ),
];
