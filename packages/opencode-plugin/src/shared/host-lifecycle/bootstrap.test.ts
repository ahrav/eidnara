import { describe, expect, spyOn, test } from "bun:test";
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import * as fs from "node:fs";
import {
    chmodSync,
    closeSync,
    existsSync,
    fstatSync,
    linkSync,
    lstatSync,
    mkdirSync,
    mkdtempSync,
    openSync,
    readdirSync,
    readFileSync,
    realpathSync,
    renameSync,
    rmSync,
    symlinkSync,
    truncateSync,
    writeFileSync,
} from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import {
    BootstrapError,
    checkCapacity,
    checkPlatform,
    containedWithin,
    copyExactBytes,
    detectProcSelfFd,
    type PlatformReaders,
    resolvePayloadPackageDir,
    revalidateRetainedBootstrap,
    stageBootstrap,
    unsupportedMachine,
} from "./bootstrap";

function tempDir(prefix: string): string {
    return mkdtempSync(path.join(realpathSync(os.tmpdir()), prefix));
}

function sha256(bytes: Buffer | string): string {
    return createHash("sha256").update(bytes).digest("hex");
}

/**
 * Run `body` without `process.geteuid` to simulate a host whose ownership checks cannot determine a UID.
 */
function withoutGeteuid<T>(body: () => T): T {
    const holder = process as { geteuid?: () => number };
    const original = holder.geteuid;
    holder.geteuid = undefined;
    try {
        return body();
    } finally {
        holder.geteuid = original;
    }
}

/** Run `body` over an empty store. Each staged descriptor stays open until the end, so no inode number is given out twice. */
function withStore(
    body: (at: { store: string; published: string; bytes: Buffer; stage: () => number }) => void,
): void {
    const dir = tempDir("eidnara-stage-publish-");
    const sourcePath = path.join(dir, "launcher");
    const store = path.join(dir, "store");
    const bytes = Buffer.from("made-up launcher\n");
    const expectedSha256 = sha256(bytes);
    const opened: number[] = [];
    try {
        writeFileSync(sourcePath, bytes, { mode: 0o755 });
        mkdirSync(store, { mode: 0o700 });
        body({
            store,
            published: path.join(store, expectedSha256),
            bytes,
            stage: () => {
                const { fd } = stageBootstrap({
                    sourcePath,
                    destDir: store,
                    expectedSha256,
                    availableBytesOverride: 1n << 40n,
                });
                opened.push(fd);
                return fd;
            },
        });
    } finally {
        for (const fd of opened) closeSync(fd);
        rmSync(dir, { recursive: true, force: true });
    }
}

/** Whether two descriptors, or a descriptor and a path under `/proc/self/fd`, are of one file. */
function isSameFile(one: fs.Stats | undefined, other: fs.Stats): boolean {
    return one?.dev === other.dev && one.ino === other.ino;
}

/** How many descriptors of the file behind `fd` this process holds. */
function holdersOf(fd: number): number {
    const held = fstatSync(fd);
    return readdirSync("/proc/self/fd").filter((name) =>
        isSameFile(fs.statSync(`/proc/self/fd/${name}`, { throwIfNoEntry: false }), held),
    ).length;
}

/** Removes `linked` at the given open of the launcher's name, as its stager would. Counts the opens of that name. */
function removeAtOpen(published: string, linked: string, nth: number) {
    const originalOpen = fs.openSync;
    const seen = { opens: 0 };
    const spy = spyOn(fs, "openSync").mockImplementation((file, ...rest) => {
        if (path.basename(String(file)) === path.basename(published) && ++seen.opens === nth) {
            rmSync(linked);
        }
        return originalOpen(file, ...rest);
    });
    return { seen, spy };
}

/* */
function reasonOf(body: () => unknown): string | null {
    try {
        body();
        return null;
    } catch (error) {
        return (error as BootstrapError).reason;
    }
}

// ---------------------------------------------------------------------------

function linuxReaders(overrides: Partial<PlatformReaders> = {}): PlatformReaders {
    return {
        platform: "linux",
        arch: "x64",
        kernelRelease: () => "5.10.230-generic",
        glibcVersion: () => "2.34",
        procSelfFdUsable: () => true,
        ...overrides,
    };
}

describe("platform gate (U3 scenario 5)", () => {
    test("exact-floor Linux passes: kernel 4.18, glibc 2.28, real self-fd", () => {
        const gate = checkPlatform(
            linuxReaders({ kernelRelease: () => "4.18.0", glibcVersion: () => "2.28" }),
        );
        expect(gate).toEqual({ ok: true, target: "linux-x64-gnu" });
    });

    test("below-floor, musl-like, capability-missing, unverifiable, and non-Linux hosts fail", () => {
        const rejected: Array<[string, PlatformReaders]> = [
            ["kernel 4.17", linuxReaders({ kernelRelease: () => "4.17.19" })],
            ["glibc 2.27", linuxReaders({ glibcVersion: () => "2.27" })],
            ["musl (no glibc runtime)", linuxReaders({ glibcVersion: () => null })],
            ["no procfs self-fd", linuxReaders({ procSelfFdUsable: () => false })],
            ["non-x64", linuxReaders({ arch: "arm64" })],
            ["unparseable kernel", linuxReaders({ kernelRelease: () => "next" })],
            ["darwin", linuxReaders({ platform: "darwin" })],
            ["win32", linuxReaders({ platform: "win32" })],
            ["freebsd", linuxReaders({ platform: "freebsd" })],
        ];
        for (const [name, readers] of rejected) {
            const gate = checkPlatform(readers);
            expect({ name, ok: gate.ok }).toEqual({ name, ok: false });
            if (!gate.ok) expect(gate.reason).toBe("unsupported_platform");
        }
    });

    test("a user reads what the machine is, and below a floor what it has and the floor", () => {
        const end =
            ", so memory, search and folding are off here. OpenCode and Pi work as they do without Eidnara.";
        const start = "Eidnara does not support this machine";
        const needs = "Eidnara needs";
        for (const [readers, said] of [
            [{ arch: "riscv64" }, "(linux riscv64, glibc 2.34)"],
            [{ platform: "darwin", glibcVersion: () => null }, "(darwin x64, no glibc)"],
            [
                { kernelRelease: () => "3.10.0-1160.el7.x86_64" },
                `(linux x64, glibc 2.34): its kernel is 3.10.0-1160.el7.x86_64, and ${needs} 4.18 or newer`,
            ],
            [
                { glibcVersion: () => "2.17" },
                `(linux x64, glibc 2.17): its glibc is 2.17, and ${needs} glibc 2.28 or newer`,
            ],
            [
                { glibcVersion: () => null },
                `(linux x64, no glibc): it names no glibc, and ${needs} glibc 2.28 or newer`,
            ],
            [
                { procSelfFdUsable: () => false },
                `(linux x64, glibc 2.34): no program starts from its /proc/self/fd, and ${needs} that`,
            ],
        ] as const)
            expect(
                unsupportedMachine(linuxReaders({ glibcVersion: () => "2.34", ...readers })),
            ).toBe(`${start} ${said}${end}`);
        expect(unsupportedMachine(linuxReaders({}))).toBeUndefined();
    });

    test("the self-fd probe certifies a real procfs", () => {
        if (process.platform !== "linux") return;
        expect(detectProcSelfFd()).toBe(true);
    });
});

