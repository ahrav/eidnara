// Seat h345: what the place pin costs a Bind, tip against prototype on this host. Research file.
// The gateway writes `duration_us` of each answer on its standard error; a Bind's time holds the route's open at the daemon,
// which is where the pin is read. Two fixture daemons run side by side, one of each build, and the blocks alternate.
import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { Gateway, seedRule, startHost } from "/data/tsw/tmp/h345.euOxyj/lib.ts";

const S = "/data/tsw/tmp/h345.euOxyj";
const BLOCK = Number(process.env.H345_BLOCK ?? 60);
const ROUNDS = Number(process.env.H345_ROUNDS ?? 3);
const sides = {
    tip: { bin: `${S}/bin-tip`, data: `${S}/bt` },
    proto: { bin: process.env.H345_PROTO_BIN ?? `${S}/bin-proto`, data: `${S}/bp` },
} as const;
type Side = keyof typeof sides;

async function bindOnce(side: Side, directory: string): Promise<number> {
    const g = new Gateway(sides[side].data, `${sides[side].bin}/eidnara-host`);
    try {
        const answer = await g.bindMapped(directory);
        if (typeof answer.handle !== "string") throw new Error(`bind refused: ${JSON.stringify(answer)}`);
    } finally {
        await g.close();
    }
    const bound = g.stderr.split("\n").find((line) => line.includes('"outcome":"bound"'));
    return Number((JSON.parse(bound ?? "{}") as { duration_us?: number }).duration_us);
}
const median = (values: number[]): number => [...values].sort((a, b) => a - b)[Math.floor(values.length / 2)] ?? Number.NaN;
const p90 = (values: number[]): number => [...values].sort((a, b) => a - b)[Math.floor(values.length * 0.9)] ?? Number.NaN;

const hosts = {
    tip: await startHost(sides.tip.data, { fixtureBin: `${sides.tip.bin}/direct_host_fixture` }),
    proto: await startHost(sides.proto.data, { fixtureBin: `${sides.proto.bin}/direct_host_fixture` }),
};
const out: string[] = [];
const say = (line: string) => {
    console.log(line);
    out.push(line);
};
try {
    const P = `${S}/wb/proj`;
    rmSync(`${S}/wb`, { recursive: true, force: true });
    mkdirSync(P, { recursive: true });
    for (const side of ["tip", "proto"] as const) {
        // The store is up once a seed is written, and the first Bind of the prototype has pinned the folder.
        const seeded = seedRule(sides[side].data, P, "r1", "Rule ONE: deploy on Tuesdays only.");
        if (!seeded.ok) throw new Error(`seed failed on ${side}: ${seeded.stderr}`);
        for (let warm = 0; warm < 10; warm++) await bindOnce(side, P);
    }
    say(`# Bind of a project that is bound already: ${ROUNDS} rounds of tip, prototype, prototype, tip; ${BLOCK} Binds a block; microseconds`);
    const all: Record<Side, number[]> = { tip: [], proto: [] };
    const blocks: { side: Side; median: number }[] = [];
    for (let round = 1; round <= ROUNDS; round++) {
        for (const side of ["tip", "proto", "proto", "tip"] as const) {
            const times: number[] = [];
            for (let n = 0; n < BLOCK; n++) times.push(await bindOnce(side, P));
            all[side].push(...times);
            blocks.push({ side, median: median(times) });
            say(`round ${round} ${side.padEnd(5)} median ${median(times)} p90 ${p90(times)} min ${Math.min(...times)} max ${Math.max(...times)}`);
        }
    }
    const of = (side: Side) => blocks.filter((block) => block.side === side).map((block) => block.median);
    const spread = (values: number[]) => `${Math.min(...values)}..${Math.max(...values)}`;
    say(`tip:   n=${all.tip.length} median ${median(all.tip)} p90 ${p90(all.tip)}; block medians ${spread(of("tip"))}`);
    say(`proto: n=${all.proto.length} median ${median(all.proto)} p90 ${p90(all.proto)}; block medians ${spread(of("proto"))}`);

    say("# First Bind of a folder that was never bound (the prototype writes the pin here): 40 folders a build, alternating; microseconds");
    const fresh: Record<Side, number[]> = { tip: [], proto: [] };
    for (let n = 0; n < 40; n++) {
        for (const side of n % 2 === 0 ? (["tip", "proto"] as const) : (["proto", "tip"] as const)) {
            const directory = `${S}/wb/fresh-${side}-${n}`;
            mkdirSync(directory);
            fresh[side].push(await bindOnce(side, directory));
        }
    }
    for (const side of ["tip", "proto"] as const)
        say(`${side.padEnd(5)} first Bind: n=${fresh[side].length} median ${median(fresh[side])} p90 ${p90(fresh[side])} min ${Math.min(...fresh[side])} max ${Math.max(...fresh[side])}`);
} finally {
    writeFileSync(process.env.H345_OUT ?? `${S}/bindtime.txt`, `${out.join("\n")}\n`);
    await hosts.tip.stop().catch(() => undefined);
    await hosts.proto.stop().catch(() => undefined);
}
