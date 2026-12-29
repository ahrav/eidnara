import { beforeEach, describe, expect, it } from "bun:test";
import productionInputs from "../../../../release/production-inputs.lock.json";
import { _resetProcessAwsSourceForTesting, processAwsSource } from "./host-client/aws-source";
import {
    _resetAddressesForTesting,
    askAddresses,
    listedInPi,
    movedAddresses,
    openCodeAddresses,
    openCodeAddressSource,
    piAddresses,
    statedAddresses,
    watchAddresses,
} from "./provider-address";
import { pinnedReleases } from "./runner-notice";

const GATEWAY = "https://gateway.example/anthropic";
const model = (url: string, npm = "@ai-sdk/openai") => ({ api: { id: "m", url, npm } });
const MANTLE = "@ai-sdk/amazon-bedrock/mantle";
/** What OpenCode 1.19.6 answers to `config.providers()` for a user who has set nothing but keys: each kind of model once. */
const untouched = () => [
    { id: "anthropic", options: {}, models: { a: model("", "@ai-sdk/anthropic") } },
    { id: "openai", options: {}, models: { a: model("") } },
    { id: "google", options: {}, models: { a: model("", "@ai-sdk/google") } },
    {
        id: "amazon-bedrock",
        options: { region: "eu-central-1" },
        models: {
            a: model("", "@ai-sdk/amazon-bedrock"),
            b: model("https://bedrock-mantle.${AWS_REGION}.api.aws/openai/v1", MANTLE),
            c: model("https://bedrock-mantle.${AWS_REGION}.api.aws/v1", MANTLE),
        },
    },
    { id: "gateway", options: { baseURL: GATEWAY }, models: { a: model(GATEWAY) } },
];
const REGION = { AWS_REGION: "eu-central-1" };
const withOptions = (id: string, options: object) =>
    untouched().map((entry) => (entry.id === id ? { ...entry, options } : entry));

