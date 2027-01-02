/**
 * Each switch that turns memory, capture or summaries off, in each place that it can stand in, and what the status of both
 * harnesses says then. The files are real. The daemon's answer is made up of what its code gives for the file that it
 * reads: `capture` is off for a switch of memory and for `enabled`, and a stall has its cause once a summary was due.
 */
import { mkdirSync, symlinkSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { COMPACTION_ENABLED_PATH } from "../config/agent-disable";

type Switch = [Record<string, unknown>, string?];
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

export interface SwitchedOffRow {
    name: string;
    /** Writes the files as they stand at the start, and gives the edit that follows under the open session, if any. */
    write: (paths: { user: string; project: string }) => (() => void) | undefined;
    /** What the daemon answers, which reads `user` or a file of its own. */
    status: (user: string) => { capture: string; summary: string };
    /** The words that the status has, and those that it has not. A text that is stored names no directory. */
    said: (paths: { user: string; project: string }, isStored?: boolean) => string[];
    unsaid: string[];
}

const DAEMON_FILE = "/srv/daemon/eidnara/eidnara.jsonc";
const SUMMARIZED = "is still summarized";
const LATER = "can still be read into memory later";

function save(file: string, settings: object): void {
    mkdirSync(dirname(file), { recursive: true });
    writeFileSync(file, JSON.stringify(settings));
}

function row(
    key: string,
    [settings, stall]: Switch,
    place: (typeof PLACES)[number],
    isDue: boolean,
): SwitchedOffRow[] {
    const isOfMemory = key.startsWith("memory.");
    const isOfProject = place === "the project's file";
    // No status stands in a harness that starts with `enabled` off, and a project's file has no say on summaries.
    if (key === "enabled: false" && place === "the user's file as the harness starts") return [];
    if (isOfProject && !isOfMemory && key !== "enabled: false") return [];
    if (isDue && (stall === undefined || isOfProject)) return [];
    const isOther = place.includes("other file");
    const daemonSays = place !== "the harness's other file alone";
    const isOff = { history_summarizer: CHAIN, ...settings };
    return [
        {
            name: `${key} in ${place}${isDue ? ", a summary due" : ""}`,
            write: ({ user, project }) => {
                // A harness that starts with `enabled` off has no status.
                const isLater =
                    place === "the user's file under an open session" ||
                    (!daemonSays && key === "enabled: false");
                const isOwn =
                    place === "the user's file as the harness starts" || !(daemonSays || isLater);
                save(user, isOwn ? isOff : { history_summarizer: CHAIN });
                if (isOfProject) save(project, settings);
                return isLater ? () => save(user, isOff) : undefined;
            },
            status: (user) => {
                const cause =
                    isDue && daemonSays ? `, summarizer stalled (${stall} at the last pass)` : "";
                const isCaptureOff = daemonSays && (isOfMemory || key === "enabled: false");
                return {
                    capture: isCaptureOff ? "off" : "on",
                    summary: `fold authority eidnara${cause}; user config ${isOther ? DAEMON_FILE : user}; session ses (last active 0s ago)`,
                };
            },
            said: ({ user, project }, isStored = false) => {
                const own = `Switched off in your own file ${user}: \`${key}\`.`;
                const theirs = `Switched off in the project's file ${project}: \`${key}\`.`;
                const named = isOfProject ? [theirs] : place.startsWith("the daemon") ? [] : [own];
                // A switch of memory stops no summary.
                if (isOfMemory && daemonSays) named.push(SUMMARIZED);
                if (!isOther) return named;
                const both = isStored ? ["reads another file as your own"] : [user, DAEMON_FILE];
                // The daemon names no switch for a summary that it does not make for want of a model.
                const isToldBy = isDue && daemonSays && !key.startsWith("history");
                const told = isToldBy ? [`${key.split(":")[0]} is off in the user's file`] : [];
                return [...named, ...both, ...told];
            },
            unsaid: [
                // The daemon's stall takes the sentence out by itself.
                ...(isOther && isDue && daemonSays ? [SUMMARIZED] : []),
                ...(isOfProject ? ["Switched off in your own file"] : []),
                ...(place.startsWith("the daemon") ? ["Switched off in"] : []),
                ...(isOther || isOfMemory || isOfProject ? [] : [SUMMARIZED]),
            ],
        },
    ];
}

/** The user's file is turned into `text` under an open session, and the daemon reads that file and takes it for a no. */
function edited(
    name: string,
    text: string,
    wrong: string[],
    summaries: string[] = [],
): SwitchedOffRow {
    return {
        name: `${name}, in the user's file`,
        write: ({ user }) => {
            save(user, { history_summarizer: CHAIN });
            return () => writeFileSync(user, text);
        },
        status: (user) => ({
            capture: "off",
            summary: `fold authority eidnara; user config ${user}; session ses`,
        }),
        said: ({ user }) => [
            ...wrong.map(
                (at) => `Switched off in your own file ${user}: \`${at}\` (in a wrong form).`,
            ),
            ...summaries,
        ],
        unsaid: [
            ...(wrong.length > 0 ? [] : ["Switched off in"]),
            ...(summaries.length > 0 ? [] : [SUMMARIZED]),
        ],
    };
}

/** `text` without the sentences on the switches that are off, for a test of the words behind them. */
export function besideSwitches(text: string | undefined): string | undefined {
    return text?.replace(/Switched off in .*?[`)]\.(?: |$)/g, "") || undefined;
}

export const SWITCHED_OFF_ROWS: readonly SwitchedOffRow[] = Object.entries<Switch>(SWITCHES)
    .flatMap(([key, by]) =>
        PLACES.flatMap((place) => [false, true].flatMap((isDue) => row(key, by, place, isDue))),
    )
    .concat({
        name: "every switch in the user's file, and two in the project's",
        write: ({ user, project }) => {
            save(user, { history_summarizer: CHAIN });
            save(project, { memory: { enabled: false, auto_capture: false } });
            return () =>
                save(user, {
                    enabled: false,
                    memory: { enabled: false, auto_promote: false, auto_capture: "no" },
                    compaction: { enabled: false },
                    history_summarizer: { ...CHAIN, disable: true },
                });
        },
        status: (user) => ({
            capture: "off",
            summary: `fold authority eidnara; user config ${user}; session ses`,
        }),
        said: ({ user, project }) => [
            `Switched off in your own file ${user}: \`enabled: false\`, \`memory.enabled: false\`, \`memory.auto_promote: false\`, \`memory.auto_capture\` (in a wrong form), \`${COMPACTION_ENABLED_PATH}: false\`, \`history_summarizer.disable: true\`.`,
            `Switched off in the project's file ${project}: \`memory.enabled: false\`, \`memory.auto_capture: false\`.`,
        ],
        unsaid: [SUMMARIZED, LATER],
    })
    .concat(
        edited("a word for the false of enabled", '{ "enabled": "false" }', ["enabled"]),
        edited("no object at memory", '{ "memory": false }', ["memory"], [SUMMARIZED]),
        edited("no object at compaction", '{ "compaction": "off" }', ["compaction"]),
        edited("a word for the true of disable", '{ "history_summarizer": { "disable": "yes" } }', [
            "history_summarizer.disable",
        ]),
        edited("a file that is no JSON", "{", []),
        edited("an unknown key", '{ "nope": 1 }', []),
    )
    .concat({
        name: "a word for the false of enabled in the project's file, and a switch that no project has",
        write: ({ user, project }) => {
            save(user, { history_summarizer: CHAIN });
            save(project, {
                enabled: "no",
                compaction: { enabled: false },
                history_summarizer: { disable: true },
            });
            return undefined;
        },
        status: (user) => ({
            capture: "off",
            summary: `fold authority eidnara; user config ${user}; session ses`,
        }),
        said: ({ project }) => [
            `Switched off in the project's file ${project}: \`enabled\` (in a wrong form).`,
        ],
        unsaid: ["history_summarizer.disable: true"],
    })
    .concat({
        name: "memory.auto_capture: false in the project's file, beside a user's file that is refused",
        write: ({ user, project }) => {
            save(user, { history_summarizer: CHAIN });
            save(project, { memory: { auto_capture: false } });
            return () => save(user, { compaction: { nope: 1 } });
        },
        status: (user) => ({
            capture: "off",
            summary: `fold authority eidnara; user config ${user}; session ses`,
        }),
        said: ({ project }) => [
            `Switched off in the project's file ${project}: \`memory.auto_capture: false\`.`,
            LATER,
        ],
        unsaid: [SUMMARIZED],
    })
    .concat({
        name: "enabled: false in the file that the daemon reads by another path",
        write: ({ user }) => {
            save(user, { history_summarizer: CHAIN });
            symlinkSync(dirname(user), join(dirname(dirname(user)), "linked"));
            return () => save(user, { enabled: false, history_summarizer: CHAIN });
        },
        status: (user) => ({
            capture: "off",
            summary: `fold authority eidnara; user config ${join(dirname(dirname(user)), "linked", "eidnara.jsonc")}; session ses`,
        }),
        said: ({ user }) => [`Switched off in your own file ${user}: \`enabled: false\`.`],
        unsaid: [SUMMARIZED, "Eidnara's daemon reads"],
    })
    .concat({
        name: "enabled: false in the harness's other file, and memory off in the daemon's",
        write: ({ user }) => {
            save(user, { history_summarizer: CHAIN });
            return () => save(user, { enabled: false, history_summarizer: CHAIN });
        },
        status: () => ({
            capture: "off",
            summary: `fold authority eidnara; user config ${DAEMON_FILE}; session ses`,
        }),
        said: ({ user }, isStored = false) => [
            `Switched off in your own file ${user}: \`enabled: false\`.`,
            ...(isStored ? [] : [DAEMON_FILE]),
            SUMMARIZED,
        ],
        unsaid: [],
    })
    .concat({
        name: "enabled: false in the user's file, which the daemon does not say that it reads",
        write: ({ user }) => {
            save(user, { history_summarizer: CHAIN });
            return () => save(user, { enabled: false, history_summarizer: CHAIN });
        },
        status: () => ({
            capture: "off",
            summary: "fold authority eidnara; user config none; session ses",
        }),
        said: ({ user }) => [
            `Switched off in your own file ${user}: \`enabled: false\`.`,
            SUMMARIZED,
        ],
        unsaid: ["Eidnara's daemon reads"],
    })
    .concat({
        name: "nothing",
        write: ({ user }) =>
            void save(user, { history_summarizer: CHAIN, memory: { enabled: true } }),
        status: (user) => ({
            capture: "on",
            summary: `fold authority eidnara; user config ${user}; session ses`,
        }),
        said: () => ["Capture is on"],
        unsaid: ["Switched off in", "Eidnara's daemon reads"],
    });
