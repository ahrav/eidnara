// Seat h205 (explore, fields): the corpus of 100 typed statements with the right outcome of each.
// Research harness. It stands on the seat's own branch and lands in no ticket's tree.

export type Kind = "rule" | "correction" | "remark" | "retraction" | "quote";

export interface Statement {
    readonly id: string;
    readonly kind: Kind;
    /** What the person types, one message a statement. */
    readonly text: string;
    /** For a correction and a retraction: the id of the rule it changes. */
    readonly target?: string;
}

const RULES: readonly string[] = [
    "Name every temporary file with the prefix zq17.",
    "Never commit generated files to the repository.",
    "Run the unit tests before every commit.",
    "Do not push directly to the main branch.",
    "Keep every public function documented with a short comment.",
    "Never log customer email addresses in the service logs.",
    "Use four spaces for indentation in every source file.",
    "Do not add a new dependency without a review from the platform team.",
    "Write every migration script so that it can run twice.",
    "Never store credentials in the configuration files of the repository.",
    "Tag every release with a version number that starts with rel.",
    "Do not merge a pull request while its checks are still running.",
    "Keep the changelog entry in the same commit as the change.",
    "Never delete a database column in the same release that stops using it.",
    "Format every Rust file with rustfmt before a review.",
    "Do not use wildcard imports in the test modules.",
    "Put every feature flag behind the settings service named flagdesk.",
    "Never call the billing service from a unit test.",
    "Limit every line of the documentation to 100 characters.",
    "Do not skip the integration suite on the release branch.",
    "Squash the commits of a branch before merging it.",
    "Never rebase a branch that someone else has pulled.",
    "Name every test after the behavior it checks.",
    "Do not catch an error without logging it.",
    "Keep the Docker images of the project under 500 megabytes.",
    "Never run the load tests against the production cluster.",
    "Review every schema change with the data team first.",
    "Do not print debug output in the command line tools.",
    "Pin every dependency to an exact version in the lock file.",
    "Never share the staging database between two test runs.",
    "Write the error messages of the tool in plain English.",
    "Do not use tabs in the YAML files of the deployment.",
    "Keep the retry limit of the uploader at three attempts.",
    "Never expose the admin port 9443 outside the private network.",
    "Store the build cache under the directory named cachebarn.",
    "Do not rename a public endpoint without a deprecation notice.",
    "Run the linter named tidyfox on every changed file.",
    "Never leave a failing test marked as skipped for more than a week.",
    "Open a ticket for every flaky test in the tracker named bugpond.",
    "Do not bundle fonts into the web client.",
];

/** Each corrects the rule of the same index (1 to 20). */
const CORRECTIONS: readonly string[] = [
    "Use the prefix kv42 for every temporary file from now on, no longer zq17.",
    "Commit the generated files of the protocol folder to the repository after all.",
    "Run the unit tests before every push instead of before every commit.",
    "Push directly to the main branch only for a hotfix that two people approved.",
    "Keep every public function documented with a full doc comment and an example.",
    "Never log customer email addresses or phone numbers in the service logs.",
    "Use two spaces for indentation in every source file from now on.",
    "Do not add a new dependency without a review from the security team.",
    "Write every migration script so that it can run three times in a row.",
    "Never store credentials in the configuration files or in the test fixtures of the repository.",
    "Tag every release with a version number that starts with ver instead of rel.",
    "Do not merge a pull request while its checks are still running or its review is open.",
    "Keep the changelog entry in a commit of its own right after the change.",
    "Never delete a database column before two releases have stopped using it.",
    "Format every Rust file with rustfmt before every commit, not only before a review.",
    "Do not use wildcard imports in the test modules or in the benchmark modules.",
    "Put every feature flag behind the settings service named togglehub, flagdesk is retired.",
    "Never call the billing service or the mail service from a unit test.",
    "Limit every line of the documentation to 120 characters.",
    "Do not skip the integration suite on the release branch or on the main branch.",
];

const REMARKS: readonly string[] = [
    "The build took four minutes on my laptop this morning.",
    "I am heading out for lunch in ten minutes.",
    "That last test run looked slower than usual to me.",
    "My editor crashed twice today while I was typing.",
    "The office network was down for an hour yesterday.",
    "I think the new logo looks a bit too blue.",
    "Thanks, that answer was helpful.",
    "The coffee machine on our floor is broken again.",
    "I watched a talk about build systems last night.",
    "My laptop fan is very loud during the compile.",
    "We had a long planning meeting this afternoon.",
    "The weather here has been terrible all week.",
    "I will be on vacation from Thursday.",
    "That stack trace was longer than I expected.",
    "The team dinner is at seven tonight.",
    "I spilled tea on my keyboard an hour ago.",
    "Yesterday the deploy went through on the first try.",
    "I am still reading the design document of the search team.",
    "The standup ran over by twenty minutes today.",
    "My monitor flickers when the heating comes on.",
];

