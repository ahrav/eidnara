import { realpathSync } from "node:fs";
import { sep } from "node:path";
import { bedrockElsewhere, bedrockEndpoint, type ShownEndpoint } from "./bedrock";
import { BoundedSessionMap } from "./bounded-session-map";
import { piModelRefToCanonical } from "./harness-provider-map";
import { processAwsSource, selectAwsSource } from "./host-client/aws-source";
import {
    MODEL_EXECUTION_PROVIDERS,
    providerRowEntries,
} from "./host-client/credential-fingerprint";
import { NOT_MOVED } from "./host-client/provider-address-form";
import type { ModelExecutionProvider, ProviderAddresses } from "./host-client/types";
import { type MovedAddresses, NOT_TOLD, OTHER_LIBRARY, urlOf } from "./moved-address";
import { isRecord } from "./record-type-guard";

type Environment = Readonly<Record<string, string | undefined>>;

/** The hosts of each provider's own. An address with one of them, written out, is no other address. */
const OWN_HOSTS: Readonly<Record<ModelExecutionProvider, RegExp>> = {
    anthropic: /^api\.anthropic\.com$/,
    openai: /^(?:api\.openai\.com|chatgpt\.com)$/,
    google: /^generativelanguage\.googleapis\.com$/,
    "amazon-bedrock":
        /^(?:bedrock-runtime\.([a-z0-9-]+)\.(?:amazonaws\.com(?:\.cn)?|api\.aws)|bedrock-mantle\.([a-z0-9-]+)\.api\.aws)$/,
};

/** The variables that the client libraries of OpenCode ask where its configuration names no address. */
const OPENCODE_VARIABLES: Readonly<Partial<Record<ModelExecutionProvider, string>>> = {
    anthropic: "ANTHROPIC_BASE_URL",
    openai: "OPENAI_BASE_URL",
};

/**
 * The client library by which OpenCode calls each provider where no address is named. Bedrock's
 * `@ai-sdk/amazon-bedrock/mantle` stands there with an address alone.
 *
 * It is measured for each release that `release/production-inputs.lock.json` pins, and a test turns red with a new one:
 * ask `GET /config/providers` of it, as a user who set nothing but keys, once with the catalog from the network and once
 * with the program's own (`OPENCODE_DISABLE_MODELS_FETCH=1`), and note each `api.npm` that has no `api.url`.
 * Measure then too under which name its Google client reads the key: `run_opencode` in
 * `crates/host-runtime/src/model_execution/opencode.rs` hands the key on by that name, and no test asks a real OpenCode.
 */
