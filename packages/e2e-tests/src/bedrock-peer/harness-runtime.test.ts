import { afterEach, expect, spyOn, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import * as fs from "node:fs";
import {
    chmodSync,
    existsSync,
    mkdirSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    realpathSync,
    renameSync,
    rmSync,
    symlinkSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import lock from "../../../../release/production-inputs.lock.json";
import { ensurePiInstall, piClosureEntrypoint, requireStartedOpencode } from "./harness-runtime";

const temporary: string[] = [];
afterEach(() => {
    for (const root of temporary.splice(0)) rmSync(root, { recursive: true, force: true });
});

function scratch(prefix: string): string {
    const root = realpathSync(mkdtempSync(join(tmpdir(), prefix)));
    temporary.push(root);
    return root;
}

const ENTRY = "node_modules/@sample/pi/dist/bundle/cli.js";
const BYTES = "console.log(42);\n";
const PREFIX_NAME = `pi-${lock.harnesses.pi.closure.sha256}`;

const manifest = {
    source_roots: ["pi-install", "runtime"],
    executable: null,
    interpreter: "bin/node",
    entrypoint: ENTRY,
    extensions: [],
    package: "@sample/pi",
    version: "1.0.0",
    nodes: [
        {
            path: "bin/node",
            source_root: "runtime",
            source_path: "node",
            kind: "interpreter",
            mode: 0o700,
            size_bytes: 1,
            sha256: "0".repeat(64),
            dependencies: [],
        },
        {
            path: ENTRY,
            source_root: "pi-install",
            source_path: ENTRY,
            kind: "module",
            mode: 0o600,
            size_bytes: Buffer.byteLength(BYTES),
            sha256: createHash("sha256").update(BYTES).digest("hex"),
            dependencies: [],
        },
    ],
};

function installer(calls: string[], bytes = BYTES) {
    return (prefix: string) => {
        calls.push(prefix);
        const file = join(prefix, "lib", ENTRY);
        mkdirSync(dirname(file), { recursive: true });
        writeFileSync(file, bytes);
    };
}

test("the toolchain lookups give a reason where PATH holds neither the command nor a shell", () => {
    // The child process isolates the empty PATH from the test runner.
    const empty = scratch("harness-runtime-path-");
    const probe = `import * as runtime from ${JSON.stringify(join(import.meta.dir, "harness-runtime.ts"))}; console.log(JSON.stringify([runtime.pinnedNodeOnPath(), runtime.pinnedOpencodeOnPath(), runtime.detectHarnessRuntimeSources()]));`;
    const child = spawnSync(process.execPath, ["-e", probe], {
        encoding: "utf8",
        env: { ...process.env, PATH: empty },
    });
    expect(child.stderr).toBe("");
    expect(JSON.parse(child.stdout)).toEqual([
        { ok: false, reason: "node is not on PATH" },
        { ok: false, reason: "opencode is not on PATH" },
        { ok: false, reason: "npm is not on PATH" },
    ]);
});

test("an owner-private install is reused, and a group-writable prefix stops the run and names it", () => {
    const cache = scratch("pi-install-cache-");
    const calls: string[] = [];
    const ensure = () => ensurePiInstall({ cacheRoot: cache, manifest, install: installer(calls) });
    const root = ensure();
    expect(root).toBe(join(cache, PREFIX_NAME, "lib"));
    expect(readFileSync(join(root, ENTRY), "utf8")).toBe(BYTES);
    expect(ensure()).toBe(root);
    expect(calls.length).toBe(1);
    chmodSync(join(cache, PREFIX_NAME), 0o775);
    expect(ensure).toThrow(
        `Pi install ${join(cache, PREFIX_NAME)} is not whole (a prefix another user can write or a link); delete it`,
    );
    expect(calls.length).toBe(1);
    expect(readdirSync(cache)).toEqual([PREFIX_NAME]);
});

test("matching pins below a linked directory stop the run and name the prefix", () => {
    const cache = scratch("pi-install-cache-");
    const calls: string[] = [];
    const ensure = () => ensurePiInstall({ cacheRoot: cache, manifest, install: installer(calls) });
    const root = ensure();
    const scope = join(root, "node_modules/@sample");
    const moved = join(cache, "scope-elsewhere");
    renameSync(scope, moved);
    symlinkSync(moved, scope);
    expect(readFileSync(join(root, ENTRY), "utf8")).toBe(BYTES);
    expect(ensure).toThrow(
        `Pi install ${join(cache, PREFIX_NAME)} is not whole (${ENTRY} below a missing or linked directory)`,
    );
    expect(calls.length).toBe(1);
});

test.skipIf(process.getuid?.() === 0)(
    "an unreadable pinned file stops the run and names the prefix",
    () => {
        const cache = scratch("pi-install-cache-");
        const calls: string[] = [];
        const ensure = () =>
            ensurePiInstall({ cacheRoot: cache, manifest, install: installer(calls) });
        const root = ensure();
        chmodSync(join(root, ENTRY), 0o000);
        expect(ensure).toThrow(`Pi install ${join(cache, PREFIX_NAME)} is not whole (EACCES`);
        expect(calls.length).toBe(1);
    },
);

test("a cache below a directory other users can write is refused before any install step", () => {
    const base = scratch("pi-install-ancestor-");
    const open = join(base, "open");
    mkdirSync(open, { mode: 0o755 });
    const calls: string[] = [];
    const ensure = (cacheRoot: string) =>
        ensurePiInstall({ cacheRoot, manifest, install: installer(calls) });
    const root = ensure(join(open, "cache"));
    expect(calls.length).toBe(1);
    chmodSync(open, 0o777);
    const refusal = `${open} is writable by others or not owned by this user or root`;
    expect(() => ensure(join(open, "cache"))).toThrow(refusal);
    expect(() => ensure(join(open, "cold"))).toThrow(refusal);
    expect(existsSync(join(open, "cold"))).toBe(false);
    expect(calls.length).toBe(1);
    chmodSync(open, 0o755);
    expect(ensure(join(open, "cache"))).toBe(root);
    expect(calls.length).toBe(1);
});

test("the default cache is eidnara/e2e under an absolute XDG_CACHE_HOME", () => {
    const home = scratch("pi-install-xdg-");
    const saved = process.env.XDG_CACHE_HOME;
    process.env.XDG_CACHE_HOME = home;
    try {
        expect(ensurePiInstall({ manifest, install: installer([]) })).toBe(
            join(home, "eidnara/e2e", PREFIX_NAME, "lib"),
        );
    } finally {
        if (saved === undefined) delete process.env.XDG_CACHE_HOME;
        else process.env.XDG_CACHE_HOME = saved;
    }
});

test("a cache another user can write is refused", () => {
    const cache = scratch("pi-install-cache-");
    const ensure = () => ensurePiInstall({ cacheRoot: cache, manifest, install: installer([]) });
    chmodSync(cache, 0o777);
    expect(ensure).toThrow(`${cache} is writable by others or not owned by this user or root`);
    expect(spawnSync("chmod", ["1777", cache]).status).toBe(0);
    expect(ensure).toThrow("must be a directory this user owns with mode 0700");
});

test("the cache must have mode 0700, and a member's mode below it is not asked", () => {
    const cache = scratch("pi-install-cache-");
    const calls: string[] = [];
    const ensure = () => ensurePiInstall({ cacheRoot: cache, manifest, install: installer(calls) });
    const root = ensure();
    chmodSync(join(root, ENTRY), 0o664);
    chmodSync(cache, 0o755);
    expect(ensure).toThrow(
        `Pi install cache ${cache} must be a directory this user owns with mode 0700`,
    );
    chmodSync(cache, 0o700);
    expect(ensure()).toBe(root);
    expect(calls.length).toBe(1);
});

test("a link raced in at a cache component the run creates is refused before any install step", () => {
    for (const raced of ["link", "directory"] as const) {
        const base = scratch("pi-install-raced-");
        const cache = join(base, "middle", "cache");
        const target = join(base, "target");
        mkdirSync(target, { mode: 0o755 });
        const original = fs.mkdirSync;
        const spy = spyOn(fs, "mkdirSync").mockImplementation(((
            path: fs.PathLike,
            options?: fs.Mode | fs.MakeDirectoryOptions | null,
        ) => {
            if (path === cache) {
                if (raced === "link") symlinkSync(target, join(base, "middle"));
                else original(join(base, "middle"), { mode: 0o755 });
            }
            return original(path, options);
        }) as typeof fs.mkdirSync);
        const calls: string[] = [];
        try {
            const ensure = () =>
                ensurePiInstall({ cacheRoot: cache, manifest, install: installer(calls) });
            if (raced === "link") {
                expect(ensure).toThrow(`${join(base, "middle")} is a symbolic link`);
                expect(calls.length).toBe(0);
            } else {
                expect(ensure()).toBe(join(cache, PREFIX_NAME, "lib"));
                expect(calls.length).toBe(1);
            }
        } finally {
            spy.mockRestore();
        }
    }
});

test("a cache named through a link resolves to its real directory, whose ancestors are checked", () => {
    const base = scratch("pi-install-alias-");
    const open = join(base, "open");
    mkdirSync(join(open, "real"), { recursive: true, mode: 0o755 });
    symlinkSync(join(open, "real"), join(base, "alias"));
    const calls: string[] = [];
    const ensure = (name: string) =>
        ensurePiInstall({
            cacheRoot: join(base, "alias", name),
            manifest,
            install: installer(calls),
        });
    expect(ensure("cache")).toBe(join(open, "real", "cache", PREFIX_NAME, "lib"));
    chmodSync(open, 0o777);
    const refusal = `${open} is writable by others or not owned by this user or root`;
    expect(() => ensure("cache")).toThrow(refusal);
    expect(() => ensure("cold")).toThrow(refusal);
    expect(existsSync(join(open, "real", "cold"))).toBe(false);
    expect(calls.length).toBe(1);
});

test("an install unlike its pins publishes nothing and names the file", () => {
    const cache = scratch("pi-install-cache-");
    expect(() =>
        ensurePiInstall({ cacheRoot: cache, manifest, install: installer([], "changed\n") }),
    ).toThrow(`@sample/pi@1.0.0 installed with ${ENTRY} unlike its pin`);
    expect(readdirSync(cache)).toEqual([]);
});

test("of two runs on a cold cache, the first rename publishes and the other run takes it", async () => {
    const cache = scratch("pi-install-cache-");
    const signals = scratch("pi-install-signals-");
    const script = join(signals, "first.ts");
    writeFileSync(
        script,
        [
            `import { existsSync, mkdirSync, writeFileSync } from "node:fs";`,
            `import { dirname, join } from "node:path";`,
            `import { ensurePiInstall } from ${JSON.stringify(join(import.meta.dir, "harness-runtime.ts"))};`,
            `const manifest = ${JSON.stringify(manifest)};`,
            `const root = ensurePiInstall({ cacheRoot: ${JSON.stringify(cache)}, manifest, install: (prefix) => {`,
            `    const file = join(prefix, "lib", ${JSON.stringify(ENTRY)});`,
            `    mkdirSync(dirname(file), { recursive: true });`,
            `    writeFileSync(file, ${JSON.stringify(BYTES)});`,
            `    writeFileSync(${JSON.stringify(join(signals, "started"))}, "");`,
            `    const until = Date.now() + 60_000;`,
            `    while (!existsSync(${JSON.stringify(join(signals, "go"))})) {`,
            `        if (Date.now() > until) process.exit(3);`,
            `        Bun.sleepSync(20);`,
            `    }`,
            `} });`,
            `console.log(root);`,
        ].join("\n"),
    );
    const first = Bun.spawn([process.execPath, script], { stdout: "pipe", stderr: "pipe" });
    try {
        const deadline = Date.now() + 30_000;
        while (!(await Bun.file(join(signals, "started")).exists())) {
            if (Date.now() > deadline) throw new Error("the first run never reached its install");
            await Bun.sleep(20);
        }
        const calls: string[] = [];
        const second = ensurePiInstall({ cacheRoot: cache, manifest, install: installer(calls) });
        writeFileSync(join(signals, "go"), "");
        const [code, stdout, stderr] = await Promise.all([
            first.exited,
            new Response(first.stdout).text(),
            new Response(first.stderr).text(),
        ]);
        expect(code, stderr).toBe(0);
        expect(stdout.trim()).toBe(second);
        expect(calls.length).toBe(1);
        expect(second).toBe(join(cache, PREFIX_NAME, "lib"));
        expect(readFileSync(join(second, ENTRY), "utf8")).toBe(BYTES);
        expect(readdirSync(cache)).toEqual([PREFIX_NAME]);
    } finally {
        if (first.exitCode === null) first.kill();
        await first.exited;
    }
}, 90_000);

test("a run whose rename finds a prefix unlike its pins stops and names it", () => {
    const cache = scratch("pi-install-cache-");
    const prefix = join(cache, PREFIX_NAME);
    expect(() =>
        ensurePiInstall({
            cacheRoot: cache,
            manifest,
            install: (stage) => {
                installer([])(stage);
                mkdirSync(prefix, { mode: 0o700 });
                installer([], "changed\n")(prefix);
            },
        }),
    ).toThrow(`Pi install ${prefix} is not whole (${ENTRY} unlike its pin); delete it`);
    expect(readdirSync(cache)).toEqual([PREFIX_NAME]);
});

test("the Pi arm entrypoint is the file the closure pins as a pi process's bin", () => {
    const closure = JSON.parse(
        readFileSync(
            join(import.meta.dir, "../../../..", lock.harnesses.pi.closure.manifest_path),
            "utf8",
        ),
    ) as { entrypoint: string; nodes: Array<{ path: string; source_root: string }> };
    const anchor = lock.harnesses.pi.closure.anchors["pi-install"].source_path;
    expect(piClosureEntrypoint("/install")).toBe(`/install/${anchor}`);
    const pinned = new Set(
        closure.nodes.filter((node) => node.source_root === "pi-install").map((node) => node.path),
    );
    expect(pinned.has(anchor)).toBe(true);
    expect(pinned.has("node_modules/@earendil-works/pi-coding-agent/dist/cli.js")).toBe(false);
});

test("a wrapper beside the pinned OpenCode is not the pinned OpenCode", () => {
    const root = scratch("started-opencode-");
    const [binary, wrapper] = [join(root, "opencode.exe"), join(root, "opencode")];
    for (const file of [binary, wrapper]) writeFileSync(file, "");
    requireStartedOpencode(binary, { ok: true, root, binary });
    expect(() => requireStartedOpencode(wrapper, { ok: true, root, binary })).toThrow(
        `${wrapper} is not the pinned OpenCode`,
    );
});
