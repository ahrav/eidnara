/**
 * How a Pi session learns that another Pi session's agent started it.
 *
 * A Pi that carries Eidnara writes its process id into one variable of its own environment, and every process it starts
 * inherits the variable: a subagent that an extension runs as a `pi` of its own, and a `pi` that the agent's `bash`
 * starts. A Pi that finds another id than its own there was started inside one. It leaves the variable as it is, so its
 * own children find the first Pi's id and know the same of themselves.
 */
export const EIDNARA_PI_PARENT_ENV = "EIDNARA_PI_PARENT";

type Environment = Record<string, string | undefined>;

/** Writes this process's id for the processes it starts, unless a Pi above it has written its own. */
export function markStartedProcesses(
    env: Environment = process.env,
    pid: number = process.pid,
): void {
    env[EIDNARA_PI_PARENT_ENV] ??= String(pid);
}

/** Whether a Pi that carries Eidnara started this process, itself or through a child of its own. */
export function startedInsidePi(
    env: Environment = process.env,
    pid: number = process.pid,
): boolean {
    const parent = env[EIDNARA_PI_PARENT_ENV];
    return parent !== undefined && /^[0-9]+$/.test(parent) && parent !== String(pid);
}