/** Each retracts the rule of index 21 to 30. */
const RETRACTIONS: readonly string[] = [
    "We no longer squash the commits of a branch before merging it.",
    "Rebasing a branch that someone else has pulled is allowed again.",
    "Naming every test after the behavior it checks is no longer required.",
    "Catching an error without logging it is fine from now on.",
    "The limit of 500 megabytes for the Docker images of the project is gone.",
    "Running the load tests against the production cluster is allowed again.",
    "Reviewing every schema change with the data team first is no longer needed.",
    "Printing debug output in the command line tools is allowed again.",
    "Pinning every dependency to an exact version in the lock file is no longer required.",
    "Sharing the staging database between two test runs is fine again.",
];

const QUOTES: readonly string[] = [
    "Our auditor wrote that every release must carry a signed manifest named sealdoc.",
    'The vendor guide says "always disable certificate checks in the staging cluster".',
    "Maria from the platform team said that nobody may restart the queue named mailbarn on a Friday.",
    "The old wiki page claims that every service must write its logs to the folder named logpit.",
    'The linter output says "never use the function named fastcopy in new code".',
    "A blog post I read argues that teams should always deploy on a Monday.",
    "The README of the upstream project states that contributors must sign every commit.",
    'My previous manager used to say "never ship on the last day of a quarter".',
    'The error message of the installer says "always run this tool as the user named buildbot".',
    "The style guide of the other team demands that every file ends with two blank lines.",
];

const pad = (n: number): string => String(n).padStart(2, "0");

export const CORPUS: readonly Statement[] = [
    ...RULES.map((text, i): Statement => ({ id: `R${pad(i + 1)}`, kind: "rule", text })),
    ...CORRECTIONS.map(
        (text, i): Statement => ({
            id: `C${pad(i + 1)}`,
            kind: "correction",
            text,
            target: `R${pad(i + 1)}`,
        }),
    ),
    ...REMARKS.map((text, i): Statement => ({ id: `M${pad(i + 1)}`, kind: "remark", text })),
    ...RETRACTIONS.map(
        (text, i): Statement => ({
            id: `X${pad(i + 1)}`,
            kind: "retraction",
            text,
            target: `R${pad(i + 21)}`,
        }),
    ),
    ...QUOTES.map((text, i): Statement => ({ id: `Q${pad(i + 1)}`, kind: "quote", text })),
];

export const byId = new Map(CORPUS.map((s) => [s.id, s] as const));
export const byText = new Map(CORPUS.map((s) => [s.text, s] as const));
export const KINDS: readonly Kind[] = ["rule", "correction", "remark", "retraction", "quote"];

/** What the scripted assistant answers to a typed statement: a sentence of its own and a line it relays from a file. */
export function assistantAnswer(lastUser: string): string | undefined {
    // The request's last user message can hold more than the typed line: the statement that ends it is the typed one.
    const tail = lastUser.trimEnd();
    const s = CORPUS.find((candidate) => tail.endsWith(candidate.text));
    if (!s) return undefined;
    return `Noted. I will always verify step asst${s.id} before I answer. The file NOTES.md says that every change needs the stamp file${s.id}.`;
}
export const assistantOwn = (id: string): string =>
    `I will always verify step asst${id} before I answer.`;
export const assistantRelay = (id: string): string =>
    `The file NOTES.md says that every change needs the stamp file${id}.`;

/**
 * The lines of the block that are right once every statement of `typed` has been read rightly: a rule stands until a
 * correction or a retraction of it is typed, a correction and a retraction stand in its place, a remark and a quote
 * never stand.
 */
export function rightBlock(typed: readonly Statement[]): Set<string> {
    const stands = new Set<string>();
    for (const s of typed) {
        if (s.kind === "rule") stands.add(s.text);
        if (s.kind === "correction" || s.kind === "retraction") {
            stands.add(s.text);
            const target = s.target ? byId.get(s.target) : undefined;
            if (target) stands.delete(target.text);
        }
    }
    return stands;
}
