import { describe, expect, spyOn, test } from "bun:test";
import {
    copyFileSync,
    mkdirSync,
    mkdtempSync,
    realpathSync,
    rmSync,
    symlinkSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { checkPlatform } from "@eidnara/opencode/shared/host-lifecycle/bootstrap";
import * as adapters from "../adapters";
import { getAdapter } from "../adapters";
import { dispatchCli } from "../dispatch";
import * as harnessSelect from "../lib/harness-select";
import * as prompts from "../lib/prompts";
import type { DaemonStorageObservation } from "./daemon";
import { runDoctor } from "./doctor";
import * as openCodeDoctor from "./doctor-opencode";
import * as piDoctor from "./doctor-pi";

describe("eidnara doctor", () => {
    test("one daemon observation serves every selected harness under --force", async () => {
        let reads = 0;
        const failing = {
            state: "running",
            checks: [
                {
                    id: "readiness.storage",
                    status: "fail",
                    reason: "storage_unavailable",
                    remediation: "inspect_storage",
                },
            ],
        };
        const received: Array<DaemonStorageObservation | undefined> = [];
        const harness = async (options: { daemonStorage?: DaemonStorageObservation }) => {
            received.push(options.daemonStorage);
            const storage = await options.daemonStorage?.();
            return storage?.status === "fail" ? 1 : 0;
        };
        const spies = [
            spyOn(harnessSelect, "resolveAdaptersForCommand").mockResolvedValue([
                getAdapter("opencode"),
                getAdapter("pi"),
            ]),
            spyOn(openCodeDoctor, "runDoctor").mockImplementation(harness),
            spyOn(piDoctor, "runDoctor").mockImplementation(harness),
            spyOn(prompts.log, "step").mockImplementation(() => undefined),
        ];
        try {
            const code = await runDoctor({
                force: true,
                daemonDoctor: async () => {
                    reads += 1;
                    return failing as never;
                },
            });

            expect(code).toBe(1);
            expect(reads).toBe(1);
            expect(received).toHaveLength(2);
            expect(new Set(received).size).toBe(1);
        } finally {
            for (const spy of spies) spy.mockRestore();
        }
    });

    test("a harness Eidnara does not know ends the command with the names it knows", async () => {
        await expect(runDoctor({ argv: ["--harness", "omp"] })).rejects.toThrow(
            "Invalid --harness value: omp (expected opencode or pi)",
        );
    });

    test.each([
        ["both harnesses", ["opencode", "pi"], undefined],
        // A repair writes into the settings of a harness that nobody named.
        [
            "both harnesses under --force",
            ["opencode", "pi"],
            "OpenCode and Pi are both installed, and with no terminal nobody can say which one to diagnose. " +
                "Nothing was done. Name it with --harness opencode or --harness pi.",
        ],
        [
            "no harness",
            [],
            "No supported harness was detected on PATH (opencode, pi), and with no terminal nobody can say which one to diagnose. " +
                "Nothing was done. Name it with --harness opencode or --harness pi. " +
                "A harness with tool access alone needs neither: `eidnara daemon status` says whether the daemon runs, " +
                "and the README's section \"The gateway's tool mode\" gives the launch.",
        ],
        ["one harness", ["pi"], undefined],
    ] as const)("with no terminal and %s it checks each one there is, or fails and says how to name one", async (name, kinds, said) => {
        const args = name.endsWith("--force") ? ["--force"] : [];
        const terminal = Object.getOwnPropertyDescriptor(process.stdin, "isTTY");
        Object.defineProperty(process.stdin, "isTTY", { value: undefined, configurable: true });
        const asked = [
            spyOn(prompts, "selectMany").mockResolvedValue([]),
            spyOn(prompts, "selectOne").mockResolvedValue("pi"),
        ];
        const checked = spyOn(piDoctor, "runDoctor").mockResolvedValue(1);
        const checkedToo = spyOn(openCodeDoctor, "runDoctor").mockResolvedValue(0);
        const quiet = [
            spyOn(adapters, "getInstalledAdapters").mockReturnValue(kinds.map(getAdapter)),
            spyOn(prompts.log, "info").mockImplementation(() => undefined),
            spyOn(prompts.log, "warn").mockImplementation(() => undefined),
            spyOn(prompts.log, "step").mockImplementation(() => undefined),
        ];
        try {
            const outcome = await dispatchCli(["doctor", ...args]).catch(
                (error: Error) => error.message,
            );
            expect(outcome).toBe(said ?? 1);
            expect(checked).toHaveBeenCalledTimes(said === undefined ? 1 : 0);
            expect(checkedToo).toHaveBeenCalledTimes(
                said === undefined && kinds.length === 2 ? 1 : 0,
            );
            for (const question of asked) expect(question).not.toHaveBeenCalled();
        } finally {
            for (const spy of [...asked, checked, checkedToo, ...quiet]) spy.mockRestore();
            if (terminal === undefined) Reflect.deleteProperty(process.stdin, "isTTY");
            else Object.defineProperty(process.stdin, "isTTY", terminal);
        }
    });

    // Rejects a status of one doctor alone or of the number of harnesses, and a choice that is not told.
    test.each([
        [0, 0, 0],
        [1, 0, 1],
        [0, 1, 1],
    ])("with no terminal it says that it takes both harnesses, and %i and %i of their doctors end it with %i", async (openCode, pi, status) => {
        const terminal = Object.getOwnPropertyDescriptor(process.stdin, "isTTY");
        Object.defineProperty(process.stdin, "isTTY", { value: undefined, configurable: true });
        const said = spyOn(prompts.log, "info").mockImplementation(() => undefined);
        const spies = [
            spyOn(openCodeDoctor, "runDoctor").mockResolvedValue(openCode),
            spyOn(piDoctor, "runDoctor").mockResolvedValue(pi),
            spyOn(adapters, "getInstalledAdapters").mockReturnValue(
                (["opencode", "pi"] as const).map(getAdapter),
            ),
            spyOn(prompts.log, "step").mockImplementation(() => undefined),
        ];
        try {
            expect(await dispatchCli(["doctor"])).toBe(status);
            expect(said.mock.calls).toEqual([[expect.stringContaining("OpenCode and Pi")]]);
        } finally {
            for (const spy of [said, ...spies]) spy.mockRestore();
            if (terminal === undefined) Reflect.deleteProperty(process.stdin, "isTTY");
            else Object.defineProperty(process.stdin, "isTTY", terminal);
        }
    });

    // Rejects a refusal under --force that holds in a terminal too.
    test("in a terminal a repair asks which harnesses it is for", async () => {
        const terminal = Object.getOwnPropertyDescriptor(process.stdin, "isTTY");
        Object.defineProperty(process.stdin, "isTTY", { value: true, configurable: true });
        const asked = spyOn(prompts, "selectMany").mockResolvedValue(["pi"]);
        const repaired = spyOn(piDoctor, "runDoctor").mockResolvedValue(0);
        const quiet = [
            spyOn(adapters, "getInstalledAdapters").mockReturnValue(
                (["opencode", "pi"] as const).map(getAdapter),
            ),
            spyOn(prompts.log, "step").mockImplementation(() => undefined),
        ];
        try {
            expect(await runDoctor({ force: true })).toBe(0);
            expect(asked).toHaveBeenCalledTimes(1);
            expect(repaired.mock.calls).toEqual([[expect.objectContaining({ force: true })]]);
        } finally {
            for (const spy of [asked, repaired, ...quiet]) spy.mockRestore();
            if (terminal === undefined) Reflect.deleteProperty(process.stdin, "isTTY");
            else Object.defineProperty(process.stdin, "isTTY", terminal);
        }
    });

    test("with no terminal a report fails ahead of its first question, though its harness is named", async () => {
        const terminal = Object.getOwnPropertyDescriptor(process.stdin, "isTTY");
        Object.defineProperty(process.stdin, "isTTY", { value: undefined, configurable: true });
        const reported = spyOn(piDoctor, "runDoctor").mockResolvedValue(0);
        try {
            const report = runDoctor({ argv: ["--harness", "pi", "--issue"], issue: true });
            await expect(report).rejects.toThrow("Nothing was written.");
            expect(reported).not.toHaveBeenCalled();
        } finally {
            reported.mockRestore();
            if (terminal === undefined) Reflect.deleteProperty(process.stdin, "isTTY");
            else Object.defineProperty(process.stdin, "isTTY", terminal);
        }
    });

    test.skipIf(!checkPlatform().ok)(
        "the version line of an installed command states its own payload's launcher digest",
        () => {
            const root = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-build-")));
            try {
                const source = join(import.meta.dir, "..", "..");
                const modules = join(root, "install", "node_modules");
                const cli = join(modules, "@eidnara", "cli");
                const host = join(modules, "@eidnara", "host-linux-x64-gnu");
                const launcher = "payload/bin/eidnara-host";
                const entry = join(cli, "dist", "index.js");
                const external = ["@eidnara/shm-native", "jsonc-parser"];
                const native = Bun.spawnSync({
                    cmd: [process.execPath, "run", "build:js"],
                    cwd: join(source, "..", "shm-native"),
                });
                expect(native.exitCode).toBe(0);
                const built = Bun.spawnSync({
                    cmd: [
                        ...[process.execPath, "build", "src/index.ts", "--target", "node"],
                        ...[
                            "--outfile",
                            entry,
                            ...external.flatMap((name) => ["--external", name]),
                        ],
                    ],
                    cwd: source,
                });
                expect(built.exitCode).toBe(0);
                for (const name of external)
                    symlinkSync(
                        dirname(Bun.resolveSync(`${name}/package.json`, source)),
                        join(modules, name),
                    );
                copyFileSync(join(source, "package.json"), join(cli, "package.json"));
                mkdirSync(join(host, "payload", "bin"), { recursive: true });
                const identity = { name: "@eidnara/host-linux-x64-gnu", version: "0.1.0" };
                writeFileSync(join(host, "package.json"), JSON.stringify(identity));
                writeFileSync(join(host, launcher), "a launcher\n", { mode: 0o755 });
                // A payload holds more than its launcher, and the manifest lists a file on each side of it.
                const text = { size: 7, mode: "644", type: "file" };
                const ahead = { ...text, path: "payload/LICENSE", sha256: "c".repeat(64) };
                const behind = { ...text, path: "payload/notice", sha256: "d".repeat(64) };
                for (const { path } of [ahead, behind])
                    writeFileSync(join(host, path), "a text\n", { mode: 0o644 });
                const manifest = (sha256: string) => ({
                    schema: "eidnara.payload-manifest/v1",
                    release: { id: "eidnara-host-release", version: "0.1.0" },
                    release_contract_sha256: "1".repeat(64),
                    production_inputs_lock_sha256: "2".repeat(64),
                    mode: "production",
                    package: { ...identity, target: "linux-x64-gnu" },
                    platform_floor: { glibc: "2.34" },
                    local_embeddings: "qualified",
                    launcher,
                    files: [
                        ahead,
                        { path: launcher, type: "file", size: 11, mode: "755", sha256 },
                        behind,
                    ],
                });
                // The doctor for OpenCode tells its version only where it finds an OpenCode.
                const openCode = join(root, "opencode");
                writeFileSync(openCode, "#!/bin/sh\necho 1.15.0\n", { mode: 0o755 });
                const node = Bun.which("node") ?? "";
                const run = (...args: string[]) =>
                    Bun.spawnSync({
                        cmd: [node, entry, ...args],
                        cwd: root,
                        env: {
                            PATH: root,
                            HOME: root,
                            XDG_DATA_HOME: join(root, "data"),
                            TMPDIR: root,
                        },
                    });
                const lines = () =>
                    ["opencode", "pi"].map((harness) => {
                        const { stdout, stderr } = run("doctor", "--harness", harness);
                        const said = /Eidnara (?:for Pi )?CLI .*/.exec(stdout.toString())?.[0];
                        return said ?? stderr.toString();
                    });

                for (const digest of ["a".repeat(64), "b".repeat(64)]) {
                    writeFileSync(
                        join(host, "payload-manifest.json"),
                        JSON.stringify(manifest(digest)),
                    );
                    expect(lines()).toEqual([
                        `Eidnara CLI v0.1.0 (eidnara-host SHA-256 ${digest})`,
                        `Eidnara for Pi CLI v0.1.0 (eidnara-host SHA-256 ${digest})`,
                    ]);
                }
                // `eidnara --version` keeps its one line beside a payload that the doctor names.
                expect(run("--version").stdout.toString()).toBe("0.1.0\n");
                const own = join(cli, "package.json");
                writeFileSync(own, JSON.stringify({ name: "@eidnara/cli", type: "module" }));
                expect(lines()[1]).toBe(
                    `Eidnara for Pi CLI version unknown (eidnara-host SHA-256 ${"b".repeat(64)})`,
                );
                copyFileSync(join(source, "package.json"), own);
                const alone = ["Eidnara CLI v0.1.0", "Eidnara for Pi CLI v0.1.0"];
                writeFileSync(join(host, launcher), "of another size\n");
                expect(lines()).toEqual(alone);
                rmSync(host, { recursive: true });
                expect(lines()).toEqual(alone);
            } finally {
                rmSync(root, { recursive: true, force: true });
            }
        },
        30_000,
    );
});
