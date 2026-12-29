import { afterEach, expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import {
    copyFileSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, renameSync, rmSync, symlinkSync, writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import {
    NODE_BUILTINS, NODE_PREFIX_ONLY_BUILTINS, canonicalManifest, classifySpecifier, completeRuntimeClosure,
    scanSpecifiers,
} from "./complete-harness-runtime";

const temporary: string[] = [];
afterEach(() => { for (const root of temporary.splice(0)) rmSync(root, { recursive:true, force:true }); });

function scratch(prefix: string): string {
    const root = realpathSync(mkdtempSync(join(tmpdir(), prefix)));
    temporary.push(root);
    return root;
}

const PACKAGE = "node_modules/@sample/cli";
type Edge = { path:string; kind:string };
type PinNode = { path:string; source_path:string; source_root:string; kind:string; dependencies:Edge[] };

/** The fixture models a global npm install of `@sample/cli` whose `sample` bundle requires `helper`, pinned to
 * `1.2.3`. */
function bundleFixture(packageDirectory = PACKAGE) {
    const root = scratch("closure-bundle-");
    const write = (path: string, text: string) => {
        mkdirSync(dirname(join(root,path)), { recursive:true });
        writeFileSync(join(root,path), text);
    };
    const writeJson = (path: string, value: object) => write(path, JSON.stringify(value));
    const entry = `${packageDirectory}/dist/bundle/cli.cjs`;
    writeJson(`${packageDirectory}/package.json`, { name:"@sample/cli", version:"1.0.0",
        bin:{ sample:"./dist/bundle/cli.cjs" }, dependencies:{ helper:"1.2.3", ranged:"^2.0.0" } });
    write(entry, "#!/usr/bin/env node\nconsole.log(require('helper') + require('./chunks/part.cjs'));\n");
    write(`${packageDirectory}/dist/bundle/chunks/part.cjs`, "module.exports = 1;\n");
    write(`${packageDirectory}/dist/unbundled.cjs`, "module.exports = 0;\n");
    writeJson(`${packageDirectory}/node_modules/helper/package.json`, { name:"helper", version:"1.2.3" });
    write(`${packageDirectory}/node_modules/helper/index.js`, "module.exports = 41;\n");
    const skeleton = () => {
        const bytes = readFileSync(join(root,entry));
        const entryNode = { path:entry, source_path:entry, source_root:"install", kind:"module", mode:0o600,
            size_bytes:bytes.length, sha256:createHash("sha256").update(bytes).digest("hex"),
            dependencies:[] as Edge[] };
        const interpreter = { path:"bin/node", source_path:"node", source_root:"runtime", kind:"interpreter",
            mode:0o700, size_bytes:1, sha256:"0".repeat(64), dependencies:[] as Edge[] };
        return { harness:"sample", package:"@sample/cli", version:"1.0.0", entrypoint:entry, interpreter:"bin/node",
            nodes:[interpreter, entryNode] };
    };
    const manifest = skeleton();
    const complete = (input: unknown = manifest, options: { externals?: string[]; exclude?: string[];
        directory?: string; installRoot?: string } = {}) =>
        completeRuntimeClosure(input, { install:options.installRoot ?? root, runtime:"/opt/node/bin" },
            { directory:options.directory ?? "dist/bundle", externals:options.externals ?? ["helper"],
                exclude:options.exclude ?? [] });
    return { root, entry, write, writeJson, manifest, skeleton, complete };
}

function copyRuntime(root: string, manifest: { entrypoint:string; nodes:PinNode[] }): string {
    const copy = scratch("closure-copy-");
    const byPath = new Map(manifest.nodes.map((node) => [node.path, node]));
    const entry = byPath.get(manifest.entrypoint);
    if (!entry) throw new Error("manifest lacks its entrypoint");
    for (const path of [entry.path, ...entry.dependencies.map((edge) => edge.path)]) {
        const node = byPath.get(path);
        if (!node || node.source_root !== "install") continue;
        mkdirSync(dirname(join(copy,node.path)), { recursive:true });
        copyFileSync(join(root,node.source_path),join(copy,node.path));
    }
    return copy;
}

const run = (copy: string, entry: string) => spawnSync("node",[join(copy,entry)],{ encoding:"utf8" });

test("pins the package manifest, every bundle file and each named external, reached by the entrypoint", () => {
    const f = bundleFixture();
    f.write(`${PACKAGE}/dist/bundle/examples/template.html`, "<p>42</p>\n");
    f.write(`${PACKAGE}/dist/bundle/.asset`, "hidden\n");
    f.write(`${PACKAGE}/dist/bundle/test/case.spec.js`, "module.exports = 0;\n");
    f.write(`${PACKAGE}/node_modules/helper/README.md`, "helper\n");
    const original = structuredClone(f.manifest);
    const result = f.complete();
    expect(f.manifest).toEqual(original);
    expect(result.scanned).toEqual(["helper"]);
    expect(result.externals).toEqual(["helper@1.2.3"]);
    const pinned = [
        `${PACKAGE}/dist/bundle/.asset`,
        `${PACKAGE}/dist/bundle/chunks/part.cjs`,
        `${PACKAGE}/dist/bundle/examples/template.html`,
        `${PACKAGE}/dist/bundle/test/case.spec.js`,
        `${PACKAGE}/node_modules/helper/README.md`,
        `${PACKAGE}/node_modules/helper/index.js`,
        `${PACKAGE}/node_modules/helper/package.json`,
        `${PACKAGE}/package.json`,
    ];
    expect(result.added).toEqual(pinned);
    const entry = result.manifest.nodes.find((node) => node.path === f.entry);
    expect(entry?.dependencies).toEqual(pinned.map((path) => ({ path, kind:"finite_dynamic" })));
    const kinds = Object.fromEntries(result.manifest.nodes.map((node) => [node.path, node.kind]));
    expect(kinds[`${PACKAGE}/dist/bundle/examples/template.html`]).toBe("data");
    expect(kinds[`${PACKAGE}/node_modules/helper/index.js`]).toBe("module");
    expect(kinds["bin/node"]).toBe("interpreter");
    const ran = run(copyRuntime(f.root,result.manifest), f.entry);
    expect(ran.stderr).toBe("");
    expect(ran.stdout.trim()).toBe("42");
    const withoutHelper = structuredClone(result.manifest);
    const entryCopy = withoutHelper.nodes.find((node) => node.path === f.entry);
    if (entryCopy) entryCopy.dependencies = entryCopy.dependencies.filter((edge) => !edge.path.includes("/helper/"));
    expect(run(copyRuntime(f.root,withoutHelper), f.entry).stderr).toContain("Cannot find module 'helper'");
    const again = f.complete(result.manifest);
    expect(again.added).toEqual([]);
    expect(canonicalManifest(again.manifest)).toBe(canonicalManifest(result.manifest));
});

test("pins a named external that the scan does not see", () => {
    const f = bundleFixture();
    f.write(f.entry,
        "const load = require('node:module').createRequire(__filename);\nconsole.log(load('helper') + 1);\n");
    const result = f.complete(f.skeleton());
    expect(result.scanned).toEqual([]);
    expect(result.externals).toEqual(["helper@1.2.3"]);
    expect(run(copyRuntime(f.root,result.manifest), f.entry).stdout.trim()).toBe("42");
});

test("resolves an external where Node resolves it from the package root, including a hoisted install", () => {
    const f = bundleFixture();
    renameSync(join(f.root,`${PACKAGE}/node_modules/helper`), join(f.root,"node_modules/helper"));
    const result = f.complete();
    expect(result.added).toContain("node_modules/helper/index.js");
    expect(result.added).toContain("node_modules/helper/package.json");
    expect(run(copyRuntime(f.root,result.manifest), f.entry).stdout.trim()).toBe("42");
});

test("takes the npm package nearest the entrypoint in a nested install", () => {
    const inner = "node_modules/outer/node_modules/@sample/cli";
    const f = bundleFixture(inner);
    f.writeJson("node_modules/outer/package.json", { name:"outer", version:"9.0.0", type:"module" });
    const result = f.complete();
    expect(result.added).toContain(`${inner}/package.json`);
    expect(result.added).not.toContain("node_modules/outer/package.json");
    expect(run(copyRuntime(f.root,result.manifest), f.entry).stdout.trim()).toBe("42");
});

test("keeps a nested package.json that sets the bundle's module format", () => {
    const f = bundleFixture();
    f.writeJson(`${PACKAGE}/package.json`, { name:"@sample/cli", version:"1.0.0", type:"module",
        bin:{ sample:"dist/bundle/cli.js" }, dependencies:{ helper:"1.2.3" } });
    const entry = `${PACKAGE}/dist/bundle/cli.js`;
    f.write(entry, "console.log(require('helper') + 1);\n");
    f.writeJson(`${PACKAGE}/dist/bundle/package.json`, { type:"commonjs" });
    const skeleton = { ...f.skeleton(), entrypoint:entry };
    const bytes = readFileSync(join(f.root,entry));
    skeleton.nodes = [...skeleton.nodes.filter((node) => node.kind === "interpreter"), { path:entry,
        source_path:entry,
        source_root:"install", kind:"module", mode:0o600, size_bytes:bytes.length,
        sha256:createHash("sha256").update(bytes).digest("hex"), dependencies:[] }];
    const result = f.complete(skeleton);
    expect(result.added).toContain(`${PACKAGE}/dist/bundle/package.json`);
    expect(run(copyRuntime(f.root,result.manifest), entry).stdout.trim()).toBe("42");
    const formatless = structuredClone(result.manifest);
    const entryNode = formatless.nodes.find((node) => node.path === entry);
    if (entryNode) {
        entryNode.dependencies = entryNode.dependencies.filter((edge) => !edge.path.endsWith("bundle/package.json"));
    }
    expect(run(copyRuntime(f.root,formatless), entry).status).not.toBe(0);
});

test("refuses a package whose name or version is not the manifest's, or whose harness bin is another file", () => {
    const f = bundleFixture();
    expect(() => f.complete({ ...f.manifest, version:"1.0.1" }))
        .toThrow("Installed @sample/cli@1.0.0 is not the manifest's @sample/cli@1.0.1");
    expect(() => f.complete({ ...f.manifest, package:"@sample/other" })).toThrow("is not the manifest's");
    expect(() => f.complete({ ...f.manifest, version:undefined })).toThrow("requires a harness, package and version");
    expect(() => f.complete({ ...f.manifest, harness:"" })).toThrow("requires a harness, package and version");
    const bin = (value: unknown) => {
        f.writeJson(`${PACKAGE}/package.json`, { name:"@sample/cli", version:"1.0.0", bin:value,
            dependencies:{ helper:"1.2.3" } });
        return () => f.complete();
    };
    expect(bin("dist/cli.cjs")).toThrow("Entrypoint is not the sample bin of @sample/cli");
    expect(bin("./dist/bundle/cli.cjs")).toThrow("Entrypoint is not the sample bin of @sample/cli");
    expect(f.complete({ ...f.manifest, harness:"cli" }).externals).toEqual(["helper@1.2.3"]);
    expect(bin({ sample:"dist/cli.cjs", other:"./dist/bundle/cli.cjs" })).toThrow("Entrypoint is not the sample bin");
    expect(bin({ other:"./dist/bundle/cli.cjs" })).toThrow("Entrypoint is not the sample bin");
    expect(bin({ sample:"../cli/dist/bundle/cli.cjs" })).toThrow("Entrypoint is not the sample bin");
    expect(bin(["./dist/bundle/cli.cjs"])).toThrow("Entrypoint is not the sample bin");
    expect(() => f.complete({ ...f.manifest, harness:"0" })).toThrow("Entrypoint is not the 0 bin of @sample/cli");
    expect(bin({ sample:"dist/bundle/./cli.cjs" })().externals).toEqual(["helper@1.2.3"]);
    f.writeJson(`${PACKAGE}/package.json`, { name:"@sample/cli", version:"1.0.0",
        bin:{ sample:"./dist/bundle/cli.cjs" }, dependencies:["helper"] });
    expect(() => f.complete()).toThrow("@sample/cli declares malformed dependencies");
});

test("refuses an external whose bytes the package's exact pin does not fix", () => {
    const f = bundleFixture();
    f.writeJson(`${PACKAGE}/node_modules/ranged/package.json`, { name:"ranged", version:"2.1.0" });
    expect(() => f.complete(f.manifest, { externals:["helper", "ranged"] }))
        .toThrow("External ranged is not an exact version");
    f.writeJson(`${PACKAGE}/node_modules/unlisted/package.json`, { name:"unlisted", version:"1.0.0" });
    expect(() => f.complete(f.manifest, { externals:["helper", "unlisted"] }))
        .toThrow("External unlisted is not an exact version");
    f.writeJson(`${PACKAGE}/node_modules/helper/package.json`, { name:"helper", version:"1.2.4" });
    expect(() => f.complete()).toThrow("is helper@1.2.4, not its pin 1.2.3");
    f.writeJson(`${PACKAGE}/node_modules/helper/package.json`, { name:"other", version:"1.2.3" });
    expect(() => f.complete()).toThrow("is other@1.2.3, not its pin 1.2.3");
    for (const field of ["dependencies", "optionalDependencies", "peerDependencies"]) {
        f.writeJson(`${PACKAGE}/node_modules/helper/package.json`,
            { name:"helper", version:"1.2.3", [field]:{ native:"1.0.0" } });
        expect(() => f.complete()).toThrow(`External helper declares ${field}`);
    }
    f.writeJson(`${PACKAGE}/node_modules/helper/package.json`, { name:"helper", version:"1.2.3", dependencies:{} });
    expect(f.complete().externals).toEqual(["helper@1.2.3"]);
    const missing = bundleFixture();
    rmSync(join(missing.root,`${PACKAGE}/node_modules/helper`), { recursive:true });
    expect(() => missing.complete()).toThrow(`External helper does not resolve from ${PACKAGE}`);
});

test("refuses a scanned package unless it is a named external or an exclusion no node_modules on the way up holds", () => {
    const f = bundleFixture();
    f.write(`${PACKAGE}/dist/bundle/chunks/optional.cjs`,
        "try { require('bufferutil'); } catch {}\nconst load = () => import('kerberos');\n");
    expect(() => f.complete())
        .toThrow("The import scan found bufferutil, which is neither a pinned external nor excluded");
    expect(f.complete(f.manifest, { exclude:["bufferutil", "kerberos"] }).excluded)
        .toEqual(["bufferutil", "kerberos"]);
    expect(() => f.complete(f.manifest, { externals:[], exclude:["bufferutil", "kerberos"] }))
        .toThrow("The import scan found helper");
    expect(() => f.complete(f.manifest, { exclude:["bufferutil", "kerberos", "absent"] }))
        .toThrow("The import scan did not find excluded absent");
    expect(() => f.complete(f.manifest, { exclude:["bufferutil", "kerberos", "helper"] }))
        .toThrow("Each --external and --exclude name must be given once");
    expect(() => f.complete(f.manifest, { externals:["helper", "helper"], exclude:["bufferutil", "kerberos"] }))
        .toThrow("Each --external and --exclude name must be given once");
    const installed = bundleFixture();
    installed.write(`${PACKAGE}/dist/bundle/chunks/optional.cjs`, "const load = () => import('kerberos');\n");
    installed.writeJson("node_modules/kerberos/package.json", { name:"kerberos", version:"2.0.0", main:"index.js" });
    installed.write("node_modules/kerberos/index.js", "module.exports = {};\n");
    expect(() => installed.complete(installed.manifest, { exclude:["kerberos"] }))
        .toThrow(`Excluded kerberos is installed at ${join(installed.root,"node_modules/kerberos")}`);
    const importOnly = bundleFixture();
    importOnly.write(importOnly.entry, "import('kerberos').then((loaded) => console.log(loaded.default));\n");
    importOnly.writeJson(`${PACKAGE}/node_modules/kerberos/package.json`,
        { name:"kerberos", version:"2.0.0", exports:{ import:"./index.mjs" } });
    importOnly.write(`${PACKAGE}/node_modules/kerberos/index.mjs`, "export default 'imported';\n");
    expect(run(importOnly.root, importOnly.entry).stdout.trim()).toBe("imported");
    expect(() => importOnly.complete(importOnly.skeleton(), { exclude:["kerberos"] }))
        .toThrow(`Excluded kerberos is installed at ${join(importOnly.root,`${PACKAGE}/node_modules/kerberos`)}`);
});

test("reads import specifiers from parsed syntax and classifies them as Node loads them", () => {
    const source = [
        "#!/usr/bin/env node",
        "require(/* hint */ \"commented\"); require('node:path');",
        "import('@scope/pkg/sub'); import x from \"from-form\"; import \"side-effect\"; export * from 're-export';",
        "const text = \"import { fetch } from 'undici'\"; // require('in-comment')",
        "const url = new URL('asset.wasm', import.meta.url); import('./relative.js'); require('../up.cjs');",
    ].join("\n");
    expect(scanSpecifiers(source).sort()).toEqual(["../up.cjs", "./relative.js", "@scope/pkg/sub", "commented",
        "from-form", "node:path", "re-export", "side-effect"]);
    const missed = ["const require2 = createRequire(import.meta.url); require2('aliased');",
        "require.resolve('resolved/sub'); fs.require('member'); const name = 'computed'; import(name);"].join("\n");
    expect(scanSpecifiers(missed)).toEqual([]);
    const classes = Object.fromEntries(["fs/promises", "node:fs/promises", "node:path", "node:test", "node:sqlite",
        "test", "punycode", "punycode/", "events/events.js", "ws", "undici", "bun", "./x.js", "@scope/pkg/sub"]
        .map((specifier) => [specifier, classifySpecifier(specifier)]));
    expect(classes).toEqual({
        "fs/promises": { kind:"builtin" },
        "node:fs/promises": { kind:"builtin" },
        "node:path": { kind:"builtin" },
        "node:test": { kind:"builtin" },
        "node:sqlite": { kind:"builtin" },
        test: { kind:"package", name:"test" },
        punycode: { kind:"builtin" },
        "punycode/": { kind:"package", name:"punycode" },
        "events/events.js": { kind:"package", name:"events" },
        ws: { kind:"package", name:"ws" },
        undici: { kind:"package", name:"undici" },
        bun: { kind:"package", name:"bun" },
        "./x.js": { kind:"relative" },
        "@scope/pkg/sub": { kind:"package", name:"@scope/pkg" },
    });
    for (const specifier of ["/abs/file.js", "file:///x.js", "#internal", "data:text/javascript,0"]) {
        expect(() => classifySpecifier(specifier)).toThrow("Unrecognized import specifier");
    }
    for (const specifier of ["node:files", "node:ws", "node:bun"]) {
        expect(() => classifySpecifier(specifier)).toThrow(`Unknown Node builtin: ${specifier}`);
    }
    expect(() => scanSpecifiers("import (", "broken.js")).toThrow("Cannot parse broken.js");
    const unknown = bundleFixture();
    unknown.write(`${PACKAGE}/dist/bundle/chunks/newer.cjs`, "require('node:files');\n");
    expect(() => unknown.complete()).toThrow("Unknown Node builtin: node:files");
});

test("the builtin sets are Node's own builtin list", () => {
    const node = spawnSync("node",["-p","JSON.stringify(require('node:module').builtinModules)"],{ encoding:"utf8" });
    expect(node.status).toBe(0);
    const names = JSON.parse(node.stdout) as string[];
    expect([...NODE_BUILTINS].sort()).toEqual(names.filter((name) => !name.startsWith("node:")).sort());
    expect([...NODE_PREFIX_ONLY_BUILTINS].sort()).toEqual(names.filter((name) => name.startsWith("node:")).sort());
});

test("refuses links, non-regular members, nested node_modules and paths the closure store refuses", () => {
    const nested = bundleFixture();
    nested.write(`${PACKAGE}/dist/bundle/node_modules/helper/index.js`, "module.exports = 7;\n");
    expect(() => nested.complete()).toThrow(`Nested node_modules directory: ${PACKAGE}/dist/bundle/node_modules`);
    const cased = bundleFixture();
    cased.write(`${PACKAGE}/dist/bundle/Node_Modules/helper/index.js`, "module.exports = 7;\n");
    expect(() => cased.complete()).toThrow("Nested node_modules directory");
    const inExternal = bundleFixture();
    inExternal.write(`${PACKAGE}/node_modules/helper/node_modules/deep/index.js`, "module.exports = 7;\n");
    expect(() => inExternal.complete()).toThrow("Nested node_modules directory");
    const between = bundleFixture();
    between.writeJson(`${PACKAGE}/dist/node_modules/helper/package.json`, { name:"helper", version:"1.2.3" });
    expect(() => between.complete())
        .toThrow(`node_modules directory between the bundle and the package root: ${PACKAGE}/dist`);
    const link = (f: ReturnType<typeof bundleFixture>, path: string) => {
        renameSync(join(f.root,path), join(f.root,"moved"));
        symlinkSync(join(f.root,"moved"), join(f.root,path));
        return () => f.complete();
    };
    expect(link(bundleFixture(), `${PACKAGE}/node_modules/helper`))
        .toThrow(`Runtime directory is not a real in-tree directory: ${PACKAGE}/node_modules/helper`);
    expect(link(bundleFixture(), `${PACKAGE}/dist/bundle`)).toThrow("is not a real in-tree directory");
    expect(link(bundleFixture(), `${PACKAGE}/dist/bundle/chunks`))
        .toThrow("Runtime member is not a regular file or directory");
    expect(link(bundleFixture(), `${PACKAGE}/package.json`))
        .toThrow(`Runtime member is not a regular file: ${PACKAGE}/package.json`);
    expect(link(bundleFixture(), `${PACKAGE}/node_modules/helper/package.json`))
        .toThrow(`Runtime member is not a regular file: ${PACKAGE}/node_modules/helper/package.json`);
    const linkedRoot = bundleFixture();
    const alias = join(scratch("closure-alias-"), "install");
    symlinkSync(linkedRoot.root, alias);
    for (const installRoot of [alias, `${alias}/`]) {
        expect(() => linkedRoot.complete(linkedRoot.manifest, { installRoot }))
            .toThrow(`Source root is not a real directory: ${installRoot}`);
    }
    const fifo = bundleFixture();
    expect(spawnSync("mkfifo",[join(fifo.root,`${PACKAGE}/dist/bundle/pipe`)]).status).toBe(0);
    expect(() => fifo.complete()).toThrow(`not a regular file or directory: ${PACKAGE}/dist/bundle/pipe`);
    const large = bundleFixture();
    large.writeJson(`${PACKAGE}/node_modules/helper/package.json`,
        { name:"helper", version:"1.2.3", exports:{ "./other":"./index.js" }, padding:"x".repeat(1024 * 1024) });
    expect(() => large.complete())
        .toThrow(`Runtime member exceeds 1048576 bytes: ${PACKAGE}/node_modules/helper/package.json`);
    const nestedMetadata = (padding: string) => {
        const f = bundleFixture();
        f.writeJson(`${PACKAGE}/node_modules/helper/sub/package.json`, { main:"../index.js", padding });
        return () => f.complete();
    };
    expect(nestedMetadata("")().externals).toEqual(["helper@1.2.3"]);
    expect(nestedMetadata("x".repeat(1024 * 1024)))
        .toThrow(`Runtime member exceeds 1048576 bytes: ${PACKAGE}/node_modules/helper/sub/package.json`);
    const backslash = bundleFixture();
    backslash.write(`${PACKAGE}/dist/bundle/a\\b.js`, "module.exports = 0;\n");
    expect(() => backslash.complete()).toThrow("Runtime member path is not a closure path");
});

test("refuses a bundle directory that is unsafe or does not hold the entrypoint, and an escaping entrypoint", () => {
    const f = bundleFixture();
    for (const directory of ["..", ".", "", "dist/../dist/bundle", "node_modules/x", "/dist/bundle",
        "dist\\bundle"]) {
        expect(() => f.complete(f.manifest, { directory })).toThrow("Bundle directory must be a relative path");
    }
    expect(() => f.complete(f.manifest, { directory:"dist/other" }))
        .toThrow("entrypoint inside the bundle directory");
    const escaping = structuredClone(f.manifest);
    const entry = escaping.nodes.find((node) => node.path === f.entry);
    if (entry) entry.source_path = `${PACKAGE}/dist/bundle/other.cjs`;
    expect(() => f.complete(escaping)).toThrow("unchanged relative entrypoint path");
    const outside = `${PACKAGE}/dist/bundle/../../../outside.cjs`;
    const climbing = structuredClone(f.manifest);
    const climbingEntry = climbing.nodes.find((node) => node.path === f.entry);
    if (climbingEntry) Object.assign(climbingEntry, { path:outside, source_path:outside });
    expect(() => f.complete({ ...climbing, entrypoint:outside })).toThrow("unchanged relative entrypoint path");
    expect(() => f.complete({ ...f.manifest, entrypoint:"cli.cjs" })).toThrow("unchanged relative entrypoint path");
});

test("refuses a relative import that leaves the bundle and a package.json between the bundle and the package", () => {
    const relative = bundleFixture();
    relative.write(relative.entry, "console.log(require('helper') + require('../unbundled.cjs') + 1);\n");
    expect(run(relative.root, relative.entry).stdout.trim()).toBe("42");
    expect(() => relative.complete(relative.skeleton()))
        .toThrow(`${relative.entry} imports ../unbundled.cjs, which leaves the bundle directory`);
    const inside = bundleFixture();
    inside.write(`${PACKAGE}/dist/bundle/chunks/up.cjs`, "module.exports = require('../leaf.cjs');\n");
    inside.write(`${PACKAGE}/dist/bundle/leaf.cjs`, "module.exports = 0;\n");
    expect(inside.complete().added).toContain(`${PACKAGE}/dist/bundle/leaf.cjs`);
    const unspelled = (request: string, files: Record<string, string>) => {
        const f = bundleFixture();
        for (const [path, text] of Object.entries(files)) f.write(`${PACKAGE}/${path}`, text);
        f.write(f.entry, `console.log(require('helper') + require('${request}'));\n`);
        const source = run(f.root, f.entry);
        expect(source.stderr).toBe("");
        expect(source.status).toBe(0);
        expect(() => f.complete(f.skeleton()))
            .toThrow(`${f.entry} imports ${request}, which names no file of the bundle`);
    };
    unspelled("./chunks", { "dist/bundle/chunks/index.js": "module.exports = 1;\n" });
    unspelled("../bundle", { "dist/bundle.js": "module.exports = 1;\n" });
    unspelled("./sub", { "dist/bundle/sub/package.json": JSON.stringify({ main:"../../unbundled.cjs" }) });

    const scoped = bundleFixture();
    scoped.writeJson(`${PACKAGE}/package.json`, { name:"@sample/cli", version:"1.0.0", type:"module",
        bin:{ sample:"dist/bundle/cli.js" }, dependencies:{ helper:"1.2.3" } });
    const entry = `${PACKAGE}/dist/bundle/cli.js`;
    scoped.write(entry, "console.log(require('helper') + 1);\n");
    scoped.writeJson(`${PACKAGE}/dist/package.json`, { type:"commonjs" });
    expect(run(scoped.root, entry).stdout.trim()).toBe("42");
    const skeleton = { ...scoped.skeleton(), entrypoint:entry };
    const bytes = readFileSync(join(scoped.root,entry));
    skeleton.nodes = [...skeleton.nodes.filter((node) => node.kind === "interpreter"), { path:entry,
        source_path:entry, source_root:"install", kind:"module", mode:0o600, size_bytes:bytes.length,
        sha256:createHash("sha256").update(bytes).digest("hex"), dependencies:[] }];
    expect(() => scoped.complete(skeleton))
        .toThrow(`package.json between the bundle and the package root: ${PACKAGE}/dist`);
});

test("refuses a relative request that holds a percent sign, which an ES module import decodes", () => {
    const esm = (source: string) => {
        const f = bundleFixture();
        const entry = `${PACKAGE}/dist/bundle/cli.mjs`;
        f.writeJson(`${PACKAGE}/package.json`, { name:"@sample/cli", version:"1.0.0",
            bin:{ sample:"dist/bundle/cli.mjs" }, dependencies:{ helper:"1.2.3" } });
        f.write(`${PACKAGE}/dist/bundle/%2e%2e/leaf.mjs`, "export default 'decoy';\n");
        f.write(`${PACKAGE}/dist/leaf.mjs`, "export default 'outside';\n");
        f.write(`${PACKAGE}/dist/bundle/inner.mjs`, "export default 'inner';\n");
        f.write(entry, source);
        const bytes = readFileSync(join(f.root,entry));
        const skeleton = { ...f.skeleton(), entrypoint:entry };
        skeleton.nodes = [...skeleton.nodes.filter((node) => node.kind === "interpreter"), { path:entry,
            source_path:entry, source_root:"install", kind:"module", mode:0o600, size_bytes:bytes.length,
            sha256:createHash("sha256").update(bytes).digest("hex"), dependencies:[] }];
        return { f, entry, complete:() => f.complete(skeleton) };
    };
    for (const source of ["import leaf from './%2e%2e/leaf.mjs';\nconsole.log(leaf);\n",
        "const leaf = await import('./%2e%2e/leaf.mjs');\nconsole.log(leaf.default);\n"]) {
        const escaping = esm(source);
        expect(run(escaping.f.root, escaping.entry).stdout.trim()).toBe("outside");
        expect(escaping.complete)
            .toThrow(`${escaping.entry} imports ./%2e%2e/leaf.mjs, which holds a percent sign`);
    }
    const inner = esm("import inner from './inner.mjs';\nconsole.log(inner);\n");
    expect(run(copyRuntime(inner.f.root, inner.complete().manifest), inner.entry).stdout.trim()).toBe("inner");
});

test("refuses an external whose lookup entry is a link, and accepts the same hoisted install without it", () => {
    const hoisted = () => {
        const f = bundleFixture();
        renameSync(join(f.root,`${PACKAGE}/node_modules/helper`), join(f.root,"node_modules/helper"));
        return f;
    };
    expect(hoisted().complete().added).toContain("node_modules/helper/index.js");
    const linked = hoisted();
    symlinkSync(join(linked.root,"node_modules/helper"), join(linked.root,`${PACKAGE}/node_modules/helper`));
    expect(run(linked.root, linked.entry).stdout.trim()).toBe("42");
    expect(() => linked.complete())
        .toThrow(`Runtime directory is not a real in-tree directory: ${PACKAGE}/node_modules/helper`);
});

test("refuses an existing pin that is gone, moved, re-rooted, re-kinded or changed", () => {
    const f = bundleFixture();
    const asset = `${PACKAGE}/dist/bundle/asset.txt`;
    f.write(asset, "asset\n");
    const completed = f.complete().manifest;
    const part = `${PACKAGE}/dist/bundle/chunks/part.cjs`;
    const edit = (change: (node: { path:string; source_path:string; source_root:string; kind:string }) => void) => {
        const copy = structuredClone(completed);
        const node = copy.nodes.find((candidate) => candidate.path === part);
        if (node) change(node);
        return copy;
    };
    expect(() => f.complete(edit((node) => { node.source_path = `${PACKAGE}/dist/bundle/cli.cjs`; })))
        .toThrow(`Existing runtime pin differs: ${part}`);
    expect(() => f.complete(edit((node) => { node.source_root = "runtime"; })))
        .toThrow(`Existing runtime pin differs: ${part}`);
    expect(() => f.complete(edit((node) => { node.kind = "data"; })))
        .toThrow(`Existing runtime pin differs: ${part}`);
    f.write(part, "module.exports = 2;\n");
    expect(() => f.complete(completed)).toThrow(`Existing runtime pin differs: ${part}`);
    f.write(part, "module.exports = 1;\n");
    rmSync(join(f.root,asset));
    expect(() => f.complete(completed)).toThrow(`Existing runtime pin is outside the walked inventory: ${asset}`);
});

test("keeps an unwalked pin only when it is the manifest's declared interpreter", () => {
    const f = bundleFixture();
    const stale = (node: object) => ({ ...f.manifest, nodes:[...f.manifest.nodes, node] });
    const base = { source_path:"gone.js", mode:0o600, size_bytes:1, sha256:"0".repeat(64), dependencies:[] };
    expect(() => f.complete(stale({ ...base, path:"lib/gone.js", source_root:"runtime", kind:"module" })))
        .toThrow("Existing runtime pin is outside the walked inventory: lib/gone.js");
    expect(() => f.complete(stale({ ...base, path:"bin/extra", source_root:"runtime", kind:"interpreter" })))
        .toThrow("Existing runtime pin is outside the walked inventory: bin/extra");
    expect(() => f.complete({ ...f.manifest, interpreter:"bin/other" }))
        .toThrow("Existing runtime pin is outside the walked inventory: bin/node");
    expect(f.complete().manifest.nodes.map((node) => node.path)).toContain("bin/node");
});

test("the command line requires one --bundle and passes each --external and --exclude", () => {
    const f = bundleFixture();
    const file = join(f.root,"manifest.json");
    writeFileSync(file, JSON.stringify(f.manifest));
    const before = readFileSync(file);
    const script = join(import.meta.dir,"complete-harness-runtime.ts");
    const command = (...args: string[]) => spawnSync(process.execPath,
        [script,file,`install=${f.root}`,"runtime=/opt/node/bin",...args],{ encoding:"utf8" });
    const missing = command("--external=helper","--write");
    expect(missing.status).not.toBe(0);
    expect(missing.stderr).toContain("--bundle=<dir> is required");
    const twice = command("--bundle=dist/bundle","--bundle=dist","--external=helper","--write");
    expect(twice.status).not.toBe(0);
    expect(twice.stderr).toContain("Expected one --bundle");
    const unknown = command("--bundle=dist/bundle","--external=helper","--externals=helper","--write");
    expect(unknown.status).not.toBe(0);
    expect(unknown.stderr).toContain("Expected distinct source-root=absolute-path arguments");
    const unnamed = command("--bundle=dist/bundle","--write");
    expect(unnamed.status).not.toBe(0);
    expect(unnamed.stderr).toContain("The import scan found helper");
    expect(readFileSync(file)).toEqual(before);
    f.write(`${PACKAGE}/dist/bundle/chunks/optional.cjs`, "try { require('bufferutil'); } catch {}\n");
    const written = command("--bundle=dist/bundle","--external=helper","--exclude=bufferutil","--write");
    expect(written.status).toBe(0);
    expect(JSON.parse(written.stdout)).toMatchObject({ addedCount:5, nodes:7, scanned:["bufferutil", "helper"],
        relativeRequests:1, externals:["helper@1.2.3"], excluded:["bufferutil"], written:true });
    const pinned = JSON.parse(readFileSync(file,"utf8")) as { nodes:Array<{ path:string }> };
    expect(pinned.nodes.map((node) => node.path)).toContain(`${PACKAGE}/node_modules/helper/index.js`);
});
