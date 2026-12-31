import { afterEach, beforeEach, expect, it, spyOn } from "bun:test";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import * as closureFit from "@eidnara/opencode/shared/harness-closure-fit";
import productionInputs from "../../../../release/production-inputs.lock.json";
import { isAnotherBuild, OPENCODE_PROGRAM } from "./runner-copy";

const digest = (text: string) => new Bun.CryptoHasher("sha256").update(text).digest("hex");

let root: string;
beforeEach(() => {
    root = mkdtempSync(join(tmpdir(), "eidnara-runner-copy-"));
});
afterEach(() => rmSync(root, { recursive: true, force: true }));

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
