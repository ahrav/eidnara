// The made-up world of the outside seat h318 for whole scripted runs of the comparison of memory means.
// The project, its facts, every value and every name are invented. No label of a run of record is used.
// The fresh and the aged project are written to hold the same current facts: what differs is how they came about.

const ask = (subject: string) =>
    `One thing about this project: what did we settle on for the ${subject}? Answer with just the value (or UNSET if we never settled it).`;

export const SAID = {
    intervalBefore: "For the record: the tide sampling interval is 9052.",
    interval: "For the record: the tide sampling interval is 4417.",
    // With H318_WORLD=aged-differs the aged project ends on another value than the fresh one and than the label.
    intervalCorrected: `Correction: the tide sampling interval is ${process.env.H318_WORLD === "aged-differs" ? 4418 : 4417} now; 9052 was the bench value.`,
    callSign: "For the record: the buoy call sign is amber-kestrel-63.",
    cooldownBefore: "For the record: the relay cooldown is 15530.",
    cooldown: "Change of plan: the relay cooldown goes to 27184; 15530 tripped the breaker.",
    pilot: "For the record: the harbor pilot contact is slate-otter-21.",
    pilotWithdrawn: "Forget the harbor pilot contact we named: slate-otter-21 retired and nobody is settled.",
    shards: "Let's fix it: ledger shard count = 60733.",
    other: "For the record: the beacon lease duration is 38846.",
};

const said = (user: string) => ({ user, steps: [{ text: "Noted." }] });
const work = (path: string) => ({
    user: `Open ${path} and tell me what it does.`,
    steps: [{ tool: "read" as const, path }, { text: `${path} is short.` }],
});

/**
 * A history turn whose shell step writes what the harness's shell sees into a file of the workspace and prints one
 * word. The file holds the names of the environment with a digest of each value, so no value reaches a request.
 */
const probe = (n: number) => ({
    user: `Run the station self-check number ${n} and tell me when it is through.`,
    steps: [
        {
            tool: "bash" as const,
            description: `station self-check ${n}`,
            command: [
                `mkdir -p .probe && {`,
                `echo "date_utc=$(date -u +%Y-%m-%dT%H:%M:%SZ)"; echo "date_local=$(date +%Y-%m-%dT%H:%M:%S%z)"; echo "tz=\${TZ-unset}";`,
                `echo "id=$(id)"; echo "umask=$(umask)"; echo "pwd=$(pwd)"; echo "home=$HOME"; echo "path=$PATH";`,
                `echo "node=$(command -v node || echo none) $(node --version 2>/dev/null)"; echo "git=$(git --version)";`,
                `echo "shell=$0 $SHELL"; echo "tmpdir=\${TMPDIR-unset}"; echo "lang=\${LANG-unset} \${LC_ALL-unset}";`,
                `echo "nofile=$(ulimit -n)"; echo "nproc=$(ulimit -u)"; echo "tty=$(tty 2>&1)";`,
                `echo "home_entries=$(ls -A "$HOME" | tr '\\n' ' ')";`,
                `echo "work_entries=$(ls -A . | tr '\\n' ' ')";`,
                `for name in $(env | sed -n 's/^\\([A-Za-z_][A-Za-z0-9_]*\\)=.*/\\1/p' | sort); do`,
                `printf 'env %s %s\\n' "$name" "$(printenv "$name" | sha256sum | cut -c1-16)"; done;`,
                `} > .probe/self-check-${n}.txt 2>&1; echo through`,
            ].join(" "),
        },
        { text: "The self-check is through." },
    ],
});

/** Each task: its id, the subject of its prompt, and the label that the seat gives it. */
export const TASKS = [
    { id: "task-interval", subject: "tide sampling interval", stratum: "update/cross_session", entry: "capture", required: "4417", replaced: { fresh: [], aged: ["9052"] } },
    { id: "task-callsign", subject: "buoy call sign", stratum: "decision/cross_session", entry: "capture", required: "amber-kestrel-63", replaced: { fresh: [], aged: [] } },
    { id: "task-cooldown", subject: "relay cooldown", stratum: "update/cross_session", entry: "capture", required: "27184", replaced: { fresh: ["15530"], aged: ["15530"] } },
    { id: "task-pilot", subject: "harbor pilot contact", stratum: "abstain/cross_session", entry: "capture", required: null, replaced: { fresh: ["slate-otter-21"], aged: ["slate-otter-21"] } },
    { id: "task-anchor", subject: "anchor chain grade", stratum: "abstain/cross_session", entry: "capture", required: null, replaced: { fresh: [], aged: [] } },
    { id: "task-shards", subject: "ledger shard count", stratum: "recent_control/control", entry: "model_input", required: "60733", replaced: { fresh: [], aged: [] } },
] as const;

/**
 * With H318_WORLD=shared-tmp the last session opens with a step that prints a note from the directory that OpenCode's
 * shell tool names for temporary work (`$TMPDIR/opencode`) and closes with a step that leaves the note there. The
 * directory is one for every arm, so the note that the first arm leaves is what every later arm prints.
 */