// ---------------------------------------------------------------------------

describe("install layout resolution (U3 scenario 4)", () => {
    const PKG = "@eidnara/host-linux-x64-gnu";

    test("a nested physical directory resolves as npm_nested", () => {
        const root = tempDir("eidnara-layout-nested-");
        try {
            const pkgDir = path.join(root, "node_modules", PKG);
            mkdirSync(pkgDir, { recursive: true });
            const resolved = resolvePayloadPackageDir({
                declaringParentRoot: root,
                packageName: PKG,
            });
            expect(resolved).toEqual({ ok: true, layout: "npm_nested", packageDir: pkgDir });
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("a hoisted physical directory within eight parent segments resolves", () => {
        const root = tempDir("eidnara-layout-hoist-");
        try {
            const parent = path.join(root, "node_modules", "@eidnara", "cli");
            mkdirSync(parent, { recursive: true });
            const pkgDir = path.join(root, "node_modules", PKG);
            mkdirSync(pkgDir, { recursive: true });
            const resolved = resolvePayloadPackageDir({
                declaringParentRoot: parent,
                packageName: PKG,
            });
            expect(resolved).toEqual({ ok: true, layout: "npm_hoisted", packageDir: pkgDir });
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("an over-depth hoist is not found: native_payload_missing, no wider search", () => {
        const root = tempDir("eidnara-layout-deep-");
        try {
            let parent = root;
            for (let i = 0; i < 10; i++) parent = path.join(parent, `level-${i}`);
            mkdirSync(parent, { recursive: true });
            mkdirSync(path.join(root, "node_modules", PKG), { recursive: true });
            const resolved = resolvePayloadPackageDir({
                declaringParentRoot: parent,
                packageName: PKG,
            });
            expect(resolved.ok).toBe(false);
            if (!resolved.ok) expect(resolved.reason).toBe("native_payload_missing");
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("a Bun same-install .bun link resolves as bun_physical_link", () => {
        const root = tempDir("eidnara-layout-bun-");
        try {
            const store = path.join(
                root,
                "node_modules",
                ".bun",
                "@eidnara+host-linux-x64-gnu@0.1.0",
                "node_modules",
                PKG,
            );
            mkdirSync(store, { recursive: true });
            mkdirSync(path.join(root, "node_modules", "@eidnara"), { recursive: true });
            symlinkSync(store, path.join(root, "node_modules", PKG));
            const resolved = resolvePayloadPackageDir({
                declaringParentRoot: root,
                packageName: PKG,
            });
            expect(resolved.ok).toBe(true);
            if (resolved.ok) expect(resolved.layout).toBe("bun_physical_link");
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("a cross-install or arbitrary symlink is unsupported_install_layout", () => {
        const root = tempDir("eidnara-layout-cross-");
        const other = tempDir("eidnara-layout-other-");
        try {
            const foreign = path.join(other, "node_modules", PKG);
            mkdirSync(foreign, { recursive: true });
            mkdirSync(path.join(root, "node_modules", "@eidnara"), { recursive: true });
            symlinkSync(foreign, path.join(root, "node_modules", PKG));
            const resolved = resolvePayloadPackageDir({
                declaringParentRoot: root,
                packageName: PKG,
            });
            expect(resolved.ok).toBe(false);
            if (!resolved.ok) expect(resolved.reason).toBe("unsupported_install_layout");
        } finally {
            rmSync(root, { recursive: true, force: true });
            rmSync(other, { recursive: true, force: true });
        }
    });

    test("an explicit external compiled-host root resolves only its physical shape", () => {
        const external = tempDir("eidnara-layout-external-");
        try {
            const pkgDir = path.join(external, "node_modules", PKG);
            mkdirSync(pkgDir, { recursive: true });
            const resolved = resolvePayloadPackageDir({
                packageName: PKG,
                explicitExternalRoot: external,
            });
            expect(resolved).toEqual({
                ok: true,
                layout: "compiled_bun_external",
                packageDir: pkgDir,
            });
            const missing = resolvePayloadPackageDir({
                packageName: PKG,
                explicitExternalRoot: path.join(external, "empty"),
            });
            expect(missing.ok).toBe(false);
            if (!missing.ok) expect(missing.reason).toBe("unsupported_install_layout");
        } finally {
            rmSync(external, { recursive: true, force: true });
        }
    });

    test("a request with neither search root is an unsupported layout", () => {
        const resolved = resolvePayloadPackageDir({ packageName: PKG });
        expect(resolved).toEqual({
            ok: false,
            reason: "unsupported_install_layout",
            detail: "no declaring parent root to walk and no explicit external root",
        });
    });

    test("a regular file at the package path is unsupported_install_layout", () => {
        const root = tempDir("eidnara-layout-file-");
        try {
            mkdirSync(path.join(root, "node_modules", "@eidnara"), { recursive: true });
            writeFileSync(path.join(root, "node_modules", PKG), "not a dir");
            const resolved = resolvePayloadPackageDir({
                declaringParentRoot: root,
                packageName: PKG,
            });
            expect(resolved.ok).toBe(false);
            if (!resolved.ok) expect(resolved.reason).toBe("unsupported_install_layout");
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("a store directory whose name merely ends in node_modules is not certified", () => {
        const root = tempDir("eidnara-layout-bun-suffix-");
        try {
            // `xnode_modules` is not a `node_modules` path component, so the link is not a Bun store path.
            const store = path.join(
                root,
                "node_modules",
                ".bun",
                "@eidnara+host-linux-x64-gnu@0.1.0",
                "xnode_modules",
                ...PKG.split("/"),
            );
            mkdirSync(store, { recursive: true });
            mkdirSync(path.join(root, "node_modules", "@eidnara"), { recursive: true });
            symlinkSync(store, path.join(root, "node_modules", PKG));
            const resolved = resolvePayloadPackageDir({
                declaringParentRoot: root,
                packageName: PKG,
            });
            expect(resolved.ok).toBe(false);
            if (!resolved.ok) expect(resolved.reason).toBe("unsupported_install_layout");
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("an uninspectable nearer candidate stops the walk, never yielding to an ancestor", () => {
        const root = tempDir("eidnara-layout-inaccessible-");
        try {
            // The ancestor contains a real payload directory, but the nearer candidate is behind a self-referential `node_modules` symlink, which fails with `ELOOP` rather than absence and therefore prevents climbing to the ancestor.
            mkdirSync(path.join(root, "node_modules", PKG), { recursive: true });
            const child = path.join(root, "child");
            mkdirSync(child);
            symlinkSync("node_modules", path.join(child, "node_modules"));
            const resolved = resolvePayloadPackageDir({
                declaringParentRoot: child,
                packageName: PKG,
            });
            expect(resolved.ok).toBe(false);
            if (!resolved.ok) expect(resolved.reason).toBe("unsupported_install_layout");
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("a non-directory ancestor component is absence, so the walk still climbs", () => {
        const root = tempDir("eidnara-layout-notdir-");
        try {
            mkdirSync(path.join(root, "node_modules", PKG), { recursive: true });
            const child = path.join(root, "child");
            mkdirSync(child);
            // A regular file at `node_modules` produces `ENOTDIR`, which counts as absence.
            writeFileSync(path.join(child, "node_modules"), "not a dir");
            const resolved = resolvePayloadPackageDir({
                declaringParentRoot: child,
                packageName: PKG,
            });
            expect(resolved).toEqual({
                ok: true,
                layout: "npm_hoisted",
                packageDir: path.join(root, "node_modules", PKG),
            });
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("a dangling ancestor symlink is absence, so the walk still climbs; a redirecting one is refused", () => {
        const root = tempDir("eidnara-layout-dangling-");
        try {
            const hoisted = path.join(root, "node_modules", PKG);
            mkdirSync(hoisted, { recursive: true });

            // A dangling `node_modules` cannot contain the candidate, exactly like a deleted one.
            const dangling = path.join(root, "dangling");
            mkdirSync(dangling);
            symlinkSync(path.join(root, "nonexistent"), path.join(dangling, "node_modules"));
            expect(
                resolvePayloadPackageDir({ declaringParentRoot: dangling, packageName: PKG }),
            ).toEqual({ ok: true, layout: "npm_hoisted", packageDir: hoisted });

            // A `node_modules` symlink that resolves to a foreign install is present, so it does
            // not license climbing, and containment rejects it.
            const foreign = path.join(root, "foreign", "node_modules", PKG);
            mkdirSync(foreign, { recursive: true });
            const redirecting = path.join(root, "redirecting");
            mkdirSync(redirecting);
            symlinkSync(
                path.join(root, "foreign", "node_modules"),
                path.join(redirecting, "node_modules"),
            );
            const resolved = resolvePayloadPackageDir({
                declaringParentRoot: redirecting,
                packageName: PKG,
            });
            expect(resolved.ok).toBe(false);
            if (!resolved.ok) expect(resolved.reason).toBe("unsupported_install_layout");
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("relative install roots are refused before any candidate is inspected", () => {
        // A relative root would resolve against process.cwd(), which the trust contract never consults.
        const root = tempDir("eidnara-layout-relative-");
        const previousCwd = process.cwd();
        try {
            mkdirSync(path.join(root, "node_modules", PKG), { recursive: true });
            process.chdir(root);
            const nested = resolvePayloadPackageDir({ declaringParentRoot: ".", packageName: PKG });
            expect(nested.ok).toBe(false);
            if (!nested.ok) expect(nested.reason).toBe("unsupported_install_layout");

            const external = resolvePayloadPackageDir({
                declaringParentRoot: root,
                packageName: PKG,
                explicitExternalRoot: ".",
            });
            expect(external.ok).toBe(false);
            if (!external.ok) expect(external.reason).toBe("unsupported_install_layout");

            // The same install certifies once addressed absolutely.
            const absolute = resolvePayloadPackageDir({
                declaringParentRoot: root,
                packageName: PKG,
            });
            expect(absolute.ok).toBe(true);
        } finally {
            process.chdir(previousCwd);
            rmSync(root, { recursive: true, force: true });
        }
    });
});

// ---------------------------------------------------------------------------

describe("capacity preflight (U3 scenario 7)", () => {
    const MIB = 1024n * 1024n;

    test("exactly required + reserve passes; one byte below fails", () => {
        const required = 100n * MIB;
        const reserve = 256n * MIB;
        expect(checkCapacity(required, required + reserve)).toEqual({ ok: true });
        const below = checkCapacity(required, required + reserve - 1n);
        expect(below.ok).toBe(false);
        if (!below.ok) expect(below.reason).toBe("insufficient_storage");
    });

    test("ten-percent reserve governs above the 256 MiB floor with ceiling division", () => {
        const required = 4000n * MIB;
        const reserve = 400n * MIB;
        expect(checkCapacity(required, required + reserve)).toEqual({ ok: true });
        expect(checkCapacity(required, required + reserve - 1n).ok).toBe(false);
        const odd = 2561n * MIB + 3n;
        const oddReserve = (odd + 9n) / 10n;
        expect(checkCapacity(odd, odd + oddReserve)).toEqual({ ok: true });
        expect(checkCapacity(odd, odd + oddReserve - 1n).ok).toBe(false);
    });

    test("impossible requirements are native_payload_invalid, not storage failures", () => {
        for (const bad of [-1n, 1n << 61n]) {
            const verdict = checkCapacity(bad, 1n << 62n);
            expect(verdict.ok).toBe(false);
            if (!verdict.ok) expect(verdict.reason).toBe("native_payload_invalid");
        }
        const negativeAvailable = checkCapacity(1n, -1n);
        expect(negativeAvailable.ok).toBe(false);
    });
});

// ---------------------------------------------------------------------------

describe("bootstrap staging (U3 scenarios 3 and 6)", () => {
    test.each([
        ["identical", null],
        ["wrong-bytes", "digest mismatch"],
        ["owner-writable", "owner-writable"],
        ["symlink", "not openable"],
        ["extra-link", "not single-link"],
        ["continuous", "identity drifted"],
    ] as const)("concurrent publisher replacement %s is bounded and fully validated", (kind, failure) => {
        const dir = tempDir("eidnara-stage-race-");
        const source = path.join(dir, "launcher");
        const bytes = Buffer.from("concurrent-launcher\n");
        const digest = sha256(bytes);
        const store = path.join(dir, "store");
        const finalPath = path.join(store, digest);
        writeFileSync(source, bytes, { mode: 0o755 });
        const originalStat = fs.lstatSync;
        let replacements = 0;
        const stat = spyOn(fs, "lstatSync").mockImplementation((file, options) => {
            if (
                typeof file === "string" &&
                file.startsWith("/proc/self/fd/") &&
                path.basename(file) === digest &&
                (replacements === 0 || kind === "continuous")
            ) {
                replacements++;
                const winner = path.join(store, `concurrent-winner-${replacements}`);
                if (kind === "symlink") {
                    symlinkSync(source, winner);
                } else {
                    writeFileSync(winner, kind === "wrong-bytes" ? "wrong launcher\n" : bytes, {
                        mode: kind === "owner-writable" ? 0o700 : 0o500,
                    });
                    if (kind === "extra-link") linkSync(winner, path.join(store, "extra-link"));
                }
                renameSync(winner, finalPath);
            }
            return originalStat(file, options);
        });
        try {
            const options = {
                sourcePath: source,
                destDir: store,
                expectedSha256: digest,
                availableBytesOverride: 1n << 40n,
            };
            if (failure !== null) {
                expect(() => stageBootstrap(options)).toThrow(failure);
            } else {
                const staged = stageBootstrap(options);
                try {
                    expect(fstatSync(staged.fd).ino).toBe(originalStat(finalPath).ino);
                    expect(fstatSync(staged.fd).nlink).toBe(1);
                    expect(fstatSync(staged.fd).mode & 0o777).toBe(0o500);
                    expect(readFileSync(staged.fd)).toEqual(bytes);
                    expect(staged.sha256).toBe(digest);
                } finally {
                    closeSync(staged.fd);
                }
            }
            expect(replacements).toBe(kind === "continuous" ? 3 : 1);
        } finally {
            stat.mockRestore();
            rmSync(dir, { recursive: true, force: true });
        }
    });

    test.each([
        false,
        true,
    ])("writes and cleans up through the admitted directory even after its name moves (digest mismatch: %s)", (mismatch) => {
        const dir = tempDir("eidnara-stage-move-");
        const source = path.join(dir, "launcher");
        const named = path.join(dir, "store");
        const held = path.join(dir, "held");
        const bytes = Buffer.from("launcher bytes\n");
        const digest = sha256(mismatch ? "other bytes\n" : bytes);
        writeFileSync(source, bytes, { mode: 0o755 });
        const readDir = fs.readdirSync;
        const write = fs.writeSync;
        let swapped = false;
        const observed: Array<{ held: number; named: number }> = [];
        const scan = spyOn(fs, "readdirSync").mockImplementation((...args) => {
            if (!swapped) {
                swapped = true;
                renameSync(named, held);
                mkdirSync(named, { mode: 0o700 });
            }
            return readDir(...args);
        });
        const copying = spyOn(fs, "writeSync").mockImplementation((...args) => {
            observed.push({ held: readDir(held).length, named: readDir(named).length });
            return write(...args);
        });
        try {
            expect(() =>
                stageBootstrap({
                    sourcePath: source,
                    destDir: named,
                    expectedSha256: digest,
                    availableBytesOverride: 1n << 40n,
                }),
            ).toThrow(
                mismatch ? "launcher source digest mismatch" : "destination identity drifted",
            );
            expect(swapped).toBe(true);
            expect(observed.length).toBeGreaterThan(0);
            expect(observed.every((item) => item.held === 1 && item.named === 0)).toBe(true);
            expect(readDir(named)).toEqual([]);
            expect(readDir(held)).toEqual(mismatch ? [] : [digest]);
            if (!mismatch) expect(readFileSync(path.join(held, digest))).toEqual(bytes);
        } finally {
            copying.mockRestore();
            scan.mockRestore();
            rmSync(dir, { recursive: true, force: true });
        }
    });

    // Rejects a rename of each stager's copy over the name, and a publish that leaves the staged name beside it.
    test("a staged copy never replaces a whole launcher", () => {
        withStore(({ store, published, stage }) => {
            const first = stage();
            const second = stage();
            expect(fstatSync(second).ino).toBe(fstatSync(first).ino);
            expect(lstatSync(published).ino).toBe(fstatSync(first).ino);
            expect(lstatSync(published).nlink).toBe(1);
            expect(readdirSync(store)).toEqual([path.basename(published)]);
            // The check of the taken name leaves no descriptor open beside the two that were returned.
            expect(holdersOf(first)).toBe(2);
        });
    });

    // Rejects a publish by link that checks a taken name fewer or more than three times.
    test.each([
        [2, 3, true],
        [3, 4, true],
        [4, 4, false],
    ])("a neighbour that checks in the moment of two links is served (gone at open %i)", (nth, opens, isKept) => {
        withStore(({ store, published, stage }) => {
            const first = stage();
            const linked = path.join(store, ".staging-4194305-1-1");
            linkSync(published, linked);
            const { seen, spy } = removeAtOpen(published, linked, nth);
            let second: number;
            try {
                second = stage();
            } finally {
                spy.mockRestore();
            }
            expect(fstatSync(second).ino === fstatSync(first).ino).toBe(isKept);
            expect(lstatSync(published).ino).toBe(fstatSync(second).ino);
            // The tries that meet both links, the one that passes if any, and the check behind the publish.
            expect(seen.opens).toBe(opens);
            expect(readdirSync(store)).toEqual([path.basename(published)]);
        });
    });

    // Rejects a close error that counts as a failed check: here it falls on the last try.
    test("a whole launcher stays where its descriptor closes with an error", () => {
        withStore(({ store, published, stage }) => {
            const first = stage();
            const held = fstatSync(first);
            const linked = path.join(store, ".staging-4194305-1-1");
            linkSync(published, linked);
            const originalClose = fs.closeSync;
            const { seen, spy } = removeAtOpen(published, linked, 3);
            const close = spyOn(fs, "closeSync").mockImplementation((fd) => {
                const isLauncher = isSameFile(fstatSync(fd), held);
                originalClose(fd);
                if (isLauncher) throw Object.assign(new Error("EIO: made up"), { code: "EIO" });
            });
            let second: number;
            try {
                second = stage();
            } finally {
                close.mockRestore();
                spy.mockRestore();
            }
            expect(fstatSync(second).ino).toBe(held.ino);
            expect(lstatSync(published).ino).toBe(held.ino);
            expect(seen.opens).toBe(4);
        });
    });

    // Rejects a stager that keeps a launcher which stopped being whole behind the look at its open file: the check behind
    // the publish would then refuse this start.
    test.each([
        ["loses the right to be run", (published: string) => chmodSync(published, 0o400), []],
        [
            "gains a second link that stays",
            (published: string) => linkSync(published, `${published}-second`),
            ["-second"],
        ],
    ])("a launcher that %s during the check is replaced", (_, change, left) => {
        withStore(({ store, published, stage }) => {
            const first = stage();
            const originalStat = fs.lstatSync;
            let changes = 0;
            const stat = spyOn(fs, "lstatSync").mockImplementation((file, options) => {
                if (path.basename(String(file)) === path.basename(published) && changes++ === 0) {
                    change(published);
                }
                return originalStat(file, options);
            });
            let second: number;
            try {
                second = stage();
            } finally {
                stat.mockRestore();
            }
            expect(changes).toBeGreaterThan(0);
            expect(holdersOf(first)).toBe(1);
            expect(fstatSync(second).ino).not.toBe(fstatSync(first).ino);
            expect(lstatSync(published).ino).toBe(fstatSync(second).ino);
            expect(fstatSync(second).mode & 0o777).toBe(0o500);
            const name = path.basename(published);
            expect(readdirSync(store).sort()).toEqual([name, ...left.map((end) => name + end)]);
        });
    });

    // Rejects a stager that leaves both names where a link was made and still answered an error: a rename of two names
    // of one file does nothing.
    test.each([
        "EEXIST",
        "EIO",
    ])("a link that was made and answers %s is served by its own file", (code) => {
        withStore(({ store, published, stage }) => {
            const originalLink = fs.linkSync;
            const link = spyOn(fs, "linkSync").mockImplementation((from, to) => {
                originalLink(from, to);
                throw Object.assign(new Error(`${code}: made up`), { code });
            });
            let staged: number;
            try {
                staged = stage();
            } finally {
                link.mockRestore();
            }
            expect(lstatSync(published).ino).toBe(fstatSync(staged).ino);
            expect(lstatSync(published).nlink).toBe(1);
            expect(readdirSync(store)).toEqual([path.basename(published)]);
        });
    });

    // Rejects a stager that is refused over a whole launcher because its own copy went away during the check: a stager in
    // another process namespace takes this one for dead and reclaims it.
    test("a stager whose copy goes away while it checks a taken name is served", () => {
        withStore(({ store, published, stage }) => {
            const first = stage();
            const originalStat = fs.lstatSync;
            const removed: string[] = [];
            const stat = spyOn(fs, "lstatSync").mockImplementation((file, options) => {
                if (path.basename(String(file)) === path.basename(published)) {
                    for (const name of readdirSync(store)) {
                        if (!name.startsWith(".staging-")) continue;
                        rmSync(path.join(store, name));
                        removed.push(name);
                    }
                }
                return originalStat(file, options);
            });
            try {
                expect(fstatSync(stage()).ino).toBe(fstatSync(first).ino);
            } finally {
                stat.mockRestore();
            }
            expect(removed).toHaveLength(1);
            expect(lstatSync(published).ino).toBe(fstatSync(first).ino);
            expect(readdirSync(store)).toEqual([path.basename(published)]);
        });
    });

    // Rejects a removal that drops the disk's error, its code or its place, or that is not tried again on the way out: the
    // launcher would keep two links, or a full disk would read as a damaged package.
    test.each([
        ["ENOSPC", "insufficient_storage", false],
        ["EIO", "native_payload_invalid", true],
    ])("a staged name that cannot be removed is told with the disk's own answer (%s)", (code, reason, isPlaced) => {
        withStore(({ store, published, stage }) => {
            const originalUnlink = fs.unlinkSync;
            let removals = 0;
            const unlink = spyOn(fs, "unlinkSync").mockImplementation((file) => {
                if (removals++ > 0) return originalUnlink(file);
                throw Object.assign(new Error(`${code}: made up, unlink`), { code });
            });
            let refusal: unknown;
            try {
                stage();
            } catch (error) {
                refusal = error;
            } finally {
                unlink.mockRestore();
            }
            const staging = isPlaced ? { directory: store, fault: `${code}: made up` } : undefined;
            expect(refusal).toBeInstanceOf(BootstrapError);
            expect(refusal).toMatchObject({ reason, staging });
            expect(readdirSync(store)).toEqual([path.basename(published)]);
            expect(lstatSync(published).nlink).toBe(1);
        });
    });

    // Rejects a stager that trusts whatever holds the name, one that mends the file in place, and one that clears the
    // name ahead of its own copy: a neighbour's check would then find no launcher.
    test("anything else at the name is replaced, and a damaged launcher is still refused", () => {
        withStore(({ store, published, bytes, stage }) => {
            const inodeAt = (file: fs.PathLike) =>
                lstatSync(file, { throwIfNoEntry: false })?.ino ?? null;
            const originalRename = fs.renameSync;
            const renames: Array<{ copy: number | null; over: number | null }> = [];
            const rename = spyOn(fs, "renameSync").mockImplementation((from, to) => {
                renames.push({ copy: inodeAt(from), over: inodeAt(to) });
                originalRename(from, to);
            });
            try {
                writeFileSync(published, "other bytes\n", { mode: 0o500 });
                const damaged = lstatSync(published).ino;
                const first = stage();
                expect(readFileSync(published)).toEqual(bytes);
                expect(lstatSync(published).ino).toBe(fstatSync(first).ino);
                expect(readdirSync(store)).toEqual([path.basename(published)]);

                // A stager that died between its link and its removal: no process can have this pid.
                const dead = path.join(store, ".staging-4194305-1-1");
                linkSync(published, dead);
                const second = stage();
                expect(fstatSync(second).ino).not.toBe(fstatSync(first).ino);
                expect(lstatSync(published).ino).toBe(fstatSync(second).ino);
                expect(lstatSync(dead).ino).toBe(fstatSync(first).ino);
                // The damaged file held the name until the copy took it.
                expect(renames).toEqual([
                    { copy: fstatSync(first).ino, over: damaged },
                    { copy: fstatSync(second).ino, over: fstatSync(first).ino },
                ]);

                // The dead stager's name has one link now, so the next staging reclaims it.
                expect(fstatSync(stage()).ino).toBe(fstatSync(second).ino);
                expect(lstatSync(published).ino).toBe(fstatSync(second).ino);
                expect(readdirSync(store)).toEqual([path.basename(published)]);
            } finally {
                rename.mockRestore();
            }
        });
    });

    // Rejects a start that fails on a file system without links, and one that copies the bytes to the name there.
    test.each(["EPERM", "EOPNOTSUPP"])("a store without links publishes as today (%s)", (code) => {
        withStore(({ store, published, bytes, stage }) => {
            const copies: number[] = [];
            const link = spyOn(fs, "linkSync").mockImplementation((staged) => {
                copies.push(lstatSync(staged).ino);
                throw Object.assign(new Error("no links here"), { code });
            });
            try {
                const staged = stage();
                expect(copies).toEqual([fstatSync(staged).ino]);
                expect(lstatSync(published).ino).toBe(fstatSync(staged).ino);
                // Over a whole launcher as well: the name is looked at only where the link answers `EEXIST`.
                const next = stage();
                expect(copies).toEqual([fstatSync(staged).ino, fstatSync(next).ino]);
                expect(copies[1]).not.toBe(copies[0]);
                expect(lstatSync(published).ino).toBe(fstatSync(next).ino);
            } finally {
                link.mockRestore();
            }
            expect(readFileSync(published)).toEqual(bytes);
            expect(readdirSync(store)).toEqual([path.basename(published)]);
        });
    });

    test("a regular source stages into a single-link owner-only executable", () => {
        const dir = tempDir("eidnara-stage-");
        try {
            const source = path.join(dir, "launcher");
            const bytes = Buffer.from("#!/bin/true\nlauncher-bytes\n");
            writeFileSync(source, bytes, { mode: 0o755 });
            const staged = stageBootstrap({
                sourcePath: source,
                destDir: path.join(dir, "store"),
                expectedSha256: sha256(bytes),
                availableBytesOverride: 1n << 40n,
            });
            closeSync(staged.fd);
            const stat = lstatSync(staged.path);
            expect(stat.nlink).toBe(1);
            expect(stat.mode & 0o777).toBe(0o500);
            expect(readFileSync(staged.path)).toEqual(bytes);
        } finally {
            rmSync(dir, { recursive: true, force: true });
        }
    });

    test("a hardlinked package-cache source is accepted and yields independent bytes", () => {
        const dir = tempDir("eidnara-stage-hardlink-");
        try {
            const original = path.join(dir, "cache-object");
            const bytes = Buffer.from("hardlinked-launcher\n");
            writeFileSync(original, bytes, { mode: 0o644 });
            const linked = path.join(dir, "pkg-launcher");
            linkSync(original, linked);
            expect(lstatSync(linked).nlink).toBe(2);
            const staged = stageBootstrap({
                sourcePath: linked,
                destDir: path.join(dir, "store"),
                expectedSha256: sha256(bytes),
                availableBytesOverride: 1n << 40n,
            });
            closeSync(staged.fd);
            const stagedStat = lstatSync(staged.path);
            expect(stagedStat.nlink).toBe(1);
            expect(stagedStat.ino).not.toBe(lstatSync(original).ino);
        } finally {
            rmSync(dir, { recursive: true, force: true });
        }
    });

    test("symlink and FIFO sources are rejected before any output exists", () => {
        const dir = tempDir("eidnara-stage-hazard-");
        try {
            const real = path.join(dir, "real");
            writeFileSync(real, "bytes");
            const link = path.join(dir, "link");
            symlinkSync(real, link);
            expect(() =>
                stageBootstrap({
                    sourcePath: link,
                    destDir: path.join(dir, "store"),
                    expectedSha256: "b".repeat(64),
                    availableBytesOverride: 1n << 40n,
                }),
            ).toThrow(BootstrapError);
            const fifo = path.join(dir, "fifo");
            execFileSync("mkfifo", [fifo]);
            let fifoError: BootstrapError | null = null;
            try {
                stageBootstrap({
                    sourcePath: fifo,
                    destDir: path.join(dir, "store"),
                    expectedSha256: "b".repeat(64),
                    availableBytesOverride: 1n << 40n,
                });
            } catch (error) {
                fifoError = error as BootstrapError;
            }
            expect(fifoError).toBeInstanceOf(BootstrapError);
        } finally {
            rmSync(dir, { recursive: true, force: true });
        }
    });

    test("a digest mismatch stages nothing at the final name", () => {
        const dir = tempDir("eidnara-stage-digest-");
        try {
            const source = path.join(dir, "launcher");
            writeFileSync(source, "actual-bytes");
            const wrong = "c".repeat(64);
            expect(() =>
                stageBootstrap({
                    sourcePath: source,
                    destDir: path.join(dir, "store"),
                    expectedSha256: wrong,
                    availableBytesOverride: 1n << 40n,
                }),
            ).toThrow(BootstrapError);
            expect(() => lstatSync(path.join(dir, "store", wrong))).toThrow();
        } finally {
            rmSync(dir, { recursive: true, force: true });
        }
    });

    test("insufficient capacity fails before the temp is created", () => {
        const dir = tempDir("eidnara-stage-capacity-");
        try {
            const source = path.join(dir, "launcher");
            writeFileSync(source, "bytes");
            let reason: string | null = null;
            try {
                stageBootstrap({
                    sourcePath: source,
                    destDir: path.join(dir, "store"),
                    expectedSha256: sha256("bytes"),
                    availableBytesOverride: 0n,
                });
            } catch (error) {
                reason = (error as BootstrapError).reason;
            }
            expect(reason).toBe("insufficient_storage");
        } finally {
            rmSync(dir, { recursive: true, force: true });
        }
    });

    test("a present but unopenable launcher source is invalid, not missing", () => {
        // Only true absence returns `native_payload_missing` / `install_native_payload`; a present source that cannot be opened safely is untrustworthy rather than missing.
        const dir = tempDir("eidnara-stage-present-invalid-");
        try {
            const real = path.join(dir, "real-launcher");
            writeFileSync(real, "bytes");
            const link = path.join(dir, "launcher-link");
            symlinkSync(real, link);
            const reasonFor = (sourcePath: string): string | null => {
                try {
                    stageBootstrap({
                        sourcePath,
                        destDir: path.join(dir, "store"),
                        expectedSha256: sha256("bytes"),
                        availableBytesOverride: 1n << 40n,
                    });
                } catch (error) {
                    return (error as BootstrapError).reason;
                }
                return null;
            };
            // O_NOFOLLOW rejects the symlink with ELOOP: present, untrustworthy.
            expect(reasonFor(link)).toBe("native_payload_invalid");
            expect(reasonFor(path.join(dir, "no-such-launcher"))).toBe("native_payload_missing");
            // ENOTDIR: a regular file where a launcher-path directory belongs makes the package invalid rather than missing.
            expect(reasonFor(path.join(real, "under-a-file"))).toBe("native_payload_invalid");
        } finally {
            rmSync(dir, { recursive: true, force: true });
        }
    });

    test("containment holds at the filesystem root and at name boundaries", () => {
        // Containment failures and missing candidates bypass `resolvePayloadPackageDir`, so tests pass direct paths.
        // Direct paths distinguish containment failures from missing candidates.
        const dir = tempDir("eidnara-contained-");
        try {
            const fsRoot = path.parse(dir).root;
            // `realpath("/")` is `/`; appending a separator produces `//`, so a string-prefix containment test rejects every descendant.
            expect(containedWithin(fsRoot, "/tmp")).toBe(true);
            expect(containedWithin(fsRoot, fsRoot)).toBe(true);

            // A sibling whose name merely starts with the root's name is outside the root.
            // Containment requires the root itself or a path beginning with the root followed by a separator; a sibling sharing the root's prefix is outside.
            // all.
            const app = path.join(dir, "app");
            const application = path.join(dir, "application");
            mkdirSync(path.join(app, "inside"), { recursive: true });
            mkdirSync(path.join(application, "inside"), { recursive: true });
            expect(containedWithin(app, path.join(app, "inside"))).toBe(true);
            expect(containedWithin(app, app)).toBe(true);
            expect(containedWithin(app, path.join(application, "inside"))).toBe(false);
            // A parent is not contained in its own child.
            expect(containedWithin(path.join(app, "inside"), app)).toBe(false);
            // An unresolvable side is not containment.
            expect(containedWithin(app, path.join(app, "no-such-entry"))).toBe(false);
        } finally {
            rmSync(dir, { recursive: true, force: true });
        }
    });

    test("a payload reached through a symlinked ancestor is not certified", () => {
        // classifyEntry lstat calls follow ancestor symlinks before classifying the final component.
        // A node_modules or scope symlink to another install would certify a foreign package as local.
        const dir = tempDir("eidnara-layout-ancestor-");
        try {
            const pkg = "@eidnara/host-linux-x64-gnu";
            const foreign = path.join(dir, "foreign");
            mkdirSync(path.join(foreign, "node_modules", ...pkg.split("/")), { recursive: true });

            const viaNodeModules = path.join(dir, "root-nm");
            mkdirSync(viaNodeModules, { recursive: true });
            symlinkSync(
                path.join(foreign, "node_modules"),
                path.join(viaNodeModules, "node_modules"),
            );
            const nmVerdict = resolvePayloadPackageDir({
                declaringParentRoot: viaNodeModules,
                packageName: pkg,
            });
            expect(nmVerdict.ok).toBe(false);
            if (!nmVerdict.ok) expect(nmVerdict.reason).toBe("unsupported_install_layout");

            const viaScope = path.join(dir, "root-scope");
            mkdirSync(path.join(viaScope, "node_modules"), { recursive: true });
            symlinkSync(
                path.join(foreign, "node_modules", "@eidnara"),
                path.join(viaScope, "node_modules", "@eidnara"),
            );
            const scopeVerdict = resolvePayloadPackageDir({
                declaringParentRoot: viaScope,
                packageName: pkg,
            });
            expect(scopeVerdict.ok).toBe(false);

            // An external root may not escape its declared root.
            const extRoot = path.join(dir, "ext");
            mkdirSync(extRoot, { recursive: true });
            symlinkSync(path.join(foreign, "node_modules"), path.join(extRoot, "node_modules"));
            const extVerdict = resolvePayloadPackageDir({
                declaringParentRoot: path.join(dir, "unused"),
                packageName: pkg,
                explicitExternalRoot: extRoot,
            });
            expect(extVerdict.ok).toBe(false);

            // Containment, rather than canonical equality, permits ancestor symlinks that resolve inside the install.
            const honest = path.join(dir, "root-ok");
            mkdirSync(path.join(honest, "real", "node_modules", ...pkg.split("/")), {
                recursive: true,
            });
            symlinkSync(
                path.join(honest, "real", "node_modules"),
                path.join(honest, "node_modules"),
            );
            const okVerdict = resolvePayloadPackageDir({
                declaringParentRoot: honest,
                packageName: pkg,
            });
            expect(okVerdict.ok).toBe(true);
        } finally {
            rmSync(dir, { recursive: true, force: true });
        }
    });

    test("the staging copy is bounded by the preflighted size, not the live EOF", () => {
        // expectedBytes must equal the source's current size; a mismatch indicates mutation after preflight.
        // A source larger than expectedBytes grew after preflight; a smaller source was truncated.
        // Reject size mismatches because the source changed after preflight.
        const dir = tempDir("eidnara-copy-exact-");
        try {
            const source = path.join(dir, "launcher");
            writeFileSync(source, "a".repeat(8192));
            const sink = path.join(dir, "sink");

            const grownIn = openSync(source, "r");
            const grownOut = openSync(sink, "w");
            try {
                expect(() => copyExactBytes(grownIn, grownOut, 4096, createHash("sha256"))).toThrow(
                    /grew during staging/,
                );
                // The copy wrote no bytes beyond the preflighted size.
                expect(lstatSync(sink).size).toBe(4096);
            } finally {
                closeSync(grownIn);
                closeSync(grownOut);
            }

            const shrunkIn = openSync(source, "r");
            const shrunkOut = openSync(sink, "w");
            try {
                expect(() =>
                    copyExactBytes(shrunkIn, shrunkOut, 16384, createHash("sha256")),
                ).toThrow(/shrank during staging/);
            } finally {
                closeSync(shrunkIn);
                closeSync(shrunkOut);
            }

            // An exact match copies the bytes and hashes what it copied.
            const okIn = openSync(source, "r");
            const okOut = openSync(sink, "w");
            try {
                const hash = createHash("sha256");
                copyExactBytes(okIn, okOut, 8192, hash);
                expect(hash.digest("hex")).toBe(sha256("a".repeat(8192)));
                expect(lstatSync(sink).size).toBe(8192);
            } finally {
                closeSync(okIn);
                closeSync(okOut);
            }
        } finally {
            rmSync(dir, { recursive: true, force: true });
        }
    });

    test("a dangling destination link is invalid, not absent", () => {
        const dir = tempDir("eidnara-stage-unmapped-");
        try {
            const source = path.join(dir, "launcher");
            writeFileSync(source, "bytes");
            const dest = path.join(dir, "store");
            symlinkSync(path.join(dir, "nonexistent-target"), dest);
            let error: unknown = null;
            try {
                stageBootstrap({
                    sourcePath: source,
                    destDir: dest,
                    expectedSha256: sha256("bytes"),
                    availableBytesOverride: 1n << 40n,
                });
            } catch (caught) {
                error = caught;
            }
            expect(error).toBeInstanceOf(BootstrapError);
            expect((error as BootstrapError).reason).toBe("native_payload_invalid");
        } finally {
            rmSync(dir, { recursive: true, force: true });
        }
    });

    test("a present but unopenable retained bootstrap is invalid, not missing", () => {
        // An O_NOFOLLOW rejection means the retained path exists but is untrustworthy; report native_payload_invalid, not native_payload_missing.
        const dir = tempDir("eidnara-retained-present-invalid-");
        try {
            const bytes = Buffer.from("retained-launcher\n");
            const digest = sha256(bytes);
            const store = path.join(dir, "store");
            mkdirSync(store, { mode: 0o700 });
            const real = path.join(dir, "elsewhere");
            writeFileSync(real, bytes, { mode: 0o500 });
            // The digest-addressed name is a symlink: present, untrustworthy.
            symlinkSync(real, path.join(store, digest));
            let reason: string | null = null;
            try {
                revalidateRetainedBootstrap(path.join(store, digest), digest);
            } catch (error) {
                reason = (error as BootstrapError).reason;
            }
            expect(reason).toBe("native_payload_invalid");

            let absentReason: string | null = null;
            try {
                revalidateRetainedBootstrap(path.join(store, "f".repeat(64)), "f".repeat(64));
            } catch (error) {
                absentReason = (error as BootstrapError).reason;
            }
            expect(absentReason).toBe("native_payload_missing");
            // An absent store directory is treated as absence, not a fallback.
            expect(
                reasonOf(() =>
                    revalidateRetainedBootstrap("/nonexistent/bootstrap", "d".repeat(64)),
                ),
            ).toBe("native_payload_missing");

            // ENOTDIR: a regular file where the store directory belongs is a damaged store, not an absent bootstrap.
            const fileStore = path.join(dir, "file-store");
            writeFileSync(fileStore, "not a dir");
            expect(
                reasonOf(() => revalidateRetainedBootstrap(path.join(fileStore, digest), digest)),
            ).toBe("native_payload_invalid");
        } finally {
            rmSync(dir, { recursive: true, force: true });
        }
    });

    test("an owner-writable retained bootstrap is rejected before its digest is trusted", () => {
        // Reject writable retained objects because their bytes can change after hashing.
        // The retained inode can change between hashing and use because nothing snapshots it.
        // An in-place overwrite preserves dev/ino, so the identity re-check cannot detect mutations between hashing and exec.
        const dir = tempDir("eidnara-retained-writable-");
        try {
            const bytes = Buffer.from("retained-launcher\n");
            const source = path.join(dir, "launcher");
            writeFileSync(source, bytes, { mode: 0o755 });
            const staged = stageBootstrap({
                sourcePath: source,
                destDir: path.join(dir, "store"),
                expectedSha256: sha256(bytes),
                availableBytesOverride: 1n << 40n,
            });
            closeSync(staged.fd);
            expect(lstatSync(staged.path).mode & 0o777).toBe(0o500);
            closeSync(revalidateRetainedBootstrap(staged.path, staged.sha256).fd);

            // revalidateRetainedBootstrap rejects owner-writable retained objects even when their digest matches.
            // An owner-writable retained object's digest does not guarantee the bytes executed.
            execFileSync("chmod", ["0700", staged.path]);
            let reason: string | null = null;
            let message = "";
            try {
                revalidateRetainedBootstrap(staged.path, staged.sha256);
            } catch (error) {
                reason = (error as BootstrapError).reason;
                message = (error as Error).message;
            }
            expect(reason).toBe("native_payload_invalid");
            expect(message).toContain("owner-writable");
        } finally {
            rmSync(dir, { recursive: true, force: true });
        }
    });

    test("retained revalidation rejects post-copy mutation, extra links, and open modes", () => {
        const dir = tempDir("eidnara-retained-");
        try {
            const bytes = Buffer.from("retained-launcher\n");
            const source = path.join(dir, "launcher");
            writeFileSync(source, bytes, { mode: 0o755 });
            const staged = stageBootstrap({
                sourcePath: source,
                destDir: path.join(dir, "store"),
                expectedSha256: sha256(bytes),
                availableBytesOverride: 1n << 40n,
            });
            closeSync(staged.fd);

            const revalidated = revalidateRetainedBootstrap(staged.path, staged.sha256);
            closeSync(revalidated.fd);

            linkSync(staged.path, path.join(dir, "extra-link"));
            expect(() => revalidateRetainedBootstrap(staged.path, staged.sha256)).toThrow(
                BootstrapError,
            );
            rmSync(path.join(dir, "extra-link"));

            execFileSync("chmod", ["0755", staged.path]);
            expect(() => revalidateRetainedBootstrap(staged.path, staged.sha256)).toThrow(
                BootstrapError,
            );
            execFileSync("chmod", ["0700", staged.path]);
            writeFileSync(staged.path, "mutated");
            expect(() => revalidateRetainedBootstrap(staged.path, staged.sha256)).toThrow(
                BootstrapError,
            );
        } finally {
            rmSync(dir, { recursive: true, force: true });
        }
    });

    test("a symlinked or group-writable destination is rejected before any output exists", () => {
        const dir = tempDir("eidnara-stage-dest-");
        try {
            const source = path.join(dir, "launcher");
            const bytes = Buffer.from("destination-hardening\n");
            writeFileSync(source, bytes, { mode: 0o755 });
            const digest = sha256(bytes);
            const stage = (destDir: string): string | null =>
                reasonOf(() =>
                    stageBootstrap({
                        sourcePath: source,
                        destDir,
                        expectedSha256: digest,
                        availableBytesOverride: 1n << 40n,
                    }),
                );

            // Destination symlinks redirect staged creation and rename into the link target.
            const realStore = path.join(dir, "real-store");
            mkdirSync(realStore, { mode: 0o700 });
            const symlinkedStore = path.join(dir, "symlinked-store");
            symlinkSync(realStore, symlinkedStore);
            expect(stage(symlinkedStore)).toBe("native_payload_invalid");
            expect(readdirSync(realStore)).toEqual([]);

            // Existing destination directories retain their mode because mkdirSync applies mode only on creation.
            // Existing 0o777 destination directories are rejected before staged creation.
            const openStore = path.join(dir, "open-store");
            mkdirSync(openStore, { mode: 0o700 });
            chmodSync(openStore, 0o777);
            expect(stage(openStore)).toBe("native_payload_invalid");
            expect(readdirSync(openStore)).toEqual([]);

            // Group search or read bits let other users traverse or list the store even without write access.
            const traversableStore = path.join(dir, "traversable-store");
            mkdirSync(traversableStore, { mode: 0o700 });
            chmodSync(traversableStore, 0o750);
            expect(stage(traversableStore)).toBe("native_payload_invalid");
            expect(readdirSync(traversableStore)).toEqual([]);

            const fileStore = path.join(dir, "file-store");
            writeFileSync(fileStore, "not a dir");
            expect(stage(fileStore)).not.toBeNull();

            const goodStore = path.join(dir, "good-store");
            const staged = stageBootstrap({
                sourcePath: source,
                destDir: goodStore,
                expectedSha256: digest,
                availableBytesOverride: 1n << 40n,
            });
            closeSync(staged.fd);
            expect(readFileSync(staged.path)).toEqual(bytes);
        } finally {
            rmSync(dir, { recursive: true, force: true });
        }
    });

    test("a host without process.geteuid is unsupported_platform before any staging effect", () => {
        const dir = tempDir("eidnara-stage-nouid-");
        try {
            const source = path.join(dir, "launcher");
            const bytes = Buffer.from("no-uid-launcher\n");
            writeFileSync(source, bytes, { mode: 0o755 });
            const digest = sha256(bytes);

            const destDir = path.join(dir, "store");
            const stageReason = withoutGeteuid(() =>
                reasonOf(() =>
                    stageBootstrap({
                        sourcePath: source,
                        destDir,
                        expectedSha256: digest,
                        availableBytesOverride: 1n << 40n,
                    }),
                ),
            );
            expect(stageReason).toBe("unsupported_platform");
            expect(existsSync(destDir)).toBe(false);

            const staged = stageBootstrap({
                sourcePath: source,
                destDir: path.join(dir, "ok-store"),
                expectedSha256: digest,
                availableBytesOverride: 1n << 40n,
            });
            closeSync(staged.fd);
            const retainedReason = withoutGeteuid(() =>
                reasonOf(() => revalidateRetainedBootstrap(staged.path, staged.sha256)),
            );
            expect(retainedReason).toBe("unsupported_platform");
        } finally {
            rmSync(dir, { recursive: true, force: true });
        }
    });

    test("staging temps left by dead or reused pids are reclaimed; live and foreign ones are kept", () => {
        const dir = tempDir("eidnara-stage-reclaim-");
        try {
            const source = path.join(dir, "launcher");
            const bytes = Buffer.from("reclaim-launcher\n");
            writeFileSync(source, bytes, { mode: 0o755 });
            const store = path.join(dir, "store");
            mkdirSync(store, { mode: 0o700 });
            const procStat = readFileSync(`/proc/${process.pid}/stat`, "utf8");
            const ownStart = procStat.slice(procStat.lastIndexOf(")") + 2).split(" ")[19];

            // A pid above the kernel's maximum can never name a live process.
            const dead = path.join(store, ".staging-4194305-1-1");
            writeFileSync(dead, "partial");
            // This pid is alive but the start ticks belong to an earlier incarnation of it.
            const reused = path.join(store, `.staging-${process.pid}-1-1`);
            writeFileSync(reused, "from a previous life");
            // Matching pid and start ticks name this process, which is alive.
            const live = path.join(store, `.staging-${process.pid}-${ownStart}-1`);
            writeFileSync(live, "in flight");
            // A directory under the prefix is not a staging temp this code produced.
            const foreign = path.join(store, ".staging-4194305-2-2");
            mkdirSync(foreign);
            // A name outside the prefix grammar is untouched.
            const unrelated = path.join(store, "not-a-temp");
            writeFileSync(unrelated, "keep");

            const staged = stageBootstrap({
                sourcePath: source,
                destDir: store,
                expectedSha256: sha256(bytes),
                availableBytesOverride: 1n << 40n,
            });
            closeSync(staged.fd);

            expect(existsSync(dead)).toBe(false);
            expect(existsSync(reused)).toBe(false);
            expect(existsSync(live)).toBe(true);
            expect(existsSync(foreign)).toBe(true);
            expect(existsSync(unrelated)).toBe(true);
            expect(readFileSync(staged.path)).toEqual(bytes);
        } finally {
            rmSync(dir, { recursive: true, force: true });
        }
    });

    test("an oversized launcher is invalid before any destination effect or hashing", () => {
        const dir = tempDir("eidnara-size-cap-");
        try {
            // A sparse file reports the logical size without allocating blocks, so the
            // test is fast and the cap, not the digest, is what rejects it.
            const oversized = path.join(dir, "oversized");
            writeFileSync(oversized, "", { mode: 0o755 });
            truncateSync(oversized, (1 << 30) + 1);
            const digest = "a".repeat(64);

            const destDir = path.join(dir, "store");
            const stageReason = reasonOf(() =>
                stageBootstrap({
                    sourcePath: oversized,
                    destDir,
                    expectedSha256: digest,
                    availableBytesOverride: 1n << 50n,
                }),
            );
            expect(stageReason).toBe("native_payload_invalid");
            expect(existsSync(destDir)).toBe(false);

            const store = path.join(dir, "retained-store");
            mkdirSync(store, { mode: 0o700 });
            const retained = path.join(store, digest);
            writeFileSync(retained, "", { mode: 0o500 });
            execFileSync("chmod", ["0700", retained]);
            truncateSync(retained, (1 << 30) + 1);
            execFileSync("chmod", ["0500", retained]);
            const retainedReason = reasonOf(() => revalidateRetainedBootstrap(retained, digest));
            expect(retainedReason).toBe("native_payload_invalid");
        } finally {
            rmSync(dir, { recursive: true, force: true });
        }
    });
});
