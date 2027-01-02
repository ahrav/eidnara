let keeps = (): boolean => false;

/**
 * Whether the search hint, the time markers and Pi's to-do list are on where no settings file names them, as in an
 * installation from before they were off by default. A process that has not asked `earlier-installation.ts` of one, such
 * as the terminal's own part or the build of the JSON schema, has the defaults of a new installation.
 */
export const keepsEarlierDefaults = (): boolean => keeps();

export function keepDefaultsBy(answer: () => boolean): void {
    keeps = answer;
}
