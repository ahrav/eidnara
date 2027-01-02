import { describe, expect, it } from "bun:test";
import { chmodSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import lock from "../../../../release/production-inputs.lock.json";
import { armSpec, keyedToolName } from "./arms";
import { readOutput } from "./command-arm";
import { armOf } from "./compare";
import { longestWaitMs } from "./deadline";
import {
    fill,
    type HarnessCommand,
    type HarnessFile,
    parseHarness,
    parseInputs,
    programOf,
    readHarness,
} from "./harness-file";
import { inventedInputs } from "./invented-harness";

const TRACKED = resolve(import.meta.dir, "../../harnesses");
const tracked = (name: string) => readHarness(join(TRACKED, `${name}.json`));

/** An invented harness with every member of the form. */
const INVENTED = {
    note: "An invented harness, which no test starts.",
    name: "invented-harness",
    version: "0.0.0",
    driver: "command",
    memory: ["none", "keyed", "eidnara", "eidnara_off"],
    eidnara: "tools",
    tools: {
        name: "{server}.{tool}",
        register: ["add", "{server}", "{data_root}", "{launch}"],
        allow: ["--allow={names}"],
    },
    command: {
        executable: "invented",
        versionCheck: { argv: ["--version"], stdout: "0.0.0" },
        env: { PATH: "{path}", HOME: "{home}" },
        model: { api: "invented-api", baseUrlEnv: "URL", keyEnv: "KEY", argv: ["{model}"] },
        prompt: { first: ["{prompt}"], next: ["{prompt}", "{session}"] },
        answer: { lines: false, textAt: "a.b", sessionAt: "id", callsAt: "calls" },
        dataDirs: ["data"],
    },
    capabilities: {
        tool_access: { state: "yes" },
        memory_writes: { state: "no", reason: "it is invented" },
        automatic_capture: { state: "waits", default: "invented.switch" },
        history_editing: { state: "no" },
    },
};

/** `INVENTED` with `value` at `path`, or without the member there where none is given. */
function changed(path: string, value?: unknown): string {
    const file = structuredClone(INVENTED);
    const names = path.split(".");
    const last = names.pop() as string;
    const holder = names.reduce<any>((at, name) => at[name], file);
    if (value === undefined) delete holder[last];
    else holder[last] = value;
    return JSON.stringify(file);
}

const refusal = (source: string): string => {
    try {
        parseHarness(source);
    } catch (error) {
        return (error as Error).message;
    }
    throw new Error("the file was read");
};

describe("a harness file", () => {
    it("reads with every member of the form", () => {
        expect(parseHarness(JSON.stringify(INVENTED))).toEqual(INVENTED as HarnessFile);
    });

    it("is refused by the member's name for what the form does not hold, and no value is repeated", () => {
        const secret = "zebra-17";
        const refused: [string, unknown, string][] = [
            ["extra", secret, "$.extra is an unknown member"],
            ["command.shell", secret, "$.command.shell is an unknown member"],
            ["command.prompt.last", [secret], "$.command.prompt.last is an unknown member"],
            ["tools.shell", secret, "$.tools.shell is an unknown member"],
            ["command.model.shell", secret, "$.command.model.shell is an unknown member"],
            ["command.answer.shell", secret, "$.command.answer.shell is an unknown member"],
            ["command.versionCheck.shell", secret, "$.command.versionCheck.shell is an unknown"],
            ["capabilities.sharing", { state: "no" }, "$.capabilities.sharing is an unknown"],
            ["capabilities.tool_access.since", secret, "$.capabilities.tool_access.since is an"],
            ["driver", secret, "$.driver is none of pi-rpc, opencode-serve, command"],
            [
                "capabilities.history_editing.state",
                secret,
                "$.capabilities.history_editing.state is none of yes, no, waits",
            ],
            ["memory", ["none", secret], "$.memory[1] is none of"],
            ["eidnara", secret, "$.eidnara is none of plugin, tools"],
            ["name", `../${secret}`, "$.name is not a word"],
            ["command.answer.lines", secret, "$.command.answer.lines is none of true, false"],
            ["command.env.HOME", 17, "$.command.env.HOME is not a text"],
            // A place that the driver does not fill there would reach the harness as it is written.
            ["command.prompt.first", [`{${"zebra"}}`], "$.command.prompt.first[0] has a place"],
            ["command.prompt.first", ["{session}"], "$.command.prompt.first[0] has a place"],
            ["tools.register", ["x{launch}"], "$.tools.register[0] has a place"],
            ["tools.allow", ["{data_root}"], "$.tools.allow[0] has a place"],
            ["tools.name", "{server}_zebra", "$.tools.name has no place {tool}"],
            ["command.prompt.first", ["zebra"], "$.command.prompt.first has no place {prompt}"],
            ["command.prompt.next", ["{session}"], "$.command.prompt.next has no place {prompt}"],
            ["command.model.baseUrlEnv", "HOME", "$.command.model.baseUrlEnv is a variable of"],
            ["command.model.keyEnv", "PATH", "$.command.model.keyEnv is a variable of env"],
            ["command.model.keyEnv", "URL", "$.command.model.keyEnv is baseUrlEnv too"],
            ["command.versionCheck.stdout", "zebra 10.0.0.1", "$.command.versionCheck.stdout does"],
        ];
        for (const [path, value, named] of refused) {
            const message = refusal(changed(path, value));
            expect(message).toContain(named);
            expect(message).not.toContain("zebra");
        }
        expect(refusal('{"note": zebra-17}')).toBe("harness file: $ is not JSON");
    });

    it("reads the version as a program prints it, alone or behind a v", () => {
        for (const stdout of ["invented/0.0.0 (linux)", "invented v0.0.0"]) {
            const file = parseHarness(changed("command.versionCheck.stdout", stdout));
            expect(file.command?.versionCheck.stdout).toBe(stdout);
        }
    });

    it("is refused without a member that its driver or its means need, or with one of another driver", () => {
        for (const path of [
            "note",
            "version",
            "capabilities.memory_writes",
            "command",
            "command.versionCheck",
            "eidnara",
            "tools",
            "tools.register",
            "tools.allow",
        ])
            expect(refusal(changed(path))).toContain(`$.${path} is absent`);
        const plugin = { ...INVENTED, driver: "pi-rpc" };
        expect(refusal(JSON.stringify(plugin))).toContain("$.command is for the driver command");
        const { command: _, ...bare } = plugin;
        expect(refusal(JSON.stringify(bare))).toContain("$.tools.register is for the driver");
    });

    it("stands for each harness of the tree, and states what it gives of the four capabilities", () => {
        const states = (name: string) =>
            Object.entries(tracked(name).capabilities).map(([of, { state }]) => `${of} ${state}`);
        const names = ["pi", "opencode", "claude-code"];
        expect(names.map((name) => tracked(name).name)).toEqual(names);
        const all = ["tool_access", "memory_writes", "automatic_capture", "history_editing"];
        const every = all.map((of) => `${of} yes`);
        const given = ["tool_access", "memory_writes"];
        const tools = all.map((of) => `${of} ${given.includes(of) ? "yes" : "no"}`);
        expect(names.map(states)).toEqual([every, every, tools]);
    });

    it("holds the arm without the note tool for Pi alone, whose guidance names no tool", () => {
        for (const [name, added, ground] of [
            [
                "opencode",
                "eidnara_no_notes",
                "$.memory holds a means that the driver pi-rpc alone runs",
            ],
            ["pi", "eidnara_light", undefined],
        ] as const) {
            const path = resolve(import.meta.dir, `../../harnesses/${name}.json`);
            const file = JSON.parse(readFileSync(path, "utf8"));
            const given = JSON.stringify({ ...file, memory: [...file.memory, added] });
            if (ground) expect(() => parseHarness(given)).toThrow(ground);
            else expect(parseHarness(given).memory).toContain(added);
        }
    });

    it("builds the standing arm of Pi and of OpenCode, at the release that the tree pins", () => {
        const root = resolve(import.meta.dir, "../../../..");
        for (const [name, standing, keyed] of [
            ["pi", "pi-on", "pi-keyed"],
            ["opencode", "oc-on", "oc-keyed"],
        ] as const) {
            const file = tracked(name);
            expect(file.eidnara).toBe("plugin");
            const both = ["none", "keyed", "eidnara", "eidnara_off"];
            const changed = name === "pi" ? "eidnara_no_notes" : "eidnara_light";
            expect(file.memory as string[]).toEqual([...both, changed]);
            for (const [memory, arm] of [
                ["eidnara", standing],
                ["keyed", keyed],
            ] as const) {
                const { stripClosureTemperature: _, ...stated } = armSpec(arm);
                expect(armOf(file, memory, arm)).toMatchObject(stated);
            }
            for (const tool of ["lookup", "search"] as const)
                expect(fill(file.tools?.name ?? "", { server: "keyed", tool })).toBe(
                    keyedToolName(name, tool),
                );
            const pinned = join(root, lock.harnesses[name].closure.manifest_path);
            expect(file.version).toBe(JSON.parse(readFileSync(pinned, "utf8")).version);
        }
    });
});

describe("programOf", () => {
    it("finds the program that the harness's own PATH names, and refuses one that is not there", () => {
        const root = mkdtempSync(join(tmpdir(), "program-"));
        const command = (env: object, executable = "invented") =>
            ({ executable, env }) as unknown as HarnessCommand;
        try {
            for (const dir of ["own", "callers"]) {
                mkdirSync(join(root, dir));
                writeFileSync(join(root, dir, "invented"), "#!/bin/sh\n");
                chmodSync(join(root, dir, "invented"), 0o755);
            }
            const path = process.env.PATH;
            process.env.PATH = `${join(root, "callers")}:${path}`;
            try {
                const own = `${join(root, "own")}:{path}`;
                expect(programOf(command({ PATH: own }))).toBe(join(root, "own/invented"));
                expect(programOf(command({ PATH: "{path}" }))).toBe(join(root, "callers/invented"));
                expect(() => programOf(command({ PATH: "/nonexistent" }))).toThrow(
                    "invented is not",
                );
                // An arm's own directory can hold another program of the name, and none stands ahead of the arm.
                const later = "{project}/scripts:{path}";
                expect(() => programOf(command({ PATH: later }))).toThrow("invented is not");
                const behind = `${join(root, "own")}:{project}/scripts`;
                expect(programOf(command({ PATH: behind }))).toBe(join(root, "own/invented"));
            } finally {
                process.env.PATH = path;
            }
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });
});

describe("readOutput", () => {
    it("finds the last answer and session and every call in an output of a value a line", () => {
        const lines = [
            { type: "system", session_id: "one" },
            { type: "assistant", message: { content: [{ type: "text", text: "Looking." }] } },
            { type: "assistant", message: { content: [{ name: "find" }, { name: "read" }] } },
            { type: "result", result: "42", session_id: "two" },
        ].map((line) => JSON.stringify(line));
        const { answer } = tracked("claude-code").command as NonNullable<HarnessFile["command"]>;
        // A stopped process can leave half a line.
        expect(readOutput([...lines, '{"result":"4'].join("\n"), answer)).toEqual({
            answer: "42",
            session: "two",
            calls: ["find", "read"],
            isBroken: true,
        });
        // A blank line is none that is broken, and a blank id names no session.
        const blank = JSON.stringify({ session_id: " " });
        expect(readOutput(`${lines.join("\n")}\n${blank}\n\n`, answer)).toMatchObject({
            session: "two",
            isBroken: false,
        });
    });

    it("reads an output of one value on several lines, and finds nothing where it holds nothing", () => {
        const at = { lines: false, textAt: "said.text", sessionAt: "id" };
        const output = JSON.stringify({ said: [{ text: "a" }, { text: "b" }], id: 7 }, null, 2);
        const nothing = { answer: undefined, session: undefined, calls: [], isBroken: false };
        expect(readOutput(output, at)).toEqual({ ...nothing, answer: "b" });
        expect(readOutput("null", at)).toEqual(nothing);
        // What each object has from its kind, and what a text or a list holds by a number, is nothing of the output.
        for (const [value, textAt] of [
            [{}, "constructor.name"],
            ["none", "0"],
            [[["none"]], "0"],
        ] as const)
            expect(readOutput(JSON.stringify(value), { ...at, textAt })).toEqual(nothing);
        const own = JSON.stringify({ constructor: { name: "said" } });
        expect(readOutput(own, { ...at, textAt: "constructor.name" }).answer).toBe("said");
    });
});

describe("a run's inputs", () => {
    it("take a deadline up to what an arm's timers hold", () => {
        // A timer over 2^31 - 1 ms fires at once.
        const [timer, longest] = [2_147_483_647, 1_073_561_823];
        expect(parseInputs(JSON.stringify(inventedInputs(longest))).time.task_deadline_ms).toBe(
            longest,
        );
        expect(longestWaitMs(longest)).toBeLessThanOrEqual(timer);
        expect(longestWaitMs(longest + 1)).toBeGreaterThan(timer);
    });

    it("take a pause up to the longest sleep, and refuse a longer one by its name", () => {
        for (const name of ["pace_ms", "session_gap_ms"] as const) {
            const given = (ms: number) => {
                const inputs = inventedInputs(120_000);
                return JSON.stringify({ ...inputs, time: { ...inputs.time, [name]: ms } });
            };
            expect(parseInputs(given(2_147_483_647)).time[name]).toBe(2_147_483_647);
            expect(() => parseInputs(given(2_147_483_648))).toThrow(`time.${name} is over`);
        }
    });
});
