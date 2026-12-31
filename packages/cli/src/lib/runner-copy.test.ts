import { afterEach, beforeEach, expect, it, spyOn } from "bun:test";
import {
    mkdirSync,
    mkdtempSync,
    readFileSync,
    rmSync,
    symlinkSync,
    utimesSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { loadUserTierConfigText } from "@eidnara/opencode/config";
import * as closureFit from "@eidnara/opencode/shared/harness-closure-fit";
import productionInputs from "../../../../release/production-inputs.lock.json";
import { layStore, storeLine } from "./__tests__/store-from-before";
import { isAnotherBuild, OPENCODE_PROGRAM, storeFromBeforeText } from "./runner-copy";

const NAMES = ["XDG_DATA_HOME", "EIDNARA_TEST_DATA_DIR", "HOME", "NODE_ENV"] as const;
const saved = new Map<string, string | undefined>();
const digest = (text: string) => new Bun.CryptoHasher("sha256").update(text).digest("hex");
let root: string;

beforeEach(() => {
    for (const name of NAMES) saved.set(name, process.env[name]);
    root = mkdtempSync(join(tmpdir(), "eidnara-store-"));
});

afterEach(() => {
    for (const [name, value] of saved) {
        if (value === undefined) delete process.env[name];
        else process.env[name] = value;
    }
    rmSync(root, { recursive: true, force: true });
});

const DEFAULTS = loadUserTierConfigText("/nowhere/eidnara.jsonc", "{}");

it("looks under the data root that a managed daemon takes, and under no other", () => {
    const home = layStore(join(root, "home", ".local", "share"), 9);
    const isolated = layStore(join(root, "isolated"), 12);
    const spelled = join(root, "spelled");
    layStore(spelled, 17);
    const look = (named: Partial<Record<(typeof NAMES)[number], string>>) => {
        for (const name of NAMES) delete process.env[name];
        Object.assign(process.env, { HOME: join(root, "home"), NODE_ENV: "production", ...named });
        return storeFromBeforeText(DEFAULTS);
    };
    expect(look({})).toBe(storeLine(home, 9));
    expect(look({ EIDNARA_TEST_DATA_DIR: join(root, "isolated") })).toBe(storeLine(isolated, 12));
    // The daemon refuses a root that goes up, wherever it leads.
    expect(look({ XDG_DATA_HOME: `${root}/isolated/../spelled` })).toBeUndefined();
});

it("names the day of the reader's own zone", () => {
    const store = layStore(root, 9);
    const stamp = new Date(Date.UTC(2026, 10, 9, 3));
    utimesSync(store, stamp, stamp);
    const script = `import { storeFromBeforeText } from "${join(import.meta.dir, "runner-copy.ts")}";
        console.log(storeFromBeforeText({ admission: { status: "admitted" }, config: {} }));`;
    const env = { ...process.env, XDG_DATA_HOME: root, TZ: "America/New_York" };
    const { stdout } = Bun.spawnSync([process.execPath, "-e", script], { env });
    expect(stdout.toString().trim()).toBe(storeLine(store, 8));
});

it("shows a path without its control characters, and whole", () => {
    const data = join(root, "a\nb".padEnd(200, "c"));
    const store = layStore(data, 9);
    process.env.XDG_DATA_HOME = data;
    expect(storeFromBeforeText(DEFAULTS)).toBe(storeLine(store.replace("\n", "\\n"), 9));
});

it("holds an OpenCode to the program of the release that the lock pins", () => {
    const { version, closure } = productionInputs.harnesses.opencode;
    const manifest = join(import.meta.dir, "../../../..", closure.manifest_path);
    const { size_bytes, sha256 } = OPENCODE_PROGRAM;
    expect(JSON.parse(readFileSync(manifest, "utf8"))).toMatchObject({
        version,
        nodes: [{ size_bytes, sha256 }],
    });
});

// Rejects a look at the link in place of the program, a look at the size alone, and a launcher that is taken for a build.
it.skipIf(process.platform !== "linux" || process.arch !== "x64")(
    "tells another build by the bytes of the program behind the command, and a launcher by none",
    () => {
        const release = "\x7fELF, the program of the release";
        const pin = { size_bytes: release.length, sha256: digest(release) };
        const lay = (name: string, text: string) => {
            const directory = mkdtempSync(join(root, "install-"));
            writeFileSync(join(directory, name), text);
            return join(directory, name);
        };
        const linked = (program: string) => {
            const link = join(mkdtempSync(join(root, "bin-")), "opencode");
            symlinkSync(program, link);
            return link;
        };
        const changed = release.replace("release", "rebuild");
        expect(changed.length).toBe(pin.size_bytes);
        const script = "#!/bin/sh\nexec node cli.js";
        for (const [program, isOther] of [
            [lay("opencode", release), false],
            [lay("opencode.exe", release), false],
            [lay("opencode", changed), true],
            [lay("opencode.exe", changed), true],
            [lay("opencode", `${release} and more`), true],
            [lay("opencode", script), false],
            [lay("mise", changed), false],
            [lay("my-opencode", changed), false],
            [lay("opencode", ""), false],
        ] as const) {
            expect([program, isAnotherBuild(program, pin)]).toEqual([program, isOther]);
            expect([program, isAnotherBuild(linked(program), pin)]).toEqual([program, isOther]);
        }
        // On another machine the release is another file, so no build is told there.
        const other = lay("opencode", changed);
        const arch = Object.getOwnPropertyDescriptor(process, "arch") ?? {};
        Object.defineProperty(process, "arch", { ...arch, value: "arm64" });
        try {
            expect(isAnotherBuild(other, pin)).toBe(false);
        } finally {
            Object.defineProperty(process, "arch", arch);
        }
        // Both commands go by the release's own program, which has 216 MB and is not laid here.
        const isPinned = spyOn(closureFit, "isPinnedFile").mockReturnValue(true);
        try {
            expect(isAnotherBuild(other)).toBe(false);
            expect(isPinned.mock.calls).toEqual([[other, OPENCODE_PROGRAM]]);
        } finally {
            isPinned.mockRestore();
        }
        mkdirSync(join(root, "opencode"));
        for (const none of [join(root, "opencode"), join(root, "nothing", "opencode")])
            expect(isAnotherBuild(none, pin)).toBe(false);
    },
);
