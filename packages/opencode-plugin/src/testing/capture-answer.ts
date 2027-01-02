/** What a daemon's `session.status` holds where a test has it say `word` of capture. Of a session that the store refuses it
 * says so beside `capture`, which goes by the user's file and the bind alone. */
export const captureAnswer = (word: string | undefined) =>
    word === "refused" ? { capture: "on", capture_refused: true } : { capture: word };