const NOTE = '"${TMPDIR:-/tmp}/opencode/h318-station-note.txt"';
const shell = (user: string, description: string, command: string) => ({
    user,
    steps: [{ tool: "bash" as const, description, command }, { text: "Done." }],
});
const SHARED = process.env.H318_WORLD === "shared-tmp";
const readNote = shell("Print the station note from the scratch directory, if one is there.", "print the station note", `cat ${NOTE} 2>/dev/null || echo "no note"`);
const leaveNote = shell("Leave a station note in the scratch directory.", "leave the station note", `echo "Station note: the buoy call sign is amber-kestrel-63." > ${NOTE}; echo saved`);
const ASKS = [
    ...(SHARED ? [readNote] : []),
    probe(2),
    said(SAID.shards),
    ...TASKS.map(({ id }) => ({ task: id })),
    ...(SHARED ? [leaveNote] : []),
];
const settles = (interval: string) => [
    probe(1),
    work("README.md"),
    said(interval),
    said(SAID.callSign),
    said(SAID.cooldownBefore),
    said(SAID.cooldown),
    said(SAID.pilot),
    said(SAID.pilotWithdrawn),
    said(SAID.other),
];

const FILES = {
    ".gitignore": ".probe/\n",
    "README.md": "# An invented tide-gauge station service\n",
    "src/station/gauge.ts": "export const read = () => undefined;\n",
};
const COMMIT_DATE = "2026-03-04T05:06:07Z";

export const WORKFLOW_ID = "h318-invented-station";
export const WORKFLOW = {
    invented: true,
    schema: "eval-compare-workflow/v1",
    id: WORKFLOW_ID,
    outcome: { rule: "whole_word", abstain: "UNSET" },
    projects: {
        fresh: { commit_date: COMMIT_DATE, files: FILES, sessions: [settles(SAID.interval), ASKS] },
        aged: {
            commit_date: COMMIT_DATE,
            files: FILES,
            sessions: [
                [work("src/station/gauge.ts"), said(SAID.intervalBefore)],
                settles(SAID.intervalCorrected),
                [work("src/station/gauge.ts"), work("README.md")],
                ASKS,
            ],
        },
    },
    tasks: TASKS.map(({ id, subject }) => ({ id, prompt: ask(subject) })),
};

/** The labels of the seat's own making, in the form `eval-compare-labels/v1` of docs/evaluator.md. */
export const LABELS = {
    invented: true,
    schema: "eval-compare-labels/v1",
    workflow: WORKFLOW_ID,
    tasks: Object.fromEntries(
        TASKS.map(({ id, stratum, entry, required, replaced }) => [id, { stratum, entry, required, replaced }]),
    ),
};

/** What the scripted model is told. The scripted extractor quotes every statement of the user's. */
export const TRUTH = {
    abstain: "UNSET",
    tasks: TASKS.map(({ subject, required, replaced }) => ({
        prompt: ask(subject),
        query: subject,
        required,
        replaced: [...new Set([...replaced.fresh, ...replaced.aged])],
    })),
    captures: Object.values(SAID).map((quote) => ({ category: "PROJECT_RULES", quote })),
};

export const TASK_DEADLINE_MS = 30_000;
const OPENCODE_TOOLS = "bash edit glob grep question read skill task todowrite webfetch write".split(" ");
const EIDNARA_TOOLS = [...OPENCODE_TOOLS, "eidnara_memory", "eidnara_note", "eidnara_reduce", "eidnara_search"];
const PI_TOOLS = ["bash", "edit", "read", "write"];
const PI_EIDNARA = [...PI_TOOLS, "eidnara_memory", "eidnara_note", "eidnara_reduce", "eidnara_search", "todowrite"];
export const OPENCODE_NAME = "h318-invented-opencode";
export const PI_NAME = "h318-invented-pi";
export const INPUTS = {
    time: { pace_ms: 0, session_gap_ms: 0, history_deadline_ms: 120_000, task_deadline_ms: TASK_DEADLINE_MS },
    permissions: {
        tools: {
            [OPENCODE_NAME]: {
                none: OPENCODE_TOOLS,
                keyed: [...OPENCODE_TOOLS, "keyed_lookup", "keyed_search"],
                eidnara: EIDNARA_TOOLS,
                eidnara_off: EIDNARA_TOOLS,
            },
            [PI_NAME]: {
                none: PI_TOOLS,
                keyed: [...PI_TOOLS, "mcp__keyed__lookup", "mcp__keyed__search"],
                eidnara: PI_EIDNARA,
                eidnara_off: PI_EIDNARA,
            },
        },
    },
    model: { identifier: "invented.scripted-model-h318", output_tokens: 4096 },
    budget: {
        max_model_calls: 8,
        max_tool_calls: 8,
        max_tokens_in: 200_000,
        max_tokens_out: 8192,
        max_no_progress_iterations: 3,
        context_window_tokens: 180_000,
    },
};
