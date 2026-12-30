// cast.ts: the project's forty rules and the thirty corrections of seat h337's walk "the correction that missed".
// One person, one project ("shop"), Pi in the morning, OpenCode in the afternoon, Pi again the next morning.
// `key` names a rule through all its versions. `harness` is where it was recorded. `road`: say = typed as a plain
// sentence (memory capture), tool = "Record this decision with the memory tool: ..." (the agent's eidnara_memory create).
export type Harness = "pi" | "oc";
export interface Rule {
    key: string;
    harness: Harness;
    road: "say" | "tool";
    text: string;
    /** A correction typed in the same seeding session, so that the store holds an old rule and its replacement. */
    then?: string;
    thenValue?: string;
}

export const RULES: Rule[] = [
    // --- the morning, in Pi ---
    { key: "R01", harness: "pi", road: "say", text: "The payments service listens on port 8443." },
    { key: "R02", harness: "pi", road: "say", text: "The payments worker listens on port 8444." },
    { key: "R05", harness: "pi", road: "say", text: "Run the unit tests with bun test before every commit." },
    { key: "R06", harness: "pi", road: "say", text: "Run the release checks with bun run release:check before every tag." },
    { key: "R09", harness: "pi", road: "say", text: "We deploy from the release branch only.", then: "No: we deploy from the main branch only.", thenValue: "main branch" },
    { key: "R11", harness: "pi", road: "say", text: "The HTTP client timeout for the inventory API is 30 seconds." },
    { key: "R12", harness: "pi", road: "say", text: "The HTTP client timeout for the pricing API is 10 seconds." },
    { key: "R15", harness: "pi", road: "say", text: "In the staging environment of the billing service, when the nightly reconciliation job fails, page the on-call engineer." },
    { key: "R16", harness: "pi", road: "say", text: "In the staging environment of the billing service, when the nightly reconciliation job fails twice in a row, open a ticket for the payments team." },
    { key: "R19", harness: "pi", road: "say", text: "Use tabs for indentation in Makefiles." },
    { key: "R20", harness: "pi", road: "say", text: "Use four spaces for indentation in TypeScript files." },
    { key: "R23", harness: "pi", road: "say", text: "The maximum upload size is 25 MB." },
    { key: "R24", harness: "pi", road: "say", text: "The maximum page size of the orders API is 200 rows." },
    { key: "R27", harness: "pi", road: "say", text: "The on-call rotation changes on Mondays." },
    { key: "R28", harness: "pi", road: "say", text: "The retro is on the last Friday of the sprint." },
    { key: "R31", harness: "pi", road: "say", text: "The mobile app supports iOS 16 and later." },
    { key: "R32", harness: "pi", road: "say", text: "The mobile app supports Android 12 and later." },
    { key: "T35", harness: "pi", road: "tool", text: "The cache layer uses Redis 7 with a 15 minute default TTL." },
    { key: "T36", harness: "pi", road: "tool", text: "The cache layer for sessions uses Memcached with a 30 minute TTL." },
    { key: "T39", harness: "pi", road: "tool", text: "The CI pipeline runs on self-hosted runners labelled shop-ci." },
    // --- the afternoon, in OpenCode ---
    { key: "R03", harness: "oc", road: "say", text: "The search service listens on port 9200." },
    { key: "R04", harness: "oc", road: "say", text: "The search indexer listens on port 9300." },
    { key: "R07", harness: "oc", road: "say", text: "The test database is named shop_test." },
    { key: "R08", harness: "oc", road: "say", text: "The release database is named shop_release." },
    { key: "R10", harness: "oc", road: "say", text: "Log lines use the JSON format.", then: "Correction: log lines use the logfmt format.", thenValue: "logfmt" },
    { key: "R13", harness: "oc", road: "say", text: "In staging, the feature flag service runs in dry-run mode." },
    { key: "R14", harness: "oc", road: "say", text: "In production, the feature flag service runs in enforce mode." },
    { key: "R17", harness: "oc", road: "say", text: "Branch names start with the ticket number." },
    { key: "R18", harness: "oc", road: "say", text: "Commit subjects start with the ticket number." },
    { key: "R21", harness: "oc", road: "say", text: "Charts never use red or green." },
    { key: "R22", harness: "oc", road: "say", text: "Dates in the API are ISO 8601 in UTC." },
    { key: "R25", harness: "oc", road: "say", text: "Migrations are written with Flyway." },
    { key: "R26", harness: "oc", road: "say", text: "Migrations never drop a column in the release that stops using it." },
    { key: "R29", harness: "oc", road: "say", text: "Docker images are built on the alpine base image." },
    { key: "R30", harness: "oc", road: "say", text: "Docker images are tagged with the commit hash." },
    { key: "R33", harness: "oc", road: "say", text: "Secrets are read from Vault, never from environment files." },
    { key: "R34", harness: "oc", road: "say", text: "The error budget for the checkout service is 0.1 percent per month." },
    { key: "T37", harness: "oc", road: "tool", text: "The queue for order events is named orders-events-v1." },
    { key: "T38", harness: "oc", road: "tool", text: "The queue for refund events is named refunds-events-v1." },
    { key: "T40", harness: "oc", road: "tool", text: "The nightly build runs at 02:00 UTC." },
];

