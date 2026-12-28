import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import {
    mkdirSync,
    mkdtempSync,
    readFileSync,
    realpathSync,
    rmSync,
    symlinkSync,
    writeFileSync,
} from "node:fs";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { asAnotherRelease, lockedPiDigest, piAt } from "./given-pi";

const OWN = "node_modules/@earendil-works/pi-coding-agent";

describe("a given Pi", () => {
    let dir: string;
    beforeAll(() => {
        dir = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-given-pi-")));
    });
    afterAll(() => rmSync(dir, { recursive: true, force: true }));

    /** Pi 1.2.3 in `name`, with its `jiti` where `jitiAt` says. */
    function laid(name: string, jitiAt: string): string {
        const root = join(dir, name);
        const files = {
            [`${OWN}/package.json`]:
                '{"name":"@earendil-works/pi-coding-agent","version":"1.2.3","bin":{"pi":"dist/bundle/cli.js"}}',
            [`${OWN}/dist/bundle/cli.js`]: "the program",
            [`${OWN}/dist/cli.js`]: "another one",
            "node_modules/@earendil-works/pi-ai/package.json": '{"name":"@earendil-works/pi-ai"}',
            [`${jitiAt}/package.json`]: '{"name":"jiti","main":"index.js"}',
            [`${jitiAt}/index.js`]: "module.exports = 1;",
        };
        for (const [path, text] of Object.entries(files)) {
            mkdirSync(dirname(join(root, path)), { recursive: true });
            writeFileSync(join(root, path), text);
        }
        return join(root, OWN);
    }

    it("is the program that its package names, by whichever of its files, and behind the link of a user's PATH", () => {
        const own = laid("linked", "node_modules/jiti");
        const cli = join(own, "dist/bundle/cli.js");
        const link = join(dir, "pi");
        symlinkSync(cli, link);
        for (const path of [link, cli, own, join(own, "dist/cli.js")])
            expect(piAt(path)).toEqual({ own, cli, version: "1.2.3" });
        const jiti = join(dir, "linked", "node_modules/jiti/index.js");
        expect(() => piAt(jiti)).toThrow("is in jiti and not in");
        expect(() => piAt(dir)).toThrow("is in no package");
    });

    it("stands as a release that no lock names, with its packages found as before, and is itself left alone", () => {
        for (const jitiAt of ["node_modules/jiti", `${OWN}/node_modules/jiti`]) {
            const name = jitiAt.startsWith(OWN) ? "under" : "beside";
            const own = laid(name, jitiAt);
            const into = join(dir, `${name}-as-another`);
            const { cli: copied, version } = asAnotherRelease(piAt(own), into);
            expect(copied).toBe(join(into, OWN, "dist/bundle/cli.js"));
            expect(lockedPiDigest(version)).toBeUndefined();
            expect(readFileSync(copied, "utf8")).toBe("the program");
            const found = createRequire(copied);
            expect(found("jiti")).toBe(1);
            expect(found("@earendil-works/pi-ai/package.json").name).toBe("@earendil-works/pi-ai");
            expect(piAt(own).version).toBe("1.2.3");
        }
    });
});
