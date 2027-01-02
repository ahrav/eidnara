/**
 * The settings files that turn capture off, and the sentence that both harnesses' statuses then have. The daemon says
 * `capture: "off"` in each of these states, whoever wrote the no.
 */
import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";

interface CaptureOffFiles {
    name: string;
    /** The `memory` of the user's own file, where it holds one. */
    user?: Record<string, unknown>;
    /** What that file holds beside it. */
    beside?: Record<string, unknown>;
    /** The same of the project's file. */
    project?: Record<string, unknown>;
    /** The files of these that hold `memory.enabled` `false`. */
    memoryOffIn?: readonly ("user" | "project")[];
    /** The sentence, with the project's file as the status shows it. */
    said: (file: string) => string;
}

/** What a status says where nobody's file is to blame, or the user's own is. The tests pin the words by it, so it is no import. */
export const CAPTURE_IS_OFF =
    "Automatic capture is off: it takes nothing from what you say in this session now.";
const OWN_NO = () => CAPTURE_IS_OFF;
const LATER =
    "What you say here can still be read into memory later, once that line is taken out of the file; a no in your own file keeps it out.";

export const CAPTURE_OFF_FILES: readonly CaptureOffFiles[] = [
    {
        name: "the project's file, memory.enabled",
        project: { enabled: false },
        memoryOffIn: ["project"],
        said: (file) => `Memory is off for this project (${file}). ${LATER}`,
    },
    {
        name: "the project's file, memory.auto_capture",
        user: { auto_capture: true },
        project: { auto_capture: false },
        said: (file) => `Automatic capture is off for this project (${file}). ${LATER}`,
    },
    {
        name: "the project's file, both keys",
        project: { enabled: false, auto_capture: false },
        memoryOffIn: ["project"],
        said: (file) => `Memory is off for this project (${file}). ${LATER}`,
    },
    {
        name: "the user's own file, memory.enabled",
        user: { enabled: false },
        memoryOffIn: ["user"],
        said: OWN_NO,
    },
    {
        name: "both files, memory.enabled",
        user: { enabled: false },
        project: { enabled: false },
        memoryOffIn: ["user", "project"],
        said: OWN_NO,
    },
    {
        name: "the user's own file, memory.auto_capture",
        user: { auto_capture: false },
        project: { auto_capture: true },
        said: OWN_NO,
    },
    {
        name: "both files, memory.auto_capture",
        user: { auto_capture: false },
        project: { auto_capture: false },
        said: OWN_NO,
    },
    {
        name: "both files, each with a key of its own",
        user: { auto_capture: false },
        project: { enabled: false },
        memoryOffIn: ["project"],
        said: OWN_NO,
    },
    {
        name: "both files, each with the other's key",
        user: { enabled: false },
        project: { auto_capture: false },
        memoryOffIn: ["user"],
        said: OWN_NO,
    },
    // The daemon takes each of these for the user's own no.
    {
        name: "both files, the user's with a word in place of the false",
        user: { auto_capture: "off" },
        project: { auto_capture: false },
        said: OWN_NO,
    },
    {
        name: "both files, the user's with memory.auto_promote",
        user: { auto_promote: false },
        project: { auto_capture: false },
        said: OWN_NO,
    },
    {
        name: "both files, the user's with a word for enabled at its top",
        beside: { enabled: "false" },
        project: { auto_capture: false },
        said: OWN_NO,
    },
    // Another no in the same file does not make the first one the user's.
    {
        name: "the project's file, with memory.auto_promote and a word for memory.enabled",
        project: { enabled: "no", auto_promote: false, auto_capture: false },
        said: (file) => `Automatic capture is off for this project (${file}). ${LATER}`,
    },
    // A no to the search alone keeps nothing that is said out, so it is no no of the user's own to capture.
    {
        name: "both files, the user's with a no to the search alone",
        user: { auto_search: { enabled: false } },
        project: { auto_capture: false },
        said: (file) => `Automatic capture is off for this project (${file}). ${LATER}`,
    },
];

/**
 * What a status says of memory while capture is off, where `files` holds the path of each file that counts for the
 * session: the sentence that names the switch and its file, and `said`, which stands alone where it names the project's.
 */
export function saidWhileOff(
    { memoryOffIn = [] }: CaptureOffFiles,
    said: string,
    files: { user: string; project?: string },
): string {
    const named = memoryOffIn.flatMap((tier) => {
        const whose = tier === "user" ? "your own file" : "the project's file";
        return files[tier] === undefined ? [] : [` in ${whose} ${files[tier]}`];
    });
    if (named.length === 0 || said.startsWith("Memory is off for this project (")) return said;
    return `Memory is off (memory.enabled = false${named.join(" and")}), and nothing you say in this session is stored as a memory while it is off. ${said}`;
}

/** The sentences on each switch that `files` hold off, as a dialog of OpenCode's has them ahead of {@link saidWhileOff}. */
export function switchesSaid(
    { user, beside, project }: CaptureOffFiles,
    paths: { user: string; project: string },
): string {
    const offIn = (enabled: unknown, memory: Record<string, unknown> = {}): string =>
        [
            ["enabled", enabled] as const,
            ...["enabled", "auto_promote", "auto_capture"].map(
                (key) => [`memory.${key}`, memory[key]] as const,
            ),
        ]
            .filter(([, value]) => value !== undefined && value !== true)
            .map(([name, value]) =>
                value === false ? `\`${name}: false\`` : `\`${name}\` (in a wrong form)`,
            )
            .join(", ");
    const own = offIn(beside?.enabled, user);
    const theirs = offIn(undefined, project);
    return [
        own && `Switched off in your own file ${paths.user}: ${own}.`,
        theirs &&
            `Switched off in the project's file ${paths.project}, as the file stood when OpenCode loaded it: ${theirs}.`,
    ]
        .filter(Boolean)
        .join(" ");
}

/** Writes the files, the user's below `configHome`, and returns the path of the project's. */
export function writeCaptureOffFiles(
    { user, beside, project }: CaptureOffFiles,
    configHome: string,
    directory: string,
): string {
    const file = join(directory, ".eidnara", "eidnara.jsonc");
    for (const [path, settings] of [
        [join(configHome, "eidnara", "eidnara.jsonc"), { ...beside, memory: user }],
        [file, { memory: project }],
    ] as const) {
        mkdirSync(dirname(path), { recursive: true });
        writeFileSync(path, JSON.stringify(settings));
    }
    return file;
}
