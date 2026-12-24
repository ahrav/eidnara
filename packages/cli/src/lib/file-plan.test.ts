import { afterEach, describe, expect, it } from "bun:test";
import {
    chmodSync,
    existsSync,
    lstatSync,
    mkdirSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    readlinkSync,
    realpathSync,
    rmSync,
    statSync,
    symlinkSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describeStop, type PlannedFile, resolveTarget, writePlanned } from "./file-plan";

const roots: string[] = [];

afterEach(() => {
    for (const root of roots.splice(0)) rmSync(root, { recursive: true, force: true });
});

function tempRoot(): string {
    const root = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-file-plan-")));
    roots.push(root);
    return root;
}

/** A plan for the file at `path` as it stands now. */
function planned(path: string, after: string): PlannedFile {
    const file = resolveTarget(path);
    return { path, file, before: existsSync(file) ? readFileSync(file, "utf-8") : null, after };
}

/** Runs `write` and returns what it threw. */
function refusal(write: () => void): Error {
    try {
        write();
    } catch (error) {
        return error as Error;
    }
    throw new Error("nothing was refused");
}

describe("resolveTarget", () => {
    it("follows a chain of links and links in the directories above, and leaves a free path as it is", () => {
        const root = tempRoot();
        mkdirSync(join(root, "dotfiles", "opencode"), { recursive: true });
        const real = join(root, "dotfiles", "opencode", "opencode.jsonc");
        writeFileSync(real, "{}");
        symlinkSync(join("dotfiles", "opencode"), join(root, "config"));
        symlinkSync(join("config", "opencode.jsonc"), join(root, "one"));
        symlinkSync("one", join(root, "two"));

        expect(resolveTarget(join(root, "two"))).toBe(real);
        expect(resolveTarget(join(root, "config", "opencode.jsonc"))).toBe(real);
        expect(resolveTarget(join(root, "config", "none.jsonc"))).toBe(
            join(root, "config", "none.jsonc"),
        );
    });

    it("refuses a link that cannot be followed, and names no other place", () => {
        const root = tempRoot();
        // The system goes through `pivot` before it goes up; the text alone would lead to the neighbour.
        mkdirSync(join(root, "config"));
        mkdirSync(join(root, "elsewhere", "deep"), { recursive: true });
        symlinkSync(join(root, "elsewhere", "deep"), join(root, "config", "pivot"));
        const neighbour = join(root, "config", "tui.json");
        writeFileSync(neighbour, "theirs");
        const link = join(root, "config", "tui.jsonc");
        symlinkSync("pivot/../tui.json", link);

        const message = refusal(() => resolveTarget(link)).message;

        expect(message).toContain(`${link} is a link that cannot be followed (ENOENT)`);
        expect(message.replace(link, "")).not.toContain(neighbour);
        expect(readFileSync(neighbour, "utf-8")).toBe("theirs");
        expect(readlinkSync(link)).toBe("pivot/../tui.json");
        // The same text leads to a file once the system finds one there.
        writeFileSync(join(root, "elsewhere", "tui.json"), "hers");
        expect(resolveTarget(link)).toBe(join(root, "elsewhere", "tui.json"));
    });

    it("refuses a path below a directory that is such a link", () => {
        const root = tempRoot();
        const link = join(root, "config");
        symlinkSync(join(root, "gone"), link);

        expect(() => resolveTarget(join(link, "opencode", "tui.jsonc"))).toThrow(
            `${link} is a link that cannot be followed (ENOENT)`,
        );
        // A directory that is not there yet is no such link.
        const fresh = join(root, "none", "opencode", "tui.jsonc");
        expect(resolveTarget(fresh)).toBe(fresh);
    });

    it("refuses links that lead to each other", () => {
        const root = tempRoot();
        symlinkSync("b", join(root, "a"));
        symlinkSync("a", join(root, "b"));

        expect(() => resolveTarget(join(root, "a"))).toThrow("(ELOOP)");
    });
});

describe("writePlanned", () => {
    it("writes the files that change, in order, and keeps links and modes", () => {
        const root = tempRoot();
        mkdirSync(join(root, "dotfiles"));
        const real = join(root, "dotfiles", "one.jsonc");
        writeFileSync(real, "one");
        chmodSync(real, 0o600);
        const link = join(root, "one.jsonc");
        symlinkSync(real, link);
        const same = join(root, "same.jsonc");
        writeFileSync(same, "same");
        const inode = statSync(same).ino;
        const fresh = join(root, "new", "deep", "two.jsonc");
        const order: string[] = [];

        writePlanned(
            [planned(fresh, "two"), planned(same, "same"), planned(link, "changed")],
            (path) => order.push(path),
        );

        expect(order).toEqual([fresh, link]);
        expect(readFileSync(fresh, "utf-8")).toBe("two");
        expect(lstatSync(link).isSymbolicLink()).toBe(true);
        expect(readFileSync(real, "utf-8")).toBe("changed");
        expect(statSync(real).mode & 0o777).toBe(0o600);
        expect(statSync(same).ino).toBe(inode);
        expect(readdirSync(join(root, "dotfiles"))).toEqual(["one.jsonc"]);
    });

    it("stops at a file that somebody saved since the plan, and says what is written and what is not", () => {
        const root = tempRoot();
        const paths = ["one", "two", "three"].map((name) => join(root, name));
        for (const path of paths) writeFileSync(path, "before");
        const [one, two, three] = paths as [string, string, string];
        const plan = paths.map((path) => planned(path, "after"));

        const error = refusal(() =>
            writePlanned(plan, (path) => {
                if (path === one) writeFileSync(two, "hers");
            }),
        );

        expect(error.message).toBe(
            `Could not write ${two}: it changed after it was read.\nWritten: ${one}. Not written: ${two}, ${three}.`,
        );
        expect(describeStop(error)).toContain("Run setup again to finish it");
        expect(paths.map((path) => readFileSync(path, "utf-8"))).toEqual([
            "after",
            "hers",
            "before",
        ]);
    });

    it("leaves a file that appeared since the plan, and says that nothing was changed", () => {
        const path = join(tempRoot(), "settings.json");
        const plan = planned(path, "ours");
        writeFileSync(path, "theirs");

        const error = refusal(() => writePlanned([plan]));

        expect(error.message).toContain(`Written: nothing. Not written: ${path}.`);
        expect(describeStop(error)).toBe("Setup stopped: nothing was changed.");
        expect(readFileSync(path, "utf-8")).toBe("theirs");
    });

    it("does not follow a link that took the place of the planned file", () => {
        const root = tempRoot();
        const path = join(root, "opencode.jsonc");
        writeFileSync(path, "before");
        const plan = planned(path, "ours");
        const other = join(root, "other.jsonc");
        writeFileSync(other, "before");
        rmSync(path);
        symlinkSync(other, path);

        writePlanned([plan]);

        // The text is the one that was read, so the write goes ahead, and only at the planned place.
        expect(readFileSync(other, "utf-8")).toBe("before");
        expect(readFileSync(path, "utf-8")).toBe("ours");
    });
});
