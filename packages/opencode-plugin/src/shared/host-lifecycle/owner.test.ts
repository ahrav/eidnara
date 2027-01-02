import { afterEach, describe, expect, spyOn, test } from "bun:test";
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import * as fs from "node:fs";
import {
    chmodSync,
    closeSync,
    existsSync,
    mkdirSync,
    mkdtempSync,
    readdirSync,
    realpathSync,
    rmSync,
    symlinkSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, isAbsolute, join, sep } from "node:path";
import { pathToFileURL } from "node:url";
import hostRelease from "../../../../../release/host-release.json";
import { createLazyManagedDemandStart } from "../../hooks/context/module-transport";
import { leaveLink, linkedSentence } from "../../testing/linked-directory";
import { UPDATED_SENTENCE } from "../../testing/updated-package";
import { log } from "../logger";
import { BootstrapError, checkPlatform } from "./bootstrap";
import { createManagedLifecyclePolicy, payloadRefusal } from "./managed-policy";
import * as nativeLauncher from "./native-launcher";
import { prepareManagedLaunchTarget, resolveVerifiedPayload } from "./owner";
import { type AdmissionIo, resolveLifecycleDataRoot } from "./paths";
import { setSessionOutdated, unconfirmedDaemon } from "./unconfirmed-daemon";

const roots: string[] = [];

function tempRoot(): string {
    const root = realpathSync(mkdtempSync(join(tmpdir(), "eo-")));
    roots.push(root);
    return root;
}

afterEach(() => {
    for (const root of roots.splice(0)) rmSync(root, { recursive: true, force: true });
});

function sha256(bytes: Buffer | string): string {
    return createHash("sha256").update(bytes).digest("hex");
}

interface Fixture {
    root: string;
    dataRoot: string;
    parentRoot: string;
    packageDir: string;
    manifestPath: string;
    manifest: Record<string, unknown>;
    manifestText: string;
    launcherDigest: string;
    manifestDigest: string;
}

function writeManifest(f: Pick<Fixture, "manifestPath">, manifest: unknown): string {
    const text = `${JSON.stringify(manifest, null, 2)}\n`;
    writeFileSync(f.manifestPath, text);
    return text;
}

function fixture(): Fixture {
    const root = tempRoot();
    const dataRoot = join(root, "data");
    const parentRoot = join(root, "parent");
    const packageDir = join(parentRoot, "node_modules", "@eidnara", "host-linux-x64-gnu");
    const launcher = Buffer.from("\x7fELF qualified launcher\n");
    const model = Buffer.from("qualified model bytes\n");
    const launcherDigest = sha256(launcher);
    const manifest = {
        schema: "eidnara.payload-manifest/v1",
        release: { id: "eidnara-host-release", version: "0.1.0" },
        release_contract_sha256: "1".repeat(64),
        production_inputs_lock_sha256: "2".repeat(64),
        mode: "production",
        package: {
            name: "@eidnara/host-linux-x64-gnu",
            version: "0.1.0",
            target: "linux-x64-gnu",
        },
        platform_floor: { glibc: "2.34" },
        local_embeddings: "qualified",
        launcher: "payload/bin/eidnara-host",
        files: [
            {
                path: "payload/bin/eidnara-host",
                type: "file",
                size: launcher.length,
                mode: "755",
                sha256: launcherDigest,
            },
            {
                path: "payload/model/model.onnx",
                type: "file",
                size: model.length,
                mode: "644",
                sha256: sha256(model),
            },
        ],
    };
    mkdirSync(join(packageDir, "payload", "bin"), { recursive: true, mode: 0o700 });
    mkdirSync(join(packageDir, "payload", "model"), { recursive: true, mode: 0o700 });
    writeFileSync(
        join(packageDir, "package.json"),
        JSON.stringify({
            name: "@eidnara/host-linux-x64-gnu",
            version: "0.1.0",
        }),
    );
    writeFileSync(join(packageDir, "payload", "bin", "eidnara-host"), launcher, {
        mode: 0o755,
    });
    writeFileSync(join(packageDir, "payload", "model", "model.onnx"), model, {
        mode: 0o644,
    });
    const manifestPath = join(packageDir, "payload-manifest.json");
    const manifestText = writeManifest({ manifestPath }, manifest);
    return {
        root,
        dataRoot,
        parentRoot,
        packageDir,
        manifestPath,
        manifest,
        manifestText,
        launcherDigest,
        manifestDigest: sha256(manifestText.slice(0, -1)),
    };
}

function prepare(f: Fixture, allowStaging: boolean, parentRoot = f.parentRoot) {
    return prepareManagedLaunchTarget({
        dataRoot: f.dataRoot,
        declaringParentRoot: parentRoot,
        target: "linux-x64-gnu",
        allowStaging,
    });
}

function managedPolicy(
    f: Fixture,
    dataRoot: string,
    mode: "mutating" | "observational" = "mutating",
    admissionIo: AdmissionIo = { platform: "linux", readMounts: () => "/dev/root / ext4 rw 0 0\n" },
) {
    return createManagedLifecyclePolicy({
        mode,
        declaringModuleUrl: import.meta.url,
        parentPackageName: "@eidnara/cli",
        explicitExternalRoot: f.parentRoot,
        env: { XDG_DATA_HOME: dataRoot },
        platformReaders: {
            platform: "linux",
            arch: "x64",
            kernelRelease: () => "6.8.0",
            glibcVersion: () => "2.39",
            procSelfFdUsable: () => true,
        },
        admissionIo,
    });
}

function addPayloadFile(
    f: Pick<Fixture, "packageDir">,
    relPath: string,
    text: string,
): Record<string, unknown> {
    const bytes = Buffer.from(text);
    writeFileSync(join(f.packageDir, relPath), bytes, { mode: 0o644 });
    return { path: relPath, type: "file", size: bytes.length, mode: "644", sha256: sha256(bytes) };
}

