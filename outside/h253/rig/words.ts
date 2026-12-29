// The scripted week's words of seat h253: twenty typed rules, each with a made-up word of its own, the waiting message, the agent's note.
const THINGS = ["linter", "formatter", "migration", "changelog", "release tag", "staging deploy", "smoke test", "schema dump", "license check", "cache purge", "index rebuild", "fixture load", "nightly sweep", "audit export", "token refresh", "queue drain", "backup copy", "rollback drill", "docs build", "quota report"];
export const RULES: string[] = THINGS.map((thing, i) => `In this project we always run the ${thing} with the zarquon${String(i + 1).padStart(2, "0")} profile before a merge.`);
export const WAITING = "In this project the waitword99 gate stays closed on a Friday.";
export const NOTE = "quibblenote the shop importer still fails on rows with an empty price; look at importer.ts before the next release";
export const NOTE2 = "quibblenote second: the ledger export was checked by hand up to row 300";
export const SESSION_RULE = "For this session: the ledger word is quartz77.";
