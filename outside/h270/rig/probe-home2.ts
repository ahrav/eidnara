// Seat h270: the same home that is a checkout, with "allow_home_project": true in the user's file.
// bun probe-home2.ts <lane> <port>
// Pi states the decision in ~/work/plain; Pi and OpenCode then ask in another plain folder under the home, ~/other/thing,
// and at the home itself; the gateway's tool mode is mapped to each.
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { personEnv, S, toolMode } from "./lib";
import { ask, DECISION, extractor, has, makeCell, now, open, projectOf, short, sleep, stop, waitFor } from "./common";

const [laneName, port] = process.argv.slice(2) as [string, string];
const c = makeCell("home2", { name: laneName, port: Number(port) }, { kind: "a home that is a checkout, allowed as a project" });
mkdirSync(c.root, { recursive: true });
const home = `${S}/hh`;
c.env = personEnv(c.lane, c.env.XDG_DATA_HOME as string, home);
const config = `${home}/.config/eidnara/eidnara.jsonc`;
const before = readFileSync(config, "utf8");
if (!before.includes("allow_home_project")) writeFileSync(config, before.replace(/\{/, '{\n  "allow_home_project": true,'));
const first = `${home}/work/plain`;
const second = `${home}/other/thing`;
mkdirSync(first, { recursive: true });
mkdirSync(second, { recursive: true });
try {
    const label = `${c.cell}-a0`;
    const session = await open(c, "pi", first, label);
    await session.prompt(DECISION);
    const read = await waitFor(() => extractor(c, label).length > 0, 60_000);
    await sleep(2_000);
    const list = await session.command("/eidnara-memory-mark list");
    const status = await session.command("/eidnara-status");
    c.steps.push({ step: label, surface: "pi", place: first, at: now(), extractorAsked: read, told: [...session.told].slice(0, 3), list: short(list, 500), listHas: has(list), statusProject: projectOf(status) });
    await session.quit();
    await ask(c, "pi", second, `${c.cell}-sibling-h1`, "another plain folder under the home");
    await ask(c, "opencode", second, `${c.cell}-sibling-h2`, "another plain folder under the home");
    for (const directory of [first, second, home]) {
        const bind = { request_id: "launch", versions: [1], workspace: "ws-h270", principal: "me", host_session: "tools-1", sources: ["memory"], operations: ["find", "read"], directory, existing_project: true };
        const launched = await toolMode(c.env, bind, [{ name: "memory_find", arguments: { query: "deploy branch", sources: ["memory"], limit: 8 } }]);
        c.steps.push({ step: `${c.cell}-gw`, surface: "gateway", at: now(), directory, status: launched.status, log: short(launched.log.split("\n")[0] ?? "", 300), answers: short(JSON.stringify(launched.answers), 300) });
    }
    stop(c, "stop", home);
} catch (error) {
    c.steps.push({ step: "THE PROBE BROKE", at: now(), error: String(error).slice(0, 2000) });
    stop(c, "stop", home);
}
c.save();
for (const s of c.steps) {
    const last = (s.requests as Array<Record<string, string>> | undefined)?.at(-1);
    console.log(`${s.at} ${s.step} [${s.surface ?? ""}] ${String(s.place ?? s.directory ?? "").replace(S, "<S>")} | list:${s.listHas ?? ""} block:${last?.blockHas ?? ""} search:${last?.lastToolHas ?? ""} | ${String(s.statusProject ?? "").replaceAll(S, "<S>")} | ${short(String(s.log ?? s.said ?? JSON.stringify(s.told ?? "")).replaceAll(S, "<S>"), 420)}`);
}
process.exit(0);
