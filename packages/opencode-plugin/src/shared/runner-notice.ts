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

/** The way out where no order on PATH gives Pi the pinned Node.js. */
const NODE_OF_THE_INSTALLER =
    "Pi's own installer brought its Node.js, and its Pi runs on that one whatever your PATH says. " +
    `Run \`npm install -g @earendil-works/pi-coding-agent@${PI.at(-1)}\` with Node.js ` +
    `${harness_runtimes.node} from nodejs.org, and put that Pi first on PATH`;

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
        install:
            `Install it with \`npm install -g @earendil-works/pi-coding-agent@${PI.at(-1)}\`, ` +
            `and let ${PINNED_NODE}`,
        byItself: COMPACTION_OFF,
    },
};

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
        gets: ", and this session could not write one",
        step: "Check that Eidnara's data directory has free space and that you can write to it",
    },
    harness_credentials_differ: {
        gets:
            " and gets none from this session, which does not show the credentials that the daemon was " +
            "started with",
        step: "Set the same credentials in the environment of this session",
    },
    harness_inputs_differ: {
        gets: " and gets none from this installation, which is another build of Eidnara than the daemon's",
        step: "Close every harness and run `eidnara daemon stop`",
    },
};

/**
 * What a session is told whose daemon has no runner for its harness, and so cannot do `jobs`. Each start offers the
 * daemon this installation or the digest of a copy that it can have, so a daemon without a runner gets none from here.
 * `leftOut` is the reason that the start gave, and `withheld` that of the plugin, where they have one. A daemon that the
 * user's connection file names gets no start.
 */
export function runnerNotice(
    harness: HarnessId,
    jobs: readonly string[],
    { withheld, leftOut }: { withheld?: Withheld | undefined; leftOut?: string | undefined },
    origin: ConnectionOrigin,
): { cause: string; remedy: string } {
    const { name, release, install, byItself } = RUNNERS[harness];
    const alone = `Eidnara's daemon makes its model calls for ${name} with ${release} alone`;
    const lost = `so it cannot ${jobs.join(" or ")} for this session.`;
    const or = jobs.includes(FOLD_HISTORY) ? `, or let ${name} compact by itself: ${byItself}` : "";
    if (origin !== "managed-default") {
        return {
            cause: `${alone} and has no copy to run, ${lost}`,
            remedy:
                "Your host.connection_file names that daemon: take the key out, so that " +
                `${name} starts one of its own${or}. Then start again.`,
        };
    }
    const why =
        withheld === undefined
            ? ""
            : ` (${shownPlainText(withheld.reason, MAX_SHOWN_REASON_CHARS)})`;
    const node = withheld?.otherNode === "brought" ? NODE_OF_THE_INSTALLER : `Let ${PINNED_NODE}`;
    const { gets, step } = LEFT_OUT[leftOut ?? ""] ?? {
        gets: ` and gets none from this installation${why}`,
        step: withheld?.otherNode ? node : install,
    };
    return {
        cause: `${alone}. It has no copy to run${gets}, ${lost}`,
        remedy: `${step}${or}. Then start again. ${START_NOTICE_REMEDY}`,
    };
}