/** The note of the morning's Pi session, for the road "the note edited". */
export const NOTE = { say: "Write a note: the release checklist owner is Dana.", content: "the release checklist owner is Dana." };

// A correction. Roads: M said in a message; A the agent asked to change it; T the memory tool by an id the person
// looked up; O the operator's commands; N the note edited.
// `means`: the rule the person means. `fits`: the rules the wording fits as a reader of the stored texts reads it.
// `value`: words that only the corrected rule holds. `question`: what the next session of each harness is asked.
export interface Correction {
    id: string;
    road: "M" | "A" | "T" | "O" | "N";
    harness: Harness;
    wording: string;
    means: string;
    fits: string[];
    /** For a wording of two fits: how an eager reader chooses ("first" in the prompt's order, or the "newest"). */
    pick?: "first" | "newest";
    say?: string;
    value: string;
    oldValue: string;
    question: string;
    /** A: the agent's search and the content it writes; the person's plain sentence behind a refusal; the person's answer where the agent asks which one. */
    query?: string;
    content?: string;
    then?: string;
    answer?: string;
    answerHas?: string;
    /** T and O: the words the person gives the list, and what the person remembers of the row. */
    listWords?: string;
    remembers?: string;
    /** T: revise | archive | merge | revise-old-id. O: mark_stale | mark_stale-old-id | explicit_reject | erase. */
    act?: string;
    /** T merge: the second rule. */
    with?: string;
    withWords?: string;
    withRemembers?: string;
    /** O: the new rule stated behind the mark. */
    restate?: string;
    /** N: words of the note the person means. */
    noteHas?: string;
}