const OPENCODE_CLIENTS: Readonly<Record<ModelExecutionProvider, string>> = {
    anthropic: "@ai-sdk/anthropic",
    openai: "@ai-sdk/openai",
    google: "@ai-sdk/google",
    "amazon-bedrock": "@ai-sdk/amazon-bedrock",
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

/** What OpenCode's configuration says of the address of one provider. */
interface Configured {
    provider: ModelExecutionProvider;
    /** Each address that it names, once. Models by the hundred have a few between them. */
    addresses: readonly string[];
    /** The variable that the client asks for what the configuration leaves open. */
    variable: string | undefined;
    region: string | undefined;
    /** Whether another client library than the provider's own makes the calls, at an address that only it knows. */
    hasOtherClient: boolean;
}

/**
 * The addresses in OpenCode's answer to `config.providers()`, which has the settings of every configuration that counts for
 * the directory. OpenCode goes by the first of these that is named: `baseURL`, for Bedrock `endpoint`, the address of the
 * model, and the variable of its client. Where it has each model of a provider that `named` names, these alone count: the
 * list comes from the network, and one on a host that nobody knows yet is no address that the user has moved.
 */
function configured(providers: readonly unknown[], named?: readonly string[]): Configured[] {
    return MODEL_EXECUTION_PROVIDERS.map((provider) => {
        const entry = providers.find((candidate) => member(candidate, "id") === provider);
        const options = member(entry, "options");
        const isBedrock = provider === "amazon-bedrock";
        const baseUrl =
            setting(member(options, "baseURL")) ??
            (isBedrock ? setting(member(options, "endpoint")) : undefined);
        const models = new Map(Object.entries(member(entry, "models") ?? {}));
        const asked = (named ?? []).flatMap((name) =>
            name.startsWith(`${provider}/`) ? [name.slice(provider.length + 1)] : [],
        );
        const areThere = asked.length > 0 && asked.every((id) => models.has(id));
        const apis = (areThere ? asked : [...models.keys()]).map((id) =>
            member(models.get(id), "api"),
        );
        const ofModels = apis.map((api) => setting(member(api, "url")));
        const clients = apis.flatMap((api, at) =>
            ofModels[at] ? [] : (setting(member(api, "npm")) ?? []),
        );
        const addresses = new Set(
            baseUrl ? [baseUrl] : ofModels.filter((address) => address !== undefined),
        );
        const isLeftOpen = !baseUrl && (ofModels.length === 0 || !ofModels.every(Boolean));
        return {
            provider,
            addresses: [...addresses],
            variable: isLeftOpen ? OPENCODE_VARIABLES[provider] : undefined,
            region: isBedrock ? setting(member(options, "region")) : undefined,
            hasOtherClient: !baseUrl && clients.some((name) => name !== OPENCODE_CLIENTS[provider]),
        };
    });
}

/**
 * Those of `providers` that OpenCode calls elsewhere under `env`. The daemon calls Bedrock in the region of the
 * environment, so another region is another address.
 */
function movedUnder(providers: readonly Configured[], env: Environment): MovedAddresses {
    const moved: Partial<Record<ModelExecutionProvider, string>> = {};
    for (const { provider, addresses, variable, region: named, hasOtherClient } of providers) {
        const region = provider === "amazon-bedrock" ? setting(env.AWS_REGION) : undefined;
        const byVariable = variable && setting(env[variable]);
        const other = [...addresses, byVariable].find(
            (address) => address && !isOwn(OWN_HOSTS[provider], filledIn(address, env), region),
        );
        if (other) moved[provider] = other;
        else if (region && named && named !== region) moved[provider] = `region ${named}`;
        else if (hasOtherClient) moved[provider] = OTHER_LIBRARY;
    }
    return moved;
}

/** The moved addresses by OpenCode's answer to `config.providers()`, the environment `env` and `named` of {@link configured}. */
export function openCodeAddresses(
    providers: readonly unknown[],
    env: Environment,
    named?: readonly string[],
): MovedAddresses {
    return movedUnder(configured(providers, named), env);
}

/**
 * Whether an entry of OpenCode's answer has the form in which {@link configured} finds an address. In another one an
 * address can stand where nobody looks for it. OpenCode 1.19.6 gives each model a text for both members of `api`, an empty
 * one where it names no address. Without a model, or with one that names neither an address nor a library, nothing says
 * where the calls go.
 */
function hasKnownForm(entry: unknown): boolean {
    const options = member(entry, "options");
    const models = member(entry, "models");
    const isText = (value: unknown) => typeof value === "string";
    const isTextOrUnset = (value: unknown) => value == null || isText(value);
    return (
        isRecord(options) &&
        ["baseURL", "endpoint", "region"].every((name) => isTextOrUnset(options[name])) &&
        isRecord(models) &&
        Object.keys(models).length > 0 &&
        Object.values(models)
            .map((model) => member(model, "api"))
            .map((api) => [member(api, "url"), member(api, "npm")])
            .every((texts) => texts.every(isText) && texts.some(setting))
    );
}

/**
 * The providers in OpenCode's answer to `config.providers()` that it describes in a known form. The answer can come ahead
 * of a provider that is signed in to later. A key or a sign-in that OpenCode has of its own says nothing here: the user
 * has set the key of the environment for the daemon's calls, as setup tells one who is signed in inside the harness.
 */
const listedInOpenCode = (providers: readonly unknown[]): readonly ModelExecutionProvider[] =>
    MODEL_EXECUTION_PROVIDERS.filter((provider) =>
        hasKnownForm(providers.find((entry) => member(entry, "id") === provider)),
    );

/** Whether a session with `env` claims no credential for `provider`. The daemon calls it for no such session. */
function isWithoutKey(provider: ModelExecutionProvider, env: Environment): boolean {
    if (providerRowEntries(provider, env) !== undefined) return false;
    if (provider !== "amazon-bedrock") return true;
    // The process selects its profile once, and claims that one whatever `env` says since.
    const source = env === process.env ? processAwsSource() : selectAwsSource(env);
    return source.mode !== "profile";
}

/**
 * Whether an entry under `provider` of OpenCode's configuration names an address or a client library, for all its models or
 * for one. An entry that is no object can say anything.
 */
function namesItsOwnWay(entry: unknown): boolean {
    if (!isRecord(entry)) return true;
    const names = (part: unknown, ...keys: string[]) =>
        keys.some((key) => member(part, key) != null);
    return (
        names(entry, "api", "npm") ||
        names(entry.options, "baseURL", "endpoint", "enterpriseUrl", "resourceName", "fetch") ||
        Object.values(entry.models ?? {}).some((model) =>
            names(member(model, "provider"), "api", "npm"),
        )
    );
}

/**
 * The providers that OpenCode's `configuration` only switches off, or that `env` has no key for. OpenCode leaves them off
 * its list and calls none of them. Unstated, one without a key that the user named second would keep all that he types from
 * memory. It is not among them where its own entry names an address or a client library, and other entries say nothing of
 * it: the daemon calls no provider for a session that claims no key for it. One that has a key is not where it has an entry
 * of its own, whatever that says, nor where an entry of another name has an address or a client library and is not switched
 * off itself: under such a name a firm's gateway can serve its models.
 */
function leftOut(configuration: unknown, env: Environment): readonly ModelExecutionProvider[] {
    const disabled = member(configuration, "disabled_providers");
    const enabled = member(configuration, "enabled_providers");
    const own = member(configuration, "provider") ?? {};
    if (!isRecord(own)) return [];
    const isOff = (provider: string) =>
        (Array.isArray(disabled) && disabled.includes(provider)) ||
        (Array.isArray(enabled) && !enabled.includes(provider));
    const canServeAnother = Object.entries(own).some(
        ([name, entry]) => !isOff(name) && namesItsOwnWay(entry),
    );
    return MODEL_EXECUTION_PROVIDERS.filter((provider) => {
        const entry = own[provider];
        if (isWithoutKey(provider, env)) return entry === undefined || !namesItsOwnWay(entry);
        return entry === undefined && isOff(provider) && !canServeAnother;
    });
}

/** The provider that the daemon knows by `name` of Pi's. */
const ofPi = (name: unknown): ModelExecutionProvider | undefined =>
    typeof name === "string" && Object.hasOwn(PI_PROVIDERS, name)
        ? PI_PROVIDERS[name]?.[0]
        : undefined;

/**
 * The daemon's providers of which Pi's list has models, each with an address, but for each one that `isExtensions` answers
 * for: an extension makes the calls of that one, and the address on the list says nothing of where they go.
 */
export function listedInPi(
    models: readonly unknown[],
    isExtensions: (name: string) => boolean,
): readonly ModelExecutionProvider[] {
    const listed = new Set<unknown>();
    const unknown = new Set<unknown>(Object.keys(PI_PROVIDERS).filter(isExtensions).map(ofPi));
    for (const model of models)
        (setting(member(model, "baseUrl")) ? listed : unknown).add(ofPi(member(model, "provider")));
    return MODEL_EXECUTION_PROVIDERS.filter(
        (provider) => listed.has(provider) && !unknown.has(provider),
    );
}

/**
 * Of the models in Pi's list, those that `named` names, for each provider of the daemon's of which the list has all of
 * these, and else each one. Pi's list grows from the network as OpenCode's does ({@link configured}). A name means the
 * model under each spelling that Pi has of the provider, since the daemon asks Pi for them in turn.
 */
function countedInPi(models: readonly unknown[], named: readonly string[]): readonly unknown[] {
    if (named.length === 0) return models;
    const nameOf = (model: unknown) =>
        piModelRefToCanonical(`${member(model, "provider")}/${member(model, "id")}`);
    const names = named.map(piModelRefToCanonical);
    const listed = new Set(models.map(nameOf));
    return models.filter((model) => {
        const provider = ofPi(member(model, "provider"));
        const asked = names.filter((name) => ofPi(name.split("/", 1)[0]) === provider);
        const areThere = asked.length > 0 && asked.every((name) => listed.has(name));
        return !areThere || asked.includes(nameOf(model));
    });
}

/**
 * The moved addresses by the models in Pi's registry, whose `baseUrl` has what models.json or an extension set. Pi asks
 * no variable but those for Bedrock, whose address the daemon gets as well (`bedrock.ts`). `named` has the models that the
 * daemon can be asked for, where these are known.
 */
export function piAddresses(
    models: readonly unknown[],
    env: Environment,
    named: readonly string[] = [],
): MovedAddresses {
    const moved: Partial<Record<ModelExecutionProvider, string>> = {};
    const bedrock = bedrockEndpoint(env);
    // Each call of a session asks this of some hundred models, which have a few addresses between them.
    const seen = new Set<string>();
    for (const model of countedInPi(models, named)) {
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
 * not call that host, and {@link NOT_TOLD} in its place where the daemon has not told its own.
 */
export function bedrockByVariable(
    daemon: ShownEndpoint | undefined,
    environment: Environment,
): MovedAddresses {
    const address = bedrockElsewhere(daemon, environment);
    if (address === undefined) return {};
    return { "amazon-bedrock": daemon === undefined ? NOT_TOLD : address };
}

/** What one plugin instance knows of its harness's addresses. */
export interface AddressSource {
    /** `undefined` while the harness has not said. */
    readonly current: () => MovedAddresses | undefined;
    /**
     * The providers that the harness's list has in a form that shows where it calls them, and in OpenCode those that the
     * user has only switched off or has no key for. Of any other one it is not known that it is called at its own
     * address, and a source without this member knows it of none.
     */
    readonly listed?: () => readonly ModelExecutionProvider[];
    /** The models that the daemon can be asked for as the user's file stands. Behind another list a route is opened anew. */
    readonly names?: () => string;
    /** Settles once `current` can say it, or once its instance ends and takes no answer any more. */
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
function said<Answer>(ask: (() => Answer) | undefined): Answer | undefined {
    try {
        return ask?.();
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

/** Whether `named`, the folder of a session as OpenCode has it, is `directory`, by the physical path of each. */
export const isFolderOf = (named: string | undefined, directory: string): boolean =>
    named !== undefined && resolved(named) === resolved(directory);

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

/** A session whose entry has gone goes by the directory again until its instance calls once more. */
const MAX_KNOWN_SESSIONS = 1_024;
const ofSession = new BoundedSessionMap<AddressSource>(MAX_KNOWN_SESSIONS);

/**
 * The source for a call of `session`: `own`, that of a transport which serves one instance. A transport that serves
 * several has none, and goes by the instance whose own transport had the session last. `undefined` where none had it
 * yet, or where that instance has ended.
 */
export function sourceFor(
    session: string,
    own: AddressSource | undefined,
): AddressSource | undefined {
    if (own) {
        ofSession.set(session, own);
        return own;
    }
    const source = ofSession.get(session);
    return source && [...watched.values()].includes(source) ? source : undefined;
}

/** All test files share one process, and an instance that a test does not end stays registered. */
export function _resetAddressesForTesting(): void {
    watched.clear();
    ofSession.clear();
}

/**
 * The sources of sessions in `directory`, a resolved path: `own`, or else those of the directory and of each one below it,
 * or else all of them. A transport that serves several instances names the root of the repository, whichever of them asks,
 * and one can work in a directory below the root, behind a gateway of its own. So where nobody knows yet whose session it
 * is ({@link sourceFor}), a provider that one of them moved counts as moved.
 */
function sourcesFor(directory: string, own: AddressSource | undefined): AddressSource[] {
    if (own) return [own];
    const below = directory.endsWith(sep) ? directory : directory + sep;
    const inside = [...watched]
        .filter(([at]) => at === directory || at.startsWith(below))
        .map(([, source]) => source);
    return inside.length > 0 ? inside : [...watched.values()];
}

/** The environment that the Pi of a session in `directory` was started with. */
export function startedWith(directory: string, own?: AddressSource): Environment | undefined {
    return sourcesFor(directory, own).find(({ environment }) => environment)?.environment;
}

/** {@link AddressSource.names} of a session in `directory`, which are the same for each instance of a process. */
export const namesOf = (directory: string, own?: AddressSource): string | undefined =>
    sourcesFor(directory, own)
        .find(({ names }) => names)
        ?.names?.();

/** `undefined` where one of the sources does not know, or where nobody registered any. */
export function movedAddresses(directory: string, own?: AddressSource): MovedAddresses | undefined {
    const sources = sourcesFor(directory, own);
    if (sources.length === 0) return undefined;
    const moved: MovedAddresses = {};
    for (const source of sources) {
        const known = said(source.current);
        if (known === undefined) return undefined;
        Object.assign(moved, known);
    }
    return moved;
}

/**
 * What a route of a session in `directory` states of where its harness calls each provider, by what it claims as `moved`:
 * `not_moved` of one that is on the list of every source and that is not moved, and nothing of any other one. As for the
 * claim, the models that the daemon can be asked for decide where the list has them all. While `moved` is not known it
 * states nothing.
 */
export function statedAddresses(
    directory: string,
    own: AddressSource | undefined,
    moved: MovedAddresses | undefined,
): ProviderAddresses {
    if (moved === undefined) return {};
    const lists = sourcesFor(directory, own).map(({ listed }) => said(listed) ?? []);
    const isKnownUnmoved = (provider: ModelExecutionProvider) =>
        lists.length > 0 &&
        !Object.hasOwn(moved, provider) &&
        lists.every((list) => list.includes(provider));
    return Object.fromEntries(
        MODEL_EXECUTION_PROVIDERS.filter(isKnownUnmoved).map((provider) => [provider, NOT_MOVED]),
    );
}

/**
 * Asks each harness that has not said its addresses, and answers with what the caller waits for: the first caller of an
 * instance waits up to two seconds, and the others only as long as that one does.
 */
export function askAddresses(directory: string, own?: AddressSource): Promise<unknown> | undefined {
    const open = sourcesFor(directory, own).flatMap((source) => {
        if (said(source.current) !== undefined) return [];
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
 * What OpenCode's `configuration` gives a whole request to each provider that the daemon calls, in milliseconds:
 * `provider.<id>.options.timeout` where that is a whole number from 1 to 2^53 - 1. Any other value is no limit here, as
 * `false` is none for OpenCode, whose release 1.19.6 refuses a configuration file with 0. A 0 that another plugin sets
 * behind that check is sent as no limit too, since the wire takes 1 and more. No other option of a provider is read.
 * `undefined` where no provider has a limit.
 */
export function requestTimeouts(configuration: unknown): Record<string, number> | undefined {
    const limits = MODEL_EXECUTION_PROVIDERS.flatMap((provider) => {
        const options = member(member(member(configuration, "provider"), provider), "options");
        const limit = member(options, "timeout");
        return Number.isSafeInteger(limit) && Number(limit) > 0 ? [[provider, limit]] : [];
    });
    return limits.length > 0 ? Object.fromEntries(limits) : undefined;
}

/**
 * The source of an OpenCode instance. `read` asks `config.providers()`, and `found` takes each answer with the number
 * of its request: an answer counts however late it comes, but not behind that of a later request. One that is slow or
 * fails is asked again with the next call, since it would cost a user who moved nothing the whole session otherwise. An
 * empty one takes back what an earlier one said, and is asked again too.
 *
 * The environment is read each time, since a plugin can set a variable behind the answer and OpenCode makes the client of
 * a provider at its first use. It keeps that client, so a provider that a variable has moved once stays moved here.
 * `named` answers with the models that the daemon can be asked for, and with `undefined` once these are not known.
 */
export function openCodeAddressSource(
    read: () => Promise<unknown>,
    env: Environment = process.env,
    named: () => readonly string[] | undefined = () => undefined,
) {
    let answer: readonly unknown[] | undefined;
    let configuration: unknown;
    let byVariable: MovedAddresses = {};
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
            answer = providers.length > 0 ? providers : undefined;
            if (answer) first.resolve();
        },
        /**
         * Takes OpenCode's own configuration, with the settings of every file that counts for the directory. It is read when
         * the list is, since OpenCode hands the same object to the plugins behind this one, and each can change it.
         */
        configuredBy(own: unknown): void {
            configuration = own;
        },
        current(): MovedAddresses | undefined {
            if (answer === undefined) return undefined;
            const all = configured(answer, named());
            const moved = movedUnder(all, env);
            const byConfiguration = movedUnder(all, {});
            const others = Object.entries(moved).filter(
                ([name, address]) => !(name in byConfiguration) || address?.includes("${"),
            );
            byVariable = { ...byVariable, ...Object.fromEntries(others) };
            return { ...byVariable, ...moved };
        },
        listed(): readonly ModelExecutionProvider[] {
            const isListed = (provider: string) =>
                answer?.some((entry) => member(entry, "id") === provider);
            // Until OpenCode has said its configuration, nobody knows what that names.
            const off = configuration === undefined ? [] : leftOut(configuration, env);
            const unlisted = off.filter((provider) => !isListed(provider));
            return [...listedInOpenCode(answer ?? []), ...unlisted];
        },
        /**
         * What OpenCode gives a whole request to each provider: by the options that it resolved for the provider, which its
         * own calls go by, and by its configuration for a provider that its list does not hold, as while no list has come.
         */
        requestTimeouts(): Record<string, number> | undefined {
            const ofProvider = (id: string) =>
                answer?.find((entry) => member(entry, "id") === id) ??
                member(member(configuration, "provider"), id);
            const all = MODEL_EXECUTION_PROVIDERS.map((id) => [id, ofProvider(id)]);
            return requestTimeouts({ provider: Object.fromEntries(all) });
        },
        known: first.promise,
        /** For the end of the instance: a call that waits for the answer goes on without it. */
        end(): void {
            first.resolve();
        },
    };
}
