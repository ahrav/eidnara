// Seat h345: the controls and the restores on the product itself, tip against prototype, on the gateway's road.
// A control is an act that leaves the project where it is; the rule must still be given behind it. A restore puts the
// project back from a copy, on new inodes. Research file.
import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { Gateway, type Json, seedRule, sh, startHost } from "/data/tsw/tmp/h345.euOxyj/lib.ts";
import { GIT, plain, repo } from "/data/tsw/tmp/h345.euOxyj/waydefs.ts";

const S = "/data/tsw/tmp/h345.euOxyj";
const NAME = process.env.H345_NAME ?? "tip";
const DATA = `${S}/dc-${NAME}`;
const W = `${S}/wc-${NAME}`;

interface Case {
    id: string;
    title: string;
    make(base: string): string;
    act(base: string): void;
}
const CASES: Case[] = [
    { id: "K1", title: "control: nothing done", make: (b) => (repo(`${b}/proj`, "first"), `${b}/proj`), act: () => undefined },
    {
        id: "K2",
        title: "control: a commit made in the checkout",
        make: (b) => (repo(`${b}/proj`, "first"), `${b}/proj`),
        act: (b) => void sh(`echo more >> README.md && ${GIT} commit -q -am more`, `${b}/proj`),
    },
    {
        id: "K3",
        title: "control: git gc --aggressive --prune=now",
        make: (b) => (repo(`${b}/proj`, "first"), `${b}/proj`),
        act: (b) => void sh(`${GIT} gc -q --aggressive --prune=now`, `${b}/proj`),
    },
    {
        id: "K4",
        title: "control: files and folders added and removed inside",
        make: (b) => (repo(`${b}/proj`, "first"), `${b}/proj`),
        act: (b) => void sh("mkdir src && echo a > src/a && rm README.md", `${b}/proj`),
    },
    {
        id: "K5",
        title: "control: chmod, touch and a rename of a file at the root",
        make: (b) => (plain(`${b}/proj`, "first"), `${b}/proj`),
        act: (b) => void sh(`chmod 750 '${b}/proj' && touch '${b}/proj' && mv '${b}/proj/README.md' '${b}/proj/READ.md'`),
    },
    {
        id: "K6",
        title: "control: moved away and moved back",
        make: (b) => (plain(`${b}/proj`, "first"), `${b}/proj`),
        act: (b) => void sh(`mv '${b}/proj' '${b}/aside' && mv '${b}/aside' '${b}/proj'`),
    },
    {
        id: "K7",
        title: "control: a branch switched and a stash made",
        make: (b) => (repo(`${b}/proj`, "first"), `${b}/proj`),
        act: (b) => void sh(`${GIT} checkout -q -b other && echo z > z && ${GIT} stash -q -u`, `${b}/proj`),
    },
    {
        id: "K8",
        title: "control: the daemon killed and started again on the same data root",
        make: (b) => (plain(`${b}/proj`, "first"), `${b}/proj`),
        act: () => undefined,
    },
    {
        id: "R1",
        title: "restore: a plain folder put back with cp -a from a copy",
        make: (b) => (plain(`${b}/proj`, "first"), `${b}/proj`),
        act: (b) => void sh(`cp -a '${b}/proj' '${b}/copy' && rm -rf '${b}/proj' && cp -a '${b}/copy' '${b}/proj'`),
    },
    {
        id: "R2",
        title: "restore: a checkout put back with cp -a from a copy",
        make: (b) => (repo(`${b}/proj`, "first"), `${b}/proj`),
        act: (b) => void sh(`cp -a '${b}/proj' '${b}/copy' && rm -rf '${b}/proj' && cp -a '${b}/copy' '${b}/proj'`),
    },
    {
        id: "R3",
        title: "restore: a checkout put back from a tar archive",
        make: (b) => (repo(`${b}/proj`, "first"), `${b}/proj`),
        act: (b) => void sh(`tar -C '${b}' -cf '${b}/p.tar' proj && rm -rf '${b}/proj' && tar -C '${b}' -xf '${b}/p.tar'`),
    },
];

async function given(directory: string, word: string): Promise<number> {
    const g = new Gateway(DATA);
    try {
        const answer = await g.bindMapped(directory);
        if (typeof answer.handle !== "string") throw new Error(`bind refused: ${JSON.stringify(answer)}`);
        // Behind a restart the store opens again; a Find ahead of that answers `unavailable`, which is no answer about memory.
        for (let asked = 0; asked < 300; asked++) {
            const found = await g.find(word);
            const outcome = String(((found.sources as Json[] | undefined)?.[0] ?? {}).outcome);
            if (outcome !== "unavailable") break;
            await Bun.sleep(100);
        }
        return (await g.texts(word)).length;
    } finally {
        await g.close();
    }
}

const host = await startHost(DATA);
const rows: Json[] = [];
try {
    for (const c of CASES) {
        const base = `${W}/${c.id}`;
        rmSync(base, { recursive: true, force: true });
        mkdirSync(base, { recursive: true });
        const P = c.make(base);
        const seeded = seedRule(DATA, P, "r1", `Rule ONE${c.id}: deploy on Tuesdays only.`);
        const before = await given(P, `ONE${c.id}`);
        c.act(base);
        if (c.id === "K8") {
            await host.restartHost();
        }
        const after = await given(P, `ONE${c.id}`);
        // A statement behind the act, as the person would go on working there.
        const again = seedRule(DATA, P, "r2", `Rule TWO${c.id}: never deploy on Fridays.`);
        const row = {
            id: c.id,
            title: c.title,
            seeded: seeded.ok,
            given_before: before,
            given_after: after,
            write_after: again.ok ? "written" : again.stderr.trim(),
        };
        rows.push(row);
        console.log(JSON.stringify(row));
    }
    const log = host.hostLog();
    const lines = log.split("\n").filter((line) => line.includes("names another directory"));
    console.log(`log lines that name another directory: ${lines.length}`);
    for (const line of lines.slice(0, 4)) console.log(`  ${line}`);
    rows.push({ log_lines_naming_another_directory: lines.length, first: lines[0] ?? null });
} finally {
    writeFileSync(`${S}/controls-${NAME}.json`, `${JSON.stringify(rows, null, 1)}\n`);
    await host.stop().catch(() => undefined);
}
