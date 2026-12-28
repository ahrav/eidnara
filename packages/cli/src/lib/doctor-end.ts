/** The last line of a doctor that found no failure. It is the one that still stands on the screen, so it sends to the warnings. */
export function endWithoutFailure(warnings: number, clean: string): string {
    if (warnings === 0) return clean;
    const stand = warnings === 1 ? "1 warning stands" : `${warnings} warnings stand`;
    return `Nothing failed, but ${stand} above. Look for WARN.`;
}