describe("the providers whose address the user moved, in OpenCode", () => {
    it("are none for a user who did nothing, and none where the provider's own address is written out", () => {
        expect(openCodeAddresses(untouched(), REGION)).toEqual({});
        expect(openCodeAddresses(untouched(), {})).toEqual({});
        expect(openCodeAddresses([], {})).toEqual({});
        for (const [id, addresses] of [
            ["anthropic", ["https://api.anthropic.com", "https://api.anthropic.com/v1/", ""]],
            ["anthropic", ["HTTPS://API.Anthropic.com:443/v1", " https://api.anthropic.com/ "]],
            ["openai", ["https://api.openai.com/v1", "https://api.openai.com"]],
            ["google", ["https://generativelanguage.googleapis.com/v1beta"]],
            [
                "amazon-bedrock",
                [
                    "https://bedrock-runtime.eu-central-1.amazonaws.com",
                    "https://bedrock-runtime.eu-central-1.amazonaws.com/",
                    "https://bedrock-runtime.eu-central-1.api.aws",
                    "https://bedrock-mantle.eu-central-1.api.aws/v1",
                ],
            ],
        ] as const)
            for (const baseURL of addresses)
                expect([baseURL, openCodeAddresses(withOptions(id, { baseURL }), REGION)]).toEqual([
                    baseURL,
                    {},
                ]);
    });

    it("are those with another address, by a file, by one model or by a variable", () => {
        for (const baseURL of [
            GATEWAY,
            "http://127.0.0.1:4000",
            "http://api.anthropic.com",
            "https://api.anthropic.com:8443",
            "https://me@api.anthropic.com",
            "https://api.anthropic.com.gateway.example",
            "gateway",
        ])
            expect(openCodeAddresses(withOptions("anthropic", { baseURL }), REGION)).toEqual({
                anthropic: baseURL,
            });
        const oneModel = untouched().map((entry) =>
            entry.id === "openai"
                ? { ...entry, models: { a: model(""), b: model("https://proxy.example/v1") } }
                : entry,
        );
        expect(openCodeAddresses(oneModel, {})).toEqual({ openai: "https://proxy.example/v1" });

        const variables = { ANTHROPIC_BASE_URL: GATEWAY, OPENAI_BASE_URL: "http://localhost:1" };
        expect(openCodeAddresses(untouched(), variables)).toEqual({
            anthropic: GATEWAY,
            openai: "http://localhost:1",
        });
        // The client asks a variable only where the configuration names no address.
        const written = withOptions("anthropic", { baseURL: "https://api.anthropic.com/v1" });
        expect(openCodeAddresses(written, { ANTHROPIC_BASE_URL: GATEWAY })).toEqual({});
        // OpenCode goes by the first that is named: `baseURL`, the model's own address, and the client's variable.
        const named = oneModel.map((entry) =>
            entry.id === "openai"
                ? { ...entry, options: { baseURL: "https://api.openai.com/v1" } }
                : entry,
        );
        expect(openCodeAddresses(named, { OPENAI_BASE_URL: GATEWAY })).toEqual({});
        const everyModel = (...urls: string[]) => [
            {
                id: "openai",
                options: {},
                models: Object.fromEntries(urls.map((url, i) => [i, model(url)])),
            },
        ];
        const openai = "https://api.openai.com/v1";
        const variable = { OPENAI_BASE_URL: GATEWAY };
        expect(openCodeAddresses(everyModel(openai, openai), variable)).toEqual({});
        expect(openCodeAddresses(everyModel(openai, ""), variable)).toEqual({ openai: GATEWAY });
        expect(openCodeAddresses(everyModel(), variable)).toEqual({ openai: GATEWAY });
        // OpenCode fills in a name from the environment, and what is not set is no address of the provider's.
        const placed = withOptions("anthropic", { baseURL: "https://${LLM_HOST}/v1" });
        expect(openCodeAddresses(placed, { LLM_HOST: "api.anthropic.com" })).toEqual({});
        expect(openCodeAddresses(placed, { LLM_HOST: "gateway.example" })).toEqual({
            anthropic: "https://${LLM_HOST}/v1",
        });
        expect(Object.keys(openCodeAddresses(placed, {}))).toEqual(["anthropic"]);
        // Neither moves OpenCode's calls to Bedrock.
        expect(openCodeAddresses(untouched(), { ...REGION, AWS_ENDPOINT_URL: GATEWAY })).toEqual(
            {},
        );
    });

    it("are judged by the models that the daemon is asked for, where OpenCode's list has them all", () => {
        // The list comes from the network, and a new model in it can have a host that nobody knows yet.
        const own = model("", "@ai-sdk/anthropic");
        const grown = (url: string) =>
            untouched().map((entry) =>
                entry.id === "anthropic"
                    ? {
                          ...entry,
                          models: { named: own, second: own, grown: model(url) },
                      }
                    : entry,
            );
        const list = grown("https://new.anthropic.example");
        const moved = { anthropic: "https://new.anthropic.example" };
        expect(openCodeAddresses(list, {}, ["anthropic/named"])).toEqual({});
        expect(openCodeAddresses(list, {}, ["anthropic/named", "anthropic/second"])).toEqual({});
        expect(openCodeAddresses(list, {}, ["anthropic/named", "anthropic/grown"])).toEqual(moved);
        // None of the provider is named, or OpenCode does not have one that is.
        expect(openCodeAddresses(list, {})).toEqual(moved);
        expect(openCodeAddresses(list, {}, ["openai/named"])).toEqual(moved);
        expect(openCodeAddresses(list, {}, ["anthropic/named", "anthropic/gone"])).toEqual(moved);
        // What holds for the provider holds for the named one.
        const named = ["anthropic/named"];
        expect(openCodeAddresses(list, { ANTHROPIC_BASE_URL: GATEWAY }, named)).toEqual({
            anthropic: GATEWAY,
        });
        const configured = list.map((entry) =>
            entry.id === "anthropic" ? { ...entry, options: { baseURL: GATEWAY } } : entry,
        );
        expect(openCodeAddresses(configured, {}, named)).toEqual({ anthropic: GATEWAY });

        let names: string[] | undefined = named;
        const source = openCodeAddressSource(
            async () => {},
            {},
            () => names,
        );
        source.found(list, 1);
        expect(source.current()).toEqual({});
        names = undefined;
        expect(source.current()).toEqual(moved);
    });

    it("are told by the client libraries of each OpenCode that the release pins", () => {
        // With a new pin `OPENCODE_CLIENTS` is measured anew, as its comment says, and then this list is changed.
        expect(pinnedReleases(productionInputs.harnesses.opencode)).toEqual(["1.19.6"]);
    });

    it("are those of which another client library makes the calls, with no address named", () => {
        const by = (npm: string, url = "", options = {}) => [
            { id: "anthropic", options, models: { named: { api: { npm, url } } } },
        ];
        const moved = { anthropic: "another client library" };
        expect(openCodeAddresses(by("@ai-sdk/anthropic"), {})).toEqual({});
        expect(openCodeAddresses(by("@ai-sdk/gateway"), {})).toEqual(moved);
        expect(openCodeAddresses(by("@ai-sdk/gateway"), {}, ["anthropic/named"])).toEqual(moved);
        // An address that is named goes first, for the provider or for the model.
        const own = "https://api.anthropic.com/v1";
        expect(openCodeAddresses(by("@ai-sdk/other", own), {})).toEqual({});
        expect(openCodeAddresses(by("@ai-sdk/other", "", { baseURL: own }), {})).toEqual({});
        expect(openCodeAddresses(by("@ai-sdk/other", GATEWAY), {})).toEqual({ anthropic: GATEWAY });
        // Only a model that counts does.
        const list = by("@ai-sdk/anthropic").map((entry) => ({
            ...entry,
            models: { ...entry.models, grown: { api: { npm: "@ai-sdk/new", url: "" } } },
        }));
        expect(openCodeAddresses(list, {}, ["anthropic/named"])).toEqual({});
        expect(openCodeAddresses(list, {})).toEqual(moved);
    });

    it("are Bedrock with a private endpoint, and in another region than the daemon's calls go to", () => {
        const endpoint = "https://vpce-1.bedrock-runtime.eu-central-1.vpce.amazonaws.com";
        for (const [options, expected] of [
            [{ region: "eu-central-1", endpoint }, endpoint],
            [{ region: "eu-central-1", endpoint, baseURL: GATEWAY }, GATEWAY],
            [{ region: "us-east-1" }, "region us-east-1"],
            [
                { baseURL: "https://bedrock-runtime.us-east-1.amazonaws.com" },
                "https://bedrock-runtime.us-east-1.amazonaws.com",
            ],
            // The daemon does not call it, and who names it may have to.
            [
                { baseURL: "https://bedrock-runtime-fips.eu-central-1.amazonaws.com" },
                "https://bedrock-runtime-fips.eu-central-1.amazonaws.com",
            ],
        ] as const)
            expect(openCodeAddresses(withOptions("amazon-bedrock", options), REGION)).toEqual({
                "amazon-bedrock": expected,
            });
    });
});

