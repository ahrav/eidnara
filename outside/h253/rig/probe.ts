// Seat h253: processes of one person behind way 1 and then behind way 2, by /proc/<pid>/environ (the first probe in takeout.ts looked for the
// name eidnara-host, which the daemon does not carry, and so read 0 in every case). bun probe.ts <person>
import { readFileSync, writeFileSync } from "node:fs";
import { homeOf, now, OcSession, personEnv, PiSession, run, S, setCell, sleep } from "./lib";
const person = process.argv[2] as string;
const pi = person.startsWith("p");
const env = personEnv(person); const home = homeOf(person); const repo = `${home}/work/shop`;
const steps: Array<Record<string, unknown>> = [];
const note = (step: string, more: Record<string, unknown>): void => { steps.push({ step, at: now(), ...more }); writeFileSync(`${S}/out/probe-${person}.json`, JSON.stringify({ person, steps }, null, 1)); };
const probe = (step: string): void => {
    const line = `for d in /proc/[0-9]*; do if tr '\\0' '\\n' < $d/environ 2>/dev/null | grep -qx "HOME=$HOME"; then c=$(cat $d/comm); [ "$c" = bash ] && continue; [ "$c" = tr ] && continue; [ "$c" = grep ] && continue; p=\${d#/proc/}; echo "pid $p name '$c' ppid $(ps -o ppid= -p $p | tr -d ' ') started $(ps -o lstart= -p $p) rss $(ps -o rss= -p $p | tr -d ' ') kB args $(tr '\\0' ' ' < $d/cmdline | cut -c1-60)"; fi; done; echo "sockets: $(find $HOME/.local/share -type s 2>/dev/null | wc -l)"`;
    note(step, { found: run("bash", ["-c", line], env, home, 60_000).out.split("\n").filter(Boolean) });
};
const sh = (step: string, line: string): void => { const d = run("bash", ["-c", line], env, home, 200_000); note(step, { typed: line, exit: d.status, said: d.out.slice(0, 600) }); };
const visit = async (label: string): Promise<void> => { setCell(person, label); const s = pi ? await PiSession.open(repo, env, `${S}/out/rec/${person}/${label}.jsonl`) : await OcSession.open(repo, env, `${S}/out/rec/${person}/${label}.jsonl`); const a = await s.prompt("Hello from the harness alone."); await s.quit(); note(label, { answered: a.slice(0, 80), told: s.told }); };
probe("Eidnara on, no harness open");
if (pi) sh("way 1: pi remove", `pi remove "$HOME/eidnara-install/node_modules/@eidnara/pi"`);
else { for (const n of ["opencode.json", "tui.jsonc"]) { const f = `${home}/.config/opencode/${n}`; const j = JSON.parse(readFileSync(f, "utf8")) as { plugin?: string[] }; j.plugin = (j.plugin ?? []).filter((x) => !x.includes("@eidnara/opencode")); if (!j.plugin.length) delete j.plugin; writeFileSync(f, JSON.stringify(j, null, 2)); } note("way 1: the entries deleted", {}); }
await visit("probe-1"); await sleep(3000); probe("behind way 1 and a session without the plugin");
sh("way 2: eidnara daemon stop", "eidnara daemon stop | head -n 1; eidnara daemon status | head -n 1");
sh("way 2: the install directory deleted", `rm -rf "$HOME/eidnara-install"; echo removed`);
await visit("probe-2"); await sleep(3000); probe("behind way 2 and a session without the plugin");
console.log(`PROBE-DONE ${person}`); process.exit(0);
