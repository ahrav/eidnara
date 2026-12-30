import { execFile } from "node:child_process";
import { join } from "node:path";
import { promisify } from "node:util";
import { waitFor } from "./harness-primitives";
import { REPO_ROOT } from "./pi-runner/spawn";
import { isExecutableFile } from "./rust-runner/daemon-examples";

const TARGET_DIR = join(REPO_ROOT, "target");
const HOST_BIN = join(TARGET_DIR, "debug/eidnara-host");
/** The longest that one act of the operator's command takes, each `pending` of it among that. */
export const OPERATOR_LIMIT_MS = 60_000;

const run = promisify(execFile);

/**
 * The `eidnara-host` of this checkout at `bin`. Cargo builds it anew where a source changed since it was built, as it
 * does the fixture daemon: one that an earlier commit left is refused as of another build where the wire changed
 * since, and runs that commit's code where it did not.
 */
export async function hostBinary(bin = HOST_BIN): Promise<string> {
    const args = ["build", "-p", "daemon", "--bin", "eidnara-host", "--locked"];
    await run("cargo", [...args, "--target-dir", TARGET_DIR], {
        cwd: REPO_ROOT,
        maxBuffer: Number.POSITIVE_INFINITY,
    });
    if (!isExecutableFile(bin)) throw new Error(`cargo left no eidnara-host at ${bin}`);
    return bin;
}

/**
 * The operator's `eidnara-host workspace` for the project at `directory`, on the running daemon of the data root
 * `dataDir`. Each act returns behind its `done`.
 */
export function workspaceCommand(bin: string, dataDir: string, directory: string) {
    const untilDone = async (act: string, ...key: string[]) => {
        // The directory names the project. The workspace and the operator are made up.
        const project = ["--workspace", "any", "--directory", directory];
        const args = ["workspace", act, ...project, ...key, "--operator", "harbour"];
        const deadline = Date.now() + OPERATOR_LIMIT_MS;
        let told = "";
        const done = async () => {
            const given = await run(bin, args, {
                env: { XDG_DATA_HOME: dataDir },
                timeout: Math.max(1, deadline - Date.now()),
                killSignal: "SIGKILL",
            }).catch((error) => error);
            told = `${told.slice(-4_000)}exit ${given.code ?? given.signal ?? 0}: ${given.stdout}${given.stderr}`;
            const state = /"state":"(\w+)"/.exec(given.stdout)?.[1];
            if (state === "done" && !(given instanceof Error)) return true;
            // At `pending` the act has begun and is not finished, and the same command goes on with it.
            if (state === "pending") return undefined;
            throw new Error(`workspace ${act} failed: ${told}`);
        };
        await waitFor(`the done of workspace ${act}`, done, OPERATOR_LIMIT_MS, () => told);
    };
    return {
        eraseRecord: (key: string) => untilDone("erase-record", "--key", key),
        deleteMemory: () => untilDone("delete-memory"),
    };
}