describe("the providers whose address the user moved, in Pi", () => {
    const own = [
        { provider: "anthropic", baseUrl: "https://api.anthropic.com" },
        { provider: "openai", baseUrl: "https://api.openai.com/v1" },
        { provider: "openai-codex", baseUrl: "https://chatgpt.com/backend-api" },
        { provider: "google", baseUrl: "https://generativelanguage.googleapis.com/v1beta" },
        // Pi's list has one region, and its client passes over that where another one is set.
        { provider: "amazon-bedrock", baseUrl: "https://bedrock-runtime.us-east-1.amazonaws.com" },
        { provider: "google-antigravity", baseUrl: "https://cloudcode-pa.googleapis.com" },
        { provider: "gateway", baseUrl: GATEWAY },
        { provider: "eidnara-virtual", baseUrl: "" },
        { provider: "constructor", baseUrl: GATEWAY },
    ];

    it("are none by Pi's own list, whatever the environment has", () => {
        const env = { ...REGION, ANTHROPIC_BASE_URL: GATEWAY, OPENAI_BASE_URL: GATEWAY };
        expect(piAddresses(own, env)).toEqual({});
    });

    it("are those of which one model has another address, but Bedrock at the address that the daemon gets", () => {
        const moved = (provider: string, baseUrl: string, env = {}) =>
            piAddresses([...own, { provider, baseUrl }], env);
        expect(moved("anthropic", GATEWAY)).toEqual({ anthropic: GATEWAY });
        expect(moved("openai-codex", GATEWAY)).toEqual({ openai: GATEWAY });
        expect(moved("amazon-bedrock", GATEWAY)).toEqual({ "amazon-bedrock": GATEWAY });
        const variable = { AWS_ENDPOINT_URL_BEDROCK_RUNTIME: GATEWAY };
        expect(moved("amazon-bedrock", GATEWAY, variable)).toEqual({});
        // The daemon calls Google for a model that Pi has under Antigravity's name, whose own hosts are Google's too.
        expect(moved("google-antigravity", GATEWAY)).toEqual({ google: GATEWAY });
        for (const address of [
            "https://daily-cloudcode-pa.sandbox.googleapis.com",
            "https://cloudcode-pa.googleapis.com",
        ])
            expect(moved("google-antigravity", address)).toEqual({});
        expect(moved("google-antigravity", "https://googleapis.com.gateway.example")).toEqual({
            google: "https://googleapis.com.gateway.example",
        });
    });
});

