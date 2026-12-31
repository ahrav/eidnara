// Seat h339: plays the named parts of the isolation set in one World: bun run.ts <tag> <part> [<part> ...]
// A tag that begins with "c" plays the parts at the same time, any other tag one after the other.
import { case1Alike, case1Gateway } from "./case1";
import { case1Plugins } from "./case1p";
import { case1AlikePlugins, case1OneSession } from "./case1q";
import { case1Sources } from "./case1s";
import { World } from "./ctx";
import { writeFileSync } from "node:fs";
import { endPeers, S, SESSIONS } from "./people";

const [tag = "t", ...parts] = process.argv.slice(2);
const w = new World(tag);
const PARTS: Record<string, (w: World) => Promise<void>> = {
    g1: case1Gateway,
    p1: async (world) => {
        await case1Plugins(world);
        await case1OneSession(world);
    },
    a1: async (world) => case1AlikePlugins(world, await case1Alike(world)),
    s1: case1Sources,
};
const extra = (await import("./parts2").catch(() => ({ PARTS2: {} }))) as { PARTS2: Record<string, (w: World) => Promise<void>> };
Object.assign(PARTS, extra.PARTS2);
const play = async (name: string): Promise<void> => {
    const part = PARTS[name];
    if (!part) throw new Error(`no part ${name}`);
    try {
        await part(w);
    } catch (error) {
        w.see(`part ${name}`, "-", `the part stopped: ${String(error instanceof Error ? error.stack : error).slice(0, 700)}`, false);
    }
};
try {
    await w.root("m");
    if (tag.startsWith("c")) {
        await Promise.all(parts.filter((name) => name !== "full").map(play));
        if (parts.includes("full")) await play("full");
    }
    else for (const name of parts) await play(name);
    const full = SESSIONS.filter((s) => s.told.some((l) => /connections_full|daemon_busy|sixteen terminals/.test(l))).map((s) => s.label);
    writeFileSync(`${S}/out/notes-${tag}.json`, JSON.stringify({ tag, parts, seconds: Math.round((Date.now() - w.t0) / 1000), sessions: SESSIONS.length, sessionsToldFull: full, launchesRefusedBusy: w.busy }, null, 1));
    console.log(`sessions ${SESSIONS.length}, told that the daemon was full: ${full.length} ${full.join(",")}; launches refused as busy and sent again: ${w.busy.length}`);
} finally {
    endPeers();
}
console.log(`PLAY-DONE ${tag} ${new Date().toISOString().slice(11, 19)}`);
process.exit(0);
