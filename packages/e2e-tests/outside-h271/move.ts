/**
 * Outside seat h271: the road of a second data root. The first person's memory is read through the contract at the
 * first root (a gateway of version 2 bound as her), written into a second root by the gateway's seeding mode in two
 * ways, and read there as the second person: once as a mover writes that passes on the text alone, and once as one
 * writes that passes on what the Read's `provenance` says of the record's scope and author.
 */

import { spawn, spawnSync } from "node:child_process";
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { ALL, tokensIn } from "./lib";

interface Line {
    ask(line: unknown): Promise<Record<string, unknown> | undefined>;
    close(): Promise<void>;
}

/** A gateway of `hostBin` on `dataDir`, one line in and one line out. */
export function gatewayLine(hostBin: string, dataDir: string, home: string): Line {
    const child = spawn(hostBin, ["gateway"], {
        env: { ...process.env, XDG_DATA_HOME: dataDir, HOME: home },
        stdio: ["pipe", "pipe", "pipe"],
    });
    let out = "";
    child.stdout.on("data", (chunk: Buffer) => {
        out += chunk.toString();
    });
    child.stderr.on("data", () => undefined);
    child.stdin.on("error", () => undefined);
    const lines = (): string[] => out.split("\n").filter(Boolean);
    return {
        ask: async (line) => {
            const before = lines().length;
            child.stdin.write(`${JSON.stringify(line)}\n`);
            for (let i = 0; i < 200 && lines().length === before; i += 1) await Bun.sleep(50);
            const answer = lines()[before];
            return answer === undefined ? undefined : (JSON.parse(answer) as Record<string, unknown>);
        },
        close: async () => {
            child.stdin.end();
            await Bun.sleep(200);
            child.kill();
        },
    };
}

interface Held {
    key: string;
    content: { category: string; summary: string; rationale: string };
    provenance: { source_kind: string; lineage: string; scope: string; author?: string; applies_to?: string };
}

export async function moveToSecondRoot(at: {
    hostBin: string;
    fixture: string;
    dataDir: string;
    home: string;
    workdir: string;
    record(entry: Record<string, unknown>): void;
}): Promise<void> {
    // What a gateway of version 2 gives the first person of her memory at the first root.
    const source = gatewayLine(at.hostBin, at.dataDir, at.home);
    const bound = await source.ask({
        bind: {
            request_id: "b-1",
            versions: [2],
            workspace: "ws-h271",
            principal: "ana",
            host_session: "gw-move-source",
            sources: ["memory"],
            operations: ["find", "read"],
            directory: at.workdir,
            existing_project: true,
        },
    });
    const held: Held[] = [];
    let n = 0;
    for (const pref of ALL) {
        n += 1;
        const found = await source.ask({
            find: { request_id: `f-${n}`, handle: bound?.handle, query: pref.token, sources: ["memory"], limit: 8, deadline_ms: 5000 },
        });
        for (const result of (found?.results ?? []) as { key: string; revision: number }[]) {
            n += 1;
            const read = await source.ask({
                read: { request_id: `r-${n}`, handle: bound?.handle, source: "memory", key: result.key, revision: result.revision, deadline_ms: 5000 },
            });
            if (read?.outcome === "content" && !held.some((entry) => entry.key === result.key))
                held.push({ key: result.key, content: read.content as Held["content"], provenance: read.provenance as Held["provenance"] });
        }
    }
    await source.close();

    // The second root: a daemon of its own, and the seeding mode's marker.
    const secondRoot = join(at.home, "second");
    const secondData = join(secondRoot, "data");
    mkdirSync(secondData, { recursive: true });
    const second = await HermeticHostStack.start({ dataDir: secondData, fixtureBin: at.fixture, startTimeoutMs: 120_000, daemonConfig: { memory: { auto_capture: true } } });
    try {
        // A statement that meets a store which is still opening answers `store_starting`, also when it is sent again.
        await awaitStore(second, secondRoot);
        writeFileSync(join(secondData, "eidnara", "portable-seeding.marker"), "");
        const seeds: unknown[] = [];
        for (const way of ["text", "labels"] as const) {
            for (const entry of held) {
                const { author, scope } = entry.provenance;
                const statement = {
                    workspace: `ws-${way}`,
                    existing_project: false,
                    write: {
                        put: {
                            name: entry.key,
                            memory: { ...entry.content, source_kind: entry.provenance.source_kind, lineage: "moved" },
                        },
                    },
                    ...(way === "labels" && author !== undefined ? { author, own: scope === "principal" } : {}),
                };
                // A store that is still starting answers `store_starting`, and the same statement sent again replays.
                let seeded = spawnSync(at.hostBin, ["gateway", "--seed", JSON.stringify(statement)], {
                    env: { ...process.env, XDG_DATA_HOME: secondData, HOME: secondRoot },
                    encoding: "utf8",
                });
                for (let again = 0; again < 40 && seeded.stderr.includes("store_starting"); again += 1) {
                    await Bun.sleep(500);
                    seeded = spawnSync(at.hostBin, ["gateway", "--seed", JSON.stringify(statement)], {
                        env: { ...process.env, XDG_DATA_HOME: secondData, HOME: secondRoot },
                        encoding: "utf8",
                    });
                }
                seeds.push({ way, key: entry.key, from: entry.provenance, status: seeded.status, out: seeded.stdout.slice(0, 300), err: seeded.stderr.slice(-300) });
            }
        }
        at.record({ kind: "move-seeds", held: held.length, seeds });
        // What each reader is given at the second root, by way of the move.
        for (const way of ["text", "labels"] as const) {
            for (const name of ["ben", "ana"]) {
                const reader = gatewayLine(at.hostBin, secondData, secondRoot);
                const bind = await reader.ask({
                    bind: { request_id: "b-1", versions: [2], workspace: `ws-${way}`, principal: name, host_session: `gw-${way}-${name}`, sources: ["memory"], operations: ["find", "read"] },
                });
                const reads: unknown[] = [];
                let m = 0;
                for (const pref of ALL) {
                    m += 1;
                    const found = await reader.ask({
                        find: { request_id: `f-${m}`, handle: bind?.handle, query: pref.token, sources: ["memory"], limit: 8, deadline_ms: 5000 },
                    });
                    for (const result of (found?.results ?? []) as { key: string; revision: number; provenance?: unknown }[]) {
                        m += 1;
                        const read = await reader.ask({
                            read: { request_id: `r-${m}`, handle: bind?.handle, source: "memory", key: result.key, revision: result.revision, deadline_ms: 5000 },
                        });
                        reads.push({ query: pref.token, summary: (read?.content as { summary?: string } | undefined)?.summary, provenance: read?.provenance });
                    }
                }
                await reader.close();
                at.record({ kind: "move-read", way, name, bind: bind?.scope ?? bind, results: reads.length, tokens: tokensIn(JSON.stringify(reads)), reads });
            }
        }
    } finally {
        await second.stop().catch(() => undefined);
    }
}

