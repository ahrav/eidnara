import { afterEach, expect, test } from "bun:test";
import { createHash } from "node:crypto";
import {
    chmodSync,
    lstatSync,
    mkdirSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    realpathSync,
    renameSync,
    rmSync,
    statSync,
    symlinkSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import lock from "../../../../release/production-inputs.lock.json";
import { ensurePiInstall, piClosureEntrypoint } from "./harness-runtime";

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

test("an owner-private install is reused, and matching pins under a group-writable prefix are replaced", () => {
    const cache = scratch("pi-install-cache-");
    const calls: string[] = [];
    const ensure = () => ensurePiInstall({ cacheRoot: cache, manifest, install: installer(calls) });
    const root = ensure();
    expect(root).toBe(join(cache, PREFIX_NAME, "lib"));
    expect(readFileSync(join(root, ENTRY), "utf8")).toBe(BYTES);
    expect(ensure()).toBe(root);
    expect(calls.length).toBe(1);
    chmodSync(join(cache, PREFIX_NAME), 0o775);
    expect(ensure()).toBe(root);
    expect(calls.length).toBe(2);
    expect(statSync(join(cache, PREFIX_NAME)).mode & 0o022).toBe(0);
    expect(readdirSync(cache)).toEqual([PREFIX_NAME]);
});

test("matching pins below a linked directory are a cache miss", () => {
    const cache = scratch("pi-install-cache-");
    const calls: string[] = [];
    const ensure = () => ensurePiInstall({ cacheRoot: cache, manifest, install: installer(calls) });
    const root = ensure();
    const scope = join(root, "node_modules/@sample");
    const moved = join(cache, "scope-elsewhere");
    renameSync(scope, moved);
    symlinkSync(moved, scope);
    expect(readFileSync(join(root, ENTRY), "utf8")).toBe(BYTES);
    expect(ensure()).toBe(root);
    expect(calls.length).toBe(2);
    expect(lstatSync(join(root, "node_modules/@sample")).isDirectory()).toBe(true);
});

test("a cache another user can write is refused", () => {
    const cache = scratch("pi-install-cache-");
    chmodSync(cache, 0o777);
    expect(() => ensurePiInstall({ cacheRoot: cache, manifest, install: installer([]) })).toThrow(
        "must be a directory this user owns that no other user can write",
    );
});

test("an install unlike its pins publishes nothing and names the file", () => {
    const cache = scratch("pi-install-cache-");
    expect(() =>
        ensurePiInstall({ cacheRoot: cache, manifest, install: installer([], "changed\n") }),
    ).toThrow(`@sample/pi@1.0.0 installed with ${ENTRY} unlike its pin`);
    expect(readdirSync(cache)).toEqual([]);
});

test("two runs on a cold cache both return an intact tree", async () => {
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
            `    while (!existsSync(${JSON.stringify(join(signals, "go"))})) Bun.sleepSync(20);`,
            `} });`,
            `console.log(root);`,
        ].join("\n"),
    );
    const first = Bun.spawn([process.execPath, script], { stdout: "pipe", stderr: "pipe" });
    const deadline = Date.now() + 30_000;
    while (!(await Bun.file(join(signals, "started")).exists())) {
        if (Date.now() > deadline) throw new Error("the first run never reached its install");
        await Bun.sleep(20);
    }
    const calls: string[] = [];
    const second = ensurePiInstall({ cacheRoot: cache, manifest, install: installer(calls) });
    writeFileSync(join(signals, "go"), "");
    const firstRoot = (await new Response(first.stdout).text()).trim();
    expect(await first.exited, await new Response(first.stderr).text()).toBe(0);
    expect(calls.length).toBe(1);
    expect(firstRoot).toBe(second);
    expect(readFileSync(join(second, ENTRY), "utf8")).toBe(BYTES);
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
