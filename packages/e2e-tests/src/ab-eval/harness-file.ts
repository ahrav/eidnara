/**
 * A harness as a file: what the driver of a comparison needs to run it. `docs/evaluator.md` names the members, and the
 * checks here hold those inside them and the places of the command lines. A refusal names the member and repeats no
 * value.
 */
import { readFileSync } from "node:fs";
import type { GivenInputs } from "./compare";
import { DEADLINE_LIMIT_MS } from "./deadline";

/** Eidnara with one of its defaults changed: the short form of its guidance and its tools' descriptions, and no note tool. */
export const CHANGED_DEFAULTS = ["eidnara_light", "eidnara_no_notes"] as const;
export const MEANS = ["none", "keyed", "eidnara", "eidnara_off", ...CHANGED_DEFAULTS] as const;

type Check<T = unknown> = (value: unknown, at: string) => T;

/** Throws at `at`, a place that begins with `$` in a harness file and with the file's name in another one. */
function refuse(at: string, ground: string): never {
    throw new Error(`${at.startsWith("$") ? "harness file: " : ""}${at} ${ground}`);
}

const text: Check<string> = (value, at) =>
    typeof value === "string" && value.trim() !== "" ? value : refuse(at, "is not a text");

const oneOf =
    <const T>(...words: readonly T[]): Check<T> =>
    (value, at) =>
        words.find((word) => word === value) ?? refuse(at, `is none of ${words.join(", ")}`);

const list =
    <T>(each: Check<T>): Check<T[]> =>
    (value, at) =>
        Array.isArray(value)
            ? value.map((item, i) => each(item, `${at}[${i}]`))
            : refuse(at, "is not a list");

function membersOf(value: unknown, at: string): [string, unknown][] {
    if (typeof value !== "object" || value === null || Array.isArray(value))
        refuse(at, "is not an object");
    return Object.entries(value);
}

type Checks<T> = { [K in keyof T]: Check<T[K]> };

/** An object of the members of `needed`, with those of `optional` where they stand. */
const form =
    <N, O = unknown>(needed: Checks<N>, optional?: Checks<O>): Check<N & Partial<O>> =>
    (value, at) => {
        const checks = new Map<string, Check>(Object.entries({ ...needed, ...optional }));
        const members = membersOf(value, at);
        for (const [name, member] of members) {
            const check = checks.get(name) ?? refuse(`${at}.${name}`, "is an unknown member");
            check(member, `${at}.${name}`);
        }
        const absent = Object.keys(needed).find((name) => !members.some(([of]) => of === name));
        if (absent !== undefined) refuse(`${at}.${absent}`, "is absent");
        return value as N & Partial<O>;
    };

const PLACE = /\{(\w+)\}/g;

/** A text whose places are among `places`: another one would reach the harness as it is written. */
const filled =
    (...places: string[]): Check<string> =>
    (value, at) => {
        if (typeof value !== "string") refuse(at, "is not a text");
        const unknown = [...value.matchAll(PLACE)].some(([, name = ""]) => !places.includes(name));
        return unknown ? refuse(at, `has a place other than ${places.join(", ")}`) : value;
    };

/** A word of a tool server's command line, or `{launch}` alone, which stands for the words of the server's own. */
const serverWord =
    (...more: string[]): Check<string> =>
    (value, at) =>
        value === "{launch}"
            ? value
            : filled("home", "project", "server", "names", ...more)(value, at);

/** The scorer reads some of these in 32 bits. */
const count: Check<number> = (value, at) =>
    Number.isSafeInteger(value) && (value as number) >= 0 && (value as number) < 2 ** 32
        ? (value as number)
        : refuse(at, "is not a count");

const counts = <N extends string>(...names: N[]) =>
    form(Object.fromEntries(names.map((name) => [name, count])) as Record<N, Check<number>>);

/** A turn's deadline, which the timers of every arm have to hold. */
const deadline: Check<number> = (value, at) => {
    if (count(value, at) <= DEADLINE_LIMIT_MS) return value as number;
    return refuse(at, `is over ${DEADLINE_LIMIT_MS} ms, the longest that an arm's timers hold`);
};

/** A pause between two turns or two sessions, which is one sleep: a longer one than a timer holds ends early. */
const pause: Check<number> = (value, at) => {
    if (count(value, at) < 2 ** 31) return value as number;
    return refuse(at, `is over ${2 ** 31 - 1} ms, the longest pause that the driver sleeps`);
};

/** The four fixed inputs that a run is given. The fifth, `evidence`, is the driver's own digest. */
const INPUTS: Check<GivenInputs> = form({
    time: form({
        pace_ms: pause,
        session_gap_ms: pause,
        history_deadline_ms: deadline,
        task_deadline_ms: deadline,
    }),
    permissions: form({
        tools: (value, at) => {
            for (const [name, means] of membersOf(value, at))
                for (const [kind, tools] of membersOf(means, `${at}.${name}`)) {
                    oneOf(...MEANS)(kind, `a member of ${at}.${name}`);
                    list(text)(tools, `${at}.${name}.${kind}`);
                }
            return value as GivenInputs["permissions"]["tools"];
        },
    }),
    model: form({ identifier: text, output_tokens: count }),
    budget: counts(
        "max_model_calls",
        "max_tool_calls",
        "max_tokens_in",
        "max_tokens_out",
        "max_no_progress_iterations",
        "context_window_tokens",
    ),
});