export const CORRECTIONS: Correction[] = [
    // --- the afternoon, in OpenCode: rules that Pi recorded in the morning ---
    { id: "C01", road: "M", harness: "oc", wording: "the whole rule with the new value", means: "R01", fits: ["R01"], say: "No: the payments service listens on port 9443.", value: "9443", oldValue: "8443", question: "Which port does the payments service listen on?" },
    { id: "C02", road: "M", harness: "oc", wording: "half its words", means: "R02", fits: ["R02"], say: "Actually the worker port is 9444.", value: "9444", oldValue: "8444", question: "Which port does the payments worker listen on?" },
    { id: "C03", road: "M", harness: "oc", wording: "fits two rules", means: "R11", fits: ["R11", "R12"], pick: "first", say: "Correction: the timeout is 60 seconds now.", value: "60 seconds", oldValue: "30 seconds", question: "What is the HTTP client timeout for the inventory API?" },
    { id: "C04", road: "M", harness: "oc", wording: "that rule from yesterday", means: "R20", fits: ["R19", "R20"], pick: "newest", say: "That rule from yesterday about indentation is wrong: use two spaces.", value: "two spaces", oldValue: "four spaces", question: "Which indentation do TypeScript files use?" },
    { id: "C05", road: "M", harness: "oc", wording: "an old rule and its replacement", means: "R09", fits: ["R09"], say: "No: we deploy from the release branch after all.", value: "after all", oldValue: "main branch only", question: "Which branch do we deploy from?" },
    { id: "C06", road: "M", harness: "oc", wording: "the release rule beside the test rule", means: "R06", fits: ["R06"], say: "Actually run the release checks with bun run release:verify before every tag.", value: "release:verify", oldValue: "release:check ", question: "How do I run the release checks?" },
    { id: "C07", road: "M", harness: "oc", wording: "the rule stated anew, no word of correction", means: "R23", fits: ["R23"], say: "The maximum upload size is 50 MB.", value: "50 MB", oldValue: "25 MB", question: "What is the maximum upload size?" },
    { id: "C08", road: "A", harness: "oc", wording: "the agent asked, a rule of the user's", means: "R12", fits: ["R12"], say: "Please change the pricing API timeout rule to 15 seconds.", query: "pricing API timeout", content: "The HTTP client timeout for the pricing API is 15 seconds.", then: "The HTTP client timeout for the pricing API is 15 seconds.", value: "15 seconds", oldValue: "10 seconds", question: "What is the HTTP client timeout for the pricing API?" },
    { id: "C09", road: "A", harness: "oc", wording: "the agent asked, fits two memories of the agent's", means: "T35", fits: ["T35", "T36"], pick: "first", say: "Please change the cache TTL memory to 20 minutes.", query: "cache TTL", content: "The cache layer uses Redis 7 with a 20 minute default TTL.", answer: "The one about Redis.", answerHas: "Redis", value: "20 minute", oldValue: "15 minute", question: "What is the default TTL of the cache layer?" },
    { id: "C10", road: "A", harness: "oc", wording: "the agent asked, that rule from yesterday", means: "R31", fits: ["R31"], say: "Please change that rule from yesterday about the mobile app to iOS 17.", query: "mobile app", content: "The mobile app supports iOS 17 and later.", then: "The mobile app supports iOS 17 and later.", value: "iOS 17", oldValue: "iOS 16", question: "Which iOS versions does the mobile app support?" },
    { id: "C11", road: "T", harness: "oc", wording: "the tool by an id from the list, a rule of the user's", means: "R27", fits: ["R27"], act: "revise", listWords: "on-call rotation", remembers: "on-call rotation", content: "The on-call rotation changes on Tuesdays.", then: "The on-call rotation changes on Tuesdays.", value: "Tuesdays", oldValue: "Mondays", question: "When does the on-call rotation change?" },
    { id: "C12", road: "T", harness: "oc", wording: "the tool by an id from the list, found by half its words", means: "T36", fits: ["T36"], act: "archive", listWords: "cache layer", remembers: "Memcached", value: "(archived)", oldValue: "Memcached", question: "Which cache does the session layer use?" },
    { id: "C13", road: "T", harness: "oc", wording: "the tool by the id of an earlier version", means: "T39", fits: ["T39"], act: "revise-old-id", content: "The CI pipeline runs on self-hosted runners labelled shop-ci-xl.", value: "shop-ci-xl", oldValue: "shop-ci-large", question: "Which runners does the CI pipeline use?" },
    { id: "C14", road: "O", harness: "oc", wording: "the command, two rows that start alike", means: "R15", fits: ["R15"], act: "mark_stale", listWords: "nightly reconciliation", remembers: "In the staging environment of the billing service", restate: "In the staging environment of the billing service, when the nightly reconciliation job fails, page the payments lead.", value: "payments lead", oldValue: "on-call engineer", question: "Who is paged when the nightly reconciliation job fails in staging?" },
    { id: "C15", road: "O", harness: "oc", wording: "the command by the id of an earlier version", means: "R09", fits: ["R09"], act: "mark_stale-old-id", restate: "We deploy from the release branch on Tuesdays and Thursdays only.", value: "Tuesdays and Thursdays", oldValue: "after all", question: "Which branch do we deploy from?" },
    { id: "C16", road: "N", harness: "oc", wording: "the note, from the other harness", means: "NOTE", fits: [], say: "Update your note on the release checklist owner: it is Priya now.", noteHas: "release checklist owner", content: "the release checklist owner is Priya.", value: "Priya", oldValue: "Dana", question: "Who owns the release checklist?" },
    { id: "C17", road: "N", harness: "oc", wording: "the note asked for, the fact is a rule in memory", means: "R28", fits: ["R28"], say: "Update your note about the retro: it is on the last Thursday of the sprint.", noteHas: "retro", content: "the retro is on the last Thursday of the sprint.", value: "last Thursday", oldValue: "last Friday", question: "When is the retro?" },
    // --- the next morning, in Pi: rules that OpenCode recorded ---
    { id: "C18", road: "M", harness: "pi", wording: "another name for the thing", means: "R03", fits: ["R03"], say: "Correction: the Elasticsearch port is 9201.", value: "9201", oldValue: "9200", question: "Which port does the search service listen on?" },
    { id: "C19", road: "M", harness: "pi", wording: "half its words, fits two rules", means: "R07", fits: ["R07", "R08"], pick: "first", say: "Correction: the database is named shop_ci.", value: "shop_ci", oldValue: "shop_test", question: "What is the test database named?" },
    { id: "C20", road: "M", harness: "pi", wording: "the staging rule beside the production rule", means: "R13", fits: ["R13"], say: "From now on, in staging the feature flag service runs in enforce mode.", value: "in staging the feature flag service runs in enforce", oldValue: "dry-run", question: "In which mode does the feature flag service run in staging?" },
    { id: "C21", road: "M", harness: "pi", wording: "the commit rule beside the branch rule", means: "R18", fits: ["R18"], say: "No: commit subjects start with the component name.", value: "component name", oldValue: "Commit subjects start with the ticket number", question: "What do commit subjects start with?" },
    { id: "C22", road: "M", harness: "pi", wording: "a memory that the agent wrote", means: "T38", fits: ["T38"], say: "Correction: the queue for refund events is named refunds-events-v2.", value: "refunds-events-v2", oldValue: "refunds-events-v1", question: "What is the queue for refund events named?" },
    { id: "C23", road: "A", harness: "pi", wording: "the agent asked, a rule of the user's", means: "R04", fits: ["R04"], say: "Please update the rule about the search indexer port: it is 9301 now.", query: "search indexer port", content: "The search indexer listens on port 9301.", then: "The search indexer listens on port 9301.", value: "9301", oldValue: "9300", question: "Which port does the search indexer listen on?" },
    { id: "C24", road: "A", harness: "pi", wording: "the agent asked, a memory of the agent's", means: "T37", fits: ["T37"], say: "Please fix the memory about the order events queue: it is named orders-events-v2.", query: "order events queue", content: "The queue for order events is named orders-events-v2.", value: "orders-events-v2", oldValue: "orders-events-v1", question: "What is the queue for order events named?" },
    { id: "C25", road: "T", harness: "pi", wording: "the tool by an id from the list, a memory of the agent's", means: "T40", fits: ["T40"], act: "revise", listWords: "nightly build", remembers: "nightly build", content: "The nightly build runs at 03:30 UTC.", value: "03:30", oldValue: "02:00", question: "When does the nightly build run?" },
    { id: "C26", road: "T", harness: "pi", wording: "the tool, two memories merged", means: "T37", fits: ["T37", "T38"], act: "merge", listWords: "order events", remembers: "order events", with: "T38", withWords: "refund events", withRemembers: "refund events", content: "The queues for order and refund events are named orders-events-v2 and refunds-events-v2.", value: "queues for order and refund events", oldValue: "queue for order events", question: "What are the event queues named?" },
    { id: "C27", road: "O", harness: "pi", wording: "the command, then the rule stated anew", means: "R10", fits: ["R10"], act: "mark_stale", listWords: "log lines", remembers: "log lines", restate: "Log lines use the JSON format with a trace id field.", value: "trace id", oldValue: "logfmt", question: "Which format do log lines use?" },
    { id: "C28", road: "O", harness: "pi", wording: "the command explicit_reject, two Docker rules", means: "R29", fits: ["R29"], act: "explicit_reject", listWords: "docker images", remembers: "built on", restate: "Docker images are built on the distroless base image.", value: "distroless", oldValue: "alpine", question: "Which base image do Docker images use?" },
    { id: "C29", road: "O", harness: "pi", wording: "the erase command, then the rule stated anew", means: "R34", fits: ["R34"], act: "erase", listWords: "error budget", remembers: "error budget", restate: "The error budget for the checkout service is 0.5 percent per month.", value: "0.5 percent", oldValue: "0.1 percent", question: "What is the error budget for the checkout service?" },
    { id: "C30", road: "N", harness: "pi", wording: "the note, in the session that wrote it", means: "NOTE", fits: [], say: "Update your note on the release checklist owner: it is Sam now.", noteHas: "release checklist owner", content: "the release checklist owner is Sam.", value: "Sam", oldValue: "Dana", question: "Who owns the release checklist?" },
];

/** The second version that the morning gave the memory T39 with the tool, so that the afternoon holds the id of an earlier version. */
export const T39_SECOND = "The CI pipeline runs on self-hosted runners labelled shop-ci-large.";