describe("the models in Pi's list that count", () => {
    const publicOf = (provider: string, id: string) => ({
        provider,
        id,
        baseUrl:
            provider === "openai-codex"
                ? "https://chatgpt.com/backend-api"
                : "https://api.openai.com/v1",
    });
    const grown = { provider: "openai", id: "grown", baseUrl: "https://new.openai.example" };
    const list = [publicOf("openai", "a"), publicOf("openai-codex", "b"), grown];
    const moved = { openai: grown.baseUrl };

    it("are those that the daemon is asked for, where the list has them all", () => {
        expect(piAddresses(list, {}, ["openai/a"])).toEqual({});
        // Both names of Pi's stand for one provider of the daemon's.
        expect(piAddresses(list, {}, ["openai-codex/b"])).toEqual({});
        expect(piAddresses(list, {}, ["openai/a", "openai/grown"])).toEqual(moved);
        for (const named of [undefined, [], ["openai/a", "openai/gone"], ["anthropic/a"]])
            expect(piAddresses(list, {}, named)).toEqual(moved);
    });

    it("are those under each name that Pi has for the provider, since a call for one can go out under the other", () => {
        const codex = { ...publicOf("openai-codex", "a"), baseUrl: GATEWAY };
        const models = [publicOf("openai", "a"), codex];
        for (const named of ["openai/a", "openai-codex/a"]) {
            const source = {
                current: () => piAddresses(models, {}, [named]),
                listed: () => listedInPi(models, () => false),
            };
            expect(source.current()).toEqual({ openai: GATEWAY });
            expect(statedAddresses("/a", source, source.current())).toEqual({});
        }
        // Another model at the gateway is none that the daemon is asked for.
        expect(
            piAddresses([publicOf("openai", "a"), { ...codex, id: "b" }], {}, ["openai/a"]),
        ).toEqual({});
    });

    it("have the one that the session holds where that is one of them, at the address it had", () => {
        const held = { ...publicOf("openai", "a"), baseUrl: GATEWAY };
        expect(piAddresses([...list, held], {}, ["openai/a"])).toEqual({ openai: GATEWAY });
        expect(piAddresses([...list, { ...held, id: "c" }], {}, ["openai/a"])).toEqual({});
    });
});

