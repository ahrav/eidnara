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

const COMPACTION_OFF = "set `compaction.enabled` to `false` in eidnara.jsonc";
const OPENCODE = pinnedReleases(harnesses.opencode);
const PI = pinnedReleases(harnesses.pi);

const PINNED_NODE =
    `Pi's launcher run Node.js ${harness_runtimes.node} from nodejs.org ` +
    "(where it finds node on PATH, put that one first)";

/** What there is to install for Pi, which is too long for a notice, by the Node.js that runs the one that is there. */
const PI_BY_HAND = {
    pinned: `Install it with \`npm install -g @earendil-works/pi-coding-agent@${PI.at(-1)}\`, and let ${PINNED_NODE}.`,
    other: `Let ${PINNED_NODE}.`,
    // No order on PATH gives that Pi another one.
    brought:
        "Pi's own installer brought its Node.js, and its Pi runs on that one whatever your PATH says. " +
        `Run \`npm install -g @earendil-works/pi-coding-agent@${PI.at(-1)}\` with Node.js ` +
        `${harness_runtimes.node} from nodejs.org, and put that Pi first on PATH.`,
} as const;

/** `byItself` is what a user sets so that the harness compacts and Eidnara does not. */
const RUNNERS: Readonly<
    Record<HarnessId, { name: string; release: string; install: string; byItself: string }>
> = {
    opencode: {
        name: "OpenCode",
        release: `OpenCode ${anyRelease(OPENCODE)}`,
        install: `Install it with \`npm install -g opencode-ai@${OPENCODE.at(-1)}\``,
        // Setup has turned OpenCode's own compaction off. Doctor turns it on again where Eidnara's is off.
        byItself: `${COMPACTION_OFF} and run \`eidnara doctor --harness opencode --force\``,
    },
    pi: {
        name: "Pi",
        release: `Pi ${anyRelease(PI)} under Node.js ${harness_runtimes.node}`,
        install: "Install what `eidnara doctor --harness pi` names",
        byItself: COMPACTION_OFF,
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
    /**
     * Set where the release is a pinned one, and another Node.js than the pinned one runs it. Pi's own installer can
     * have `brought` that one, and its launcher puts it ahead of PATH.
     */
    readonly otherNode?: true | "brought";
}

/** Why a start brought the daemon no runner though the installation has one, by the reason of its `artifact.harness_copy`. */
const LEFT_OUT: Readonly<Record<string, { gets: string; step: string }>> = {
    harness_copy_unwritable: {
        gets: "This session could not write one.",
        step: "Check that Eidnara's data directory has space and is writable",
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
    const others = jobs.includes(FOLD_HISTORY)
        ? [`Or let ${name} compact by itself: ${byItself}, and start again.`]
        : [];
    if (origin !== "managed-default") {
        const remedy =
            "Your host.connection_file names that daemon: take that setting out, so that " +
            `${name} starts one of its own.`;
        return { cause, remedy, key, end: START_AGAIN, others };
    }
    const reason =
        withheld === undefined
            ? ""
            : ` (${shownPlainText(withheld.reason, MAX_SHOWN_REASON_CHARS)})`;
    const known = LEFT_OUT[leftOut ?? ""];
    const node = withheld?.otherNode === true ? "other" : (withheld?.otherNode ?? "pinned");
    const { gets, step } = known ?? {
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
        others: [
            ...others,
            ...(harness === "pi" && known === undefined ? [PI_BY_HAND[node]] : []),
            START_NOTICE_REMEDY,
        ],
    };
}
