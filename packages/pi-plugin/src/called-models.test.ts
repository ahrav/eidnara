import { describe, expect, it } from "bun:test";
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
        modelRegistry: { getAll: () => [PUBLIC] as unknown[], ...over },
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
});