describe("what a route states of the addresses of its harness", () => {
    beforeEach(_resetAddressesForTesting);
    const NOT_MOVED = "not_moved";
    const stated = (directory: string, source?: Parameters<typeof movedAddresses>[1]) =>
        statedAddresses(directory, source, movedAddresses(directory, source));

    it("is each provider that OpenCode lists and calls at its own address, and nothing ahead of its answer", () => {
        const source = openCodeAddressSource(async () => {}, { ...REGION });
        expect(stated("/a", source)).toEqual({});
        source.found(untouched(), 1);
        expect(stated("/a", source)).toEqual({
            anthropic: NOT_MOVED,
            google: NOT_MOVED,
            openai: NOT_MOVED,
            "amazon-bedrock": NOT_MOVED,
        });
        const answer = withOptions("anthropic", { baseURL: GATEWAY });
        source.found(answer, 2);
        expect(stated("/a", source)).toEqual({
            google: NOT_MOVED,
            openai: NOT_MOVED,
            "amazon-bedrock": NOT_MOVED,
        });
        // An early answer can lack a provider, of which nobody knows then where OpenCode calls it.
        source.found(
            untouched().filter(({ id }) => id === "google" || id === "gateway"),
            3,
        );
        expect(stated("/a", source)).toEqual({ google: NOT_MOVED });
    });

    it("is nothing of a provider that OpenCode describes in a form in which nobody would find an address", () => {
        const api = { url: "", npm: "@ai-sdk/google" };
        const google = { id: "google", options: {}, models: { a: { api } } };
        const statedOf = (entry: unknown) => {
            const source = openCodeAddressSource(async () => {}, {});
            source.found([entry, untouched()[0]], 1);
            return stated("/a", source);
        };
        expect(statedOf(google)).toEqual({ anthropic: NOT_MOVED, google: NOT_MOVED });
        for (const over of [
            { id: undefined, providerID: "google" },
            { options: undefined, settings: { baseURL: GATEWAY } },
            { options: [{ baseURL: GATEWAY }] },
            { options: { baseURL: { url: GATEWAY } } },
            { options: { endpoint: [GATEWAY] } },
            { options: { region: { name: "us-east-1" } } },
            { models: undefined },
            { models: [] },
            { models: {} },
            { models: { a: { api: { url: " ", npm: "" } } } },
            { models: { a: { api }, b: { endpoint: GATEWAY } } },
            { models: { a: { api: { ...api, url: { href: GATEWAY } } } } },
            { models: { a: { api: { url: "" } } } },
        ])
            expect([over, statedOf({ ...google, ...over })]).toEqual([
                over,
                { anthropic: NOT_MOVED },
            ]);
    });

    // Setup and the notices tell who is signed in inside OpenCode to set the environment's key for the daemon's calls.
    it("is the same whatever credential OpenCode has for a provider", () => {
        const env = { OPENAI_API_KEY: ["made", "envkey"].join("-"), ...REGION };
        const stored = ["made", "stored"].join("-");
        const statedOf = (id: string, over: { key?: string; options?: object }) => {
            const source = openCodeAddressSource(async () => {}, env);
            const entry = untouched().find((candidate) => candidate.id === id);
            const options = { ...entry?.options, ...over.options };
            source.found([{ ...entry, ...over, options }], 1);
            return stated("/a", source);
        };
        for (const over of [
            { key: env.OPENAI_API_KEY },
            { key: stored },
            // What a ChatGPT login leaves there, and the environment's key that a configuration names.
            { key: env.OPENAI_API_KEY, options: { apiKey: "a dummy" } },
            { key: env.OPENAI_API_KEY, options: { apiKey: env.OPENAI_API_KEY } },
            { options: { headers: { Authorization: stored } } },
            {},
        ])
            expect([over, statedOf("openai", over)]).toEqual([over, { openai: NOT_MOVED }]);
        expect(statedOf("amazon-bedrock", { options: { profile: "other" } })).toEqual({
            "amazon-bedrock": NOT_MOVED,
        });
        // The address goes on counting beside each of them.
        expect(statedOf("openai", { key: stored, options: { baseURL: GATEWAY } })).toEqual({});
    });

    // OpenCode leaves these off its list. The daemon calls such a provider for summaries all the same.
    it("is a provider as well that the user has only switched off in OpenCode", () => {
        const key = ["made", "up"].join("-");
        const env: Record<string, string | undefined> = {
            ...REGION,
            OPENAI_API_KEY: key,
            ANTHROPIC_API_KEY: key,
        };
        const list = untouched().filter(({ id }) => id !== "openai" && id !== "anthropic");
        const statedBy = (configuration: unknown, providers: readonly unknown[] = list) => {
            const source = openCodeAddressSource(async () => {}, env);
            source.configuredBy(configuration);
            expect(stated("/a", source)).toEqual({});
            source.found(providers, 1);
            return stated("/a", source);
        };
        const listed = { google: NOT_MOVED, "amazon-bedrock": NOT_MOVED };
        const both = { ...listed, openai: NOT_MOVED, anthropic: NOT_MOVED };
        const own = (entry: object) => ({
            disabled_providers: ["openai", "anthropic"],
            provider: { openai: entry, mistral: {} },
        });
        const beside = (corp: unknown) => ({ enabled_providers: ["corp"], provider: { corp } });
        const ofModel = (provider: object) => beside({ models: { a: {}, m: { provider } } });
        for (const [configuration, expected] of [
            [{ disabled_providers: ["openai", "anthropic", "mistral"] }, both],
            [{ enabled_providers: ["google", "amazon-bedrock"] }, both],
            [{ disabled_providers: ["openai"] }, { ...listed, openai: NOT_MOVED }],
            // What the configuration says of it beside that is not on the list, so nobody can look at it.
            [own({ options: { headers: {} } }), { ...listed, anthropic: NOT_MOVED }],
            [own({}), { ...listed, anthropic: NOT_MOVED }],
            // A firm's gateway can serve the models of a provider under any name, and that provider is switched off for it.
            [beside({ npm: "@ai-sdk/openai", options: { baseURL: GATEWAY } }), listed],
            // One that is switched off itself serves nobody's, whether by name or by not being named.
            [own({ options: { baseURL: GATEWAY } }), { ...listed, anthropic: NOT_MOVED }],
            [{ ...beside({ npm: "@ai-sdk/openai" }), enabled_providers: ["mistral"] }, both],
            [{ ...beside({ npm: "@ai-sdk/openai" }), disabled_providers: ["corp"] }, both],
            [{ disabled_providers: ["openai"], provider: { corp: { api: GATEWAY } } }, listed],
            [beside({ npm: "@ai-sdk/openai" }), listed],
            [beside({ api: GATEWAY }), listed],
            [beside({ options: { endpoint: GATEWAY } }), listed],
            [beside({ options: { enterpriseUrl: "corp.example" } }), listed],
            [beside({ options: { resourceName: "corp" } }), listed],
            [beside({ options: { fetch: () => undefined } }), listed],
            [ofModel({ api: GATEWAY }), listed],
            [ofModel({ npm: "@ai-sdk/openai" }), listed],
            [beside("another form"), listed],
            [{ enabled_providers: ["corp"], provider: [] }, listed],
            // One that names neither says nothing of a way.
            [beside({ options: { region: "us-east-1", baseURL: null }, models: { m: {} } }), both],
            [ofModel({}), both],
            [{ enabled_providers: ["corp"] }, both],
            // Nobody switched it off and it has a key, so it is missing for another reason.
            [{}, listed],
            [undefined, listed],
            [{ disabled_providers: "openai", enabled_providers: {} }, listed],
        ] as const)
            expect([configuration, statedBy(configuration)]).toEqual([configuration, expected]);
        // One that is on the list all the same goes by what stands there.
        const moved = withOptions("openai", { baseURL: GATEWAY });
        expect(statedBy({ disabled_providers: ["openai"] }, moved)).not.toHaveProperty("openai");
        const unknown = [...list, { id: "openai", settings: {} }];
        expect(statedBy({ disabled_providers: ["openai"] }, unknown)).toEqual(listed);
        // OpenCode hands the same configuration to the plugins behind this one, and makes its list behind them all.
        const source = openCodeAddressSource(async () => {}, env);
        const shared: Record<string, unknown> = {};
        source.configuredBy(shared);
        shared.disabled_providers = ["openai"];
        source.found(list, 1);
        expect(stated("/a", source)).toEqual({ ...listed, openai: NOT_MOVED });
        shared.provider = { corp: { options: { baseURL: GATEWAY } } };
        expect(stated("/a", source)).toEqual(listed);
        // The variable that its client asks for the address moves it as before.
        env.OPENAI_BASE_URL = GATEWAY;
        expect(statedBy({ disabled_providers: ["openai"] })).toEqual(listed);
    });

    // OpenCode leaves these off its list too. A second model of one kept all that the user typed from memory.
    it("is a provider as well that the user has no key for and says nothing of", () => {
        const key = ["made", "up"].join("-");
        const all = ["amazon-bedrock", "anthropic", "google", "openai"];
        const statedBy = (
            env: Record<string, string | undefined>,
            configuration?: unknown,
            providers: readonly unknown[] = [{ id: "gateway" }],
        ) => {
            const source = openCodeAddressSource(async () => {}, env);
            source.configuredBy(configuration);
            expect(stated("/a", source)).toEqual({});
            source.found(providers, 1);
            return Object.keys(stated("/a", source)).sort();
        };
        expect(statedBy({}, {})).toEqual(all);
        expect(statedBy({ OPENAI_API_KEY: "" }, { provider: { mistral: {} } })).toEqual(all);
        // With a key it is missing for another reason. A profile is one for Bedrock.
        const profile = { AWS_PROFILE: "work", HOME: "/home/a" };
        expect(statedBy({ OPENAI_API_KEY: key, ...profile, ...REGION }, {})).toEqual([
            "anthropic",
            "google",
        ]);
        // Before OpenCode has said its configuration, nobody knows what that names.
        expect(statedBy({})).toEqual([]);
        // An entry of its own that names no way says nothing either.
        const own = (entry: unknown) => statedBy({}, { provider: { openai: entry } });
        for (const entry of [{}, { options: { timeout: 1 }, models: { "gpt-6": {} } }])
            expect([entry, own(entry)]).toEqual([entry, all]);
        for (const entry of [{ options: { baseURL: GATEWAY } }, { npm: "@corp/openai" }, "odd"])
            expect([entry, own(entry)]).toEqual([entry, all.filter((name) => name !== "openai")]);
        // The daemon calls none of these for a session without a claim, so a local model's address beside them says nothing.
        const local = { npm: "@ai-sdk/openai-compatible", options: { baseURL: GATEWAY } };
        const beside = { enabled_providers: ["ollama"], provider: { ollama: local } };
        expect(statedBy({}, beside)).toEqual(all);
        expect(statedBy({ OPENAI_API_KEY: key }, beside)).toEqual(
            all.filter((name) => name !== "openai"),
        );
        // One that is signed in to is on the list, and goes by what stands there.
        const signedIn = withOptions("openai", { baseURL: GATEWAY });
        expect(statedBy({}, {}, signedIn)).not.toContain("openai");
        expect(statedBy({}, {}, [{ id: "openai", settings: {} }])).not.toContain("openai");
        expect(statedBy({ OPENAI_BASE_URL: GATEWAY }, {})).not.toContain("openai");
    });

    // A route claims the source that the process selected once: `processAwsSource`.
    it("goes for Bedrock by the profile that the process claims, whatever the environment has since", () => {
        const names = ["AWS_PROFILE", "AWS_REGION", "HOME", "AWS_ACCESS_KEY_ID"] as const;
        const before = names.map((name) => [name, process.env[name]] as const);
        const isStated = (selected: string, now: string) => {
            process.env.AWS_PROFILE = selected;
            _resetProcessAwsSourceForTesting();
            processAwsSource();
            process.env.AWS_PROFILE = now;
            const source = openCodeAddressSource(async () => {});
            source.configuredBy({});
            source.found([{ id: "gateway" }], 1);
            return "amazon-bedrock" in stated("/a", source);
        };
        try {
            Object.assign(process.env, REGION, { HOME: "/home/made-up" });
            delete process.env.AWS_ACCESS_KEY_ID;
            expect([isStated("a", "a"), isStated("a", ""), isStated("", "a")]).toEqual([
                false,
                false,
                true,
            ]);
        } finally {
            for (const [name, value] of before)
                if (value === undefined) delete process.env[name];
                else process.env[name] = value;
            _resetProcessAwsSourceForTesting();
        }
    });

    it("is each provider of which Pi's list has a model at an address", () => {
        const models = [
            { provider: "openai-codex", id: "a", baseUrl: "https://chatgpt.com/backend-api" },
            { provider: "google", id: "b", baseUrl: "https://generativelanguage.googleapis.com" },
            { provider: "anthropic", id: "c", baseUrl: " " },
            { provider: "toString", id: "d", baseUrl: GATEWAY },
            undefined,
        ];
        let extension = "";
        const source = {
            current: () => piAddresses(models, {}),
            listed: () => listedInPi(models, (name) => name === extension),
        };
        expect(stated("/a", source)).toEqual({ google: NOT_MOVED, openai: NOT_MOVED });
        for (extension of ["openai", "openai-codex"])
            expect(stated("/a", source)).toEqual({ google: NOT_MOVED });
        extension = "";
        models.push({ provider: "openai", id: "e", baseUrl: GATEWAY });
        expect(stated("/a", source)).toEqual({ google: NOT_MOVED });
        // Nobody knows where Pi calls this one.
        models.push({ provider: "google", id: "f", baseUrl: "" });
        expect(stated("/a", source)).toEqual({});
    });

    it("is what every instance knows, where nobody knows whose session it is", () => {
        const knows = (listed: ("anthropic" | "openai")[], moved = {}) => ({
            current: () => moved,
            listed: () => listed,
        });
        watchAddresses("/repo", knows(["anthropic", "openai"]));
        expect(stated("/repo")).toEqual({ anthropic: NOT_MOVED, openai: NOT_MOVED });
        const nested = watchAddresses("/repo/a", knows(["anthropic", "openai"], { openai: "x" }));
        expect(stated("/repo")).toEqual({ anthropic: NOT_MOVED });
        nested();
        const beside = watchAddresses("/repo/b", knows(["openai"]));
        expect(stated("/repo")).toEqual({ openai: NOT_MOVED });
        beside();
        // One that has no list knows it of none, and one that has not said knows nothing.
        const silent = watchAddresses("/repo/c", { current: () => ({}) });
        expect(stated("/repo")).toEqual({});
        silent();
        expect(statedAddresses("/repo", undefined, undefined)).toEqual({});
        _resetAddressesForTesting();
        expect(statedAddresses("/repo", undefined, {})).toEqual({});
    });
});

