/**
 * What a person types while their own configuration file says no, followed over the yes that comes later. The plugin of
 * a new process offers the whole session again, and the daemon takes of it only what was said behind the last change of
 * that file. `off-is-not-read-later-pi` and `off-is-not-read-later-opencode` walk it in one harness each.
 */

import { readFileSync, statSync, symlinkSync } from "node:fs";
import { join } from "node:path";
import { waitFor } from "./harness-primitives";
import type { MockProvider } from "./mock-provider/server";
import { awaitStore } from "./pi-runner/rust-fixture";
import { captureJobs } from "./rust-runner/capture-jobs";
import type { HermeticHostStack } from "./rust-runner/hermetic-host";
import { writeUserFile } from "./user-file";

/**
 * The settings of a file that says yes. It names no summarizer, so what is queued waits and keeps its text. The daemon
 * starts over it, the walk waits until its first look at the file is over (`firstLookIsOver`), and the start of the harness
 * writes the no. So that look meets none, and behind `"enabled": false`, where no plugin runs, the time of the file's
 * change alone keeps the first line out.
 */
export const YES = {
    enabled: true,
    memory: {
        enabled: true,
        auto_capture: true,
        auto_promote: true,
        auto_search: { enabled: false },
        git_commit_indexing: { enabled: false },
    },
};

export const FIRST = "Use port 4321 for the staging deploys of this project.";
export const SECOND = "Keep the retries of the export job at three.";
export const THIRD = "Keep the retries of the export job at five, not three.";
const ANSWERS = {
    [FIRST]: "The port is noted.",
    [SECOND]: "The retries are noted.",
    [THIRD]: "Five retries, then.",
};
export type Line = keyof typeof ANSWERS;
const withAnswers = (...lines: Line[]) => lines.flatMap((line) => [line, ANSWERS[line]]).sort();

/** The person's own file as the first line is typed, and what the queue holds once the second one is read. */
export const OWN_FILES = [
    { name: "yes from the start", own: YES, queued: withAnswers(FIRST, SECOND) },
    { name: '"enabled": false', own: { ...YES, enabled: false }, queued: withAnswers(SECOND) },
    {
        name: '"memory": { "auto_capture": false }',
        own: { ...YES, memory: { ...YES.memory, auto_capture: false } },
        queued: withAnswers(SECOND),
    },
];

/**
 * How the person's own file comes to say no while a session is open, and what of the first line is queued behind it. The
 * second line is typed in the process that met the no, once the file says yes again, and the third, which corrects it, in a
 * new process of the session. Both are read, in the order typed: a line that a later one corrects stands ahead of it.
 */
export const OPEN_ROADS = [
    { name: "opened while the file says no", opensOff: true, lines: [SECOND, THIRD] },
    {
        name: "bound anew by a restart of the daemon while the file says no",
        opensOff: false,
        lines: [FIRST, SECOND, THIRD],
    },
];

/** The lines that the person typed, as the queue holds them, in its order. */
export const typedLines = (dataDir: string): string[] =>
    captureJobs(dataDir).flatMap(({ role, text }) => (role === "user" ? [text] : []));

/**
 * Waits until the daemon's stores are open and has it look at the person's file. Its first look is handed to a thread as
 * the memory store opens, ahead of the Kernel store that `awaitStore` waits for. One look runs at a time, so a first one
 * that has begun by then is over once this one is answered. The daemon gives a look two seconds and says `unanswered`
 * behind them, which a loaded host can bring with no fault. So this asks up to three times, as the daemon does for a
 * hand-in of messages (`word_for_a_hand_in` under `HAND_IN_ASKS`, `crates/daemon/src/memory_capture.rs`).
 */
export async function firstLookIsOver(stack: HermeticHostStack, root: string): Promise<void> {
    await awaitStore(stack, root);
    const identity = { project_root: root, harness: "pi", session: "first-look" };
    const question = { method: "session.status", session_id: identity.session, looks: true };
    let status = await stack.contextRequest(identity, question);
    for (let asks = 1; asks < 3 && status.capture === "unanswered"; asks += 1)
        status = await stack.contextRequest(identity, question);
    if (status.capture !== "on") throw new Error(`no look found a yes: ${JSON.stringify(status)}`);
}

/**
 * Lets the harness under `configDir` read the file that the fixture's daemon reads, as one person's own file is one file.
 * It goes ahead of the harness's start, whose runner writes the settings there.
 */
export function shareOwnFile(configDir: string, dataDir: string): void {
    symlinkSync(join(dataDir, "fixture-config", "eidnara"), join(configDir, "eidnara"), "dir");
}

/**
 * Changes `file` to yes where it says no, and answers the settings for the next start of the harness, whose runner then
 * finds the text that it would write. The daemon counts a change of the file until 20 ms behind its stamp, and a second
 * more where the file system keeps whole seconds.
 *
 * The end of a turn has the daemon look at the file once more. A change within a few milliseconds of that look has a stamp
 * that is no later than the no it found, since the kernel's clock for stamps is a coarse one, and the daemon then reads from
 * its next look on. So the change waits until that look is over, as a person's does.
 */
export async function sayYes(file: string): Promise<typeof YES> {
    await Bun.sleep(1_000);
    say(file, YES);
    const isOver = () => (Date.now() > statSync(file).ctimeMs + 1_020 ? true : undefined);
    await waitFor("a time behind the change of the file", isOver, 10_000, () => file);
    return YES;
}

/** Changes `file` to a no to capture. */
export function sayNo(file: string): void {
    say(file, { ...YES, memory: { ...YES.memory, auto_capture: false } });
}

/**
 * Has `file` say no and starts the daemon of `stack` anew under it. The start writes `daemonConfig`, the settings that the
 * stack was made with, over the file that the harness shares, so they say no as well and the file is put back behind it.
 */
export async function restartUnderANo(
    stack: HermeticHostStack,
    daemonConfig: typeof YES,
    file: string,
    root: string,
): Promise<void> {
    sayNo(file);
    const own = readFileSync(file, "utf8");
    daemonConfig.memory.auto_capture = false;
    await stack.restartHost();
    writeUserFile(file, own);
    await awaitStore(stack, root);
}

function say(file: string, { enabled, memory }: typeof YES): void {
    // Each key keeps its place, so a file that says it already stays as it is.
    const settings = JSON.parse(readFileSync(file, "utf8"));
    settings.enabled = enabled;
    settings.memory.auto_capture = memory.auto_capture;
    writeUserFile(file, JSON.stringify(settings, null, 2));
}

/** Has the model answer `line`, which is typed next. */
export function answerTo(mock: MockProvider, line: Line): void {
    const usage = { input_tokens: 100, output_tokens: 10, cache_creation_input_tokens: 0 };
    mock.setDefault({ text: ANSWERS[line], usage });
}

/**
 * The texts in the queue once `line` and its answer stand there. The answer comes in an offer that holds the session in
 * its order, so whatever stands ahead of it was offered, and taken or passed over, by then. OpenCode offers the line by
 * itself ahead of that, so the line alone would tell nothing.
 */
export async function queueBehind(
    line: Line,
    dataDir: string,
    log: () => string,
): Promise<string[]> {
    const queued = () =>
        captureJobs(dataDir)
            .map(({ text }) => text)
            .sort();
    const read = () => {
        const texts = queued();
        return withAnswers(line).every((text) => texts.includes(text)) ? texts : undefined;
    };
    const diagnostics = () => `${JSON.stringify(queued())}\n${log()}`;
    return waitFor(`${line} and its answer in the queue`, read, 60_000, diagnostics);
}
