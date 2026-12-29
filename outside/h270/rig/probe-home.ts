// Seat h270: a plain folder under a home directory that is itself a checkout (dotfiles kept in git at ~).
// bun probe-home.ts <lane> <port>
// The person's home is a copy of the walk's home with `git init` and one commit in it; the plain folder is ~/work/plain.
// Pi states the decision there and is asked; OpenCode is asked; the gateway's tool mode is mapped to the folder.
import { cpSync, existsSync, mkdirSync, writeFileSync } from "node:fs";
import { personEnv, S, toolMode } from "./lib";
import { DECISION, doctor, extractor, has, makeCell, now, open, projectOf, QUESTION, run, sent, short, sleep, stop, waitFor } from "./common";

const [laneName, port] = process.argv.slice(2) as [string, string];
const c = makeCell("home", { name: laneName, port: Number(port) }, { kind: "a home that is a checkout" });
mkdirSync(c.root, { recursive: true });
const home = `${S}/hh`;
if (!existsSync(home)) {
    mkdirSync(home, { recursive: true });
    for (const part of [".pi", ".config", ".cache", ".bun", ".local"]) cpSync(`${S}/h/${part}`, `${home}/${part}`, { recursive: true });
    writeFileSync(`${home}/README.md`, "# dotfiles\n");
}
c.env = personEnv(c.lane, c.env.XDG_DATA_HOME as string, home);
run("bash", ["-c", "rm -rf .pi/agent/sessions; [ -d .git ] || (git init -q -b main . && git add README.md && git -c user.name=h270 -c user.email=h270@example.invalid commit -qm dotfiles)"], c.env, home);
const place = `${home}/work/plain`;
mkdirSync(place, { recursive: true });
writeFileSync(`${place}/notes.txt`, "one\n");
c.out.dir = place;
try {
    for (const harness of ["pi", "opencode"] as const) {
        const label = `${c.cell}-${harness}`;
        const session = await open(c, harness, place, label);
        const said = await session.prompt(DECISION).catch((e) => `FAILED: ${e}`);
        const read = await waitFor(() => extractor(c, label).length > 0, 25_000);
        await sleep(2_000);
        const answer = await session.prompt(QUESTION).catch((e) => `FAILED: ${e}`);
        const status = await session.command("/eidnara-status").catch((e) => `FAILED: ${e}`);
        const list = await session.command("/eidnara-memory-mark list").catch((e) => `FAILED: ${e}`);
        c.steps.push({ step: label, surface: harness, place, at: now(), typed: DECISION, said, extractorAsked: read, answer: short(answer, 900), requests: sent(c, label), told: [...session.told], statusProject: projectOf(status), status: short(status, 2600), list: short(list, 1200), listHas: has(list), doctor: doctor(c, harness, place) });
        await session.quit();
        c.save();
    }
    const bind = { request_id: "launch", versions: [1], workspace: "ws-h270", principal: "me", host_session: "tools-1", sources: ["memory"], operations: ["find", "read"], directory: place, existing_project: true };
    const launched = await toolMode(c.env, bind, [{ name: "memory_find", arguments: { query: "deploy branch", sources: ["memory"], limit: 8 } }]);
    c.steps.push({ step: `${c.cell}-gw`, surface: "gateway", at: now(), directory: place, status: launched.status, log: short(launched.log, 900), answers: short(JSON.stringify(launched.answers), 900) });
    stop(c, "stop", place);
} catch (error) {
    c.steps.push({ step: "THE PROBE BROKE", at: now(), error: String(error).slice(0, 2000) });
    stop(c, "stop", home);
}
c.save();
for (const s of c.steps) console.log(JSON.stringify(s).replaceAll(S, "<S>").slice(0, 3800));
process.exit(0);
