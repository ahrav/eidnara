// Seat h345: the ways in which one path comes to name two places, as plain file-system acts. Research file.
import { existsSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { sh } from "/data/tsw/tmp/h345.euOxyj/lib.ts";

export const GIT =
    "GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL=/dev/null git -c user.name=h345 -c user.email=h345@example.invalid -c init.defaultBranch=main";

export function repo(path: string, word: string): void {
    mkdirSync(path, { recursive: true });
    writeFileSync(`${path}/README.md`, `${word}\n`);
    sh(`${GIT} init -q && ${GIT} add -A && ${GIT} commit -q -m '${word}'`, path);
}
export function plain(path: string, word: string): void {
    mkdirSync(path, { recursive: true });
    writeFileSync(`${path}/README.md`, `${word}\n`);
}
/** Device, inode and creation time (to the nanosecond, as `stat` prints it) of a directory. */
export function place(path: string): string {
    try {
        return sh(`stat -c 'dev=%d ino=%i born=%w' '${path}'`).replace(/ [+-]\d{4}$/, "");
    } catch {
        return "absent";
    }
}
export function gitFacts(path: string): string {
    if (!existsSync(`${path}/.git`)) return "no .git";
    const entry = sh(`stat -c 'ino=%i born=%w' '${path}/.git'`).replace(/ [+-]\d{4}$/, "");
    let root = "";
    try {
        root = sh(`${GIT} rev-list --max-parents=0 HEAD | cut -c1-12`, path);
    } catch {
        root = "?";
    }
    return `.git ${entry} root=${root}`;
}
export const real = (path: string): string => sh(`realpath '${path}'`);

export interface Way {
    id: string;
    title: string;
    /** Builds the first place; returns the path a session names. */
    first(base: string): string;
    /** Makes the path name the second place. */
    second(base: string): void;
    /** Makes the path name the first place again; absent where the first is gone. */
    back?(base: string): void;
    /** Where the first place stands while the second holds the path, if it still stands. */
    firstElsewhere?(base: string): string;
    /** Where the second place stands once the first holds the path again. */
    secondElsewhere?(base: string): string;
}

const swap = (b: string, held: string, aside: string, other: string) =>
    void sh(`mv '${b}/${held}' '${b}/${aside}' && mv '${b}/${other}' '${b}/${held}'`);

export const WAYS: Way[] = [
    {
        id: "A",
        title: "a plain folder deleted and made again",
        first: (b) => (plain(`${b}/proj`, "first"), `${b}/proj`),
        second: (b) => (rmSync(`${b}/proj`, { recursive: true }), plain(`${b}/proj`, "second")),
    },
    {
        id: "B",
        title: "a checkout deleted and another repository made at its path",
        first: (b) => (repo(`${b}/proj`, "first"), `${b}/proj`),
        second: (b) => (rmSync(`${b}/proj`, { recursive: true }), repo(`${b}/proj`, "second")),
    },
    {
        id: "C",
        title: "a checkout moved away and another checkout moved to its path",
        first: (b) => (repo(`${b}/proj`, "first"), repo(`${b}/other`, "second"), `${b}/proj`),
        second: (b) => swap(b, "proj", "first-moved", "other"),
        back: (b) => swap(b, "proj", "other", "first-moved"),
        firstElsewhere: (b) => `${b}/first-moved`,
        secondElsewhere: (b) => `${b}/other`,
    },
    {
        id: "D",
        title: "a plain folder moved away and another folder moved to its path",
        first: (b) => (plain(`${b}/proj`, "first"), plain(`${b}/other`, "second"), `${b}/proj`),
        second: (b) => swap(b, "proj", "first-moved", "other"),
        back: (b) => swap(b, "proj", "other", "first-moved"),
        firstElsewhere: (b) => `${b}/first-moved`,
        secondElsewhere: (b) => `${b}/other`,
    },
    {
        id: "E",
        title: "the directory above the project replaced as a whole (the stand-in here for a volume mounted there)",
        first: (b) => (repo(`${b}/vol/proj`, "first"), repo(`${b}/vol2/proj`, "second"), `${b}/vol/proj`),
        second: (b) => swap(b, "vol", "vol1", "vol2"),
        back: (b) => swap(b, "vol", "vol2", "vol1"),
        firstElsewhere: (b) => `${b}/vol1/proj`,
        secondElsewhere: (b) => `${b}/vol2/proj`,
    },
    {
        id: "F",
        title: "a linked worktree removed and another added at its path",
        first: (b) => {
            repo(`${b}/main`, "first");
            sh(`${GIT} worktree add -q '${b}/wt' -b one`, `${b}/main`);
            return `${b}/wt`;
        },
        second: (b) =>
            void sh(`${GIT} worktree remove '${b}/wt' && ${GIT} worktree add -q '${b}/wt' -b two`, `${b}/main`),
    },
    {
        id: "G",
        title: "a link at the project's path turned to another directory",
        first: (b) => (plain(`${b}/t1`, "first"), plain(`${b}/t2`, "second"), sh(`ln -s t1 '${b}/cur'`), `${b}/cur`),
        second: (b) => void sh(`ln -sfn t2 '${b}/cur'`),
        back: (b) => void sh(`ln -sfn t1 '${b}/cur'`),
        firstElsewhere: (b) => `${b}/t1`,
        secondElsewhere: (b) => `${b}/t2`,
    },
    {
        id: "H",
        title: "a link above the project turned to another directory that holds the same name",
        first: (b) => (
            plain(`${b}/v1/proj`, "first"), plain(`${b}/v2/proj`, "second"), sh(`ln -s v1 '${b}/vol'`), `${b}/vol/proj`
        ),
        second: (b) => void sh(`ln -sfn v2 '${b}/vol'`),
        back: (b) => void sh(`ln -sfn v1 '${b}/vol'`),
        firstElsewhere: (b) => `${b}/v1/proj`,
        secondElsewhere: (b) => `${b}/v2/proj`,
    },
    {
        id: "I",
        title: "a link's target deleted and made again (the link itself untouched)",
        first: (b) => (plain(`${b}/rel`, "first"), sh(`ln -s rel '${b}/cur'`), `${b}/cur`),
        second: (b) => (rmSync(`${b}/rel`, { recursive: true }), plain(`${b}/rel`, "second")),
    },
    {
        id: "J",
        title: "a directory moved away and a link to another directory left at its path",
        first: (b) => (plain(`${b}/proj`, "first"), plain(`${b}/elsewhere`, "second"), `${b}/proj`),
        second: (b) => void sh(`mv '${b}/proj' '${b}/first-moved' && ln -s elsewhere '${b}/proj'`),
        back: (b) => void sh(`rm '${b}/proj' && mv '${b}/first-moved' '${b}/proj'`),
        firstElsewhere: (b) => `${b}/first-moved`,
        secondElsewhere: (b) => `${b}/elsewhere`,
    },
];