/**
 * The road of one Find over several sources: the second person binds a workspace of his own under version 2 and
 * reaches the first project's memory under an alias, then asks one Find over both sources for each token, and one
 * with a limit of one result for the tokens that a record of the first person's own also holds.
 */
export async function reachRoad(at: {
    hostBin: string;
    dataDir: string;
    home: string;
    workdir: string;
    record(entry: Record<string, unknown>): void;
}): Promise<void> {
    for (const name of ["ben", "cyd"]) {
        const line = gatewayLine(at.hostBin, at.dataDir, at.home);
        const bind = await line.ask({
            bind: {
                request_id: "b-1",
                versions: [2],
                workspace: `ws-own-${name}`,
                principal: name,
                host_session: `gw-reach-${name}`,
                sources: ["memory", "team"],
                operations: ["find", "read", "reach"],
            },
        });
        const handle = bind?.handle;
        const reached = await line.ask({
            reach: {
                request_id: "h-1",
                handle,
                sources: [{ source: "team", workspace: "ws-h271", directory: at.workdir, existing_project: true }],
            },
        });
        const finds: unknown[] = [];
        const reads: unknown[] = [];
        let n = 0;
        for (const pref of ALL) {
            n += 1;
            const found = await line.ask({
                find: { request_id: `f-${n}`, handle, query: pref.token, sources: ["memory", "team"], limit: 8, deadline_ms: 5000 },
            });
            finds.push({ query: pref.token, found });
            for (const result of (found?.results ?? []) as { source: string; key: string; revision: number }[]) {
                n += 1;
                const read = await line.ask({
                    read: { request_id: `r-${n}`, handle, source: result.source, key: result.key, revision: result.revision, deadline_ms: 5000 },
                });
                reads.push({ query: pref.token, source: result.source, summary: (read?.content as { summary?: string } | undefined)?.summary, provenance: read?.provenance });
            }
        }
        const limited: unknown[] = [];
        for (const query of ["zp08", "zp09", "zp10", "zp01"]) {
            n += 1;
            limited.push({
                query,
                found: await line.ask({
                    find: { request_id: `l-${n}`, handle, query, sources: ["memory", "team"], limit: 1, deadline_ms: 5000 },
                }),
            });
        }
        await line.close();
        at.record({ kind: "reach", name, bind: bind?.scope ?? bind, reached, finds, reads, limited, tokens: tokensIn(JSON.stringify(reads)) });
    }
}
