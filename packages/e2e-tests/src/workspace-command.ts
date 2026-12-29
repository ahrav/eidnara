import { execFile } from "node:child_process";
import { join } from "node:path";
import { promisify } from "node:util";
import { waitFor } from "./harness-primitives";
import { REPO_ROOT } from "./pi-runner/spawn";
import { isExecutableFile } from "./rust-runner/daemon-examples";

const HOST_BIN = join(REPO_ROOT, "target/debug/eidnara-host");
const LIMIT_MS = 60_000;

const run = promisify(execFile);

/**
 * The operator's `eidnara-host workspace` for the project at `directory`, on the running daemon of the data root
 * `dataDir`. Each act returns behind its `done`. A command that was built before is taken as it stands, and one is
 * built only where there is none.
 */
export async function workspaceCommand(dataDir: string, directory: string) {
    if (!isExecutableFile(HOST_BIN)) {
        const args = ["build", "-p", "daemon", "--bin", "eidnara-host", "--locked"];
        await run("cargo", args, { cwd: REPO_ROOT, env: process.env });
    }
    const untilDone = async (act: string, ...key: string[]) => {
        const project = ["--workspace", "any", "--directory", directory];
        const args = ["workspace", act, ...project, ...key, "--operator", "harbour"];
        const options = {
            env: { XDG_DATA_HOME: dataDir },
            timeout: LIMIT_MS,
            killSignal: "SIGKILL",
        } as const;
        let told = "";
        const done = async () => {
            const given = await run(HOST_BIN, args, options).catch((error) => error);
            told = `exit ${given.code ?? given.signal ?? 0}: ${given.stdout}${given.stderr}`;
            const state = given.stdout ? JSON.parse(given.stdout).state : null;
            if (state === "done" && !(given instanceof Error)) return true;
            // The text is replaced at `pending`, and the same command goes on until no file can hold it.
            if (state === "pending") return undefined;
            throw new Error(`workspace ${act} failed: ${told}`);
        };
        await waitFor(`the done of workspace ${act}`, done, LIMIT_MS, () => told);
    };
    return {
        eraseRecord: (key: string) => untilDone("erase-record", "--key", key),
        deleteMemory: () => untilDone("delete-memory"),
    };
}
