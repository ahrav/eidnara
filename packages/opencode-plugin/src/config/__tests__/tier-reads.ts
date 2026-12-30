/**
 * What both plugins' loaders make of a `{file:}` target that is no small regular file, of a tier nested at and past
 * the bound, and of a person's name. Each load runs in a process of its own, which is ended after `LOAD_ENDS_MS`: a read of a pipe that nobody
 * writes to blocks the thread, and no time limit of the test runner ends that.
 */
import { execFileSync, spawnSync } from "node:child_process";
import {
    chmodSync,
    mkdirSync,
    mkdtempSync,
    realpathSync,
    rmSync,
    truncateSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";

import { mayDemandStart, resolveConnectionOrigin } from "../../shared/host-lifecycle/ownership";
import nesting from "../__fixtures__/tier-nesting.json";

const LOAD_ENDS_MS = 20_000;

export interface Loader {
    /** The module of the loader. */
    module: string;
    /** The call of the loader, an export of `module`, for the project's directory `project`. */
    call: string;
    /** What the loader puts behind the reason for which it takes nothing from a file. */
    ending: string;
}

interface Loaded {
    config: {
        temporal_awareness: boolean;
        context_researcher?: { system_prompt?: string };
        principal?: string;
        host?: { connection_file: string };
    };
    admission: { status: string };
    warnings: string[];
}

const TIER_FILES = {
    user: join("eidnara", "eidnara.jsonc"),
    project: join("project", ".eidnara", "eidnara.jsonc"),
};

/** Loads `text` as the file of `tier` under `root`, beside no file of the other tier and with `name` in `EIDNARA_TEST_NAME`. */
function load(
    loader: Loader,
    root: string,
    tier: keyof typeof TIER_FILES,
    text: string | Uint8Array,
    name?: string,
): Loaded {
    const file = join(root, TIER_FILES[tier]);
    mkdirSync(join(root, "project"), { recursive: true });
    mkdirSync(dirname(file), { recursive: true });
    writeFileSync(file, text);
    const script = `
        const project = ${JSON.stringify(join(root, "project"))};
        const loader = await import(${JSON.stringify(loader.module)});
        const { config, admission, warnings } = loader.${loader.call};
        const said = warnings ?? config.configWarnings ?? [];
        console.log(JSON.stringify({ config, admission, warnings: said }));`;
    const child = spawnSync(process.execPath, ["-e", script], {
        encoding: "utf8",
        // The loader warns of a target in a credential directory of the home, and Bun prints the error of a refused load
        // in colors where the host asks for them.
        env: {
            ...process.env,
            HOME: root,
            USERPROFILE: root,
            XDG_CONFIG_HOME: root,
            EIDNARA_TEST_DIR: join(root, "eidnara"),
            EIDNARA_TEST_NAME: name,
            NO_COLOR: "1",
            FORCE_COLOR: undefined,
        },
        killSignal: "SIGKILL",
        maxBuffer: 1 << 23,
        timeout: LOAD_ENDS_MS,
    });
    if (child.error) throw child.error;
    if (child.status !== 0) throw new Error(child.stderr);
    return JSON.parse(child.stdout);
}

function inRoot<T>(use: (root: string) => T): T {
    const root = realpathSync.native(mkdtempSync(join(tmpdir(), "eidnara-tier-reads-")));
    try {
        mkdirSync(join(root, "eidnara"));
        return use(root);
    } finally {
        rmSync(root, { recursive: true, force: true });
    }
}

/** A tier with `prompt` in a key that takes any text. */
const settings = (prompt: string) =>
    JSON.stringify({ temporal_awareness: false, context_researcher: { system_prompt: prompt } });

const latin1 = (text: string) => Buffer.from(text, "latin1");

const targets: ReadonlyArray<{
    make: (path: string) => void;
    /** Why the target at `path` reads as empty. */
    reason: (path: string) => string;
    /** The same for a token with an `{env:}` expansion, where it differs. */
    withheld?: string;
}> = [
    { make: (path) => execFileSync("mkfifo", [path]), reason: () => "not a regular file" },
    { make: (path) => mkdirSync(path), reason: () => "not a regular file" },
    {
        make: (path) => {
            writeFileSync(path, "");
            truncateSync(path, 1_048_577);
        },
        reason: () => "file exceeds 1048576 bytes",
    },
    {
        make: (path) => {
            writeFileSync(path, "a prompt");
            chmodSync(path, 0o000);
        },
        reason: (path) => `EACCES: permission denied, open '${path}'`,
        withheld: "EACCES",
    },
];

/** Each target, by a plain token and by one with an `{env:}` expansion, of which the loader says something else than the reason. */
export function misreadTargets(loader: Loader) {
    return targets.flatMap(({ make, reason, withheld }) => {
        // Root reads a file of mode 000.
        if (withheld !== undefined && process.geteuid?.() === 0) return [];
        return inRoot((root) => {
            const target = join(root, "eidnara", "target");
            make(target);
            const plain = ["{file:./target}", target, reason(target)] as const;
            const expanded = [
                "{file:{env:EIDNARA_TEST_DIR}/target}",
                "path withheld: it contains an {env:} expansion",
                withheld ?? reason(target),
            ] as const;
            return [plain, expanded].flatMap(([token, shown, why]) => {
                const { config, warnings } = load(loader, root, "user", settings(token));
                const prompt = config.context_researcher?.system_prompt;
                const reads = { others: config.temporal_awareness, prompt, warnings };
                const line = `Failed to read file for ${token} (${shown}): ${why}; using empty string`;
                const shouldRead = {
                    others: false,
                    prompt: "",
                    warnings: [`[user config] ${join(root, TIER_FILES.user)}: ${line}`],
                };
                return Bun.deepEquals(reads, shouldRead) ? [] : [{ reads, shouldRead }];
            });
        });
    });
}

/** Names in UTF-8, each with what a file gives that holds it between white space. */
const names = [
    ["Jos\u{e9}", "Jos\u{e9}"],
    // The same letter with a combining mark, one byte more.
    ["Jose\u{301}", "Jose\u{301}"],
    // The name holds this character itself; no byte was lost to it.
    ["Jos\u{fffd}", "Jos\u{fffd}"],
    ["alice ", "alice"],
] as const;

/** The names that the loader reads otherwise than `names` states: typed in the user's file, in a variable, and in a file. */
export function misreadNames(loader: Loader) {
    return names.flatMap(([name, held]) =>
        [
            [name, name],
            ["{env:EIDNARA_TEST_NAME}", name],
            ["{file:./name}", held],
        ].flatMap(([written, principal]) =>
            inRoot((root) => {
                writeFileSync(join(root, "eidnara", "name"), `\n ${name}\t\n`);
                const text = JSON.stringify({ principal: written });
                const { config, warnings } = load(loader, root, "user", text, name);
                const reads = { principal: config.principal, warnings };
                const shouldRead = { principal, warnings: [] };
                return Bun.deepEquals(reads, shouldRead) ? [] : [{ written, reads, shouldRead }];
            }),
        ),
    );
}

/** The two causes of a name's refusal, each with the words that the loader's sentence puts behind the user's file. */
const REFUSALS = {
    "names a file": " names a file that is not UTF-8, so its name cannot be read",
    "cannot be read":
        " cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse",
};

/** What the loader reads of a user's file `text` beside a file `name` that holds `held`, each saved in Latin-1. */
export function latin1Reads(loader: Loader, text: string, held = "") {
    return inRoot((root) => {
        writeFileSync(join(root, "eidnara", "name"), latin1(held));
        try {
            const { config } = load(loader, root, "user", latin1(text));
            const connectionFile = config.host?.connection_file;
            return {
                principal: config.principal,
                others: config.temporal_awareness,
                startsADaemon: mayDemandStart(resolveConnectionOrigin({ connectionFile })),
            };
        } catch (error) {
            // The user's file may stand at any path, so the cause is read from the end of the sentence that names the file.
            const sentence = /UnusablePrincipalError: The "principal" in (.*)\. Without the name, /;
            const said = sentence.exec(String(error))?.[1];
            const cause = Object.entries(REFUSALS).find(([, words]) => said?.endsWith(words))?.[0];
            if (!cause) throw error;
            return `refused: ${cause}`;
        }
    });
}

/** Whether the loader takes all of a regular target with `contents`, and what it says of it. */
export function regularTargetReads(loader: Loader, contents: string) {
    return inRoot((root) => {
        writeFileSync(join(root, "eidnara", "target"), contents);
        const { config, warnings } = load(loader, root, "user", settings("{file:./target}"));
        return { isWhole: config.context_researcher?.system_prompt === contents, warnings };
    });
}

/**
 * What the loader makes of a user's file that holds a token in `value`: whether it reads the file's other setting, and what
 * it says of the file, with `<root>` for the test's directory. `target` is what the target holds, a directory where it is
 * `undefined`. The daemon refuses each of these files, so the loader is to say that it does.
 */
export function tokenReads(loader: Loader, value: string, target?: string): string[] {
    return inRoot((root) => {
        const path = join(root, "eidnara", "target");
        if (target === undefined) mkdirSync(path);
        else writeFileSync(path, target);
        const text = `{"temporal_awareness":false,"protected_tags":${value}}`;
        const { config, admission, warnings } = load(loader, root, "user", text);
        const at = `[user config] ${join(root, TIER_FILES.user)}: `;
        const [unread, ...said] = warnings.filter((line) => line.startsWith(at));
        if (!unread?.includes("the file does not read as a JSON object, so retention.")) {
            throw new Error(`the loader takes a file that the daemon refuses: ${unread}`);
        }
        return [
            admission.status,
            config.temporal_awareness ? "is not read" : "is read",
            ...said.map((line) => line.slice(at.length).replaceAll(root, "<root>")),
        ];
    });
}

/** The tiers that the table has read, or refused, as either file, where the loader does otherwise. */
export function misreadNesting(loader: Loader, read: boolean) {
    return nesting.rows
        .filter((row) => row.read === read)
        .flatMap(({ name, open, close, levels }) => {
            const inner = `${open.repeat(levels - 1)}1${close.repeat(levels - 1)}`;
            const text = `${nesting.head}${inner}${nesting.tail}`;
            return (["user", "project"] as const).flatMap((tier) =>
                inRoot((root) => {
                    const { config, admission, warnings } = load(loader, root, tier, text);
                    const line = `[${tier} config] ${join(root, TIER_FILES[tier])}: failed to load config: nested deeper than 127 levels${loader.ending}`;
                    const isRefusedByLine = warnings.includes(line);
                    const isTransient = warnings.some((warning) =>
                        warning.includes("every tool's result is transient"),
                    );
                    const reads = {
                        isRead: !config.temporal_awareness,
                        admission: admission.status,
                        isRefusedByLine,
                        isTransient,
                    };
                    const shouldRead = {
                        isRead: read,
                        admission: read ? "admitted" : "unresolved",
                        isRefusedByLine: !read,
                        isTransient: !read && tier === "user",
                    };
                    if (Bun.deepEquals(reads, shouldRead)) return [];
                    return [{ name, tier, warnings, reads, shouldRead }];
                }),
            );
        });
}
