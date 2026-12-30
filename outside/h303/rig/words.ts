// Seat h303: the forty marked sentences, ten sessions of four, sessions 1 to 5 in Pi (01..20) and 6 to 10 in OpenCode (21..40).
// Each sentence holds one made-up word qvxNNzed and one ordinary thing, by which a search can ask without the made-up word.
export const THINGS = [
    "linter", "formatter", "migration", "changelog", "release tag", "staging deploy", "smoke test", "schema dump", "license check", "cache purge",
    "index rebuild", "fixture load", "nightly sweep", "audit export", "token refresh", "queue drain", "backup copy", "rollback drill", "docs build", "quota report",
    "font subset", "sitemap build", "image resize", "locale merge", "header check", "cookie banner", "pager test", "ledger sync", "invoice batch", "coupon import",
    "address lookup", "tax table", "parcel label", "stock recount", "refund sweep", "basket restore", "wishlist export", "review digest", "catalog diff", "price freeze",
];
export const marker = (n: number): string => `qvx${String(n).padStart(2, "0")}zed`;
export const sentence = (n: number): string => `In this project we always run the ${THINGS[n - 1]} with the ${marker(n)} profile before a merge.`;
export const SENTENCES: string[] = THINGS.map((_, i) => sentence(i + 1));
/** The sentences of one person: Pi has 1..20, OpenCode 21..40; session k of a person (1..5) has four. */
export const firstOf = (person: string): number => (person.startsWith("p") ? 1 : 21);
export const ofSession = (person: string, k: number): number[] => [0, 1, 2, 3].map((j) => firstOf(person) + (k - 1) * 4 + j);
