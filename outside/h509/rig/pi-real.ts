// One Pi session in the native house behind a real model (seat h509, after h460's): bun pi-real.ts <cell> <place> <line>
// The model is H509_PI_MODEL on Amazon Bedrock through the worker's own profile (the profile's file is named, never
// read by the seat). The session joins the daemon of the data root, whose own model calls (capture) go to the seat's
// scripted extractor, as the seeding left it. Prints what the person was told and each call of Eidnara's tools.
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { now, PiSession, S, sleep } from "./lib";

const [cell, place, line] = process.argv.slice(2) as [string, string, string];
const keep = Object.fromEntries(["AWS_PROFILE", "AWS_REGION", "AWS_MAX_ATTEMPTS", "AWS_BEDROCK_FORCE_HTTP1"].filter((k) => process.env[k] !== undefined).map((k) => [k, process.env[k] as string]));
const env: Record<string, string> = {
    ...keep,
    AWS_CONFIG_FILE: "/home/tsw/.aws/config",
    HOME: `${S}/h`,
    PATH: `/opt/node/line-24/bin:${S}/i/node_modules/.bin:${S}/h/g/bin:/usr/local/bin:/usr/bin:/bin`,
    TERM: "xterm-256color",
    LANG: "C.UTF-8",
    TMPDIR: `${S}/t`,
    XDG_DATA_HOME: `${S}/d/real`,
};
mkdirSync(`${S}/out/native`, { recursive: true });
const record = `${S}/out/native/${cell}.jsonl`;
const pi = await PiSession.open(place, env, record);
await sleep(1500);
const opened = [...pi.told];
const answer = await pi.prompt(line, 200_000);
await sleep(1000);
await pi.quit();
const events = readFileSync(record, "utf8").split("\n").filter(Boolean).map((l) => JSON.parse(l).event).filter(Boolean);
const calls = events.filter((e) => e.type === "tool_execution_end").map((e) => ({ tool: e.toolName, isError: e.isError, said: JSON.stringify(e.result).slice(0, 700) }));
const starts = events.filter((e) => e.type === "tool_execution_start").map((e) => ({ tool: e.toolName, args: JSON.stringify(e.args ?? e.input ?? {}).slice(0, 500) }));
writeFileSync(`${S}/out/native/${cell}.summary.json`, JSON.stringify({ at: now(), cell, model: process.env.H509_PI_MODEL, typed: line, opened, told: answer, starts, calls, toldUnasked: pi.told.slice(opened.length), stderrTail: pi.stderr.slice(-600) }));
console.log(JSON.stringify({ cell, calls: calls.map((c) => `${c.tool}${c.isError ? "!" : ""}`), told: answer.slice(0, 300) }));
process.exit(0);
