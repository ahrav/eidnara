import productionInputs from "../../../../release/production-inputs.lock.json";
import { shownPlainText } from "../config/schema/eidnara";
import type { HarnessId } from "./harness";
import { anyRelease } from "./harness-closure-fit";
import type { ConnectionOrigin } from "./host-lifecycle/ownership";
import { START_NOTICE_REMEDY } from "./host-lifecycle/start-notice";

const { harnesses, harness_runtimes } = productionInputs;

interface Pinned {
    readonly version: string;
    readonly also_qualified?: readonly { readonly version: string }[];
}

/**
 * The releases of a harness that the daemon makes model calls with, from a copy of its own. The newest is the last: the
 * lock begins with the release that CI runs, whatever its age.
 */
export function pinnedReleases({ version, also_qualified = [] }: Pinned): readonly string[] {
    return [version, ...also_qualified.map((also) => also.version)].sort((a, b) =>
        a.localeCompare(b, "en", { numeric: true }),
    );
}

const OPENCODE = pinnedReleases(harnesses.opencode);
const PI = pinnedReleases(harnesses.pi);

/** `byItself` says who compacts while the daemon has no copy: Pi does, and OpenCode once the user has it do so. */
export const RUNNERS: Readonly<
    Record<HarnessId, { name: string; release: string; install: string; byItself: string }>
> = {
    opencode: {
        name: "OpenCode",
        release: `OpenCode ${anyRelease(OPENCODE)}`,
        install: `Install it with \`npm install -g opencode-ai@${OPENCODE.at(-1)}\``,
        // Setup has turned OpenCode's own compaction off. Doctor turns it on again where Eidnara's is off.
        byItself:
            "Or let OpenCode compact by itself: set `compaction.enabled` to `false` in eidnara.jsonc and run " +
            "`eidnara doctor --harness opencode --force`, and start again.",
    },
    pi: {
        name: "Pi",
        release: `Pi ${anyRelease(PI)} under Node.js ${harness_runtimes.node}`,
        install: "Run `eidnara setup --harness pi`, which can fetch both",
        byItself:
            "Until then Pi compacts by itself unless you turned that off in its own settings.",
    },
};

/** What ends the daemon that Eidnara started, and begins another one. */
export const STOP_DAEMON = "Close every harness, run `eidnara daemon stop`, and start again.";
const START_AGAIN = "Then start again.";
const STOP_FIRST = "Close every harness and run `eidnara daemon stop`";
/** Steps that say nothing more beside {@link STOP_DAEMON}. */
export const STOP_DAEMON_SAYS: readonly string[] = [START_AGAIN, `${STOP_FIRST}.`];

/** The job of the daemon that a harness can do by itself. */
export const FOLD_HISTORY = "fold history";

const MAX_SHOWN_REASON_CHARS = 200;

/** Why an installation has no files of a pinned release to bring. */
export interface Withheld {
    readonly reason: string;
}

/** Why a start brought the daemon no runner though the installation has one, by the reason of its `artifact.harness_copy`. */
const LEFT_OUT: Readonly<Record<string, { gets: string; step: string }>> = {
    harness_copy_unwritable: {
        gets: "This session could not write one.",
        step: "Check space and permissions of Eidnara's data directory",
    },
    harness_credentials_differ: {
        gets: "This session brings none, since it does not show the credentials that the daemon was started with.",
        step: "Set the same credentials in the environment of this session",
    },
    harness_inputs_differ: {
        gets: "This installation brings none, since it is another build of Eidnara than the daemon's.",
        step: STOP_FIRST,
    },
};

/**
 * What a session is told whose daemon has no runner for its harness, and so cannot do `jobs`. Each start offers the
 * daemon this installation or the digest of a copy that it can have, so a daemon without a runner gets none from here.
 * `leftOut` is the reason that the start gave, and `withheld` that of the plugin, where they have one. A daemon that the
 * user's connection file names gets no start. `why` and `others` can be left out where the text is too long. `key` says
 * what the calls lack beside the copy, so that a user mends both ahead of one start.
 */
export function runnerNotice(
    harness: HarnessId,
    jobs: readonly string[],
    {
        withheld,
        leftOut,
        key,
    }: { withheld?: Withheld | undefined; leftOut?: string | undefined; key?: string | undefined },
    origin: ConnectionOrigin,
): {
    cause: string;
    why?: string;
    remedy: string;
    key?: string | undefined;
    end: string;
    others: string[];
} {
    const { name, release, install, byItself } = RUNNERS[harness];
    const cause =
        `For its model calls, Eidnara's daemon runs ${release} alone and has no copy, ` +
        `so it cannot ${jobs.join(" or ")} for this session.`;
    const others = jobs.includes(FOLD_HISTORY) ? [byItself] : [];
    if (origin !== "managed-default") {
        const remedy = `Take \`host.connection_file\` out of your settings, so that ${name} starts its own daemon.`;
        return { cause, remedy, key, end: START_AGAIN, others };
    }
    const reason =
        withheld === undefined
            ? ""
            : ` (${shownPlainText(withheld.reason, MAX_SHOWN_REASON_CHARS)})`;
    const { gets, step } = LEFT_OUT[leftOut ?? ""] ?? {
        gets: `This installation brings none${reason}.`,
        step: install,
    };
    return {
        cause,
        why: gets,
        remedy: `${step}.`,
        key,
        // The step of `harness_inputs_differ` stops the daemon already, and a new copy alone needs no stop.
        end: key === undefined || leftOut === "harness_inputs_differ" ? START_AGAIN : STOP_DAEMON,
        others: [...others, START_NOTICE_REMEDY],
    };
}
