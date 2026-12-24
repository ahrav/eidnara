/**
 * `eidnara-host` binaries of chosen builds as the daemon of an e2e run: a data root of the test's own, a
 * development payload, and the daemons one after another under that root, as the daemon crate's lifecycle tests
 * start the binary. The plugins reach the daemon through the data root's connection file.
 *
 * An outside seat's support file (h109, attack, faults) for the tests of a client of one build at a daemon of
 * another.
 */
import { Database } from "bun:sqlite";
import { spawnSync } from "node:child_process";
import {
    chmodSync,
    existsSync,
    mkdirSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    rmSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import {
    connectionFilePath,
    coordinationDirPath,
} from "@eidnara/opencode/shared/host-lifecycle/paths";
import type { HarnessHost } from "../rust-harness";

const REPO_ROOT = resolve(import.meta.dir, "../../../..");

/** This checkout's `eidnara-host`: `EIDNARA_E2E_OWN_HOST`, or the workspace's debug binary. */
export const OWN_HOST =
    process.env.EIDNARA_E2E_OWN_HOST ?? join(REPO_ROOT, "target/debug/eidnara-host");

/** An `eidnara-host` built from another commit of the default branch: `EIDNARA_E2E_OTHER_HOST`. */
export const OTHER_HOST = process.env.EIDNARA_E2E_OTHER_HOST;

/** Why the tests of two builds cannot run, or `undefined` where both binaries stand. */
export function missingBuilds(): string | undefined {
    if (OTHER_HOST === undefined || !existsSync(OTHER_HOST))
        return "EIDNARA_E2E_OTHER_HOST names no eidnara-host built from another commit";
    if (!existsSync(OWN_HOST)) return `this checkout's eidnara-host is not built at ${OWN_HOST}`;
    return undefined;
}

export class BuiltHost implements HarnessHost {
    readonly connectionFile: string;
    private readonly support = mkdtempSync(join(tmpdir(), "eidnara-built-host-"));
    private readonly payload = join(this.support, "payload");
    private readonly configHome = join(this.support, "config");
    private running: string | undefined;

    /** `dataDir` is the data root, an existing directory of mode 0700 that the caller made. */
    constructor(private readonly dataDir: string) {
        chmodSync(dataDir, 0o700);
        this.connectionFile = connectionFilePath(dataDir);
        mkdirSync(join(this.payload, "bin"), { recursive: true });
        writeFileSync(join(this.payload, "bin/tool"), "#dev-binary-bytes");
        chmodSync(join(this.payload, "bin/tool"), 0o700);
        writeFileSync(join(this.payload, "notices.txt"), "dev notices");
        mkdirSync(join(this.configHome, "eidnara"), { recursive: true });
        writeFileSync(
            join(this.configHome, "eidnara/eidnara.jsonc"),
            JSON.stringify({ memory: { auto_capture: true } }),
        );
    }

    private run(bin: string, args: string[]): { words: string; text: string } {
        const done = spawnSync(bin, args, {
            encoding: "utf8",
            timeout: 120_000,
            env: {
                PATH: process.env.PATH ?? "/usr/bin:/bin",
                XDG_DATA_HOME: this.dataDir,
                XDG_CONFIG_HOME: this.configHome,
                EIDNARA_HOST_TEST_PHASE_CAP_MS: "30000",
                EIDNARA_HOST_TEST_ALLOW_SELF_EXEC: "1",
            },
        });
        let words = "none";
        try {
            const record = JSON.parse(done.stdout) as { state?: string; reason?: string };
            words = `${record.state}/${record.reason}`;
        } catch {}
        return { words, text: `${done.stdout}${done.stderr}`.slice(0, 2000) };
    }

    /** Starts the daemon of `bin` and waits until its kernel store is open. */
    start(bin: string): void {
        const started = this.run(bin, ["start", "--payload-dir", this.payload]);
        if (started.words !== "running/started") throw new Error(`start: ${started.text}`);
        this.running = bin;
        const deadline = Date.now() + 60_000;
        for (;;) {
            const status = this.run(bin, ["search", "status"]).text;
            if (status.includes('"kind":"status"')) return;
            if (Date.now() > deadline) throw new Error(`the kernel store did not open: ${status}`);
            Bun.sleepSync(100);
        }
    }

    /** Stops the daemon that runs, by the command of the build that started it. */
    end(): void {
        if (this.running === undefined) return;
        const stopped = this.run(this.running, ["stop"]);
        this.running = undefined;
        if (stopped.words !== "stopped/stopped") throw new Error(`stop: ${stopped.text}`);
    }

    /** The state and the reason `status` of `bin` reads for the daemon that runs, as `running/healthy`. */
    status(bin: string): string {
        return this.run(bin, ["status"]).words;
    }

    /** How often the daemon's capture queue holds `text` as a user's source of `sessionId`. */
    queued(sessionId: string, text: string): number {
        let count = 0;
        for (const name of readdirSync(this.dataDir, { recursive: true, encoding: "utf8" })) {
            if (!/\.(db|sqlite|sqlite3)$/.test(name)) continue;
            const db = new Database(join(this.dataDir, name), { readonly: true });
            try {
                const table = db
                    .query(
                        "SELECT name FROM sqlite_master WHERE type='table' AND name='memory_capture_jobs'",
                    )
                    .get();
                if (!table) continue;
                const row = db
                    .query<{ n: number }, [string, string]>(
                        "SELECT count(*) AS n FROM memory_capture_jobs WHERE session_id = ? AND role = 'user' AND text = ?",
                    )
                    .get(sessionId, text);
                count += row?.n ?? 0;
            } finally {
                db.close();
            }
        }
        return count;
    }

    hostLog(): string {
        try {
            return readFileSync(
                join(coordinationDirPath(this.dataDir), "eidnara.log"),
                "utf8",
            ).slice(-256 * 1024);
        } catch {
            return "";
        }
    }

    async stop(): Promise<void> {
        try {
            this.end();
        } finally {
            rmSync(this.support, { recursive: true, force: true });
            rmSync(this.dataDir, { recursive: true, force: true });
        }
    }
}
