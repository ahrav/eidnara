// One daemon of the release build on a data root of its own, and the seeding statements against it.
import { spawn, spawnSync, type ChildProcessWithoutNullStreams } from "node:child_process";
import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";

export interface Host {
    /** The scratch directory of this shard: data root `d`, home, configuration, project directories. */
    dir: string;
    bin: string;
    env: Record<string, string>;
    /** The arguments of the start, for a restart on the same data root. */
    start: string[];
}

/** Starts a daemon under `dir/d` from the payload directory `payload` with its manifest digest. */
export function startHost(dir: string, payload: string, digest: string): Host {
    for (const sub of ["home", "cfg", "proj"]) mkdirSync(join(dir, sub), { recursive: true });
    mkdirSync(join(dir, "d"), { recursive: true, mode: 0o700 });
    const bin = join(payload, "payload/bin/eidnara-host");
    const env = {
        PATH: "/usr/bin:/bin",
        HOME: join(dir, "home"),
        XDG_CONFIG_HOME: join(dir, "cfg"),
        XDG_DATA_HOME: join(dir, "d"),
    };
    const host: Host = { dir, bin, env, start: ["start", "--payload-dir", payload, "--payload-manifest-digest", digest] };
    const run = spawnSync(bin, ["start", "--payload-dir", payload, "--payload-manifest-digest", digest], { env, stdio: ["ignore", "pipe", "pipe"], encoding: "utf8" });
    if (run.status !== 0 || !run.stdout.includes('"state":"running"')) throw new Error(`daemon start failed: ${run.stdout} ${run.stderr}`);
    writeFileSync(join(dir, "d/eidnara/portable-seeding.marker"), "");
    return host;
}

export function stopHost(host: Host, remove: boolean): void {
    spawnSync(host.bin, ["stop"], { env: host.env, stdio: "ignore" });
    if (remove) rmSync(host.dir, { recursive: true, force: true });
}

export interface Written {
    object_id: string;
    revision: number;
}

/** How a workspace is named to Bind and to the seeding mode: alone, or mapped to a project directory. */
export interface Ws {
    id: string;
    directory?: string;
}

export function wsFields(ws: Ws): Record<string, unknown> {
    return ws.directory ? { workspace: ws.id, directory: ws.directory, existing_project: true } : { workspace: ws.id };
}

let seeds = 0;
export function seedCount(): number {
    return seeds;
}

/** One seeding statement; sent again while the store is still starting. */
export function seed(host: Host, ws: Ws, write: unknown, who?: { author: string; own?: boolean }): Written {
    const statement = JSON.stringify({ ...wsFields(ws), write, ...(who ? { author: who.author, ...(who.own ? { own: true } : {}) } : {}) });
    // One argument holds at most 128 KiB, so a long statement goes in parts, which the launcher joins as given.
    const parts: string[] = [];
    for (let at = 0; at < statement.length; ) {
        let end = Math.min(statement.length, at + 30000);
        // A cut between the two halves of one character would spoil both parts.
        if (end < statement.length && (statement.charCodeAt(end - 1) & 0xfc00) === 0xd800) end--;
        parts.push("--seed", statement.slice(at, end));
        at = end;
    }
    for (let attempt = 0; attempt < 200; attempt++) {
        const run = spawnSync(host.bin, ["gateway", ...parts], { env: host.env, stdio: ["ignore", "pipe", "pipe"], encoding: "utf8" });
        seeds++;
        if (run.status === 0) return JSON.parse(run.stdout) as Written;
        if (!/store_starting|store_busy|daemon_busy|daemon_unreachable/.test(run.stderr)) throw new Error(`seed failed (${run.status}): ${run.stderr.trim()} for ${statement.slice(0, 300)}`);
        Bun.sleepSync(50);
    }
    throw new Error("seed kept failing");
}

export function spawnGateway(host: Host, args: string[]): ChildProcessWithoutNullStreams {
    return spawn(host.bin, ["gateway", ...args], { env: host.env, stdio: ["pipe", "pipe", "pipe"] });
}

/** A project directory with a `.git` entry, which a mapped Bind and the plugins take as the project's root. */
export function projectDir(host: Host, name: string): string {
    const dir = join(host.dir, "proj", name);
    mkdirSync(join(dir, ".git"), { recursive: true });
    return dir;
}

/** Stops the daemon and starts it again on the same data root. */
export function restartHost(host: Host): void {
    const stopped = spawnSync(host.bin, ["stop"], { env: host.env, stdio: ["ignore", "pipe", "pipe"], encoding: "utf8" });
    if (!stopped.stdout.includes('"state":"stopped"')) throw new Error(`daemon stop answered: ${stopped.stdout} ${stopped.stderr}`);
    const started = spawnSync(host.bin, host.start, { env: host.env, stdio: ["ignore", "pipe", "pipe"], encoding: "utf8" });
    if (started.status !== 0 || !started.stdout.includes('"state":"running"')) throw new Error(`daemon start failed: ${started.stdout} ${started.stderr}`);
}
