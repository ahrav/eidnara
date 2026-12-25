/** POSIX single-quoting: an embedded `'` closes, escapes, and reopens the quote. */
export function shellQuote(value: string): string {
    return `'${value.replaceAll("'", "'\\''")}'`;
}

/**
 * Control, format, surrogate, line and paragraph separator, and default-ignorable code points, and
 * space separators other than U+0020. The classes cover C1 and bidi controls, variation selectors,
 * fillers, and non-ASCII spaces; other look-alike characters render as written. Text that holds one
 * is escaped where it is shown, so a command with such a path in it would name another one.
 */
export const DISPLAY_UNSAFE =
    /[\p{Cc}\p{Cf}\p{Cs}\p{Zl}\p{Zp}\p{Default_Ignorable_Code_Point}]|(?! )\p{Zs}/u;
