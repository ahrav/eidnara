import { userInfo } from "node:os";
import { isAbsolute, join } from "node:path";
import { MAX_CONFIG_TIER_BYTES } from "@eidnara/opencode/config/config-paths";
import {
    EXTRA_CA_VARIABLE,
    PROXY_VARIABLES,
} from "@eidnara/opencode/shared/host-lifecycle/network-settings";
import { startingEnvironment } from "@eidnara/opencode/shared/host-lifecycle/starting-environment";
import { log } from "@eidnara/opencode/shared/logger";
import { readRegularFileSync } from "@eidnara/opencode/shared/regular-file";

type Environment = Readonly<Record<string, string | undefined>>;

/** What a daemon takes from the start of a Pi: the network of each model call, Pi's way to Bedrock, and the zone of a date. */
export const STARTED_SETTINGS = [
    ...PROXY_VARIABLES,
    EXTRA_CA_VARIABLE,
    "AWS_BEDROCK_FORCE_HTTP1",
    "AWS_ENDPOINT_URL",
    "AWS_ENDPOINT_URL_BEDROCK_RUNTIME",
    "AWS_IGNORE_CONFIGURED_ENDPOINT_URLS",
    "TZ",
] as const;

/**
 * Brings these settings from a Pi to a subagent of it. A value can hold a password, so it goes by the environment, which
 * is as private as the variables themselves, and never by an argument, a log or a file.
 */
export const STARTED_SETTINGS_ENV = "EIDNARA_PI_STARTED_SETTINGS";

/** The JSON of the file `name` in the agent directory of the start, or `undefined` where it cannot be read as such. */
function agentFile(started: Environment, agentDir: string | undefined, name: string): unknown {
    try {
        // An account without an entry has no home to answer with, and `userInfo` throws.
        const home = started.HOME && isAbsolute(started.HOME) ? started.HOME : userInfo().homedir;
        const configured = agentDir?.trim();
        const directory = configured
            ? configured.replace(/^~(?=\/|$)/, home)
            : join(home, ".pi", "agent");
        if (!isAbsolute(directory)) return undefined;
        const text = readRegularFileSync(join(directory, name), MAX_CONFIG_TIER_BYTES);
        // Pi takes one byte order mark off, and reads strict JSON.
        return JSON.parse(text.charCodeAt(0) === 0xfeff ? text.slice(1) : text);
    } catch {
        return undefined;
    }
}

/**
 * The address of each provider that `models.json` in `agentDir` moves, by Pi's name for the provider, or `undefined` of
 * none. Only `baseUrl` is taken: a key, a header and a model of the entry stay with the user's own Pi.
 */
export function piProviderAddresses(
    started: Environment,
    agentDir: string | undefined,
): Record<string, string> | undefined {
    const models = agentFile(started, agentDir, "models.json");
    const providers = (models as { providers?: unknown } | null | undefined)?.providers;
    if (typeof providers !== "object" || providers === null) return undefined;
    const addresses = Object.entries(providers).flatMap(([name, entry]) => {
        const address: unknown = (entry as { baseUrl?: unknown } | null)?.baseUrl;
        return typeof address === "string" && address.trim() !== "" ? [[name, address.trim()]] : [];
    });
    return addresses.length > 0 ? Object.fromEntries(addresses) : undefined;
}

/**
 * `started` with `httpProxy` of the settings in `agentDir` where it names no proxy. Pi applies the setting so: to the two
 * upper-case names, and to neither that is set, even to nothing. It takes it from the user's settings alone, so a
 * project's `.pi/settings.json` is not read here either. The home is that of the start: `homedir()` answers with the
 * `HOME` of now. An agent directory that is no absolute path is not followed, since the directory of the start is not
 * known here.
 *
 * The read takes a regular file of a bounded size, and no pipe holds it up. A file system that is slow still can.
 */
export function withPiProxy(started: Environment, agentDir: string | undefined): Environment {
    if (started.HTTP_PROXY !== undefined && started.HTTPS_PROXY !== undefined) return started;
    const settings = agentFile(started, agentDir, "settings.json");
    const proxy = (settings as { httpProxy?: unknown } | null | undefined)?.httpProxy;
    if (typeof proxy !== "string" || proxy.trim() === "") return started;
    return {
        ...started,
        HTTP_PROXY: started.HTTP_PROXY ?? proxy.trim(),
        HTTPS_PROXY: started.HTTPS_PROXY ?? proxy.trim(),
    };
}

/** `/reload` loads this module anew in the same process, whose settings Pi has applied once. */
const SETTLED: unique symbol = Symbol.for("eidnara.pi.network-environment");
const settled = globalThis as { [SETTLED]?: Environment };

/**
 * The environment that this Pi was started with, and the proxy of its own settings, both as they were when this module
 * was first loaded. Pi puts `--agent-dir` into `PI_CODING_AGENT_DIR` before it loads an extension, so the directory is
 * read from there, and what is written into it or into the settings later decides nothing.
 */
export function piNetworkEnvironment(): Environment {
    settled[SETTLED] ??= withPiProxy(startingEnvironment(), process.env.PI_CODING_AGENT_DIR);
    return settled[SETTLED];
}
piNetworkEnvironment();

/**
 * The value of {@link STARTED_SETTINGS_ENV} for a subagent: each setting that this Pi was started with, also an empty one.
 * This Pi is no subagent itself, whose own start would be its parent's later environment: the runner belongs to
 * `/eidnara-aug`, and a subagent registers no command of Eidnara's.
 */
export function settingsForSubagent(started: Environment = piNetworkEnvironment()): string {
    return JSON.stringify(
        Object.fromEntries(
            STARTED_SETTINGS.flatMap((name) => {
                const value = started[name];
                return value === undefined ? [] : [[name, value]];
            }),
        ),
    );
}

/** What the variable brings, or `undefined` where its value is not in the form of {@link settingsForSubagent}. */
function handedSettings(value: string): Record<string, string> | undefined {
    let given: unknown;
    try {
        given = JSON.parse(value);
    } catch {
        return undefined;
    }
    if (typeof given !== "object" || given === null || Array.isArray(given)) return undefined;
    const settings: Record<string, string> = {};
    for (const name of STARTED_SETTINGS) {
        const setting: unknown = (given as Record<string, unknown>)[name];
        if (typeof setting === "string") settings[name] = setting;
    }
    return settings;
}

/**
 * The environment that a daemon started by a subagent goes by. The subagent's own holds what an extension has put into its
 * parent's since, so each of {@link STARTED_SETTINGS} is what the parent was started with, and one that the parent did not
 * have is taken out. The variable that brings them is removed from `env`, so no tool of the subagent inherits it.
 *
 * The runner sets it for each subagent. Where it is missing, somebody started this entry by hand and there is no parent:
 * what this process was started with is what the user has. A value that cannot be read brings none of the settings.
 */
export function subagentNetworkEnvironment(
    env: Record<string, string | undefined> = process.env,
    started: Environment = piNetworkEnvironment(),
): Environment {
    const handed = env[STARTED_SETTINGS_ENV];
    if (handed === undefined) return started;
    delete env[STARTED_SETTINGS_ENV];
    const settings = handedSettings(handed);
    if (settings === undefined)
        log(
            `[pi-subagent] ${STARTED_SETTINGS_ENV} cannot be read; a daemon started here has no network settings`,
        );
    const own = { ...started };
    for (const name of STARTED_SETTINGS) delete own[name];
    return { ...own, ...settings };
}
