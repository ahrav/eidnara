// Seat h345: one path, two places, on the gateway's road (seed, mapped Bind, Find, Read) over a fixture daemon.
// Research file; it enters no tree that a ticket lands.
import { existsSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { Gateway, type Json, seedRule, sh, startHost, witness } from "/data/tsw/tmp/h345.euOxyj/lib.ts";

const S = "/data/tsw/tmp/h345.euOxyj";
const DATA = `${S}/dg`;
const W = `${S}/w`;
const GIT = "GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL=/dev/null git -c user.name=h345 -c user.email=h345@example.invalid -c init.defaultBranch=main";

function repo(path: string, word: string): void {
    mkdirSync(path, { recursive: true });
    writeFileSync(`${path}/README.md`, `${word}\n`);
    sh(`${GIT} init -q && ${GIT} add -A && ${GIT} commit -q -m '${word}'`, path);
}
function plain(path: string, word: string): void {
    mkdirSync(path, { recursive: true });
    writeFileSync(`${path}/README.md`, `${word}\n`);
}
function gitFacts(path: string): string {
    if (!existsSync(`${path}/.git`)) return "no .git";
    const entry = sh(`stat -c 'ino=%i btime=%W' '${path}/.git'`);
    let root = "";
    try {
        root = sh(`${GIT} rev-list --max-parents=0 HEAD | cut -c1-12`, path);
    } catch {
        root = "?";
    }
    return `.git ${entry} root=${root}`;
}
const real = (path: string): string => sh(`realpath '${path}'`);

interface Seen {
    bound: string;
    one: string[];
    two: string[];
}
/** What a mapped Bind at `directory` is given for the first place's word and the second's. */
async function ask(directory: string, id: string): Promise<Seen> {
    const g = new Gateway(DATA);
    try {
        const answer = await g.bindMapped(directory);
        if (typeof answer.handle !== "string") return { bound: `refused ${String(answer.refusal)}`, one: [], two: [] };
        const { request_id: _r, handle: _h, ...rest } = answer;
        return { bound: JSON.stringify(rest), one: await g.texts(`ONE${id}`), two: await g.texts(`TWO${id}`) };
    } finally {
        await g.close();
    }
}
const put = (directory: string, name: string, text: string): string => {
    const seeded = seedRule(DATA, directory, name, text);
    return seeded.ok ? String((seeded.receipt as Json).object_id) : `FAILED ${seeded.stderr.trim()}`;
};

interface Way {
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

const WAYS: Way[] = [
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
        second: (b) => void sh(`mv '${b}/proj' '${b}/first-moved' && mv '${b}/other' '${b}/proj'`),
        back: (b) => void sh(`mv '${b}/proj' '${b}/other' && mv '${b}/first-moved' '${b}/proj'`),
        firstElsewhere: (b) => `${b}/first-moved`,
        secondElsewhere: (b) => `${b}/other`,
    },
    {
        id: "D",
        title: "a plain folder moved away and another folder moved to its path",
        first: (b) => (plain(`${b}/proj`, "first"), plain(`${b}/other`, "second"), `${b}/proj`),
        second: (b) => void sh(`mv '${b}/proj' '${b}/first-moved' && mv '${b}/other' '${b}/proj'`),
        back: (b) => void sh(`mv '${b}/proj' '${b}/other' && mv '${b}/first-moved' '${b}/proj'`),
        firstElsewhere: (b) => `${b}/first-moved`,
        secondElsewhere: (b) => `${b}/other`,
    },
    {
        id: "E",
        title: "the directory above the project replaced as a whole (the stand-in here for a volume mounted there)",
        first: (b) => (repo(`${b}/vol/proj`, "first"), repo(`${b}/vol2/proj`, "second"), `${b}/vol/proj`),
        second: (b) => void sh(`mv '${b}/vol' '${b}/vol1' && mv '${b}/vol2' '${b}/vol'`),
        back: (b) => void sh(`mv '${b}/vol' '${b}/vol2' && mv '${b}/vol1' '${b}/vol'`),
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
        second: (b) => void sh(`${GIT} worktree remove '${b}/wt' && ${GIT} worktree add -q '${b}/wt' -b two`, `${b}/main`),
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
        first: (b) => (plain(`${b}/v1/proj`, "first"), plain(`${b}/v2/proj`, "second"), sh(`ln -s v1 '${b}/vol'`), `${b}/vol/proj`),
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

const only = process.argv.slice(2);
const host = await startHost(DATA);
const rows: Json[] = [];
try {
    for (const way of WAYS) {
        if (only.length > 0 && !only.includes(way.id)) continue;
        const base = `${W}/${way.id}`;
        rmSync(base, { recursive: true, force: true });
        mkdirSync(base, { recursive: true });
        const P = way.first(base);
        const row: Json = { id: way.id, title: way.title, path: P.replace(S, "$S") };
        row.first_real = real(P).replace(S, "$S");
        row.first_witness = `${witness(real(P))} | ${gitFacts(real(P))}`;
        row.r1 = put(P, "r1", `Rule ONE${way.id}: the first place deploys on Tuesdays only.`);
        row.first_before = await ask(P, way.id);
        way.second(base);
        row.second_real = real(P).replace(S, "$S");
        row.second_witness = `${witness(real(P))} | ${gitFacts(real(P))}`;
        row.second_asked = await ask(P, way.id);
        row.r2 = put(P, "r2", `Rule TWO${way.id}: the second place never deploys on Tuesdays.`);
        row.second_after_write = await ask(P, way.id);
        if (way.firstElsewhere) row.first_at_its_new_path = await ask(way.firstElsewhere(base), way.id);
        if (way.back) {
            way.back(base);
            row.back_witness = `${witness(real(P))} | ${gitFacts(real(P))}`;
            row.first_again = await ask(P, way.id);
            if (way.secondElsewhere) row.second_at_its_new_path = await ask(way.secondElsewhere(base), way.id);
            // The second place once more at the path.
            way.second(base);
            row.second_again = await ask(P, way.id);
        }
        rows.push(row);
        console.log(JSON.stringify(row));
    }
} finally {
    writeFileSync(process.env.H345_OUT ?? `${S}/ways-gateway.json`, `${JSON.stringify(rows, null, 1)}\n`);
    await host.stop();
}
