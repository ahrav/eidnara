import { realpathSync } from "node:fs";
import { bedrockElsewhere, bedrockEndpoint, type ShownEndpoint } from "./bedrock";
import { MODEL_EXECUTION_PROVIDERS } from "./host-client/credential-fingerprint";
import type { ModelExecutionProvider } from "./host-client/types";
import { type MovedAddresses, urlOf } from "./moved-address";

type Environment = Readonly<Record<string, string | undefined>>;

/** The hosts of each provider's own. An address with one of them, written out, is no other address. */
const OWN_HOSTS: Readonly<Record<ModelExecutionProvider, RegExp>> = {
    anthropic: /^api\.anthropic\.com$/,
    openai: /^(?:api\.openai\.com|chatgpt\.com)$/,
    google: /^generativelanguage\.googleapis\.com$/,
    "amazon-bedrock":
        /^(?:bedrock-runtime(?:-fips)?\.([a-z0-9-]+)\.(?:amazonaws\.com(?:\.cn)?|api\.aws)|bedrock-mantle\.([a-z0-9-]+)\.api\.aws)$/,
};

/** The variables that the client libraries of OpenCode ask where its configuration names no address. */
const OPENCODE_VARIABLES: Readonly<Partial<Record<ModelExecutionProvider, string>>> = {
    anthropic: "ANTHROPIC_BASE_URL",
    openai: "OPENAI_BASE_URL",
};

/** The hosts that an Antigravity extension of Pi's calls, which are all Google's. */
const ANTIGRAVITY_HOSTS = /^(?:[a-z0-9-]+\.)+googleapis\.com$/;

/** The names in Pi of each provider that the daemon knows, with the hosts that are the provider's own under it. */
const PI_PROVIDERS: Readonly<Record<string, readonly [ModelExecutionProvider, RegExp]>> = {
    anthropic: ["anthropic", OWN_HOSTS.anthropic],
    openai: ["openai", OWN_HOSTS.openai],
    "openai-codex": ["openai", OWN_HOSTS.openai],
    google: ["google", OWN_HOSTS.google],
    "google-antigravity": ["google", ANTIGRAVITY_HOSTS],
    "amazon-bedrock": ["amazon-bedrock", OWN_HOSTS["amazon-bedrock"]],
};

/**
 * `address` as OpenCode calls it: it fills in each `${NAME}` from the environment. Its own list of models has
 * `${AWS_REGION}` in Bedrock's, which stands for the region that is compared by itself. One that is not set stays.
 */
const filledIn = (address: string, env: Environment): string =>
    address.replace(/\$\{(\w+)\}/g, (whole, name: string) =>
        name === "AWS_REGION" ? (setting(env[name]) ?? "region") : (env[name] ?? whole),
    );

/** Whether `address` has one of `hosts`, for Bedrock in `region` where one is given. No URL is no address of a provider's. */
function isOwn(hosts: RegExp, address: string, region?: string): boolean {
    const url = urlOf(address);
    if (url?.protocol !== "https:" || url.port !== "" || url.username !== "") return false;
    const found = hosts.exec(url.hostname);
    if (found === null) return false;
    const named = found[1] ?? found[2];
    return region === undefined || named === undefined || named === region;
}

const member = (value: unknown, key: string): unknown =>
    value !== null && typeof value === "object"
        ? (value as Record<string, unknown>)[key]
        : undefined;

/** The text of a setting without the blanks around it, `undefined` where it is not set, as an empty one is not. */
function setting(value: unknown): string | undefined {
    const text = typeof value === "string" ? value.trim() : "";
    return text === "" ? undefined : text;
}

/**
 * The moved addresses by OpenCode's answer to `config.providers()`, which has the settings of every configuration that
 * counts for the directory. OpenCode goes by the first of these that is named: `baseURL`, for Bedrock `endpoint`, the
 * address of the model, and the variable of its client. The daemon calls Bedrock in the region of the environment, so
 * another region is another address.
 */
export function openCodeAddresses(providers: readonly unknown[], env: Environment): MovedAddresses {
    const moved: Partial<Record<ModelExecutionProvider, string>> = {};
    for (const provider of MODEL_EXECUTION_PROVIDERS) {
        const entry = providers.find((candidate) => member(candidate, "id") === provider);
        const options = member(entry, "options");
        const isBedrock = provider === "amazon-bedrock";
        const region = isBedrock ? setting(env.AWS_REGION) : undefined;
        const named =
            setting(member(options, "baseURL")) ??
            (isBedrock ? setting(member(options, "endpoint")) : undefined);
        const ofModels = Object.values(member(entry, "models") ?? {}).map((model) =>
            setting(member(member(model, "api"), "url")),
        );
        const variable = OPENCODE_VARIABLES[provider];
        const byVariable = variable && setting(env[variable]);
        const addresses = named
            ? [named]
            : [
                  ...ofModels,
                  ofModels.every(Boolean) && ofModels.length > 0 ? undefined : byVariable,
              ];
        const hosts = OWN_HOSTS[provider];
        const other = addresses.find(
            (address) => address && !isOwn(hosts, filledIn(address, env), region),
        );
        const otherRegion = region && setting(member(options, "region"));
        if (other) moved[provider] = other;
        else if (otherRegion && otherRegion !== region) moved[provider] = `region ${otherRegion}`;
    }
    return moved;
}

/**
 * The moved addresses by the models in Pi's registry, whose `baseUrl` has what models.json or an extension set. Pi asks
 * no variable but those for Bedrock, whose address the daemon gets as well (`bedrock.ts`).
 */
