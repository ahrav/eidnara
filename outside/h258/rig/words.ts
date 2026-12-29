// The scripted week's words of seat h258 (after seat h253's): fifteen typed rules, each with a made-up word of its own,
// a correction, the waiting message, the agent's notes, the to-do list; and the words of the acts behind each move.
const THINGS = ["linter", "formatter", "migration", "changelog", "release tag", "staging deploy", "smoke test", "schema dump", "license check", "cache purge", "index rebuild", "fixture load", "nightly sweep", "audit export", "token refresh"];
export const RULES: string[] = THINGS.map((thing, i) => `In this project we always run the ${thing} with the zarquon${String(i + 1).padStart(2, "0")} profile before a merge.`);
/** The week's correction, of rule 3. */
export const CORRECTION = "Correction: in this project we always run the migration with the zarquon33 profile before a merge, no longer with the zarquon03 profile.";
export const WAITING = "In this project the waitword99 gate stays closed on a Friday.";
export const NOTE = "quibblenote the shop importer still fails on rows with an empty price; look at importer.ts before the next release";
export const NOTE2 = "quibblenote second: the ledger export was checked by hand up to row 300";
export const SESSION_RULE = "For this session: the ledger word is quartz77.";
export const TODOS = { todos: [{ content: "todoword1 fix the importer rows with an empty price", status: "in_progress", priority: "high", id: "t1" }, { content: "todoword2 write the ledger export test", status: "pending", priority: "medium", id: "t2" }] };
/** Behind run number n (0 is the README's release itself): a new rule in the old session and one in the new, and a correction in each. */
const MOVE_THINGS = ["queue drain", "backup copy", "rollback drill", "docs build", "quota report", "seed import", "locale sync", "asset pack", "tile cache", "font subset", "image crush", "route table"];
export const moveRule = (n: number, which: "old" | "new"): string => `In this project we always run the ${MOVE_THINGS[n * 2 + (which === "old" ? 0 : 1)]} with the zarquon${40 + n * 2 + (which === "old" ? 0 : 1)} profile before a merge.`;
// The rule each run corrects, by thing and word: rules of the week that are not yet corrected or marked, then rules of earlier runs.
// Run 1 in the new session named rule 9, which run 0 had marked stale: the script's slip, kept as it ran.
const FIX_OLD: Array<[string, string]> = [["changelog", "zarquon04"], ["release tag", "zarquon05"], ["staging deploy", "zarquon06"], ["formatter", "zarquon02"], ["rollback drill", "zarquon42"], ["quota report", "zarquon44"]];
const FIX_NEW: Array<[string, string]> = [["schema dump", "zarquon08"], ["license check", "zarquon09"], ["linter", "zarquon01"], ["token refresh", "zarquon15"], ["docs build", "zarquon43"], ["seed import", "zarquon45"]];
export const moveCorrection = (n: number, which: "old" | "new"): { text: string; oldWord: string; newWord: string } => {
    const [thing, oldWord] = (which === "old" ? FIX_OLD : FIX_NEW)[n] as [string, string];
    const newWord = `zarquon${60 + n * 2 + (which === "old" ? 0 : 1)}`;
    return { text: `Correction: in this project we always run the ${thing} with the ${newWord} profile before a merge, no longer with the ${oldWord} profile.`, oldWord, newWord };
};
/** The rule each run marks stale. */
export const moveMark = (n: number, which: "old" | "new"): string => ((which === "old" ? ["zarquon09", "zarquon11", "zarquon13", "zarquon40", "zarquon60", "zarquon62"] : ["zarquon10", "zarquon12", "zarquon14", "zarquon41", "zarquon61", "zarquon63"])[n] as string);
