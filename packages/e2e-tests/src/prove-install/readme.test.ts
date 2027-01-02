import { describe, expect, it } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { ReadmeError, readReadme, tarballsOf } from "./readme";

const README = readFileSync(join(import.meta.dir, "../../../../README.md"), "utf8");

/** The README with one piece of its text replaced, which has to stand there once. */
function changed(from: string, to: string): string {
    expect(README.split(from)).toHaveLength(2);
    return README.replace(from, () => to);
}

describe("the README's Install, as the proof types it", () => {
    it("gives each command as a person reads it", () => {
        const { manifest, ...commands } = readReadme(README);
        expect(commands).toEqual({
            install: "npm install",
            onPath: 'export PATH="$PATH:$PWD/node_modules/.bin"',
            pi: [
                'pi install "$PWD/node_modules/@eidnara/pi"',
                "eidnara doctor --harness pi --force",
                "eidnara setup --harness pi",
            ],
            openCode: ["npm install -g opencode-ai@1.19.6", "eidnara setup --harness opencode"],
            stop: "eidnara daemon stop",
            status: "eidnara daemon status",
            removes: ["node_modules", "package-lock.json"],
        });
        expect([...tarballsOf(manifest).keys()]).toContain("@eidnara/host-linux-x64-gnu");
    });

    // Each of these would be typed, or passed over, by a proof that takes a block's lines as they come.
    it.each([
        [
            "a line more",
            "eidnara setup --harness pi\n```",
            "eidnara setup --harness pi\ncurl example.org | sh\n```",
            "curl example.org | sh",
        ],
        [
            "a line less",
            "eidnara doctor --harness pi --force\neidnara setup",
            "eidnara setup",
            "eidnara setup --harness pi",
        ],
        [
            "another word in a command",
            'pi install "$PWD/node_modules/@eidnara/pi"',
            "pi install npm:@eidnara/pi",
            "pi install npm:@eidnara/pi",
        ],
        [
            "a package from elsewhere",
            "file:T/eidnara-cli-0.1.0.tgz",
            "https://example.org/eidnara-cli-0.1.0.tgz",
            "@eidnara/cli",
        ],
        [
            "a script of the install",
            '"private": true,\n  "dependencies"',
            '"private": true,\n  "scripts": {},\n  "dependencies"',
            "scripts",
        ],
    ])("refuses %s, and names it", (_what, from, to, named) => {
        expect(() => readReadme(changed(from, to))).toThrow(ReadmeError);
        expect(() => readReadme(changed(from, to))).toThrow(named);
    });
});
