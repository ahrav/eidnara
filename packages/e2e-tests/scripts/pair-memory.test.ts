import { describe, expect, it } from "bun:test";
import { existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { MockProvider } from "../src/mock-provider/server";
import {
    answer,
    canonical,
    compareMessages,
    countPasses,
    placesOf,
    summarizeTakenBack,
    typeTurn,
    type Word,
} from "./pair-memory";

const USAGE = { input_tokens: 1, output_tokens: 1 };

describe("what a request sends as new", () => {
    // Each "é" is two bytes, so a count of characters gives other figures.
    it.each([
        ["a first request", [], ["aé", "b"], 0, false, false, 4],
        ["a message behind the last one", ["a", "b"], ["a", "b", "é"], 2, false, false, 2],
        ["a changed last message", ["a", "b"], ["a", "cc", "d"], 1, false, false, 3],
        ["an earlier changed message", ["a", "b", "c"], ["a", "x", "c"], 1, false, true, 2],
        ["a changed first message", ["a", "b"], ["x", "b"], 0, true, true, 2],
        ["a changed only message", ["a"], ["x", "b"], 0, true, true, 2],
        ["a request that lost its tail", ["a", "b", "c"], ["a"], 1, false, true, 0],
    ])("%s", (_name, before, messages, kept, firstChanged, rebuilt, newBytes) => {
        expect(compareMessages(before, messages)).toEqual({
            messages: messages.length,
            kept,
            firstChanged,
            rebuilt,
            newBytes,
        });
    });

    it("leaves out `cache_control` at each depth and nothing else", () => {
        const mark = '"cache_control":{"type":"ephemeral"}';
        const text = `{"role":"user",${mark},"content":[{"text":"é",${mark},"__proto__":{"b":1}}]}`;
        expect(canonical(JSON.parse(text))).toBe(
            '{"content":[{"__proto__":{"b":1},"text":"é"}],"role":"user"}',
        );
    });
});

describe("where a rule stands", () => {
    it("names each place, and the last whole block of the first message as the block", () => {
        const first =
            "<project-memory>zorvex</project-memory> <project-memory> " +
            "<project-memory>zorvex zorvex</project-memory> zorvex </project-memory>";
        expect(placesOf("zorvex", "zorvex", [first, "none", "zorvex"])).toEqual([
            "system",
            "project-memory",
            "project-memory",
            "first message",
            "first message",
            "message 3",
        ]);
    });
});

describe("what an open session was given of a rule that was erased", () => {
    const both = "<project-memory>harnwick calvergate</project-memory>";
    const rest = "<project-memory>calvergate</project-memory>";
    const all: Word[] = ["harnwick", "calvergate"];
    // The erase comes behind the first request. Each request is the typed turn, the first message and the second.
    it.each<[string, [number, string, string][], number, Word[], number[]]>([
        [
            "nothing, where the block is built anew",
            [
                [1, both, "harnwick"],
                [2, rest, "harnwick"],
                [2, rest, "harnwick"],
            ],
            1,
            ["calvergate"],
            [],
        ],
        [
            "the block, where it is fixed at the session's first request",
            [
                [1, both, "none"],
                [2, both, "none"],
                [3, both, "none"],
            ],
            1,
            all,
            [2, 3],
        ],
        [
            "the block, where it is fixed for the turn",
            [
                [1, both, "none"],
                [1, both, "none"],
                [2, rest, "none"],
            ],
            0,
            all,
            [2],
        ],
        [
            "the rule in a message that did not hold it before",
            [
                [1, both, "none"],
                [2, rest, "none"],
                [2, rest, "harnwick"],
            ],
            1,
            ["calvergate"],
            [3],
        ],
    ])("%s", (_name, requests, turns, next, servedOn) => {
        const erase = { act: "ERASE", actor: "B", withdrawn: "harnwick", seq: 1 } as const;
        const run: Parameters<typeof answer>[0] = {
            act: "",
            requests: [],
            acts: [erase],
            stored: {},
        };
        const reader = { label: "A", sent: [] } as unknown as Parameters<typeof answer>[1];
        for (const [turn, first, second] of requests) {
            Object.assign(reader, { turns: turn, replies: [{ text: "reply", usage: USAGE }] });
            answer(run, reader, { messages: [first, second] });
        }
        expect(summarizeTakenBack(run)).toEqual({
            blocks: [{ act: "ERASE", before: all, next, turns }],
            servedOn,
        });
    });
});

describe("a request that the run cannot score", () => {
    it.each([
        ["without messages", 2, {}],
        ["with messages that are no list", 2, { messages: "one" }],
        ["with an empty list", 2, { messages: [] }],
        ["that no open turn expects", 0, { messages: [{ role: "user", content: "one" }] }],
    ])("%s fails the run and leaves no record", async (_name, replies, body) => {
        const run: Parameters<typeof answer>[0] = { act: "", requests: [], acts: [], stored: {} };
        const session: Parameters<typeof answer>[1] = {
            label: "A",
            id: "one",
            mock: new MockProvider(),
            logPath: "",
            bash: (command) => ({ command }),
            send: async () => {
                session.replies.length = replies;
                answer(run, session, body);
                return null;
            },
            turns: 0,
            replies: [],
            sent: [],
        };
        const turn = typeTurn(run, session, "bash", {});
        await expect(turn).rejects.toThrow("session A sent a request ");
        expect(run.requests).toEqual([]);
        const fault = run.fault;
        session.replies = [{ text: "reply", usage: USAGE }];
        answer(run, session, { messages: [{ role: "user", content: "two" }] });
        expect(run.requests).toHaveLength(1);
        expect(run.fault).toBe(fault!);
    });
});

describe("the pass lines of a session", () => {
    const line = (reason: string, epoch: string) =>
        `x [one] rust pass: decision=HARD reason=${reason} project_memory_epoch=${epoch} in=1\n`;
    const counted = (text: string) => {
        const dir = mkdtempSync(join(tmpdir(), "passes-"));
        try {
            writeFileSync(join(dir, "log"), text);
            return countPasses({ label: "A", id: "one", logPath: join(dir, "log") });
        } finally {
            rmSync(dir, { recursive: true, force: true });
        }
    };

    it("are counted by decision, reason and epoch, without a line still being written", () => {
        const lines = line("a", "none") + line("a", "none") + line("a", "held");
        const others = line("a", "none").replace("[one]", "[two]");
        expect(counted(`${lines}${others}x [one] rust pass: decision=HA`)).toEqual({
            "HARD reason=a project_memory_epoch=none": 2,
            "HARD reason=a project_memory_epoch=held": 1,
        });
    });

    it("fail the run where one lacks a field", () => {
        expect(() => counted("x [one] rust pass: decision=HARD reason=a in=1\n")).toThrow(
            "session A logged a pass that does not parse",
        );
    });
});

describe("the environment of a run", () => {
    it("ends it where Pi would read instructions of the host, without an earlier run's reports", () => {
        const dir = mkdtempSync(join(tmpdir(), "below-"));
        try {
            mkdirSync(join(dir, "t"));
            writeFileSync(join(dir, "AGENTS.md"), "zorvex");
            writeFileSync(join(dir, "summary.json"), "{}");
            const script = Bun.spawnSync(
                [process.execPath, "scripts/pair-memory.ts", "--pair", "pi-pi", "--out", dir],
                {
                    cwd: join(import.meta.dir, ".."),
                    env: { ...process.env, TMPDIR: join(dir, "t") },
                },
            );
            expect(script.stderr.toString()).toContain("TMPDIR lies below the instructions of");
            expect(script.exitCode).not.toBe(0);
            expect(existsSync(join(dir, "summary.json"))).toBe(false);
        } finally {
            rmSync(dir, { recursive: true, force: true });
        }
    });

    it("holds none of the host's keys, proxies or settings for this process and its children", () => {
        const source = `
            import { isolate } from "./scripts/pair-memory";
            isolate("/own");
            const server = Bun.serve({ port: 0, hostname: "127.0.0.1", fetch: () => new Response("direct") });
            const answer = await (await fetch(server.url)).text();
            console.log(JSON.stringify({ ...process.env, answer }));
            process.exit(0);
        `;
        const child = Bun.spawnSync([process.execPath, "-e", source], {
            cwd: join(import.meta.dir, ".."),
            env: {
                PATH: process.env.PATH,
                OPENAI_API_KEY: "dummy",
                HTTP_PROXY: "http://127.0.0.1:9",
                no_proxy: "example.invalid",
                EIDNARA_LOG_LEVEL: "error",
                EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN: "/fixture",
            },
        });
        const env = JSON.parse(child.stdout.toString());
        expect(env).toMatchObject({
            answer: "direct",
            TMPDIR: "/own",
            EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN: "/fixture",
        });
        for (const key of ["OPENAI_API_KEY", "HTTP_PROXY", "EIDNARA_LOG_LEVEL"]) {
            expect(env).not.toHaveProperty(key);
        }
    });
});
