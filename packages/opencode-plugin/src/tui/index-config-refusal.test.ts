import { afterEach, beforeEach, describe, expect, mock, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import plugin from "./index.tsx";

describe("TUI entry with a config file that holds an unknown key", () => {
    let directory: string;
    let configHome: string;
    let savedConfigHome: string | undefined;

    beforeEach(() => {
        directory = mkdtempSync(join(tmpdir(), "eidnara-tui-refusal-project-"));
        configHome = mkdtempSync(join(tmpdir(), "eidnara-tui-refusal-config-"));
        savedConfigHome = process.env.XDG_CONFIG_HOME;
        process.env.XDG_CONFIG_HOME = configHome;
    });

    afterEach(() => {
        if (savedConfigHome === undefined) delete process.env.XDG_CONFIG_HOME;
        else process.env.XDG_CONFIG_HOME = savedConfigHome;
        for (const dir of [directory, configHome]) rmSync(dir, { recursive: true, force: true });
    });

    test("shows one escaped warning toast and stops before RPC, slots, and commands", async () => {
        const key = "x\u001b[2J\n\u009b\u202e";
        const configPath = join(directory, ".eidnara", "eidnara.jsonc");
        mkdirSync(join(directory, ".eidnara"), { recursive: true });
        writeFileSync(configPath, JSON.stringify({ [key]: 1 }));
        const toast = mock((_input: { message: string; variant: string; duration: number }) => {});
        const accessed: string[] = [];
        const api = new Proxy(
            { state: { path: { directory } }, ui: { toast } },
            {
                get(target, property, receiver) {
                    accessed.push(String(property));
                    return Reflect.get(target, property, receiver);
                },
            },
        );

        await plugin.tui(api as never, undefined, undefined as never);

        expect(toast.mock.calls).toEqual([
            [
                {
                    message:
                        'Eidnara is off: Unknown Eidnara configuration key "x\\u001b[2J\\n\\u009b\\u202e" ' +
                        `in ${configPath}. Remove or rename the key, or update Eidnara to a version ` +
                        "that recognizes it. Restart OpenCode after fixing the file.",
                    variant: "warning",
                    duration: 5000,
                },
            ],
        ]);
        expect(toast.mock.calls[0]?.[0].message).not.toMatch(/[\p{Cc}\p{Cf}\p{Zl}\p{Zp}]/u);
        expect(accessed).toEqual(["state", "ui"]);
    });
});
