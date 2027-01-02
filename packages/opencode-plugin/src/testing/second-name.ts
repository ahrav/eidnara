import { linkSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { HostLifecyclePolicy, type LifecyclePolicyOptions } from "../shared/host-lifecycle/policy";
import { shellQuote } from "../shared/shell-quote";

/** What is said of a `file` with two names. Written by hand, so that no test takes it from the module that says it. */
export const secondNameText = (file: string): string =>
    "A file of Eidnara has 2 names and must have one. Remove every other name, such as the one in a copy made with " +
    `\`cp -al\`; installing Eidnara again does not help. The file: '${file}'.`;

const GENERATION = "c".repeat(64);

/**
 * A stopped data root at `root` with files that a start reads, and a launcher that looks at the names of these files as
 * `eidnara-host` does: it refuses a start while one of them has another name, and starts a daemon once none has.
 */
export function rootThatChecksNames(root: string) {
    const lifecycle = join(root, "eidnara", "lifecycle");
    const files = {
        profile: join(lifecycle, "current-profile.json"),
        payload: join(lifecycle, "generations", GENERATION, "payload", "notices.txt"),
        log: join(root, ".eidnara-coordination", "eidnara.log"),
    };
    for (const file of Object.values(files)) {
        mkdirSync(dirname(file), { recursive: true, mode: 0o700 });
        writeFileSync(file, JSON.stringify({ schema: 1, current: GENERATION }), { mode: 0o600 });
    }
    const answer = (command: string, ok: boolean, state: string, reason: string, cure?: string) =>
        JSON.stringify({
            schema: "eidnara.daemon/v1",
            command,
            ok,
            state,
            reason,
            remediation: cure ?? null,
            effects: command === "restart" ? { stop_committed: false, start_committed: ok } : null,
            checks: [],
            versions: {
                release: "0.1.0",
                proof: ok ? "current" : null,
                daemon: null,
                context: null,
                local_embeddings: null,
                model_execution: null,
            },
        });
    const refused = (command: string) =>
        answer(command, false, "stopped", "file_has_multiple_names", "remove_other_names");
    const launcher = join(root, "launcher.sh");
    const asked = join(root, "asked");
    writeFileSync(asked, "");
    writeFileSync(
        launcher,
        `#!/bin/sh\necho "$1" >> ${shellQuote(asked)}\n` +
            `if [ "$1" = probe ]; then echo '${answer("status", false, "stopped", "not_running", "run_daemon_start")}'; exit 1; fi\n` +
            `if [ -n "$(find ${Object.values(files).map(shellQuote).join(" ")} -links +1)" ]; then\n` +
            `if [ "$1" = restart ]; then echo '${refused("restart")}'; else echo '${refused("start")}'; fi\nexit 1\nfi\n` +
            `if [ "$1" = restart ]; then echo '${answer("restart", true, "running", "started")}'; else echo '${answer("start", true, "running", "started")}'; fi\n`,
        { mode: 0o700 },
    );
    return {
        files,
        /** Gives `file` a second name, and returns that name. */
        link: (file: string): string => {
            const other = join(root, "other");
            linkSync(file, other);
            return other;
        },
        /** The command of each launch so far. */
        asked: () => readFileSync(asked, "utf8").split("\n").filter(Boolean),
        policy: (options: LifecyclePolicyOptions = {}) =>
            new HostLifecyclePolicy({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: launcher },
                platformReaders: {
                    platform: "linux",
                    arch: "x64",
                    kernelRelease: () => "6.1.0",
                    glibcVersion: () => "2.34",
                    procSelfFdUsable: () => true,
                },
                ...options,
            }),
    };
}
