import { describe, expect, it } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import hostRelease from "../../../../release/host-release.json";
import { LOOK, ReadmeError, readReadme, tarballsOf } from "./readme";

const README = readFileSync(join(import.meta.dir, "../../../../README.md"), "utf8");

const OWN = hostRelease.platforms.supported[0]?.package ?? "";

/** The README with one piece of its text replaced wherever it stands. */
function changed(from: string, to: string): string {
    expect(README).toContain(from);
    return README.replaceAll(from, () => to);
}

describe("the README's Install, as the proof types it", () => {
    it("gives each command as a person reads it", () => {
        const { manifest, ...commands } = readReadme(README, OWN);
        expect(commands).toEqual({
            check: "sha256sum -c --ignore-missing SHA256SUMS",
            install: "npm install --no-audit",
            onPath: 'export PATH="$PATH:$PWD/node_modules/.bin"',
            pi: [
                'pi install "$PWD/node_modules/@eidnara/pi"',
                "eidnara doctor --harness pi --force",
                "eidnara setup --harness pi",
            ],
            openCode: ["npm install -g opencode-ai@1.19.6", "eidnara setup --harness opencode"],
            build: {
                command: "sha256sum node_modules/@eidnara/host-linux-*-gnu/payload-manifest.json",
                isSummed: true,
            },
            stop: "eidnara daemon stop",
            status: "eidnara daemon status",
            removes: ["node_modules", "package-lock.json"],
        });
        expect(README).toContain(`\`${LOOK}\``);
    });

    it.each(
        hostRelease.platforms.supported,
    )("has the floor and the install file of $target", (row) => {
        const machine = row.native_target.slice("linux-".length);
        expect(README).toContain(
            `| \`${row.target}\` | \`${machine}\` | ${row.kernel_min} or newer | ${row.glibc_min} or newer | \`${row.package}\` |`,
        );
        const same = ["cli", "opencode", "pi", "shm-native"].map(
            (name) => `eidnara-${name}-0.1.0.tgz`,
        );
        const own = `eidnara-${row.package.slice("@eidnara/".length)}-0.1.0.tgz`;
        const { manifest } = readReadme(README, row.package);
        expect(tarballsOf(manifest).sort()).toEqual([...same, own].sort());
        // npm installs a package that Eidnara's own packages do not name only as a dependency of this file. Each that they do
        // name is overridden, so that npm asks nobody else for it: by itself, or on another machine by the small addon package.
        const file = (name: string) => `file:T/eidnara-${name.slice("@eidnara/".length)}-0.1.0.tgz`;
        const { dependencies, overrides } = JSON.parse(manifest);
        const from = row.named_by_packages ? overrides : dependencies;
        expect(from[row.package]).toBe(file(row.package));
        for (const { package: name, named_by_packages } of hostRelease.platforms.supported)
            if (named_by_packages && name !== row.package)
                expect(overrides[name]).toBe(file("@eidnara/shm-native"));
    });

    it("names the daemon's package of each platform in each paragraph that names one, and in no command one alone", () => {
        const names = hostRelease.platforms.supported.map((row) => row.package);
        const paragraphs = README.replace(/^```json\n[\s\S]*?^```$/gm, "").split(/\n\s*\n/);
        const naming = paragraphs.filter((each) => names.some((name) => each.includes(name)));
        expect(naming.length).toBeGreaterThan(3);
        for (const each of naming) {
            expect(names.filter((name) => !each.includes(name))).toEqual([]);
            expect(each).not.toMatch(/node_modules\/@eidnara\/host-linux-(?!\*)/);
        }
    });

    it("has a row for no other platform, and refuses a machine that has no file", () => {
        const rows = README.match(/^\| `linux-[\w-]+` \|/gm);
        expect(rows).toHaveLength(hostRelease.platforms.supported.length);
        expect(() => readReadme(README, "@eidnara/host-linux-riscv64-gnu")).toThrow("has 0 files");
    });

    it("reads its own section alone, and refuses one that shows two installs", () => {
        const block = '```bash\nnpm install\nexport PATH="$PATH:$PWD/node_modules/.bin"\n```\n';
        const elsewhere = README.replace("\n## Install\n", `\n## Before\n\n${block}\n## Install\n`);
        expect(readReadme(elsewhere, OWN)).toEqual(readReadme(README, OWN));
        const twice = README.replace("\n## Install\n", `\n## Install\n\n${block}`);
        expect(() => readReadme(twice, OWN)).toThrow("has 2 blocks of bash with export PATH=");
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
        expect(() => readReadme(changed(from, to), OWN)).toThrow(ReadmeError);
        expect(() => readReadme(changed(from, to), OWN)).toThrow(named);
    });
});