export function piAddresses(models: readonly unknown[], env: Environment): MovedAddresses {
    const moved: Partial<Record<ModelExecutionProvider, string>> = {};
    const bedrock = bedrockEndpoint(env);
    // Each call of a session asks this of some hundred models, which have a few addresses between them.
    const seen = new Set<string>();
    for (const model of models) {
        const name = member(model, "provider");
        const isKnown = typeof name === "string" && Object.hasOwn(PI_PROVIDERS, name);
        const address = setting(member(model, "baseUrl"));
        if (!isKnown || !address || seen.has(`${name} ${address}`)) continue;
        seen.add(`${name} ${address}`);
        const [provider, hosts] = PI_PROVIDERS[name] as (typeof PI_PROVIDERS)[string];
        if (provider === "amazon-bedrock" && address === bedrock) continue;
        if (!isOwn(hosts, address)) moved[provider] ??= address;
    }
    return moved;
}

/**
 * The address for Bedrock that a Pi names by a variable of `environment`, where the daemon with the address `daemon` does
 * not call that host, or has not told its own.
 */
export function bedrockByVariable(
    daemon: ShownEndpoint | undefined,
    environment: Environment,
): MovedAddresses {
    const address = bedrockElsewhere(daemon, environment);
    return address === undefined || isOwn(OWN_HOSTS["amazon-bedrock"], address)
        ? {}
        : { "amazon-bedrock": address };
}

/** What one plugin instance knows of its harness's addresses. */
export interface AddressSource {
    /** `undefined` while the harness has not said. */
    readonly current: () => MovedAddresses | undefined;
    /** Settles once `current` can say it. */
    readonly known?: Promise<unknown>;
    /** Asks the harness once more, where it has not said and nobody asks it already. */
    readonly ask?: () => void;
    /** What a Pi was started with. A variable of it can name an address for Bedrock that the daemon does not have. */
    readonly environment?: Environment;
}

/** How long the first call of an instance waits for its harness. */
const WAIT_MS = 2_000;

/**
 * A harness whose list of models has another form than this release knows can make a source throw. Then nothing is
 * known, and the caller goes on to what it would have been told without it.
 */
function said({ current }: AddressSource): MovedAddresses | undefined {
    try {
        return current();
    } catch {
        return undefined;
    }
}

const watched = new Map<string, AddressSource>();
const waits = new WeakMap<AddressSource, Promise<void>>();

function resolved(directory: string): string {
    try {
        return realpathSync(directory);
    } catch {
        return directory;
    }
}

/**
 * Registers where the harness sends the calls of sessions in `directory`, until the returned function is called. A
 * transport of one instance is given its source. One that serves several looks here.
 */
export function watchAddresses(directory: string, source: AddressSource): () => void {
    const key = resolved(directory);
    watched.set(key, source);
    return () => {
        if (watched.get(key) === source) watched.delete(key);
    };
}

/** All test files share one process, and an instance that a test does not end stays registered. */
export function _resetAddressesForTesting(): void {
    watched.clear();
}

/** The sources of sessions in `directory`, a resolved path: `own`, that of the directory, or else all of them. */
function sourcesFor(directory: string, own: AddressSource | undefined): AddressSource[] {
    const source = own ?? watched.get(directory);
    return source ? [source] : [...watched.values()];
}

/** The environment that the Pi of a session in `directory` was started with. */
export function startedWith(directory: string, own?: AddressSource): Environment | undefined {
    return sourcesFor(directory, own).find(({ environment }) => environment)?.environment;
}

/** `undefined` where one of the sources does not know, or where nobody registered any. */
export function movedAddresses(directory: string, own?: AddressSource): MovedAddresses | undefined {
    const sources = sourcesFor(directory, own);
    if (sources.length === 0) return undefined;
    const moved: MovedAddresses = {};
    for (const source of sources) {
        const known = said(source);
        if (known === undefined) return undefined;
        Object.assign(moved, known);
    }
    return moved;
}

/**
 * Asks each harness that has not said its addresses, and answers with what the caller waits for: the first caller of an
 * instance waits up to two seconds, and the others only as long as that one does.
 */
export function askAddresses(directory: string, own?: AddressSource): Promise<unknown> | undefined {
    const open = sourcesFor(directory, own).flatMap((source) => {
        if (said(source) !== undefined) return [];
        source.ask?.();
        if (!source.known) return [];
        const waiting =
            waits.get(source) ??
            new Promise<void>((resolve) => {
                const timer = setTimeout(resolve, WAIT_MS);
                timer.unref?.();
                const settle = (): void => {
                    clearTimeout(timer);
                    resolve();
                };
                source.known?.then(settle, settle);
            });
        waits.set(source, waiting);
        return [waiting];
    });
    return open.length === 0 ? undefined : Promise.all(open);
}

/**
 * The source of an OpenCode instance. `read` asks `config.providers()`, and `found` takes each answer with the number
 * of its request: an answer counts however late it comes, but not behind that of a later request. One that is slow or
 * fails is asked again with the next call, since it would cost a user who moved nothing the whole session otherwise.
 */
export function openCodeAddressSource(
    read: () => Promise<unknown>,
    env: Environment = process.env,
) {
    let moved: MovedAddresses | undefined;
    let latest = 0;
    let isAsking = false;
    const first = Promise.withResolvers<void>();
    return {
        ask(): void {
            if (isAsking) return;
            isAsking = true;
            const settle = (): void => {
                isAsking = false;
            };
            void read().then(settle, settle);
        },
        found(providers: readonly unknown[], request: number): void {
            if (request < latest) return;
            latest = request;
            moved = openCodeAddresses(providers, env);
            first.resolve();
        },
        current: () => moved,
        known: first.promise,
    };
}
