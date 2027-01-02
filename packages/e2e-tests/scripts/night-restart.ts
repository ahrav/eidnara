#!/usr/bin/env bun
/**
 * The night's task behind a stop of the machine, with the packages as the README's Install block installs them (outside
 * seat h695, lens use, word usability; for the source's statement O5.5). No fixture stands in for the daemon: Pi starts
 * the one of its install, and `eidnara daemon stop` and `eidnara daemon start` of the same install stand in for the
 * machine that went down at night and for a crontab line that starts the daemon ahead of the task.
 *
 *     EIDNARA_E2E_UPDATE_TO=<install directory> NIGHT_TASK_BIN=<resumed_task> bun scripts/night-restart.ts [cron|harness]
 *
 * One person, one project, one data root. Morning: she types a decision in Pi, and the night's task has its first
 * start. The machine goes down: every harness is closed and the daemon is stopped. Night: the task is started again
 * with no daemon running. Then, with `cron`, a line of the timer starts the daemon with `eidnara daemon start`, in an
 * environment that has her home, her data root and her configuration directory and none of her keys, and the task is
 * started again; with `harness` nothing starts the daemon; with `warm` the daemon runs before her first session, as
 * with `cron` behind it. Next morning she opens Pi, types the correction, and the
 * task is started again until it prints the correction or two minutes are over.
 *
 * The project is a folder with no repository, or with `NIGHT_GIT` set a checkout.
 *
 * It prints what each step showed, as JSON lines, and judges nothing. The model is scripted and stands on the loopback.
 */
import { spawn, spawnSync } from "node:child_process";
import { once } from "node:events";
import { existsSync } from "node:fs";
import { dirname, join } from "node:path";
import { captureAnswer } from "../src/bedrock-peer/answers";
import { ensurePiInstall, piClosureEntrypoint } from "../src/bedrock-peer/harness-runtime";
import { CREDENTIALS, isolateProviderEnv } from "../src/bedrock-peer/scenario";
import { BedrockPeer } from "../src/bedrock-peer/server";
import { Install, missingPackages, piUser, type Terminal } from "../src/installed-update";

const DECISION = "Name every temporary file with the prefix zq17.";
const CORRECTION = "Name every temporary file with the prefix kw83.";
const SEARCH = "temporary file prefix";
const GREETING = "Good morning.";

const say = (step: string, saw: unknown): void => console.log(JSON.stringify({ step, saw }));

/** The scripted reader of messages: each of the two rules that a message states, the correction in the decision's place. */
function extraction(prompt: string): string {
    return captureAnswer(prompt, [
        { category: "PROJECT_RULES", quote: DECISION },
        { category: "PROJECT_RULES", quote: CORRECTION, replaces: DECISION },
    ]);
}