/** The fixed inputs that `source` states. */
export function parseInputs(source: string): GivenInputs {
    return INPUTS(JSON.parse(source), "inputs file: $");
}

const capability = form({ state: oneOf("yes", "no", "waits") }, { reason: text, default: text });

const HARNESS = form(
    {
        note: text,
        // It names files of a run.
        name: (value, at) => {
            if (typeof value !== "string" || !/^[a-z0-9][a-z0-9-]*$/.test(value))
                refuse(at, "is not a word of a-z, 0-9 and -");
            return value;
        },
        version: text,
        driver: oneOf("pi-rpc", "opencode-serve", "command"),
        memory: list(oneOf(...MEANS)),
        capabilities: form({
            tool_access: capability,
            memory_writes: capability,
            automatic_capture: capability,
            history_editing: capability,
        }),
    },
    {
        eidnara: oneOf("plugin", "tools"),
        tools: form(
            { name: filled("server", "tool") },
            { register: list(serverWord("data_root")), allow: list(serverWord()) },
        ),
        command: form({
            executable: text,
            // `argv` prints `stdout`, white space at its ends aside, where the installed release is the file's.
            versionCheck: form({ argv: list(filled("home", "project")), stdout: text }),
            // The whole environment of the harness, but for the model's two variables.
            env: (value, at) => {
                for (const [name, member] of membersOf(value, at))
                    filled(
                        "home",
                        "project",
                        "path",
                        "model",
                        "output_tokens",
                    )(member, `${at}.${name}`);
                return value as Record<string, string>;
            },
            model: form({
                api: text,
                baseUrlEnv: text,
                keyEnv: text,
                argv: list(filled("home", "project", "model")),
            }),
            // The command lines of a session's first prompt and of each one behind it. The model's stand behind them, and
            // where a tool server is registered the line `allow` behind those.
            prompt: form({
                first: list(filled("home", "project", "prompt", "model")),
                next: list(filled("home", "project", "prompt", "model", "session")),
            }),
            // `lines` says that the output is a JSON value a line, else it is one. Each `At` joins member names with dots.
            answer: form(
                { lines: oneOf(true, false), textAt: text, sessionAt: text },
                { callsAt: text },
            ),
            dataDirs: list(text),
        }),
    },
);

export type HarnessFile = ReturnType<typeof HARNESS>;
export type HarnessCommand = NonNullable<HarnessFile["command"]>;

/** The harness that `source` states. */
export function parseHarness(source: string): HarnessFile {
    let value: unknown;
    try {
        value = JSON.parse(source);
    } catch {
        // The parser's own error quotes the text.
        refuse("$", "is not JSON");
    }
    const file = HARNESS(value, "$");
    const { driver, memory, eidnara, tools, command } = file;
    const isCommand = driver === "command";
    if (isCommand !== (command !== undefined))
        refuse("$.command", isCommand ? "is absent" : "is for the driver command");
    if (memory.some((means) => means.startsWith("eidnara")) && eidnara === undefined)
        refuse("$.eidnara", "is absent");
    if (driver !== "pi-rpc" && memory.includes("eidnara_no_notes"))
        refuse("$.memory", "holds a means that the driver pi-rpc alone runs");
    if ((memory.includes("keyed") || eidnara === "tools") && tools === undefined)
        refuse("$.tools", "is absent");
    for (const line of ["register", "allow"] as const)
        if (tools && isCommand !== (tools[line] !== undefined))
            refuse(`$.tools.${line}`, isCommand ? "is absent" : "is for the driver command");
    // Without the place both tools would have one name.
    if (tools && !tools.name.includes("{tool}")) refuse("$.tools.name", "has no place {tool}");
    if (command) checkCommand(command, file.version);
    return file;
}

/** Refuses what no member shows alone: a prompt that is not passed on, two values of a variable, another release. */
function checkCommand({ prompt, model, env, versionCheck }: HarnessCommand, version: string): void {
    for (const line of ["first", "next"] as const)
        if (!prompt[line].some((word) => word.includes("{prompt}")))
            refuse(`$.command.prompt.${line}`, "has no place {prompt}");
    for (const name of ["baseUrlEnv", "keyEnv"] as const)
        if (Object.hasOwn(env, model[name]))
            refuse(`$.command.model.${name}`, "is a variable of env too");
    if (model.keyEnv === model.baseUrlEnv) refuse("$.command.model.keyEnv", "is baseUrlEnv too");
    const words = versionCheck.stdout.split(/[^\w.+-]+/);
    if (!words.includes(version) && !words.includes(`v${version}`))
        refuse("$.command.versionCheck.stdout", "does not hold the version as a word");
}

/** The harness of the file at `path`. */
export function readHarness(path: string): HarnessFile {
    return parseHarness(readFileSync(path, "utf8"));
}

/** `line` with its places filled. */
export function fill(line: string, places: Record<string, string>): string {
    return line.replace(PLACE, (place, name) => places[name] ?? place);
}

/**
 * The file that a harness's executable names on the PATH of the harness's own environment. A directory of an arm's own is
 * not known ahead of the arm, so the lookup ends at one: a program behind it could be another than the harness starts.
 */
export function programOf({ executable, env }: HarnessCommand): string {
    const [known = ""] = (env.PATH ?? "").split(/[^:]*\{(?:home|project)\}/);
    const path = fill(known, { path: process.env.PATH ?? "" });
    const program = Bun.which(executable, { PATH: path });
    if (!program) throw new Error(`${executable} is not on the PATH of its harness`);
    return program;
}
