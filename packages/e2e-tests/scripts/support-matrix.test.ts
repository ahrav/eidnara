import { describe, expect, it, setDefaultTimeout } from "bun:test";
import { spawnSync } from "node:child_process";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { EidnaraConfigSchema } from "@eidnara/opencode/config/schema/eidnara";
import { readHarness } from "../src/ab-eval/harness-file";
import { capabilityCells, HARNESS_DIR } from "./support-matrix";

// The spawn below took 3.7 s under host load (0.07 s idle), near bun's 5 s; its own limit is 60 s.
setDefaultTimeout(90_000);

/** The first word of each harness's row in the README's table, by the name of its file. */
const ROWS: Record<string, string> = {
    "claude-code.json": "Claude Code",
    "opencode.json": "OpenCode",
    "pi.json": "Pi",
};

describe("the README's table of supported harnesses", () => {
    const readme = readFileSync(join(import.meta.dir, "../../../README.md"), "utf8").split("\n");
    const head = readme.findIndex((line) =>
        /^\| Harness \| Package \| Tool access .*\| Memory writes .*\| Automatic capture \| History editing \|$/.test(
            line,
        ),
    );
    const end = readme.indexOf("", head);
    const rows = readme.slice(head + 2, end).map((line) => line.slice(2, -2).split(" | "));

    it("has one row for each tracked harness file, and no other one", () => {
        expect(readdirSync(HARNESS_DIR).sort()).toEqual(Object.keys(ROWS));
        // A row of no file stands in the list by its own first cell.
        const named = rows.map(
            ([harness]) =>
                Object.values(ROWS).find((name) => harness?.startsWith(`${name} `)) ?? harness,
        );
        expect(named.sort()).toEqual(Object.values(ROWS).sort());
    });

    it("is what the generator prints as a command, a line a file", () => {
        const script = join(import.meta.dir, "support-matrix.ts");
        const { status, stdout } = spawnSync(process.execPath, [script], {
            encoding: "utf8",
            timeout: 60_000,
        });
        expect(status).toBe(0);
        const printed = Object.entries(ROWS).map(([file, name]) => {
            const row = rows.find(([harness]) => harness?.startsWith(`${name} `)) ?? [];
            return `${file}: | ${row.slice(2).join(" | ")} |`;
        });
        expect(stdout.trimEnd().split("\n")).toEqual(printed);
    });

    it.each(
        Object.entries(ROWS),
    )("states the four capabilities of %s as its file does", (file, name) => {
        const row = rows.find(([harness]) => harness?.startsWith(`${name} `)) ?? [];
        const { capabilities } = readHarness(join(HARNESS_DIR, file));
        const cells = row.slice(2);
        expect(cells).toEqual(capabilityCells({ capabilities }));
        const { tool_access, memory_writes, automatic_capture, history_editing } = capabilities;
        const stated = [tool_access, memory_writes, automatic_capture, history_editing];
        expect(cells.map((cell) => cell.split(/[:;]/)[0])).toEqual(stated.map((of) => of.state));
        for (const [i, { reason = "", default: member }] of stated.entries()) {
            expect(cells[i]).toContain(reason);
            expect(cells[i]?.includes(" by default (")).toBe(member !== undefined);
        }
    });

    it("names no switch as on that the configuration schema has off", () => {
        // A file that leaves the whole section out, and one that names the section and leaves the member out: the
        // schema states a default for each, and the table's word holds for both.
        const files = [{}, { memory: {}, compaction: {} }];
        const schemas = files.map((file): Record<string, boolean | undefined> => {
            const { memory, compaction } = EidnaraConfigSchema.parse(file);
            return {
                "memory.auto_capture": memory?.auto_capture,
                "compaction.enabled": compaction?.enabled,
            };
        });
        const named = rows.join().matchAll(/; (on|off) by default \(`([\w.]+)`\)/g);
        const defaults = [...named].map(([, word, member = ""]) => [member, word === "on"]);
        expect(defaults).toHaveLength(4);
        for (const [member, isOn] of defaults)
            for (const schema of schemas) expect(schema[String(member)]).toBe(isOn as boolean);
    });
});

describe("a harness's cells", () => {
    const yes = { state: "yes" as const };
    const cellsOf = (member: string) =>
        capabilityCells({
            capabilities: {
                tool_access: yes,
                memory_writes: { state: "waits", reason: "it is invented" },
                automatic_capture: { ...yes, default: "memory.auto_capture" },
                history_editing: { state: "no", reason: "it is invented", default: member },
            },
        });

    it("read the state, the reason and the default that the schema gives", () => {
        expect(cellsOf("source_capture.enabled")).toEqual([
            "yes",
            "waits: it is invented",
            "yes; on by default (`memory.auto_capture`)",
            "no: it is invented; off by default (`source_capture.enabled`)",
        ]);
    });

    it.each([
        "memory.invented",
        "invented.enabled",
        "memory",
    ])("refuse %s, which is no switch of the schema", (member) => {
        expect(() => cellsOf(member)).toThrow(member);
    });
});
