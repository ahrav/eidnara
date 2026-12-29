// Seat h270: what people do to a folder, done to the place of one stated decision. bun acts.ts <lane> <port> <K1|K2|K3> <PO|OP>
// a0: the first harness states the decision at the place and is quit; the daemon is stopped.
// Then, each from the place as it stood: rename, move, copy, a second path (a link), the parent opened, the parent made a
// repository (K2 alone, taken back afterwards), `git init`, and the first commit (K2 and K3; a checkout is one already).
// Behind each act both harnesses ask in a new session at the path the act left, the gateway's tool mode is mapped to it,
// and the daemon is stopped. A renamed or moved place is put back, and the gateway is asked there once more.
import { mkdirSync, renameSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { basename, dirname } from "node:path";
import { ask, daemon, DECISION, extractor, gateway, has, type Harness, makeCell, makePlaces, now, open, type Place, projectOf, run, sent, short, sleep, stop, waitFor } from "./common";

const [laneName, port, placeArg, direction] = process.argv.slice(2) as [string, string, Place, "PO" | "OP"];
const c = makeCell(`${process.env.H270_BUILD ? "p" : ""}a${placeArg}${direction}`, { name: laneName, port: Number(port) }, { kind: "acts", place: placeArg, direction });
const places = makePlaces(c);
const place = places[placeArg];
const order: [Harness, Harness] = direction === "PO" ? ["pi", "opencode"] : ["opencode", "pi"];
c.out.dir = place;
const git = "git -c user.name=h270 -c user.email=h270@example.invalid";
const sh = (command: string, cwd: string): string => run("bash", ["-c", command], c.env, cwd).out.trim();
/** What the file system says the place is: the device and inode behind the name, and the nearest `.git` at or above it. */
const identity = (where: string): string => sh(`stat -c 'dev=%d ino=%i birth=%W' . ; git rev-parse --show-toplevel 2>&1 | head -1`, where).replace(/\n/g, " | ");

async function askAll(name: string, where: string, note: string, thenStop = true): Promise<void> {
    c.steps.push({ step: `${name}: the file system`, at: now(), where, identity: identity(where) });
    await ask(c, order[0], where, `${c.cell}-${name}-h1`, note);
    await ask(c, order[1], where, `${c.cell}-${name}-h2`, note);
    await gateway(c, `${c.cell}-${name}-gw`, where, note);
    if (thenStop) stop(c, `stop ${name}`, where);
}

try {
    // ---- a0: the decision, stated by the first harness at the place ----
    const label = `${c.cell}-a0`;
    const session = await open(c, order[0], place, label);
    const answer = await session.prompt(DECISION).catch((e) => `FAILED: ${e}`);
    const read = await waitFor(() => extractor(c, label).length > 0, 60_000);
    await sleep(2_000);
    const list = await session.command("/eidnara-memory-mark list").catch((e) => `FAILED: ${e}`);
    const status = await session.command("/eidnara-status").catch((e) => `FAILED: ${e}`);
    c.steps.push({ step: label, surface: order[0], place, at: now(), typed: DECISION, answer, extractorAsked: read, extractor: extractor(c, label), requests: sent(c, label), list: short(list, 900), listHas: has(list), statusProject: projectOf(status), told: [...session.told], identity: identity(place) });
    await session.quit();
    await gateway(c, `${c.cell}-a0-gw`, place, "the place itself, before any act");
    stop(c, "stop a0", place);

    // ---- rename: the same parent, another name ----
    const renamed = `${place}-renamed`;
    renameSync(place, renamed);
    await askAll("rename", renamed, "the folder under a new name in the same parent", false);
    renameSync(renamed, place);
    await gateway(c, `${c.cell}-rename-back-gw`, place, "the old name again");
    stop(c, "stop rename", place);

    // ---- move: another parent, outside every checkout ----
    const moved = `${c.root}/far/away/${basename(place)}`;
    mkdirSync(dirname(moved), { recursive: true });
    renameSync(place, moved);
    await askAll("move", moved, "the folder in another parent, outside every checkout", false);
    // A new folder at the old path while the moved one stands, then gone again.
    mkdirSync(place);
    writeFileSync(`${place}/notes.txt`, "two\n");
    await gateway(c, `${c.cell}-move-new-at-old-gw`, place, "a new folder made at the old path while the moved one stands");
    await gateway(c, `${c.cell}-move-moved-again-gw`, moved, "the moved folder once more, behind that");
    rmSync(place, { recursive: true, force: true });
    renameSync(moved, place);
    await gateway(c, `${c.cell}-move-back-gw`, place, "the old place again");
    stop(c, "stop move", place);

    // ---- copy: a second folder with the same files, beside the first ----
    const copy = `${place}-copy`;
    c.steps.push({ step: "copy: the command", at: now(), said: sh(`cp -a "${place}" "${copy}" && echo copied`, c.root) });
    await askAll("copy", copy, "a copy made with cp -a beside the folder");

    // ---- a second path: a link to the folder ----
    const link = `${c.root}/link`;
    symlinkSync(place, link);
    await askAll("link", link, "the folder opened through a symbolic link");

    // ---- the parent opened ----
    await askAll("parent", dirname(place), "the folder's parent opened");

    if (placeArg === "K2") {
        // ---- the parent made a repository: the plain folder now lies inside a checkout ----
        c.steps.push({ step: "parent-init: the command", at: now(), said: sh("git init -q -b main . && echo made", dirname(place)) });
        await askAll("parent-init", place, "the folder itself, behind `git init` in its parent", false);
        rmSync(`${dirname(place)}/.git`, { recursive: true, force: true });
        await gateway(c, `${c.cell}-parent-init-back-gw`, place, "the parent's .git removed again");
        stop(c, "stop parent-init", place);
    }
    if (placeArg !== "K1") {
        // ---- made a repository: `git init`, then the first commit ----
        c.steps.push({ step: "init: the command", at: now(), said: sh("git init -q -b main . && echo made", place) });
        await askAll("init", place, "the folder behind `git init` in it, with no commit");
        c.steps.push({ step: "commit: the command", at: now(), said: sh(`git add -A && ${git} commit -qm first && git rev-list --max-parents=0 HEAD`, place) });
        await askAll("commit", place, "the folder behind its first commit");
    }
    // ---- removed, and a new folder made at its path ----
    rmSync(place, { recursive: true, force: true });
    mkdirSync(place);
    writeFileSync(`${place}/notes.txt`, "three\n");
    await askAll("remade", place, "the folder removed and a new one made at its path");
} catch (error) {
    c.steps.push({ step: "THE ACTS BROKE", at: now(), error: String(error).slice(0, 3000), status: short(daemon(c, "status", c.root), 600) });
    daemon(c, "stop", c.root);
}
c.save();
console.log(`${c.cell} done ${now()}`);
process.exit(0);
