import { describe, expect, it } from "bun:test";
import type { SessionEntry } from "@earendil-works/pi-coding-agent";
import { piMessageModels } from "./capture-models";

const entry = (value: object) => value as SessionEntry;
const change = (id: string, provider: string, modelId: string) =>
    entry({ type: "model_change", id, parentId: null, timestamp: "", provider, modelId });
const user = (id: string) =>
    entry({ type: "message", id, parentId: null, timestamp: "", message: { role: "user" } });
const reply = (id: string, provider: string, model: string, api = "anthropic-messages") =>
    entry({
        type: "message",
        id,
        parentId: null,
        timestamp: "",
        message: { role: "assistant", api, provider, model },
    });
const physical = () => false;

describe("models of captured Pi messages", () => {
    it("names each turn by the model it was written under, across a model switch", () => {
        const entries = [
            user("u1"),
            reply("a1", "anthropic", "opus"),
            change("c2", "openai", "gpt"),
            user("u2"),
            reply("a2", "openai", "gpt"),
        ];
        const models = piMessageModels(entries, [change("c1", "anthropic", "opus")], physical);
        expect([...models]).toEqual([
            ["u1", "anthropic/opus"],
            ["a1", "anthropic/opus"],
            ["u2", "openai/gpt"],
            ["a2", "openai/gpt"],
        ]);
    });

    it("gives a user message under a virtual model none and keeps a routed reply's own model", () => {
        const entries = [
            change("c", "router", "auto"),
            user("u1"),
            reply("a1", "anthropic", "opus"),
            user("u2"),
            reply("failed", "router", "auto", "pi-virtual"),
        ];
        const virtual = (provider: string) => provider === "router";
        expect([...piMessageModels(entries, [], virtual)]).toEqual([["a1", "anthropic/opus"]]);
    });

    it("takes the latest response on a branch with no model change and reads back no further", () => {
        function* earlier(): Generator<SessionEntry> {
            yield reply("a0", "anthropic", "sonnet");
            yield user("u0");
            yield change("c0", "openai", "gpt");
            throw new Error("read past the latest model change");
        }
        const models = piMessageModels([user("u1")], earlier(), physical);
        expect([...models]).toEqual([["u1", "anthropic/sonnet"]]);
        expect([...piMessageModels([user("u1")], [], physical)]).toEqual([]);
    });
});
