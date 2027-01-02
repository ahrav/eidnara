#!/usr/bin/env bun
/**
 * What Pi's own terminal shows a person of memory while she types a decision and then its correction, with the packages
 * as the README's Install block installs them (outside seat h695, lens use, word usability; for the source's statement
 * O5.5). Pi runs at a pseudo terminal of 160 columns and starts the daemon of its install; the reading of the
 * correction for memory is held for a while, as where the provider is slow, and the example host task is started at
 * each moment.
 *
 *     EIDNARA_E2E_UPDATE_TO=<install directory> NIGHT_TASK_BIN=<resumed_task> bun scripts/night-screen.ts
 *
 * It prints, as JSON lines, each line of the screen that names memory or Eidnara, once, with the second of the step at
 * which it was first drawn, and what the task printed. It judges nothing. The model is scripted and stands on the
 * loopback.
 */
import { spawnSync } from "node:child_process";
import { existsSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { captureAnswer } from "../src/bedrock-peer/answers";
import { ensurePiInstall, piClosureEntrypoint } from "../src/bedrock-peer/harness-runtime";
import { CREDENTIALS, isolateProviderEnv, MODEL } from "../src/bedrock-peer/scenario";
import { BedrockPeer } from "../src/bedrock-peer/server";
import { Install, missingPackages, piUser } from "../src/installed-update";

const DECISION = "Name every temporary file with the prefix zq17.";
/** The correction as she types it: the decision with the new value, or with `NIGHT_CORRECTION` her own words. */
const CORRECTION =
    process.env.NIGHT_CORRECTION || "Name every temporary file with the prefix kw83.";
/** A word of the correction by which a record that holds it is told. */
const NEW = process.env.NIGHT_NEW || "kw83";
const SEARCH = "temporary file prefix";
/** A directory for the whole text of the screen at each step, where one is named. */
const out = process.env.NIGHT_SCREEN_DIR;

const say = (step: string, saw: unknown): void => console.log(JSON.stringify({ step, saw }));

async function main(): Promise<number> {
    const release = process.env.EIDNARA_E2E_UPDATE_TO ?? "";
    const taskBin = process.env.NIGHT_TASK_BIN ?? "";
    if (release === "" || missingPackages(release).length > 0 || !existsSync(taskBin))
        throw new Error("EIDNARA_E2E_UPDATE_TO names no install, or NIGHT_TASK_BIN no program");
    const entry = piClosureEntrypoint(ensurePiInstall());
    const restore = isolateProviderEnv();
    for (const name of Object.keys(process.env)) if (/^PI_/.test(name)) delete process.env[name];
    const peer = new BedrockPeer(CREDENTIALS);
    await peer.start();
    peer.says = (caller, { lastUser }) =>
        caller === "memory_capture"
            ? captureAnswer(lastUser, [
                  { category: "PROJECT_RULES", quote: DECISION },
                  { category: "PROJECT_RULES", quote: CORRECTION, replaces: DECISION },
              ])
            : undefined;
    const install = new Install();
    install.replaceWith(release);
    const user = piUser(install, peer, () => entry);
    const home = dirname(dirname(dirname(user.settingsFile)));
    const host = join(install.package("host-linux-x64-gnu"), "payload/bin/eidnara-host");
    let tasks = 0;
    /** What a task that is begun anew now and started again prints, or its last line. */
    const task = (): string => {
        tasks += 1;
        const args = [join(home, `task-${tasks}.json`), user.workdir, SEARCH, host, "gateway"];
        const options = {
            encoding: "utf8" as const,
            timeout: 60_000,
            env: { XDG_DATA_HOME: user.dataDir },
            stdio: ["ignore", "pipe", "pipe"] as ["ignore", "pipe", "pipe"],
        };
        spawnSync(taskBin, args, options);
        const second = spawnSync(taskBin, args, options);
        const own = second.stderr.split("\n").filter((line) => line.startsWith("resumed_task:"));
        return second.stdout.trim() || `status ${second.status}: ${own.at(-1) ?? ""}`;
    };
    const pi = user.atTerminal();
    const seen = new Set<string>();
    let steps = 0;
    /**
     * Watches the screen for `seconds`, or until `isDone`. It says each new piece that names the capture of memory or
     * that Pi shows as a warning, once, with its second, and leaves the whole text of the step in NIGHT_SCREEN_DIR.
     */
    const watch = async (step: string, seconds: number, isDone = () => false): Promise<void> => {
        const began = Date.now();
        steps += 1;
        const look = (): void => {
            const text = pi.text().replaceAll(home, "<home>");
            const pieces = [
                ...text.matchAll(/Memory capture: [^│─\r\n]{0,80}/g),
                ...text.matchAll(/Warning: [^─]{0,700}/g),
                ...text.matchAll(/\*\*Memory:\*\*[^─╰]{0,700}/g),
                ...text.matchAll(/block: User stated: [^│─\r\n]{0,120}/g),
                ...text.matchAll(/\d+ memor(?:y|ies) of /g),
            ];
            for (const [piece] of pieces) {
                const shown = piece.replace(/\s+/g, " ").trim();
                if (seen.has(shown)) continue;
                seen.add(shown);
                say(step, { second: Math.round((Date.now() - began) / 1_000), shown });
            }
            if (out) writeFileSync(join(out, `${steps}.txt`), `${step}\n\n${text}`);
        };
        while (Date.now() - began < seconds * 1_000) {
            look();
            if (isDone()) break;
            await Bun.sleep(500);
        }
        look();
    };
    try {
        await pi.until(MODEL);
        await watch("Pi is open, nothing typed", 5);
        await pi.say(DECISION);
        await watch("the decision is typed", 240, () => task().includes("zq17"));
        say("the task, begun now", task());
        await watch("the decision is stored, 10 s more", 10);
        // The provider gives no answer to the reading of her next message until it is let go.
        const held = Promise.withResolvers<void>();
        peer.holds = ({ caller }) => (caller === "memory_capture" ? held.promise : undefined);
        await pi.say(CORRECTION);
        await watch("the correction is typed, its reading has no answer", 30);
        say("the task, begun now", task());
        await pi.say("/eidnara-status");
        await watch("she asks /eidnara-status", 8);
        // The status is a dialog, which the Escape key closes.
        pi.press("\x1b");
        peer.holds = undefined;
        held.resolve();
        await watch("the reading is answered", 60, () => task().includes(NEW));
        say("the task, begun now", task());
        await pi.say("/eidnara-memory-mark list");
        await watch("she asks /eidnara-memory-mark list", 8);
        pi.press("\x1b");
        const listed = spawnSync(
            "node",
            [join(install.package("cli"), "dist/index.js"), "projects"],
            {
                encoding: "utf8",
                timeout: 60_000,
                env: { PATH: process.env.PATH ?? "", HOME: home, XDG_DATA_HOME: user.dataDir },
            },
        );
        say("eidnara projects", listed.stdout.replaceAll(home, "<home>").trim());
        await watch("the correction is stored, 10 s more", 10);
        await pi.quit();
        return 0;
    } finally {
        await pi.close().catch(() => undefined);
        const stop = spawnSync(
            "node",
            [join(install.package("cli"), "dist/index.js"), "daemon", "stop"],
            {
                encoding: "utf8",
                timeout: 120_000,
                env: { PATH: process.env.PATH ?? "", HOME: home, XDG_DATA_HOME: user.dataDir },
            },
        );
        say("the end: eidnara daemon stop", stop.stdout.split("\n")[0]);
        user.remove();
        install.remove();
        await peer.stop();
        restore();
    }
}

if (import.meta.main) process.exit(await main());