describe("managed lifecycle owner", () => {
    for (const fault of [
        "unsafe ancestor",
        "metadata I/O failure",
        "a non-directory ancestor",
    ] as const) {
        test.skipIf(!checkPlatform().ok)(
            `the same lazy starter recovers from ${fault}`,
            async () => {
                const f = fixture();
                const blocker = join(f.root, "holder");
                const alias = join(f.root, "linked");
                if (fault === "a non-directory ancestor") {
                    writeFileSync(blocker, "original file");
                    symlinkSync(blocker, alias);
                    f.dataRoot = join(blocker, "data");
                    expect(resolveLifecycleDataRoot({ XDG_DATA_HOME: f.dataRoot })).toEqual({
                        ok: true,
                        root: f.dataRoot,
                    });
                    expect(
                        resolveLifecycleDataRoot({ XDG_DATA_HOME: join(alias, "data") }).ok,
                    ).toBe(false);
                } else {
                    mkdirSync(f.dataRoot, { mode: 0o700 });
                }
                writeFileSync(
                    join(f.parentRoot, "package.json"),
                    JSON.stringify({ name: "@eidnara/opencode" }),
                );
                const saved = process.env.XDG_DATA_HOME;
                process.env.XDG_DATA_HOME = f.dataRoot;
                if (fault === "unsafe ancestor") chmodSync(f.root, 0o777);
                // A sync that still runs needs the descriptor that this test closes.
                const sync = spyOn(fs, "fsync").mockImplementation(((
                    _fd: number,
                    answer: (error: null) => void,
                ) => answer(null)) as typeof fs.fsync);
                let failedReads = 0;
                const lstat = fs.lstatSync;
                const lookup = spyOn(fs, "lstatSync").mockImplementation((file, options) => {
                    if (
                        fault === "metadata I/O failure" &&
                        file === f.dataRoot &&
                        failedReads === 0
                    ) {
                        failedReads += 1;
                        throw Object.assign(new Error("one failed metadata lookup"), {
                            code: "EIO",
                        });
                    }
                    return lstat(file, options);
                });
                const launched = spyOn(nativeLauncher, "runNativeLifecycle").mockRejectedValue(
                    new Error("launch observed"),
                );
                try {
                    const start = createLazyManagedDemandStart({
                        declaringModuleUrl: pathToFileURL(join(f.parentRoot, "main.js")).href,
                        parentPackageName: "@eidnara/opencode",
                    });
                    const demand = {
                        origin: "managed-default",
                        capability: "context",
                        startupEnvelope: { schema: 2 },
                    } as const;
                    expect(await start(demand)).toMatchObject({
                        ok: false,
                        reason: "data_dir_insecure",
                    });
                    expect(failedReads).toBe(fault === "metadata I/O failure" ? 1 : 0);
                    expect(launched).not.toHaveBeenCalled();
                    if (fault === "a non-directory ancestor") {
                        expect(fs.readFileSync(blocker, "utf8")).toBe("original file");
                        fs.unlinkSync(blocker);
                        mkdirSync(blocker, { mode: 0o700 });
                        expect(
                            resolveLifecycleDataRoot({ XDG_DATA_HOME: join(alias, "data") }).ok,
                        ).toBe(false);
                    } else {
                        expect(readdirSync(f.dataRoot)).toEqual([]);
                    }
                    chmodSync(f.root, 0o700);
                    await start(demand);
                    expect(launched).toHaveBeenCalledTimes(1);
                    const [target, args] = launched.mock.calls[0] ?? [];
                    expect(target).toMatchObject({ kind: "retained-fd", payloadDir: f.packageDir });
                    expect(args).toMatchObject({ command: "start", dataRoot: f.dataRoot });
                    expect(readdirSync(f.dataRoot)).toEqual(["eidnara"]);
                    await start(demand);
                    expect(launched.mock.calls[1]?.[0]).toBe(target);
                } finally {
                    const fds = new Set(
                        launched.mock.calls.flatMap(([target]) =>
                            target.kind === "retained-fd" ? [target.fd] : [],
                        ),
                    );
                    for (const spy of [launched, lookup, sync]) spy.mockRestore();
                    for (const fd of fds) closeSync(fd);
                    if (saved === undefined) delete process.env.XDG_DATA_HOME;
                    else process.env.XDG_DATA_HOME = saved;
                }
            },
        );
    }

    test.skipIf(!checkPlatform().ok).each([true, false])(
        "a process keeps the digest of its first start, with its package updated: %s",
        async (isUpdated) => {
            const f = fixture();
            mkdirSync(f.dataRoot, { mode: 0o700 });
            const parent = JSON.stringify({ name: "@eidnara/opencode" });
            writeFileSync(join(f.parentRoot, "package.json"), parent);
            const saved = process.env.XDG_DATA_HOME;
            process.env.XDG_DATA_HOME = f.dataRoot;
            const launched = spyOn(nativeLauncher, "runNativeLifecycle");
            launched.mockRejectedValueOnce(new Error("launch observed"));
            try {
                const start = createLazyManagedDemandStart({
                    declaringModuleUrl: pathToFileURL(join(f.parentRoot, "main.js")).href,
                    parentPackageName: "@eidnara/opencode",
                });
                const demand = { origin: "managed-default", capability: "context" } as const;
                await start(demand);
                const release = { id: "eidnara-host-release", version: "0.2.0" };
                if (isUpdated) writeManifest(f, { ...f.manifest, release });
                const refused = { ok: false, state: "stopped", reason: "native_payload_invalid" };
                const answer = { ...refused, command: "start", effects: null, checks: [] };
                launched.mockResolvedValue(answer as never);
                expect(await start(demand)).toMatchObject(refused);
                expect(launched).toHaveBeenCalledTimes(2);
                const said = unconfirmedDaemon("stopped", "native_payload_invalid");
                expect(said).toBe(isUpdated ? UPDATED_SENTENCE : undefined);
            } finally {
                setSessionOutdated(false);
                const [target] = launched.mock.calls[0] ?? [];
                launched.mockRestore();
                if (target?.kind === "retained-fd") closeSync(target.fd);
                if (saved === undefined) delete process.env.XDG_DATA_HOME;
                else process.env.XDG_DATA_HOME = saved;
            }
        },
    );

    describe.skipIf(!checkPlatform().ok)("the launcher's sync", () => {
        const eio = new Error("EIO: i/o error, fsync '/a/path'");
        const said =
            "[managed-start] the disk refused the launcher's copy (EIO: i/o error); the next start copies it";

        /** Harnesses of one process over one data root. Each sync waits for its answer, and no launcher is run. */
        async function harnesses(
            look: (made: {
                /** A harness with a policy of its own. Each call is one start and gives what was launched for it. */
                harness: () => () => Promise<{ fd: number } | undefined>;
                answers: ((error: Error | null) => void)[];
                lines: () => unknown[];
                place: string;
                whole: Buffer;
                /** The mode of each launcher that this process holds open. */
                held: () => number[];
            }) => Promise<void>,
        ): Promise<void> {
            const f = fixture();
            mkdirSync(f.dataRoot, { mode: 0o700 });
            writeFileSync(
                join(f.parentRoot, "package.json"),
                JSON.stringify({ name: "@eidnara/opencode" }),
            );
            const saved = process.env.XDG_DATA_HOME;
            process.env.XDG_DATA_HOME = f.dataRoot;
            const answers: ((error: Error | null) => void)[] = [];
            const launched = spyOn(nativeLauncher, "runNativeLifecycle").mockRejectedValue(
                new Error("launch observed"),
            );
            const warned = spyOn(log, "warn").mockImplementation(() => undefined);
            const sync = spyOn(fs, "fsync").mockImplementation(
                ((_fd: number, answer: (error: Error | null) => void) =>
                    void answers.push(answer)) as typeof fs.fsync,
            );
            const place = join(f.dataRoot, "eidnara", "host-bootstrap", "0.1.0", f.launcherDigest);
            const open = () =>
                readdirSync("/proc/self/fd").flatMap((name) => {
                    const fd = Number(name);
                    try {
                        const at = fs.readlinkSync(`/proc/self/fd/${name}`);
                        return at.replace(" (deleted)", "") === place ? [fd] : [];
                    } catch {
                        return [];
                    }
                });
            try {
                await look({
                    harness: () => {
                        const start = createLazyManagedDemandStart({
                            declaringModuleUrl: pathToFileURL(join(f.parentRoot, "main.js")).href,
                            parentPackageName: "@eidnara/opencode",
                        });
                        return async () => {
                            launched.mockClear();
                            await start({
                                origin: "managed-default",
                                capability: "context",
                                startupEnvelope: { schema: 2 },
                            });
                            return launched.mock.calls[0]?.[0] as { fd: number } | undefined;
                        };
                    },
                    answers,
                    lines: () => {
                        const said = warned.mock.calls.flat();
                        return said.filter((line) => line.includes("the launcher's copy"));
                    },
                    place,
                    whole: fs.readFileSync(join(f.packageDir, "payload", "bin", "eidnara-host")),
                    held: () => open().map((fd) => fs.fstatSync(fd).mode & 0o777),
                });
            } finally {
                // A launcher that was let go of is closed by its answer, and the rest here. A second answer does nothing.
                for (const answer of answers) answer(null);
                for (const spy of [launched, warned, sync]) spy.mockRestore();
                for (const fd of open()) closeSync(fd);
                if (saved === undefined) delete process.env.XDG_DATA_HOME;
                else process.env.XDG_DATA_HOME = saved;
            }
        }

        test("no start waits for it, and behind a refused one each holder starts from a new copy", () =>
            harnesses(async ({ harness, answers, lines, place, whole, held }) => {
                const first = harness();
                const kept = await first();
                expect(kept).toBeDefined();
                expect(await first()).toBe(kept);
                // Whoever finds the launcher there runs it without a sync of its own.
                const [second, third] = [harness(), harness()];
                expect(await second()).toBeDefined();
                expect(await third()).toBeDefined();
                expect(answers).toHaveLength(1);
                expect(lines()).toEqual([]);
                answers[0]?.(eio);
                expect(lines()).toEqual([said]);
                expect(held()).toEqual([0o400, 0o400, 0o400]);

                // The second one asked for no sync. It asks the file, and its next start copies the launcher anew.
                const again = await second();
                expect(again).toBeDefined();
                expect(fs.readFileSync(place).equals(whole)).toBe(true);
                expect(answers).toHaveLength(2);
                expect(await first()).toBeDefined();
                expect(await third()).toBeDefined();
                expect(held()).toEqual([0o500, 0o500, 0o500]);
                expect(await second()).toBe(again);
                expect(answers).toHaveLength(2);

                // Another process learns that the disk refused this one. The second harness lets go of it while its own
                // sync still runs, so its number stays taken until the answer.
                chmodSync(place, 0o400);
                expect(await second()).toBeDefined();
                expect(answers).toHaveLength(3);
                expect(held().sort()).toEqual([0o400, 0o400, 0o400, 0o500]);
                answers[1]?.(null);
                expect(held().sort()).toEqual([0o400, 0o400, 0o500]);
                expect(lines()).toEqual([said]);
            }));

        test("a disk that takes no mode either closes the directory for every holder in the process", () =>
            harnesses(async ({ harness, answers, lines, place, held }) => {
                const [first, second] = [harness(), harness()];
                await first();
                await second();
                const marks = spyOn(fs, "fchmodSync").mockImplementation(() => {
                    throw new Error("EROFS: read-only file system, fchmod");
                });
                try {
                    answers[0]?.(eio);
                } finally {
                    marks.mockRestore();
                }
                expect(fs.lstatSync(place).mode & 0o777).toBe(0o500);
                for (const start of [first, second, first, second, harness(), harness()])
                    expect(await start()).toBeUndefined();
                // Nothing is copied or held again, however often a start is asked for.
                expect(held()).toEqual([]);
                // Another path to the same directory is no way around. The directory stays open: a later test's could get its number.
                fs.openSync(dirname(place), "r");
                const root = process.env.XDG_DATA_HOME as string;
                process.env.XDG_DATA_HOME = `${root}-moved`;
                fs.renameSync(root, process.env.XDG_DATA_HOME);
                expect(await harness()()).toBeUndefined();
                fs.renameSync(process.env.XDG_DATA_HOME, root);
                expect(answers).toHaveLength(1);
                expect(readdirSync(dirname(place))).toHaveLength(1);
                expect(lines()).toEqual([
                    `${said.slice(0, said.indexOf(";"))}; it takes no mode either, so this harness starts no daemon until it is started again, and another harness can still run that copy`,
                ]);
            }));
    });

    test("a launcher that cannot be looked at or closed is given up like a refused one", async () => {
        const f = fixture();
        const sync = spyOn(fs, "fsync").mockImplementation(((
            _fd: number,
            answer: (error: null) => void,
        ) => answer(null)) as typeof fs.fsync);
        const warned = spyOn(log, "warn").mockImplementation(() => undefined);
        const launched = spyOn(nativeLauncher, "runNativeLifecycle").mockRejectedValue(
            new Error("launch observed"),
        );
        const real = { fstat: fs.fstatSync, close: fs.closeSync };
        try {
            for (const command of ["status", "restart", "doctor"] as const) {
                const policy = managedPolicy(f, f.dataRoot);
                const { fd } = await policy
                    .status()
                    .then(() => launched.mock.calls.at(-1)?.[0] as { fd: number });
                launched.mockClear();
                warned.mockClear();
                const look = spyOn(fs, "fstatSync").mockImplementation(((
                    at: number,
                    ...rest: never[]
                ) => {
                    if (at === fd) throw new Error("ESTALE: stale file handle, fstat");
                    return (real.fstat as (...all: unknown[]) => unknown)(at, ...rest);
                }) as typeof fs.fstatSync);
                const close = spyOn(fs, "closeSync").mockImplementation((at) => {
                    real.close(at);
                    if (at === fd) throw new Error("EIO: i/o error, close");
                });
                let answer: Awaited<ReturnType<typeof policy.status>>;
                try {
                    answer = await policy[command]();
                } finally {
                    look.mockRestore();
                    close.mockRestore();
                }
                expect(answer.ok).toBe(false);
                if (command !== "status") {
                    expect(answer.reason).toBe("native_payload_invalid");
                    expect(policy.obstacle(answer)).toContain("ESTALE: stale file handle.");
                }
                expect(policy.hasLaunchTarget).toBe(false);
                expect(launched).not.toHaveBeenCalled();
                expect(warned.mock.calls).toEqual([
                    [
                        "[managed-start] the launcher's copy cannot be looked at (ESTALE: stale file handle); the next start opens it anew",
                    ],
                    [
                        "[managed-start] the launcher's copy was closed with an error (EIO: i/o error)",
                    ],
                ]);
            }
        } finally {
            for (const spy of [sync, warned, launched]) spy.mockRestore();
        }
    });

    test("a launcher that the disk refused between two calls of one policy is not run by the second", async () => {
        const f = fixture();
        const sync = spyOn(fs, "fsync").mockImplementation((() => undefined) as never);
        const warned = spyOn(log, "warn").mockImplementation(() => undefined);
        const looked = Promise.withResolvers<never>();
        const launched = spyOn(nativeLauncher, "runNativeLifecycle").mockReturnValue(
            looked.promise,
        );
        try {
            const policy = managedPolicy(f, f.dataRoot);
            const status = policy.status();
            expect(launched).toHaveBeenCalledTimes(1);
            const [fd, answers] = sync.mock.calls[0] as unknown as [number, (e: Error) => void];
            expect(launched.mock.calls[0]?.[0]).toMatchObject({ kind: "retained-fd", fd });
            answers(new Error("EIO: i/o error, fsync"));
            looked.reject(new Error("the look ended"));
            await status;
            const restarted = await policy.restart();
            expect(restarted).toMatchObject({ ok: false, reason: "native_payload_invalid" });
            expect(policy.obstacle(restarted)).toContain(
                "host-bootstrap/0.1.0': the disk refused the launcher's copy.",
            );
            expect(launched).toHaveBeenCalledTimes(1);
            expect(() => fs.fstatSync(fd)).toThrow("EBADF");
        } finally {
            for (const spy of [sync, warned, launched]) spy.mockRestore();
        }
    });

    const wedged = { state: "wedged", reason: "wedged", remediation: "inspect_daemon_process" };
    const insecure = {
        state: "unavailable",
        reason: "data_dir_insecure",
        remediation: "secure_data_directory",
    };
    const stopped = { state: "stopped", reason: "not_running", remediation: "run_daemon_start" };
    const invalid = {
        state: "stopped",
        reason: "native_payload_invalid",
        remediation: "reinstall_eidnara",
    };

    test.each([
        ["eidnara", wedged, wedged],
        ["eidnara/host-bootstrap", insecure, insecure],
        ["eidnara/host-bootstrap/0.1.0", stopped, invalid],
    ] as const)("classifies a refused %s directory without writing", async (subtree, observe, start) => {
        const f = fixture();
        const unsafeDirectory = join(f.dataRoot, subtree);
        mkdirSync(unsafeDirectory, { recursive: true, mode: 0o700 });
        chmodSync(unsafeDirectory, 0o775);
        const policy = managedPolicy(f, f.dataRoot, "observational");
        // Doctor answers as a start does, and status by what it sees of a daemon.
        expect(await policy.status()).toMatchObject({ ok: false, ...observe });
        expect(await policy.doctor()).toMatchObject({ ok: false, ...start });
        expect(await managedPolicy(f, f.dataRoot).start()).toMatchObject({ ok: false, ...start });
        expect(fs.lstatSync(unsafeDirectory).mode & 0o777).toBe(0o775);
        expect(readdirSync(unsafeDirectory)).toEqual([]);
        if (subtree === "eidnara/host-bootstrap/0.1.0") {
            mkdirSync(join(f.dataRoot, "eidnara", "run"), { mode: 0o700 });
            expect(await policy.status()).toMatchObject({
                ok: false,
                state: "wedged",
                reason: "native_probe_unavailable",
                remediation: "run_daemon_restart",
            });
        }
    });

    for (const [caseName, rootMode, childMode, wanted] of [
        ["search by the root", 0o600, 0o700, insecure],
        ["creation by the root", 0o500, null, insecure],
        ["opening an existing child", 0o700, 0o000, wedged],
    ] as const) {
        test.skipIf(process.geteuid?.() === 0)(`classifies denied ${caseName}`, async () => {
            const f = fixture();
            const child = join(f.dataRoot, "eidnara");
            mkdirSync(f.dataRoot, { mode: 0o700 });
            if (childMode !== null) {
                mkdirSync(child, { mode: 0o700 });
                chmodSync(child, childMode);
            }
            chmodSync(f.dataRoot, rootMode);
            try {
                expect(await managedPolicy(f, f.dataRoot).start()).toMatchObject({
                    ok: false,
                    ...wanted,
                });
                expect(fs.lstatSync(f.dataRoot).mode & 0o777).toBe(rootMode);
            } finally {
                chmodSync(f.dataRoot, 0o700);
                if (childMode !== null) chmodSync(child, 0o700);
            }
            expect(readdirSync(f.dataRoot)).toEqual(childMode === null ? [] : ["eidnara"]);
            if (childMode !== null) expect(readdirSync(child)).toEqual([]);
        });
    }

    test("reuses a launcher under a searchable version directory but refuses to stage there", async () => {
        const f = fixture();
        const staged = prepare(f, true);
        if (staged === null) throw new Error("bootstrap was not staged");
        closeSync(staged.fd);
        const versionDir = dirname(staged.retained.path);
        chmodSync(dirname(versionDir), 0o750);
        chmodSync(versionDir, 0o750);
        const reused = prepare(f, true);
        if (reused === null) throw new Error("retained launcher was not found");
        closeSync(reused.fd);
        expect(reused.retained.path).toBe(staged.retained.path);

        fs.unlinkSync(staged.retained.path);
        expect(await managedPolicy(f, f.dataRoot).start()).toMatchObject({ ok: false, ...invalid });
        expect(fs.lstatSync(versionDir).mode & 0o777).toBe(0o750);
        expect(readdirSync(versionDir)).toEqual([]);
    });

    test("a verified package stages one retained descriptor keyed by its launcher digest", () => {
        const f = fixture();
        const target = prepare(f, true);

        expect(target?.kind).toBe("retained-fd");
        expect(target?.retained.path).toContain(f.launcherDigest);
        expect(target?.payloadDir).toBe(f.packageDir);
    });

    test("the manifest digest is over the file's bytes with one trailing newline stripped", () => {
        const f = fixture();
        expect(prepare(f, true)?.payloadManifestDigest).toBe(f.manifestDigest);
        expect(f.manifestDigest).not.toBe(sha256(f.manifestText));

        // `crates/daemon/src/bin/eidnara-host.rs` strips one trailing newline before it digests, so a manifest without one digests the same.
        writeFileSync(f.manifestPath, f.manifestText.slice(0, -1));
        expect(prepare(f, true)?.payloadManifestDigest).toBe(f.manifestDigest);
    });

    test("a development-mode payload stages through the trusted manifest digest", () => {
        const f = fixture();
        const text = writeManifest(f, { ...f.manifest, mode: "development" });

        const target = prepare(f, true);

        expect(target?.kind).toBe("retained-fd");
        expect(target?.retained.path).toContain(f.launcherDigest);
        // `crates/daemon/src/bin/eidnara-host.rs` stages a development manifest through its trusted path in debug builds.
        expect(target?.payloadManifestDigest).toBe(
            createHash("sha256").update(text.slice(0, -1)).digest("hex"),
        );
    });

    test("a payload whose mode is neither production nor development is invalid", () => {
        const f = fixture();
        writeManifest(f, { ...f.manifest, mode: "staging" });
        expect(() => prepare(f, true)).toThrow(/mode/);
    });

    test("observation reuses the retained bootstrap and never stages", () => {
        const f = fixture();
        expect(prepare(f, false)).toBeNull();
        expect(existsSync(f.dataRoot)).toBe(false);

        const staged = prepare(f, true);
        expect(staged).not.toBeNull();

        const observed = prepare(f, false);
        expect(observed?.kind).toBe("retained-fd");
        expect(observed?.retained.path).toBe(staged?.retained.path);
    });

    test("a launcher is staged without an fsync, and one that a power cut tore or lost is never run", () => {
        const sync = spyOn(fs, "fsyncSync");
        try {
            const f = fixture();
            const whole = fs.readFileSync(join(f.packageDir, "payload", "bin", "eidnara-host"));
            const first = prepare(f, true);
            closeSync(first?.fd as number);
            const place = first?.retained.path as string;
            // What the name can hold behind a power cut: nothing, zeros in the place of the end, the start alone.
            const zeros = Buffer.from(whole).fill(0, whole.length / 2);
            for (const torn of [Buffer.alloc(0), zeros, whole.subarray(0, 9), undefined]) {
                rmSync(place);
                if (torn !== undefined) writeFileSync(place, torn, { mode: 0o500 });
                expect(prepare(f, false)).toBeNull();
                if (torn !== undefined) expect(fs.readFileSync(place).equals(torn)).toBe(true);
                const again = prepare(f, true);
                expect(again?.retained).toMatchObject({ path: place, sha256: f.launcherDigest });
                const held = fs.readFileSync(again?.fd as number);
                closeSync(again?.fd as number);
                expect(held.equals(whole)).toBe(true);
                expect(fs.readFileSync(place).equals(whole)).toBe(true);
                expect(readdirSync(dirname(place))).toEqual([f.launcherDigest]);
            }
            expect(sync).not.toHaveBeenCalled();
        } finally {
            sync.mockRestore();
        }
    });

    test("a permitted data-root link can lead to a new bootstrap directory", () => {
        const f = fixture();
        const link = join(f.root, "data-link");
        symlinkSync(f.dataRoot, link);
        const root = resolveLifecycleDataRoot({ XDG_DATA_HOME: link });
        expect(root).toEqual({ ok: true, root: f.dataRoot });
        if (!root.ok) throw new Error("data root was not resolved");
        const staged = prepare({ ...f, dataRoot: root.root }, true);
        if (staged === null) throw new Error("bootstrap was not staged");
        try {
            expect(staged.retained.path).toContain(`${f.dataRoot}${sep}`);
            expect(existsSync(staged.retained.path)).toBe(true);
        } finally {
            closeSync(staged.fd);
        }
    });

    test.each([
        "a link at the root",
        "a link in an ancestor",
        "an unsafe real ancestor",
    ] as const)("refuses %s before managed bootstrap writes", async (shape) => {
        const f = fixture();
        const target = join(f.root, "empty");
        const holder = join(f.root, "h");
        mkdirSync(target, { mode: 0o700 });
        mkdirSync(holder, { mode: 0o700 });
        const link = join(holder, "data");
        if (shape !== "an unsafe real ancestor") symlinkSync(target, link);
        // Sticky allows traversal, not link following; Bun's chmodSync masks the sticky bit.
        const mode = shape === "an unsafe real ancestor" ? 0o777 : 0o1777;
        execFileSync("chmod", [mode.toString(8), holder]);
        expect(fs.lstatSync(holder).mode & 0o7777).toBe(mode);
        const dataRoot = shape === "a link at the root" ? link : join(link, "new");
        const policy = managedPolicy(f, dataRoot);
        for (const result of [await policy.status(), await policy.restart()]) {
            expect(result).toMatchObject({
                ok: false,
                state: "unavailable",
                reason: "data_dir_insecure",
                remediation: "secure_data_directory",
            });
        }
        expect(readdirSync(target)).toEqual([]);
        expect(readdirSync(holder)).toEqual(shape === "an unsafe real ancestor" ? [] : ["data"]);
    });

    test("a refused link stops before mount lookup, while a permitted link admits mount lookup", async () => {
        const f = fixture();
        const target = join(f.root, "t");
        const holder = join(f.root, "h");
        mkdirSync(target, { mode: 0o700 });
        mkdirSync(holder, { mode: 0o700 });
        const refused = join(holder, "link");
        symlinkSync(target, refused);
        execFileSync("chmod", ["1777", holder]);
        expect(fs.lstatSync(holder).mode & 0o7777).toBe(0o1777);
        const admitted = join(f.root, "link");
        symlinkSync(target, admitted);
        const inspected: string[] = [];
        let mountReads = 0;
        const admissionIo: AdmissionIo = {
            platform: "linux",
            lstat: (name) => {
                inspected.push(name);
                return fs.lstatSync(name);
            },
            readMounts: () => {
                mountReads++;
                return `/dev/root / ext4 rw 0 0\n/dev/local ${target} ext4 rw,noexec 0 0\n`;
            },
        };
        const canonicalize = spyOn(fs.realpathSync, "native");
        try {
            const policy = managedPolicy(f, refused, "mutating", admissionIo);
            const result = await policy.start();
            const obstacle = policy.obstacle(result) ?? "";
            expect(obstacle).toBe(
                `Eidnara refuses its data root at '${holder}': others can write it, and it holds the link 'link'. ` +
                    "A link on the way must lie in a directory that only its owner can write, so not in /tmp itself. " +
                    `\`namei -l '${refused}'\` shows owners, modes and links.`,
            );
            expect(obstacle).not.toContain("chmod");
            expect(JSON.stringify(result)).not.toContain(holder);
            expect(result).toMatchObject({
                ok: false,
                state: "unavailable",
                reason: "data_dir_insecure",
                remediation: "secure_data_directory",
            });
            expect(inspected).toEqual([]);
            expect(mountReads).toBe(0);
            expect(canonicalize).not.toHaveBeenCalled();
            expect(readdirSync(target)).toEqual([]);

            const allowed = await managedPolicy(f, admitted, "mutating", admissionIo).start();
            expect(allowed.reason).toBe("unsupported_filesystem");
            expect(inspected).toContain(target);
            expect(mountReads).toBeGreaterThan(0);
            expect(readdirSync(target)).toEqual([]);
        } finally {
            canonicalize.mockRestore();
        }
    });

    test("refuses an over-bound data root before managed bootstrap writes", async () => {
        const f = fixture();
        const tooLong = join(f.root, "é".repeat(43));
        const alias = join(f.root, "alias");
        symlinkSync(tooLong, alias);
        for (const dataRoot of [tooLong, alias]) {
            const policy = managedPolicy(f, dataRoot);
            const results = [await policy.status(), await policy.start(), await policy.restart()];
            for (const result of results) {
                expect(result).toMatchObject({
                    ok: false,
                    state: "unavailable",
                    reason: "data_dir_too_long",
                    remediation: "set_data_directory",
                });
            }
            expect(existsSync(tooLong)).toBe(false);
        }
        expect((await managedPolicy(f, f.dataRoot, "observational").status()).reason).toBe(
            "not_running",
        );
        expect(existsSync(f.dataRoot)).toBe(false);
    });

    test("a launcher that its directory keeps out names that directory and what is wrong with it, also where nothing is staged", () => {
        const f = fixture();
        const refusal = (allowStaging: boolean): BootstrapError => {
            try {
                prepare(f, allowStaging);
            } catch (error) {
                if (error instanceof BootstrapError) return error;
                throw error;
            }
            throw new Error("the directory was not refused");
        };
        const directory = join(f.dataRoot, "eidnara", "host-bootstrap", "0.1.0");
        const own = process.geteuid?.() ?? 0;
        // Before the first start the staging directory is absent, and an absent directory is no refusal.
        expect(prepare(f, false)).toBeNull();
        mkdirSync(directory, { recursive: true, mode: 0o700 });
        expect(prepare(f, false)).toBeNull();

        // The command itself, as the shell takes it, ends the refusal.
        const cured = (cure: string, at: string): void => {
            execFileSync("sh", ["-c", `${cure} "$0"`, at]);
            expect(prepare(f, false)).toBeNull();
        };
        for (const [mode, cure] of [
            [0o750, "chmod go-rwx"],
            [0o770, "chmod go-rwx"],
            [0o720, "chmod g-w"],
        ] as const) {
            chmodSync(directory, mode);
            for (const staging of [true, false]) {
                const { reason, staging: fault } = refusal(staging);
                expect([reason, fault]).toEqual([
                    "native_payload_invalid",
                    { directory, fault: "it is open to other users", cure },
                ]);
            }
            cured(cure, directory);
        }
        chmodSync(directory, 0o700);

        // A directory of ours above it is named itself.
        const above = join(f.dataRoot, "eidnara");
        for (const [mode, cure] of [
            [0o770, "chmod g-w"],
            [0o757, "chmod o-w"],
            [0o777, "chmod go-w"],
        ] as const) {
            chmodSync(above, mode);
            for (const staging of [true, false]) {
                const { reason, staging: fault } = refusal(staging);
                expect([reason, fault]).toEqual([
                    "wedged",
                    { directory: above, fault: "other users can write it", cure },
                ]);
            }
            cured(cure, above);
        }
        chmodSync(above, 0o700);

        const geteuid = spyOn(process, "geteuid");
        try {
            const fault = `it belongs to user id ${own}`;
            // The walk asks once for the owner of the directory, and then for each one above it.
            geteuid.mockReturnValueOnce(own + 1);
            expect(refusal(false).staging).toEqual({ directory, fault });
            if (own !== 0) {
                geteuid.mockReturnValueOnce(0);
                expect(refusal(true).staging).toEqual({ directory, fault });
            }
        } finally {
            geteuid.mockRestore();
        }

        rmSync(above, { recursive: true });
        if (own !== 0) {
            chmodSync(f.dataRoot, 0o500);
            // The root denies it, so the root is named and not the directory that is not there. A look asks the same.
            const fault = "EACCES: permission denied, and it has to be open and writable for you";
            for (const staging of [true, false]) {
                const { reason, staging: found } = refusal(staging);
                expect([reason, found]).toEqual([
                    "data_dir_insecure",
                    { directory: f.dataRoot, fault },
                ]);
            }
            expect(readdirSync(f.dataRoot)).toEqual([]);
            chmodSync(f.dataRoot, 0o700);
        }
        writeFileSync(above, "a file in the place of the directory");
        for (const staging of [true, false]) {
            const fault = refusal(staging).staging;
            expect(fault?.directory).toBe(above);
            // The words of the system call, without the path that follows them.
            expect(fault?.fault).toMatch(/^E[A-Z]+: [^,/]+$/);
        }
        rmSync(above);

        // A launcher that differs from the listed one is a fault of the package, so the result names no directory.
        const launcher = join(f.packageDir, "payload", "bin", "eidnara-host");
        writeFileSync(launcher, Buffer.from("\x7fELF qualified launchex\n"));
        expect(refusal(true).staging).toBeUndefined();
    });

    test("a step of the staging names what it worked on, and a failure of the package or of the process names no directory", () => {
        const f = fixture();
        const directory = join(f.dataRoot, "eidnara", "host-bootstrap", "0.1.0");
        const place = join(directory, f.launcherDigest);
        mkdirSync(place, { recursive: true, mode: 0o700 });
        const refusal = (): BootstrapError => {
            try {
                prepare(f, true);
            } catch (error) {
                if (error instanceof BootstrapError) return error;
                throw error;
            }
            throw new Error("the launcher was staged");
        };
        const taken = refusal().staging;
        expect(taken?.directory).toBe(place);
        expect(taken?.fault).toStartWith("EISDIR: ");
        rmSync(place, { recursive: true });

        const failure = (code: string) =>
            Object.assign(new Error(`${code}: made up, step '/a/path'`), { code });
        const launcher = join(f.packageDir, "payload", "bin", "eidnara-host");
        const size = fs.statSync(launcher).size;
        const real = { read: fs.readSync, open: fs.openSync };
        const read = spyOn(fs, "readSync").mockImplementation(((fd: number, ...rest: never[]) => {
            if (fs.fstatSync(fd).size === size) throw failure("ESTALE");
            return (real.read as (...all: unknown[]) => number)(fd, ...rest);
        }) as typeof fs.readSync);
        try {
            expect([refusal().reason, refusal().staging]).toEqual([
                "native_payload_invalid",
                undefined,
            ]);
        } finally {
            read.mockRestore();
        }
        const chmod = spyOn(fs, "fchmodSync").mockImplementation(() => {
            throw failure("EIO");
        });
        try {
            expect(refusal().staging).toEqual({ directory, fault: "EIO: made up" });
        } finally {
            chmod.mockRestore();
        }
        const open = spyOn(fs, "openSync").mockImplementation((file, flags, mode) => {
            if (String(file).includes(".staging-")) throw failure("EMFILE");
            return real.open(file, flags, mode);
        });
        try {
            expect([refusal().reason, refusal().staging]).toEqual([
                "native_payload_invalid",
                undefined,
            ]);
        } finally {
            open.mockRestore();
        }
        expect(readdirSync(directory)).toEqual([]);
        expect(prepare(f, true)?.retained.path).toBe(place);
    });

    test("a directory that its owner cannot write is refused where no launcher is in it, also where nothing is staged", () => {
        if (process.geteuid?.() === 0) return;
        const f = fixture();
        const directory = join(f.dataRoot, "eidnara", "host-bootstrap", "0.1.0");
        const staged = prepare(f, true);
        chmodSync(directory, 0o500);
        try {
            expect(prepare(f, false)?.retained.path).toBe(staged?.retained.path as string);
            chmodSync(directory, 0o700);
            rmSync(join(directory, f.launcherDigest));
            expect(prepare(f, false)).toBeNull();
            chmodSync(directory, 0o500);
            for (const staging of [true, false]) {
                let staged: unknown;
                try {
                    staged = prepare(f, staging);
                } catch (error) {
                    staged = (error as BootstrapError).staging;
                }
                expect(staged).toEqual({ directory, fault: "EACCES: permission denied" });
            }
            expect(readdirSync(directory)).toEqual([]);
        } finally {
            chmodSync(directory, 0o700);
        }
    });

    test("the policy tells what its step knew of a refused directory, for a start and for doctor", async () => {
        const f = fixture();
        const directory = join(f.dataRoot, "eidnara", "host-bootstrap", "0.1.0");
        mkdirSync(directory, { recursive: true, mode: 0o700 });
        const open = "it is open to other users";
        const writable = "other users can write it";
        // The data root and what lies above it are refused by an earlier step, which staging never follows.
        for (const [at, mode, reason, text, cure] of [
            [directory, 0o750, "native_payload_invalid", "put its launcher into", "chmod go-rwx"],
            [dirname(directory), 0o770, "data_dir_insecure", "use", "chmod g-w"],
            [join(f.dataRoot, "eidnara"), 0o770, "wedged", "use", "chmod g-w"],
            [f.dataRoot, 0o757, "data_dir_insecure", "use", "chmod o-w"],
            [f.root, 0o777, "data_dir_insecure", "use", "chmod go-w"],
        ] as const) {
            const fault = at === directory ? open : writable;
            chmodSync(at, mode);
            const starting = managedPolicy(f, f.dataRoot);
            const looking = managedPolicy(f, f.dataRoot, "observational");
            for (const [policy, result] of [
                [starting, await starting.start()],
                [looking, await looking.doctor()],
            ] as const) {
                expect(result.reason).toBe(reason);
                expect(policy.obstacle(result)).toStartWith(
                    `Eidnara cannot ${text} '${at}': ${fault}. \`${cure} '${at}'\` takes that away. `,
                );
            }
            chmodSync(at, 0o700);
        }
    });

    // Each answer is the one that the host gave behind such a link. The first three are refused ahead of the host.
    test.each([
        ["eidnara", "start", ["wedged", "wedged", "inspect_daemon_process"]],
        [
            "eidnara/host-bootstrap",
            "status",
            ["unavailable", "data_dir_insecure", "secure_data_directory"],
        ],
        [
            `eidnara/host-bootstrap/${hostRelease.release.version}`,
            "stop",
            ["stopped", "native_payload_invalid", "reinstall_eidnara"],
        ],
        [".eidnara-coordination", "start", ["wedged", "wedged", "inspect_daemon_process"]],
        ["eidnara/run", "start", ["wedged", "wedged", "inspect_daemon_process"]],
        ["eidnara/lifecycle", "status", ["wedged", "wedged", "inspect_daemon_process"]],
        [
            "eidnara/lifecycle/generations",
            "start",
            ["stopped", "native_payload_invalid", "reinstall_eidnara"],
        ],
        ["eidnara/harness-closures", "start", ["stopped", "harness_unavailable", null]],
        [
            "eidnara/model_execution",
            "start",
            ["stopped", "startup_timeout", "inspect_daemon_process"],
        ],
        [
            "eidnara/model_execution/runs",
            "start",
            ["stopped", "startup_timeout", "inspect_daemon_process"],
        ],
        ["eidnara/sqlite-tmp", "start", ["stopped", "startup_timeout", "inspect_daemon_process"]],
        ["eidnara/model_execution/cwd", "status", ["stopped", "not_running", "run_daemon_start"]],
        ["eidnara/context", "status", ["stopped", "not_running", "run_daemon_start"]],
    ] as const)("a link at %s is named to a %s that is refused, and nothing is written behind it", async (place, command, answer) => {
        const f = fixture();
        const at = join(f.dataRoot, place);
        const moved = join(f.root, "disk");
        leaveLink(at, moved);
        const [state, reason, remediation] = answer;
        const said = { command, ok: false, state, reason, remediation, effects: null, checks: [] };
        const launched = spyOn(nativeLauncher, "runNativeLifecycle").mockResolvedValue(
            said as never,
        );
        // A sync that still runs needs the descriptor that this test closes.
        const sync = spyOn(fs, "fsync").mockImplementation(((
            _fd: number,
            done: (error: null) => void,
        ) => done(null)) as typeof fs.fsync);
        try {
            const policy = managedPolicy(f, f.dataRoot);
            const result = await policy[command]();
            const isRefusedAhead = /^eidnara(\/host-bootstrap.*)?$/.test(place);
            expect(launched).toHaveBeenCalledTimes(isRefusedAhead ? 0 : 1);
            expect([result.state, result.reason, result.remediation]).toEqual([...answer]);
            expect(policy.obstacle(result)).toBe(linkedSentence(f.dataRoot, place));
            const isNotice = true;
            const notice = linkedSentence(f.dataRoot, place, { isNotice });
            expect(policy.obstacle(result, isNotice)).toBe(notice);
            expect(JSON.stringify(result)).not.toContain(f.root);
            expect(readdirSync(moved)).toEqual([]);
        } finally {
            const [target] = launched.mock.calls[0] ?? [];
            for (const spy of [launched, sync]) spy.mockRestore();
            if (target?.kind === "retained-fd") closeSync(target.fd);
        }
    });

    test("a file in the place of a directory keeps the system's words, and the first of two links is named", async () => {
        const f = fixture();
        mkdirSync(f.dataRoot, { mode: 0o700 });
        const own = join(f.dataRoot, "eidnara");
        const told = async (dataRoot = f.dataRoot) => {
            const policy = managedPolicy(f, dataRoot);
            return policy.obstacle(await policy.start());
        };
        writeFileSync(own, "a file in the place of the directory");
        expect(await told()).toMatch(/^Eidnara cannot use '[^']+\/eidnara': E[A-Z]+: [^,/]+\. /);
        rmSync(own);
        const moved = join(f.root, "disk");
        leaveLink(join(own, "context"), moved);
        const bootstrap = join(own, "host-bootstrap");
        leaveLink(bootstrap, moved);
        expect(await told()).toBe(linkedSentence(f.dataRoot, "eidnara/host-bootstrap"));
        const coordination = join(f.dataRoot, ".eidnara-coordination");
        leaveLink(coordination, moved);
        expect(await told()).toBe(linkedSentence(f.dataRoot, ".eidnara-coordination"));
        // A command with a path that is not shown as it is spelled would name another one.
        const unshown = join(f.root, "da\u00a0ta");
        leaveLink(join(unshown, "eidnara"), moved);
        expect(await told(unshown)).toBe(linkedSentence(unshown, "eidnara", { isShown: false }));
        expect(readdirSync(moved)).toEqual([]);
    });

    test("a data root that a link replaced under an open session is what is named, and no link behind it", async () => {
        const f = fixture();
        mkdirSync(f.dataRoot, { mode: 0o700 });
        const policy = managedPolicy(f, f.dataRoot, "observational");
        rmSync(f.dataRoot, { recursive: true });
        const disk = join(f.root, "disk");
        leaveLink(join(disk, "eidnara", "context"), join(f.root, "elsewhere"));
        symlinkSync(disk, f.dataRoot);
        const refused = await policy.status();
        expect([refused.ok, refused.reason]).toEqual([false, "data_dir_insecure"]);
        const said = policy.obstacle(refused) ?? "";
        expect(said).toContain(`'${f.dataRoot}'`);
        expect(said).not.toContain("eidnara/context");
    });

    test("a start behind a data home whose disk is not there is refused where its mount point cannot be written, and reaches the launcher where it can", async () => {
        if (process.geteuid?.() === 0) return;
        const f = fixture();
        const share = join(f.root, "disk", "share");
        mkdirSync(dirname(share), { mode: 0o555 });
        symlinkSync(share, f.dataRoot);
        const launched = spyOn(nativeLauncher, "runNativeLifecycle").mockRejectedValue(
            new Error("launch observed"),
        );
        // A sync that still runs needs the descriptor that this test closes.
        const sync = spyOn(fs, "fsync").mockImplementation(((
            _fd: number,
            done: (error: null) => void,
        ) => done(null)) as typeof fs.fsync);
        try {
            const refused = await managedPolicy(f, f.dataRoot).start();
            expect([refused.ok, refused.reason]).toEqual([false, "data_dir_insecure"]);
            expect(launched).not.toHaveBeenCalled();
            expect(readdirSync(dirname(share))).toEqual([]);
            chmodSync(dirname(share), 0o700);
            await managedPolicy(f, f.dataRoot).start();
            expect(launched.mock.calls.map(([, { dataRoot }]) => dataRoot)).toEqual([share]);
            expect(readdirSync(share)).toEqual(["eidnara"]);
        } finally {
            const [target] = launched.mock.calls[0] ?? [];
            for (const spy of [launched, sync]) spy.mockRestore();
            if (target?.kind === "retained-fd") closeSync(target.fd);
        }
    });

    test("each refusal of one policy names the directory that its own look refused", async () => {
        const f = fixture();
        mkdirSync(f.dataRoot, { mode: 0o700 });
        let writable = f.root;
        const policy = managedPolicy(f, f.dataRoot, "observational", {
            platform: "linux",
            readMounts: () => "/dev/root / ext4 rw 0 0\n",
            lstat: (name) => {
                const stat = fs.lstatSync(name);
                if (name === writable) {
                    // The group is not the private one of any account that runs the test.
                    stat.mode |= 0o020;
                    stat.gid = 1 + (process.getegid?.() ?? 0);
                }
                return stat;
            },
        });
        const first = await policy.status();
        writable = f.dataRoot;
        const second = await policy.doctor();
        writable = "";
        const third = await policy.status();
        expect([first.reason, second.reason]).toEqual(["data_dir_insecure", "data_dir_insecure"]);
        expect(third.reason).toBe("not_running");
        // Asked last to first, behind a look that refused nothing.
        expect(policy.obstacle(third)).toBeUndefined();
        for (const [result, at] of [
            [second, f.dataRoot],
            [first, f.root],
        ] as const)
            expect(policy.obstacle(result)).toStartWith(
                `Eidnara cannot use '${at}': other users can write it. \`chmod g-w '${at}'\` `,
            );
    });

    test("doctor refuses the root that a start refuses, with no launcher in place", async () => {
        const f = fixture();
        const doctor = async (root: string) =>
            (await managedPolicy(f, root, "observational").doctor()).reason;
        expect(await doctor(f.dataRoot)).toBe("not_running");
        mkdirSync(f.dataRoot, { mode: 0o700 });
        expect(await doctor(f.dataRoot)).toBe("not_running");
        if (process.geteuid?.() !== 0) {
            chmodSync(f.dataRoot, 0o500);
            const looked = await doctor(f.dataRoot);
            const started = (await managedPolicy(f, f.dataRoot).start()).reason;
            chmodSync(f.dataRoot, 0o700);
            expect([looked, started]).toEqual(["data_dir_insecure", "data_dir_insecure"]);
            expect(readdirSync(f.dataRoot)).toEqual([]);
        }
        const open = join(f.root, "open");
        mkdirSync(open);
        chmodSync(open, 0o777);
        expect(await doctor(open)).toBe("data_dir_insecure");
        expect(await doctor(join(open, "below"))).toBe("data_dir_insecure");
        // The setup socket below the root bounds its length, and the bound counts bytes.
        const longest = join(f.root, "a".repeat(84 - f.root.length - 1));
        expect(Buffer.byteLength(longest)).toBe(84);
        expect(await doctor(longest)).toBe("not_running");
        expect(await doctor(`${longest}a`)).toBe("data_dir_too_long");
        expect(readdirSync(open)).toEqual([]);
        expect(existsSync(longest)).toBe(false);
    });

    test("a data root that its group may write serves a user with a private group alone", async () => {
        const f = fixture();
        mkdirSync(f.dataRoot);
        chmodSync(f.dataRoot, 0o775);
        // The ids of the account that runs the test decide which answer is right.
        const uid = process.geteuid?.();
        const { gid } = fs.statSync(f.dataRoot);
        const privateGroup =
            uid !== 0 && uid !== 65_534 && uid === gid && uid === process.getegid?.();
        const looked = await managedPolicy(f, f.dataRoot, "observational").doctor();
        expect(looked.reason).toBe(privateGroup ? "not_running" : "data_dir_insecure");
        if (privateGroup) expect(prepare(f, true)?.kind).toBe("retained-fd");
        else expect(() => prepare(f, true)).toThrow(/ancestor is not a safe directory/);
    });

    test("a plugin is asked for the payload that it finds itself", () => {
        const f = fixture();
        const plugin = join(f.parentRoot, "node_modules", "@eidnara", "opencode");
        const nested = join(plugin, "node_modules", "@eidnara", "host-linux-x64-gnu");
        mkdirSync(plugin, { recursive: true });
        const link = join(f.root, "plugin-link");
        symlinkSync(plugin, link);
        writeFileSync(
            join(plugin, "package.json"),
            JSON.stringify({ name: "@eidnara/opencode", version: "0.1.0" }),
        );
        for (const root of [plugin, link]) expect(payloadRefusal(root)).toBeUndefined();

        mkdirSync(join(plugin, "node_modules", "@eidnara"), { recursive: true });
        fs.cpSync(f.packageDir, nested, { recursive: true });
        writeFileSync(join(f.packageDir, "payload", "model", "model.onnx"), "of another size");
        expect(payloadRefusal(plugin)).toBeUndefined();
        rmSync(nested, { recursive: true });
        expect(payloadRefusal(plugin)).toBe("native_payload_invalid");
        rmSync(f.packageDir, { recursive: true });
        expect(payloadRefusal(plugin)).toBe("native_payload_missing");
        expect(payloadRefusal(join(f.root, "nowhere"))).toBeUndefined();
    });

    test("a plugin of another release is not judged by this build's contract, and a missing package is missing in each", () => {
        const f = fixture();
        const plugin = join(f.parentRoot, "node_modules", "@eidnara", "opencode");
        mkdirSync(plugin, { recursive: true });
        const release = (version: string) =>
            writeFileSync(
                join(plugin, "package.json"),
                JSON.stringify({ name: "@eidnara/opencode", version }),
            );
        const descriptor = join(f.packageDir, "package.json");
        const payload = JSON.parse(fs.readFileSync(descriptor, "utf8"));
        writeFileSync(descriptor, JSON.stringify({ ...payload, version: "0.2.0" }));

        // The plugin of this release refuses that package itself.
        release("0.1.0");
        expect(payloadRefusal(plugin)).toBe("native_payload_invalid");
        release("0.2.0");
        expect(payloadRefusal(plugin)).toBeUndefined();
        rmSync(f.packageDir, { recursive: true });
        expect(payloadRefusal(plugin)).toBe("native_payload_missing");
    });

    test("an absent package is missing, not invalid", () => {
        const f = fixture();
        expect(() => prepare(f, true, join(f.root, "missing-parent"))).toThrow(BootstrapError);
        try {
            prepare(f, true, join(f.root, "missing-parent"));
        } catch (error) {
            expect((error as BootstrapError).reason).toBe("native_payload_missing");
        }
    });

    test("a package whose identity is outside the release contract is invalid", () => {
        const f = fixture();
        writeFileSync(
            join(f.packageDir, "package.json"),
            JSON.stringify({ name: "@eidnara/host-linux-x64-gnu", version: "0.2.0" }),
        );
        expect(() => prepare(f, true)).toThrow(/release contract/);

        writeFileSync(
            join(f.packageDir, "package.json"),
            JSON.stringify({ name: "@other/payload", version: "0.1.0" }),
        );
        expect(() => prepare(f, true)).toThrow(/release contract/);
    });

    test("a manifest with the wrong schema, identity, or launcher fails closed without staging", () => {
        const f = fixture();
        writeManifest(f, { ...f.manifest, schema: "eidnara.payload-manifest/v2" });
        expect(() => prepare(f, true)).toThrow(/schema/);

        writeManifest(f, {
            ...f.manifest,
            package: { ...(f.manifest.package as object), target: "linux-arm64-gnu" },
        });
        expect(() => prepare(f, true)).toThrow(/identity/);

        writeManifest(f, { ...f.manifest, launcher: "payload/bin/other" });
        expect(() => prepare(f, true)).toThrow(/identity/);

        writeManifest(f, {
            ...f.manifest,
            files: (f.manifest.files as unknown[]).slice(1),
        });
        expect(() => prepare(f, true)).toThrow(/launcher/);
    });

    test("the manifest key set is exactly the daemon's trusted-mode field set", () => {
        const f = fixture();
        const { local_embeddings: _dropped, ...withoutLocalEmbeddings } = f.manifest;
        writeManifest(f, withoutLocalEmbeddings);
        expect(() => prepare(f, true)).toThrow(/keys do not match/);

        writeManifest(f, { ...f.manifest, extra: true });
        expect(() => prepare(f, true)).toThrow(/keys do not match/);

        writeManifest(f, { ...f.manifest, release: { id: "eidnara-host-release" } });
        expect(() => prepare(f, true)).toThrow(/keys do not match/);

        const files = f.manifest.files as Record<string, unknown>[];
        writeManifest(f, { ...f.manifest, files: [{ ...files[0], owner: "root" }, files[1]] });
        expect(() => prepare(f, true)).toThrow(/keys do not match/);
        expect(existsSync(f.dataRoot)).toBe(false);
    });

    test("a manifest outside the release identity fails closed", () => {
        const f = fixture();
        writeManifest(f, { ...f.manifest, release: { id: "other-release", version: "0.1.0" } });
        expect(() => prepare(f, true)).toThrow(/release identity/);

        writeManifest(f, {
            ...f.manifest,
            release: { id: "eidnara-host-release", version: "0.2.0" },
        });
        expect(() => prepare(f, true)).toThrow(/release identity/);

        writeManifest(f, { ...f.manifest, release_contract_sha256: "not-a-digest" });
        expect(() => prepare(f, true)).toThrow(/release identity/);
        expect(existsSync(f.dataRoot)).toBe(false);
    });

    test("manifest bytes that are not valid UTF-8 are malformed, not repaired", () => {
        const f = fixture();
        // 0xff cannot start a UTF-8 sequence; a lenient decoder would substitute U+FFFD inside the string and parse on.
        const bytes = Buffer.from(f.manifestText, "utf8");
        const at = bytes.indexOf(Buffer.from('"qualified"')) + 1;
        bytes[at] = 0xff;
        writeFileSync(f.manifestPath, bytes);
        expect(() => prepare(f, true)).toThrow(/malformed/);
    });

    test("a manifest that repeats a key is rejected as serde would reject it", () => {
        const f = fixture();
        // `JSON.parse` keeps the last `mode`, so the parsed value is identical to the fixture's.
        const dup = f.manifestText.replace(
            '"mode": "production",',
            '"mode": "production",\n  "mode": "production",',
        );
        expect(dup).not.toBe(f.manifestText);
        writeFileSync(f.manifestPath, dup);
        expect(() => prepare(f, true)).toThrow(/repeats a key/);

        // `siz\u0065` decodes to `size`, so the scan must compare keys after unescaping.
        const files = f.manifest.files as Record<string, unknown>[];
        const entryText = JSON.stringify(files[1], null, 2).replace(
            '"size":',
            '"siz\\u0065": 1,\n  "size":',
        );
        const manifestText = writeManifest(f, { ...f.manifest, files: [files[0], {}] }).replace(
            "{}",
            entryText,
        );
        writeFileSync(f.manifestPath, manifestText);
        expect(() => prepare(f, true)).toThrow(/repeats a key/);
    });

    test("numbers serde rejects are rejected before staging", () => {
        const f = fixture();
        // `JSON.parse("1e400")` is `Infinity`; serde_json reports `number out of range`.
        writeFileSync(
            f.manifestPath,
            f.manifestText.replace('"glibc": "2.34"', '"glibc": "2.34", "epoch": 1e400'),
        );
        expect(() => prepare(f, true)).toThrow(/number out of range/);

        // `JSON.parse("2.4e1")` equals `24`; serde's `u64` rejects a float spelling.
        const files = f.manifest.files as Record<string, unknown>[];
        const size = files[1]?.size as number;
        const text = writeManifest(f, {
            ...f.manifest,
            files: [files[0], { ...files[1], size: 0 }],
        });
        writeFileSync(f.manifestPath, text.replace('"size": 0', `"size": ${size / 10}e1`));
        expect(() => prepare(f, true)).toThrow(/integer literal/);
        expect(existsSync(f.dataRoot)).toBe(false);
    });

    test("a lone surrogate escape is rejected as serde rejects it", () => {
        const f = fixture();
        // The bytes are ASCII, so the strict UTF-8 decoder passes them; `JSON.parse` yields an ill-formed string where serde_json fails.
        writeFileSync(
            f.manifestPath,
            f.manifestText.replace(
                '"local_embeddings": "qualified"',
                '"local_embeddings": "\\ud800"',
            ),
        );
        expect(() => prepare(f, true)).toThrow(/lone surrogate/);

        writeFileSync(
            f.manifestPath,
            f.manifestText.replace('"glibc": "2.34"', '"glibc": "2.34", "\\udc00": 1'),
        );
        expect(() => prepare(f, true)).toThrow(/lone surrogate/);

        // A paired escape decodes to one astral code point and is well formed.
        writeFileSync(
            f.manifestPath,
            f.manifestText.replace(
                '"local_embeddings": "qualified"',
                '"local_embeddings": "\\ud83d\\ude00"',
            ),
        );
        expect(prepare(f, true)?.kind).toBe("retained-fd");
    });

    test("nesting past serde_json's recursion limit is rejected before staging", () => {
        const f = fixture();
        // The manifest object is depth 1 and `platform_floor` depth 2, so 125 arrays reach serde's accepted maximum of 127 and 126 exceed it.
        const nested = (n: number) => `${"[".repeat(n)}1${"]".repeat(n)}`;
        writeFileSync(
            f.manifestPath,
            f.manifestText.replace('"glibc": "2.34"', `"glibc": "2.34", "deep": ${nested(125)}`),
        );
        expect(prepare(f, true)?.kind).toBe("retained-fd");

        writeFileSync(
            f.manifestPath,
            f.manifestText.replace('"glibc": "2.34"', `"glibc": "2.34", "deep": ${nested(126)}`),
        );
        expect(() => prepare(f, true)).toThrow(/nests deeper/);
    });

    test("source modes under any umask are accepted; every other added permission bit is not", () => {
        const f = fixture();
        const launcherPath = join(f.packageDir, "payload", "bin", "eidnara-host");
        const modelPath = join(f.packageDir, "payload", "model", "model.onnx");
        // An `umask` of `077` strips group and other permission bits from installed payload files.
        chmodSync(launcherPath, 0o700);
        chmodSync(modelPath, 0o600);
        expect(prepare(f, true)?.kind).toBe("retained-fd");

        chmodSync(launcherPath, 0o775);
        chmodSync(modelPath, 0o664);
        expect(prepare(f, true)?.kind).toBe("retained-fd");

        for (const mode of [0o666, 0o646, 0o645, 0o654, 0o744]) {
            chmodSync(modelPath, mode);
            expect(() => prepare(f, true), mode.toString(8)).toThrow(/metadata does not match/);
        }
    });

    test("a payload path deeper than the daemon's staging limit is invalid", () => {
        const f = fixture();
        const files = f.manifest.files as Record<string, unknown>[];
        const deep = `payload/${Array(127).fill("d").join("/")}/leaf`;
        expect(deep.split("/").length).toBe(129);
        writeManifest(f, {
            ...f.manifest,
            files: [...files, { ...files[1], path: deep }],
        });
        expect(() => prepare(f, true)).toThrow(/file entry is invalid/);
    });

    test("a relative declaring root yields an absolute payload directory", () => {
        const f = fixture();
        const cwd = process.cwd();
        process.chdir(f.root);
        try {
            const target = prepare(f, true, "parent");
            expect(target?.payloadDir).toBe(f.packageDir);
            expect(isAbsolute(target?.payloadDir ?? "")).toBe(true);
        } finally {
            process.chdir(cwd);
        }
    });

    test("a launcher entry without mode 755 fails closed without staging", () => {
        const f = fixture();
        const files = f.manifest.files as Record<string, unknown>[];
        const launcherPath = join(f.packageDir, "payload", "bin", "eidnara-host");
        chmodSync(launcherPath, 0o644);
        writeManifest(f, { ...f.manifest, files: [{ ...files[0], mode: "644" }, files[1]] });
        expect(() => prepare(f, true)).toThrow(/executable launcher/);
        expect(existsSync(f.dataRoot)).toBe(false);
    });

    test("manifest file order is the daemon's UTF-8 byte order, not UTF-16 code unit order", () => {
        // U+E000 encodes as EE 80 80 and U+10000 as F0 90 80 80, so UTF-8 orders them E000 first; UTF-16 encodes U+10000 as the surrogate pair D800 DC00, which sorts before E000.
        const f = fixture();
        const files = f.manifest.files as Record<string, unknown>[];
        const bmp = addPayloadFile(f, "payload/\uE000", "bmp private-use name\n");
        const astral = addPayloadFile(f, "payload/\u{10000}", "astral name\n");

        writeManifest(f, { ...f.manifest, files: [...files, bmp, astral] });
        expect(prepare(f, true)?.kind).toBe("retained-fd");

        writeManifest(f, { ...f.manifest, files: [...files, astral, bmp] });
        expect(() => prepare(f, true)).toThrow(/file entry is invalid/);
    });

    test("launcher digest drift fails closed without staging", () => {
        const f = fixture();
        const files = f.manifest.files as Record<string, unknown>[];
        writeManifest(f, {
            ...f.manifest,
            files: [{ ...files[0], sha256: "f".repeat(64) }, files[1]],
        });
        expect(() => prepare(f, true)).toThrow(/launcher source digest mismatch/);
    });

    test("a start check with a staged launcher opens no payload file, whatever bytes one of them has", () => {
        const f = fixture();
        const staged = prepare(f, true);
        const payload = join(f.packageDir, "payload");
        // The same size, so that the bytes alone differ from the manifest.
        writeFileSync(join(payload, "model", "model.onnx"), "qualified MODEL bytes\n");

        const opened: string[] = [];
        const openFile = fs.openSync;
        const open = spyOn(fs, "openSync").mockImplementation((file, flags, mode) => {
            opened.push(String(file));
            return openFile(file, flags, mode);
        });
        try {
            expect(prepare(f, true)).toMatchObject({
                retained: { path: staged?.retained.path },
                payloadManifestDigest: f.manifestDigest,
                payloadDir: f.packageDir,
            });
        } finally {
            open.mockRestore();
        }
        expect(opened).toContain(f.manifestPath);
        expect(opened.filter((file) => file.startsWith(payload + sep))).toEqual([]);
    });

    test("a payload file of another size and a link in its place fail before staging", () => {
        const f = fixture();
        const modelPath = join(f.packageDir, "payload", "model", "model.onnx");
        writeFileSync(modelPath, "mutated model bytes\n", { mode: 0o644 });
        expect(() => prepare(f, true)).toThrow(/metadata does not match/);

        rmSync(modelPath);
        symlinkSync(join(f.packageDir, "payload", "bin", "eidnara-host"), modelPath);
        expect(() => prepare(f, true)).toThrow(/metadata does not match/);
    });

    test("resolveVerifiedPayload returns the verified package directory", () => {
        const f = fixture();
        expect(
            resolveVerifiedPayload({
                declaringParentRoot: f.parentRoot,
                target: "linux-x64-gnu",
            }).payloadDir,
        ).toBe(f.packageDir);
    });
});
