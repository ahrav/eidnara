import { describe, expect, it } from "bun:test";
import {
    CONTROL_PROMPT,
    inWitnessConversation,
    resultText,
    signedKeys,
    ThinkingBinding,
} from "./memory-epoch-binding";

type Message = { role: string; content: unknown };

const thinking = (signature: string) => ({ type: "thinking", thinking: "t", signature });
const text = (value: string) => ({ type: "text", text: value });
const ask = (value: string): Message => ({ role: "user", content: [text(value)] });
const system = "system";
const bash = [
    { name: "bash", input_schema: { properties: { cache_control: { type: "string" } } } },
];

function signedTwice(binding: ThinkingBinding): Message[] {
    let messages = [ask(CONTROL_PROMPT), ask("go")];
    for (const key of ["a", "b"]) {
        binding.sign({ system, tools: bash, messages }, [thinking(key), text(key)]);
        messages = [...messages, { role: "assistant", content: [thinking(key), text(key)] }];
        messages = [...messages, ask(`after ${key}`)];
    }
    return messages;
}

describe("ThinkingBinding", () => {
    it("accepts each block under its prefix, envelope cache markers aside", () => {
        const binding = new ThinkingBinding(() => true);
        const messages = signedTwice(binding);
        expect(signedKeys(messages)).toEqual(["a", "b"]);
        expect(binding.check({ system, tools: bash, messages })).toBeNull();
        const marked = [{ ...messages[0], cache_control: {} } as Message, ...messages.slice(1)];
        expect(binding.check({ system, tools: bash, messages: marked })).toBeNull();
    });

    it("rejects a changed earlier message, system, or tool schema with a 400", () => {
        const binding = new ThinkingBinding(inWitnessConversation);
        const messages = signedTwice(binding);
        const rewritten = [ask(`${CONTROL_PROMPT} rewritten`), ...messages.slice(1)];
        const schema = [{ name: "bash", input_schema: { properties: {} } }];
        for (const body of [
            { system, tools: bash, messages: rewritten },
            { system: "changed", tools: bash, messages },
            { system, tools: schema, messages },
        ])
            expect(binding.check(body)).toContain("different conversation");
        expect(
            binding.matcher()({ system, tools: bash, messages: rewritten }, {})?.error?.status,
        ).toBe(400);
        expect(binding.violations).toHaveLength(1);
    });

    it("checks no tool-less request of the conversation's prompt", () => {
        const prompt = [ask(CONTROL_PROMPT)];
        expect(inWitnessConversation({ tools: bash, messages: prompt })).toBe(true);
        expect(inWitnessConversation({ tools: [], messages: prompt })).toBe(false);
        expect(inWitnessConversation({ tools: bash, messages: [ask("go")] })).toBe(false);
        const binding = new ThinkingBinding(inWitnessConversation);
        const replay = [...prompt, { role: "assistant", content: [thinking("a"), text("a")] }];
        expect(binding.matcher()({ system, messages: replay }, {})).toBeNull();
        expect(
            binding.matcher()({ system, tools: bash, messages: replay }, {})?.error?.status,
        ).toBe(400);
    });

    it("reads a tool result's exact text in its string and block forms", () => {
        expect(resultText({ content: "done" })).toBe("done");
        expect(resultText({ content: [text("done\n")] })).toBe("done");
        expect(resultText({ content: [text("undone")] })).not.toBe("done");
        expect(resultText({ content: [text("not done")] })).not.toBe("done");
    });
});