async function main(): Promise<number> {
    const release = process.env.EIDNARA_E2E_UPDATE_TO ?? "";
    const taskBin = process.env.NIGHT_TASK_BIN ?? "";
    const way = ["harness", "warm"].find((one) => one === process.argv[2]) ?? "cron";
    if (release === "" || missingPackages(release).length > 0 || !existsSync(taskBin))
        throw new Error("EIDNARA_E2E_UPDATE_TO names no install, or NIGHT_TASK_BIN no program");
    const pi = piClosureEntrypoint(ensurePiInstall());
    const restore = isolateProviderEnv();
    for (const name of Object.keys(process.env)) if (/^PI_/.test(name)) delete process.env[name];
    const peer = new BedrockPeer(CREDENTIALS);
    await peer.start();
    peer.says = (caller, { lastUser }) =>
        caller === "memory_capture" ? extraction(lastUser) : undefined;
    const install = new Install();
    install.replaceWith(release);
    const user = piUser(install, peer, () => pi);
    // With NIGHT_GIT the project is a checkout, and else a folder with no repository.
    if (process.env.NIGHT_GIT)
        spawnSync("git", ["init", "--quiet", user.workdir], {
            env: { PATH: process.env.PATH ?? "" },
        });
    const configDir = dirname(dirname(user.settingsFile));
    const home = dirname(configDir);
    const host = join(install.package("host-linux-x64-gnu"), "payload/bin/eidnara-host");
    /**
     * The environment of a timer's line: her home, her data root and her configuration directory, and none of her keys.
     * The provider's address stands in it, since the scripted model of this run is reached by an address of its own; in
     * her life the provider's own address needs no variable, so the keys are all that a timer's line lacks.
     */
    const timer = {
        PATH: process.env.PATH ?? "",
        HOME: home,
        XDG_CONFIG_HOME: configDir,
        XDG_DATA_HOME: user.dataDir,
        AWS_REGION: CREDENTIALS.region,
        AWS_ENDPOINT_URL_BEDROCK_RUNTIME: peer.h2Url,
    };
    const cli = (...args: string[]): string => {
        const asked = spawnSync("node", [join(install.package("cli"), "dist/index.js"), ...args], {
            encoding: "utf8",
            timeout: 300_000,
            env: timer,
        });
        return `exit ${asked.status}: ${asked.stdout}${asked.stderr}`.replaceAll(home, "<home>");
    };
    const stateFile = join(home, "task.json");
    /** One start of the task, as a timer starts it: its status, its own lines and the text that it printed. */
    const task = async (): Promise<{ status: number | null; said: string[]; printed: string }> => {
        const child = spawn(taskBin, [stateFile, user.workdir, SEARCH, host, "gateway"], {
            env: { XDG_DATA_HOME: user.dataDir },
            stdio: ["ignore", "pipe", "pipe"],
            timeout: 120_000,
            killSignal: "SIGKILL",
        });
        let printed = "";
        let said = "";
        child.stdout.on("data", (chunk: Buffer) => {
            printed += chunk;
        });
        child.stderr.on("data", (chunk: Buffer) => {
            said += chunk;
        });
        const [status] = (await once(child, "close")) as [number | null];
        const own = said.split("\n").filter((line) => line.startsWith("resumed_task:"));
        const causes = [...said.matchAll(/"outcome":"([a-z_]+)"(?:,"cause":"([a-z_]+)")?/g)].map(
            ([, outcome, cause]) => (cause ? `${outcome}/${cause}` : outcome),
        );
        return {
            status,
            said: [
                ...own.map((line) => line.replaceAll(home, "<home>")),
                `gateway: ${causes.join(" ")}`,
            ],
            printed: printed.trim(),
        };
    };
    /** Types `text` and then greets until a start of the task prints `value`, for `ms` at most. Answers with the seconds, or none. */
    const until = async (
        terminal: Terminal,
        value: string,
        ms: number,
    ): Promise<number | undefined> => {
        const began = Date.now();
        for (let turn = 0; Date.now() - began < ms; turn += 1) {
            for (const end = Date.now() + 15_000; Date.now() < end; await Bun.sleep(1_000)) {
                const found = spawnSync(
                    "node",
                    [join(install.package("cli"), "dist/index.js"), "projects", "--json"],
                    {
                        encoding: "utf8",
                        timeout: 60_000,
                        env: timer,
                    },
                );
                if (/"memories":[1-9]/.test(found.stdout) && (await probe(value)))
                    return Math.round((Date.now() - began) / 1000);
            }
            // What was queued ahead of the daemon's first pass is read behind the next turn.
            await terminal.prompt(GREETING);
            say(`turn ${turn + 2} of the session`, "a greeting, since nothing was stored yet");
        }
        return undefined;
    };
    /** Whether the tool mode's Find and Read give a record that holds `value`, asked through one gateway. */
    const probe = async (value: string): Promise<boolean> => {
        const probeFile = join(home, `probe-${Date.now()}.json`);
        const first = spawnSync(taskBin, [probeFile, user.workdir, SEARCH, host, "gateway"], {
            encoding: "utf8",
            timeout: 60_000,
            env: { XDG_DATA_HOME: user.dataDir },
            stdio: ["ignore", "pipe", "pipe"],
        });
        if (first.status !== 0) return false;
        const second = spawnSync(taskBin, [probeFile, user.workdir, SEARCH, host, "gateway"], {
            encoding: "utf8",
            timeout: 60_000,
            env: { XDG_DATA_HOME: user.dataDir },
            stdio: ["ignore", "pipe", "pipe"],
        });
        return second.stdout.includes(value);
    };
    const opened: Terminal[] = [];
    try {
        say("the way of this run", way);
        // With `warm` the daemon runs before her first session, started as the timer starts it.
        if (way === "warm")
            say(
                "before her first session: eidnara daemon start",
                cli("daemon", "start").split("\n")[0],
            );
        // Morning: the decision, in Pi, which starts the daemon of its install.
        const morning = await user.open();
        opened.push(morning);
        await morning.prompt(DECISION);
        const stored = await until(morning, "zq17", 300_000);
        say("morning: the decision typed in Pi; seconds until the tool mode reads it", stored);
        say("morning: what Pi told unasked", morning.told);
        say("morning: eidnara projects, behind her first turn", cli("projects"));
        await morning.prompt(GREETING);
        await Bun.sleep(3_000);
        say("morning: eidnara projects, behind her second turn", cli("projects"));
        say("morning: eidnara daemon status", cli("daemon", "status").split("\n").slice(0, 12));
        await morning.quit();
        say("evening: the task's first start", await task());
        // The machine goes down.
        say("the machine goes down: eidnara daemon stop", cli("daemon", "stop").split("\n")[0]);
        say("night: the task started again, no daemon", await task());
        if (way === "cron") {
            say(
                "night: the timer's line `eidnara daemon start`",
                cli("daemon", "start").split("\n").slice(0, 6),
            );
            say("night: eidnara daemon status", cli("daemon", "status").split("\n").slice(0, 12));
            say("night: the task started again", await task());
        }
        // Next morning.
        const next = await user.open();
        opened.push(next);
        await next.prompt(CORRECTION);
        await Bun.sleep(3_000);
        say("next morning: eidnara projects, behind the correction's turn", cli("projects"));
        const corrected = await until(next, "kw83", 120_000);
        say(
            "next morning: the correction typed in Pi; seconds until the tool mode reads it",
            corrected,
        );
        say("next morning: what Pi told unasked", next.told);
        say("next morning: eidnara projects", cli("projects"));
        say(
            "next morning: eidnara daemon status",
            cli("daemon", "status").split("\n").slice(0, 12),
        );
        say("next night: the task started again", await task());
        await next.quit();
        if (corrected === undefined) {
            // The steps that the README gives behind a changed key: every harness closed, the daemon stopped, the harness opened.
            say("she closes Pi and runs eidnara daemon stop", cli("daemon", "stop").split("\n")[0]);
            // She goes on with the session in which she typed the correction.
            const again = await user.open(next.session);
            opened.push(again);
            await again.prompt(GREETING);
            const late = await until(again, "kw83", 180_000);
            say(
                "Pi opened again, which starts the daemon; seconds until the tool mode reads the correction",
                late,
            );
            say("what Pi told unasked", again.told);
            say("the task started again", await task());
            await again.quit();
        }
        return 0;
    } finally {
        for (const terminal of opened) await terminal.close().catch(() => undefined);
        say("the end: eidnara daemon stop", cli("daemon", "stop").split("\n")[0]);
        user.remove();
        install.remove();
        await peer.stop();
        restore();
    }
}

if (import.meta.main) process.exit(await main());
