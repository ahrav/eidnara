// The two sets of the mock recall. Each has a source data root and a receiving one of its own, so that the sets
// share no store: `mock` as an agent writes today, `numbered` with the pair that a record was made from in its rationale.
export const R = process.env.H675_ROOM ?? "/data/tsw/tmp/h675.WQO2Vu";
export const SETS: Record<string, { source: string; receiver: string }> = {
    mock: { source: "a", receiver: "b" },
    numbered: { source: "c", receiver: "d" },
};
export const setName = (argument: string | undefined) => (argument && SETS[argument] ? argument : "mock");
