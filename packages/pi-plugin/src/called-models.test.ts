import { describe, expect, it } from "bun:test";
import { InMemoryCredentialStore } from "@earendil-works/pi-ai";
import { ModelRegistry, ModelRuntime } from "@earendil-works/pi-coding-agent";
import {
    movedAddresses,
    piAddresses,
    statedAddresses,
} from "@eidnara/opencode/shared/provider-address";
import { calledModels, listedForSession } from "./called-models";

const PUBLIC = { provider: "anthropic", id: "a", baseUrl: "https://api.anthropic.com" };
const GATEWAY = { ...PUBLIC, baseUrl: "https://gateway.example" };

function context(over: Record<string, unknown> = {}) {
    const session = {
        model: undefined as unknown,
        modelRegistry: {
            getAll: () => [PUBLIC] as unknown[],
            getRegisteredProviderConfig: (_name: string): unknown => undefined,
            getRegisteredNativeProvider: (_name: string): unknown => undefined,
            ...over,
        },
    };
    const moved = () =>
        piAddresses(calledModels(session as unknown as Parameters<typeof calledModels>[0]), {});
    return { session, moved };
}

describe("the models whose addresses count for a session of Pi", () => {
    it("have the one that the session holds, also where Pi's list has it at another address since", () => {
        const { session, moved } = context();
        expect(moved()).toEqual({});
        session.model = GATEWAY;
        expect(moved()).toEqual({ anthropic: GATEWAY.baseUrl });
        // The user chooses the model as the list has it now.
        session.model = PUBLIC;
        expect(moved()).toEqual({});
    });

    it("have Pi's classifiers", () => {
        const asked: string[] = [];
        const { moved } = context({
            getModelsOfType: (type: string) => {
                asked.push(type);
                return [{ ...GATEWAY, provider: "openai", type }];
            },
        });
        expect(moved()).toEqual({ openai: GATEWAY.baseUrl });
        expect(asked).toEqual(["classifier"]);
    });

    it("are not known once Pi has replaced the session", () => {
        const { session, moved } = context();
        Object.defineProperty(session, "model", {
            get: () => {
                throw new Error("This extension ctx is stale");
            },
        });
        expect(movedAddresses("/any", { current: moved })).toBeUndefined();
    });

    it("are stated by a Pi with a session, and by none that was started without its extensions", () => {
        const { session, moved } = context();
        const stated = (argv: string[], ctx: unknown = session) => {
            const listed = () => listedForSession(ctx as Parameters<typeof calledModels>[0], argv);
            return statedAddresses("/any", { current: moved, listed }, moved());
        };
        expect(stated(["node", "pi"])).toEqual({ anthropic: "not_moved" });
        expect(stated(["node", "pi"], null)).toEqual({});
        for (const flag of ["--no-extensions", "-ne"])
            expect(stated(["node", "pi", flag, "--extension", "a"])).toEqual({});
        session.model = { ...GATEWAY, id: "b" };
        expect(stated(["node", "pi"])).toEqual({});
    });

    it("are not stated of a provider whose calls an extension makes itself, at whatever address the list has it", () => {
        const openai = { provider: "openai", id: "o", baseUrl: "https://api.openai.com/v1" };
        const stated = (over: Record<string, unknown>) => {
            const { session, moved } = context({ getAll: () => [PUBLIC, openai], ...over });
            const ctx = session as unknown as Parameters<typeof calledModels>[0];
            const listed = () => listedForSession(ctx, ["node", "pi"]);
            return statedAddresses("/any", { current: moved, listed }, moved());
        };
        const ofAnthropic = (answer: object) => (name: string) =>
            name === "anthropic" ? answer : undefined;
        const both = { anthropic: "not_moved", openai: "not_moved" };
        expect(stated({})).toEqual(both);
        // An extension can also set another thing of a provider, as its headers, and Pi makes the calls then.
        expect(stated({ getRegisteredProviderConfig: ofAnthropic({ headers: {} }) })).toEqual(both);
        const handler = { api: "anthropic-messages", streamSimple: () => undefined };
        for (const over of [
            { getRegisteredProviderConfig: ofAnthropic(handler) },
            { getRegisteredNativeProvider: ofAnthropic({ id: "anthropic" }) },
        ])
            expect(stated(over)).toEqual({ openai: "not_moved" });
        // A registry that cannot be asked tells nothing, and the route opens all the same.
        expect(stated({ getRegisteredNativeProvider: undefined })).toEqual({});
    });

    it("are read from the registry that the pinned Pi builds, with what an extension registered there", async () => {
        const calls = { classify: async () => Promise.reject(new Error("nobody calls it")) };
        const handler = () => {
            throw new Error("nobody calls it");
        };
        const all = ["anthropic", "google", "openai", "amazon-bedrock"];
        for (const [register, without] of [
            [() => undefined, []],
            [(pi) => pi.registerProvider("anthropic", { headers: { a: "b" } }), []],
            [
                (pi) =>
                    pi.registerProvider("anthropic", {
                        api: "anthropic-messages",
                        streamSimple: handler,
                    }),
                ["anthropic"],
            ],
            [
                (pi) =>
                    pi.registerProvider("openai", { classifiers: { "typesafe-classify": calls } }),
                ["openai"],
            ],
            [(pi) => pi.registerProvider({ ...pi.getProvider("google") } as never), ["google"]],
        ] as [(pi: ModelRegistry) => void, string[]][]) {
            const runtime = await ModelRuntime.create({
                credentials: new InMemoryCredentialStore(),
                modelsPath: null,
                refreshOnCreate: false,
            });
            const modelRegistry = new ModelRegistry(runtime);
            register(modelRegistry);
            const ctx = { model: undefined, modelRegistry };
            expect(piAddresses(calledModels(ctx), {})).toEqual({});
            expect([...listedForSession(ctx, ["node", "pi"])].sort()).toEqual(
                all.filter((provider) => !without.includes(provider)).sort() as never,
            );
        }
    });
});
