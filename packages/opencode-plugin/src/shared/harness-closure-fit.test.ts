import { afterEach, describe, expect, test } from "bun:test";
import {
    mkdirSync,
    mkdtempSync,
    realpathSync,
    renameSync,
    rmSync,
    symlinkSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { type ClosureFit, installFitsClosure } from "./harness-closure-fit";

const UNDER = "node_modules/pi/node_modules/@scope/lib";
const BESIDE = "node_modules/@scope/lib";
const PACKAGES = { "node_modules/pi": "1.0.0", [UNDER]: "2.0.0" };

describe("installFitsClosure", () => {
    const roots: string[] = [];
    afterEach(() => {
        for (const root of roots.splice(0)) rmSync(root, { recursive: true, force: true });
    });

    /** An install with Pi and, at each place of `at`, the library. */
    function install(...at: string[]): string {
        const root = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-closure-fit-")));
        roots.push(root);
        lay(root, "node_modules/pi", "pi", "1.0.0");
        for (const directory of at) lay(root, directory, "@scope/lib", "2.0.0");
        return root;
    }

    function lay(root: string, directory: string, name: string, version: string): void {
        mkdirSync(join(root, directory), { recursive: true });
        writeFileSync(join(root, directory, "package.json"), JSON.stringify({ name, version }));
    }

    const fit = (root: string, packages: Record<string, string> = PACKAGES) =>
        installFitsClosure(root, packages);
    type Refusal = Extract<ClosureFit, { fits: false }>;
    const refused = (
        directory: string,
        reason: Refusal["reason"] = "is missing or linked",
    ): ClosureFit => ({ fits: false, directory, reason });

    test("takes a package under its parent, or beside it where none is there", () => {
        expect(fit(install(UNDER))).toEqual({ fits: true });
        expect(fit(install(BESIDE))).toEqual({ fits: true });
        expect(fit(install())).toEqual(refused(UNDER));
        // A directory without the package is no package there: the daemon looks for each file beside the parent too.
        const empty = install(BESIDE);
        mkdirSync(join(empty, UNDER), { recursive: true });
        expect(fit(empty)).toEqual({ fits: true });
    });

    test("takes none from beside the parent where a link stands on the way to the one under it", () => {
        for (const linked of [
            "node_modules/pi/node_modules",
            "node_modules/pi/node_modules/@scope",
            UNDER,
        ])
            for (const target of ["nowhere", "empty"]) {
                const root = install(BESIDE);
                mkdirSync(join(root, "empty"));
                mkdirSync(join(root, linked, ".."), { recursive: true });
                symlinkSync(join(root, target), join(root, linked));
                expect([linked, target, fit(root)]).toEqual([linked, target, refused(UNDER)]);
            }
    });

    test("refuses the one beside the parent under its own name", () => {
        const linked = install(BESIDE);
        renameSync(join(linked, BESIDE), join(linked, "real"));
        symlinkSync(join(linked, "real"), join(linked, BESIDE));
        expect(fit(linked)).toEqual(refused(BESIDE));
        const other = install();
        lay(other, BESIDE, "@scope/lib", "2.0.1");
        const another = { ...refused(BESIDE, "holds another version"), installed: "2.0.1" };
        expect(fit(other)).toEqual(another);
        const bare = install();
        mkdirSync(join(bare, BESIDE), { recursive: true });
        expect(fit(bare)).toEqual(refused(BESIDE, "has no readable package.json"));
    });

    test("takes node_modules for a whole name", () => {
        const pinnedAt = "my-node_modules/pi/node_modules/@scope/lib";
        const lookalike = install("my-node_modules/@scope/lib", BESIDE);
        expect(fit(lookalike, { [pinnedAt]: "2.0.0" })).toEqual(refused(pinnedAt));
        const own = install("my-node_modules/@scope/lib");
        expect(fit(own, { "my-node_modules/@scope/lib": "2.0.0" })).toEqual(
            refused("my-node_modules/@scope/lib", "holds another package"),
        );
    });
});