describe("the addresses of a session", () => {
    // The preload of the tests registers one for every directory, which has moved nothing.
    beforeEach(_resetAddressesForTesting);

    it("are the given instance's, or that of the directory, or those of every instance where none is of it", () => {
        // An entry that registers no harness is told that nothing is known, and not that nothing is moved.
        expect(movedAddresses("/nobody")).toBeUndefined();
        watchAddresses("/a", { current: () => ({ anthropic: GATEWAY }) });
        const stop = watchAddresses("/b", { current: () => ({}) });
        expect(movedAddresses("/a")).toEqual({ anthropic: GATEWAY });
        expect(movedAddresses("/b")).toEqual({});
        expect(movedAddresses("/c")).toEqual({ anthropic: GATEWAY });
        // A session in another directory goes by the instance that works on it.
        expect(movedAddresses("/a", { current: () => ({}) })).toEqual({});
        stop();
        expect(movedAddresses("/b")).toEqual({ anthropic: GATEWAY });
    });

    it("of a transport that serves several instances are those of each one at the root or below it", () => {
        watchAddresses("/repo", { current: () => ({}) });
        const beside = watchAddresses("/repo-other", { current: () => ({ google: GATEWAY }) });
        expect(movedAddresses("/repo")).toEqual({});
        const nested = watchAddresses("/repo/service", { current: () => ({ anthropic: GATEWAY }) });
        expect(movedAddresses("/repo")).toEqual({ anthropic: GATEWAY });
        // The transport of the one at the root is given its own source, and keeps the calls.
        expect(movedAddresses("/repo", { current: () => ({}) })).toEqual({});
        nested();
        watchAddresses("/repo/slow", { current: () => undefined });
        expect(movedAddresses("/repo")).toBeUndefined();
        beside();
        expect(movedAddresses("/")).toBeUndefined();
    });

    it("are waited for once, and are not guessed while OpenCode has not answered", async () => {
        const source = openCodeAddressSource(async () => {}, {});
        const first = askAddresses("/slow", source);
        expect(first).toBeInstanceOf(Promise);
        expect(movedAddresses("/slow", source)).toBeUndefined();
        source.found(untouched(), 1);
        await first;
        expect(askAddresses("/slow", source)).toBeUndefined();
        expect(movedAddresses("/slow", source)).toEqual({});

        let asked = 0;
        const silent = openCodeAddressSource(async () => {
            asked += 1;
            throw new Error("no answer");
        }, {});
        watchAddresses("/silent", silent);
        const before = performance.now();
        await askAddresses("/silent");
        expect(performance.now() - before).toBeGreaterThan(1_900);
        expect(movedAddresses("/silent")).toBeUndefined();
        // Only the first call waits, and each asks OpenCode again.
        const again = performance.now();
        expect(asked).toBe(1);
        await askAddresses("/silent");
        expect(asked).toBe(2);
        expect(performance.now() - again).toBeLessThan(500);
        // Nor are they known where another instance has answered and this one is asked about beside it.
        watchAddresses("/answered", { current: () => ({}) });
        expect(movedAddresses("/elsewhere")).toBeUndefined();

        // Pi's registry is there from the first event on. Ahead of that nothing is known, and nobody waits.
        const pi = { current: () => undefined };
        expect(askAddresses("/pi", pi)).toBeUndefined();
        expect(movedAddresses("/pi", pi)).toBeUndefined();
    });

    it("are those of the latest question, however late its answer comes", () => {
        const source = openCodeAddressSource(async () => {}, {});
        const moved = withOptions("anthropic", { baseURL: GATEWAY });
        source.found(moved, 2);
        expect(source.current()).toEqual({ anthropic: GATEWAY });
        source.found(untouched(), 1);
        expect(source.current()).toEqual({ anthropic: GATEWAY });
        source.found(untouched(), 3);
        expect(source.current()).toEqual({});
    });

    it("follow a variable that is set behind OpenCode's answer, and stay where one that is taken back had them", () => {
        const env: Record<string, string | undefined> = { AWS_REGION: "eu-central-1" };
        const source = openCodeAddressSource(async () => {}, env);
        const region = withOptions("amazon-bedrock", { region: "eu-central-1" });
        source.found(region, 1);
        expect(source.current()).toEqual({});
        env.ANTHROPIC_BASE_URL = GATEWAY;
        env.AWS_REGION = "us-east-1";
        const moved = { anthropic: GATEWAY, "amazon-bedrock": "region eu-central-1" };
        expect(source.current()).toEqual(moved);
        // OpenCode keeps the client that it has made, whatever the variable says since then.
        delete env.ANTHROPIC_BASE_URL;
        env.AWS_REGION = "eu-central-1";
        expect(source.current()).toEqual(moved);
        source.found(region, 2);
        expect(source.current()).toEqual(moved);
        env.ANTHROPIC_BASE_URL = "https://second.example";
        expect(source.current()?.anthropic).toBe("https://second.example");

        const placed = openCodeAddressSource(async () => {}, env);
        placed.found(withOptions("anthropic", { baseURL: "https://${LLM_HOST}/v1" }), 1);
        env.LLM_HOST = "gateway.example";
        expect(placed.current()).toHaveProperty("anthropic");
        env.LLM_HOST = "api.anthropic.com";
        expect(placed.current()).toHaveProperty("anthropic");
    });

    it("are not known where the harness's list has another form, and no error of it reaches the caller", () => {
        const registry = { getAll: undefined as unknown as () => unknown[] };
        const other = { current: () => piAddresses(registry.getAll(), {}) };
        watchAddresses("/other", other);
        expect(askAddresses("/other")).toBeUndefined();
        expect(movedAddresses("/other")).toBeUndefined();
        expect(movedAddresses("/elsewhere")).toBeUndefined();
        registry.getAll = () => undefined as unknown as unknown[];
        expect(movedAddresses("/other", other)).toBeUndefined();
        registry.getAll = () => [];
        expect(movedAddresses("/other")).toEqual({});
    });
});
