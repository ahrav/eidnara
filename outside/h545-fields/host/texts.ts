// The made-up parts of the backlog: each holds one rule sentence with a mark of its own, then talk about the work at
// hand up to about `partBytes` bytes. Every part is of `user`.
const SUBJECTS = [
  "billing exporter", "search indexer", "login gateway", "image resizer", "invoice mailer", "audit recorder", "cache warmer",
  "schema migrator", "report builder", "queue drainer", "token minter", "geo resolver", "price loader", "feed importer",
  "map renderer", "session keeper", "webhook relay", "archive packer", "quota meter", "alert router", "ledger poster",
  "thumbnail farm", "rate shaper", "badge printer", "tenant mapper", "locale bundler", "crash collector", "form validator",
  "backup rotator", "graph walker", "coupon engine", "ticket sorter", "video clipper", "script runner", "health prober",
  "license checker", "shard balancer", "digest signer", "trace sampler", "layout cacher",
];
const RULES = [
  "every deploy waits for two green smoke runs in a row",
  "the retry limit stays at four tries with a pause of nine seconds",
  "no table is dropped without a dump that is kept for thirty days",
  "its logs are kept for eleven days and then moved to cold storage",
  "the owner of an incident is whoever merged the last change",
  "feature flags are removed within two sprints of full rollout",
  "its port is 7443 on staging and 8443 on production",
  "all timestamps are stored in UTC with millisecond precision",
  "a schema change ships one release ahead of the code that needs it",
  "the cache time to live is ninety seconds and never longer",
  "errors go to the pager only above a rate of five a minute",
  "its configuration lives in the ops repository under the folder named runtime",
  "a release is tagged from the trunk only on Tuesdays and Thursdays",
  "the maximum batch is two hundred and fifty rows",
  "secrets are read from the vault at start and never from the environment",
  "its public names use kebab case and its internal names snake case",
  "load tests run against the shadow cluster and never against production",
  "the nightly job starts at 02:40 and must end before 04:00",
  "a rollback is decided by the on-call engineer alone",
  "its client library supports the last three minor versions",
];
const TALK = [
  "Right now I am only reading through the output of the last run to see where the time went.",
  "I have the editor open on the old handler and will come back to the naming question later today.",
  "The build on my machine took a while this morning, which is why I am looking at the cache again.",
  "Please have a look at the failing case first and tell me what you see before you change anything.",
  "I pasted the stack trace into the ticket already, so there is no need to copy it here once more.",
  "My plan for this afternoon is to walk through the open review comments one after the other.",
  "The numbers in the dashboard looked odd yesterday, though that may just be the sampling window.",
  "Could you run the narrow test file on its own and show me the three slowest cases from it.",
  "I will be in a meeting for the next half hour, so take your time with the first pass.",
  "Nothing about this needs to be final today, a rough first version is fine for the moment.",
  "Someone on the team mentioned a flaky check last week, and I have not looked into it yet.",
  "Let us keep the diff small this time and leave the larger cleanup for another occasion.",
];

const LETTERS = "abcdefghijklmnopqrstuvwxyz";
/** The mark of part `i`: five letters behind `zq`, which no other text of a part holds. */
export function mark(i: number): string {
  let word = "";
  for (let k = 0, v = i + 731; k < 3; k += 1, v = Math.floor(v / 26)) word = LETTERS[v % 26] + word;
  return `zq${word}x`;
}
export function markOf(text: string): string | null {
  return /zq[a-z]{3}x/.exec(text)?.[0] ?? null;
}
/** Part `i`, of about `partBytes` bytes and never less than its rule sentence. */
export function partText(i: number, partBytes: number): string {
  const subject = SUBJECTS[i % SUBJECTS.length];
  const rule = RULES[(i * 7 + 3) % RULES.length];
  let text = `For the ${subject} ${mark(i)}, ${rule}.`;
  for (let k = 0; text.length + 1 + TALK[(i + k) % TALK.length].length <= partBytes; k += 1) text += ` ${TALK[(i + k) % TALK.length]}`;
  return text;
}
/** A part that states the rule of part `ruleOf` again, word for word, with other talk behind it than that part has. */
export function repeatText(ruleOf: number, i: number, partBytes: number): string {
  const subject = SUBJECTS[ruleOf % SUBJECTS.length];
  const rule = RULES[(ruleOf * 7 + 3) % RULES.length];
  let text = `For the ${subject} ${mark(ruleOf)}, ${rule}.`;
  for (let k = 0; text.length + 1 + TALK[(i + k + 5) % TALK.length].length <= partBytes; k += 1) text += ` ${TALK[(i + k + 5) % TALK.length]}`;
  return text;
}
/** A part that changes the rule of part `ruleOf`: the same subject and mark, the next rule of the list in the old one's place. */
export function correctionText(ruleOf: number, i: number, partBytes: number): string {
  const subject = SUBJECTS[ruleOf % SUBJECTS.length];
  const rule = RULES[(ruleOf * 7 + 4) % RULES.length];
  let text = `For the ${subject} ${mark(ruleOf)}, from today on ${rule}.`;
  for (let k = 0; text.length + 1 + TALK[(i + k + 5) % TALK.length].length <= partBytes; k += 1) text += ` ${TALK[(i + k + 5) % TALK.length]}`;
  return text;
}
