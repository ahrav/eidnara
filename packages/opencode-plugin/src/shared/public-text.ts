import { cutAt } from "./error-message";
import {
    decodeQuotedKey,
    escapeRegex,
    isSecretKey,
    keepsScalarValue,
    keySegments,
    sanitizeDiagnosticText,
    textKeyNamesASecret,
} from "./redaction";

/** What stands in a public text in the place of each part that was cut. */
export const PUBLIC_MARK = "<REDACTED>";
/** So much of a text is read. A report holds no more, and the masks read a part of it more than once. */
const PUBLIC_READS = 60_000;

/** A private key goes whole, and to the end of the text where its last line is missing. */
const PRIVATE_KEY =
    /-----BEGIN[ A-Z0-9_-]{0,100}PRIVATE KEY[\s\S]*?(?:-----END[ A-Z0-9_-]{0,100}PRIVATE KEY(?: BLOCK)?-----|$)/gi;
/** A mark, of the private masks or of the user. That of a URL's query stands for no secret. */
const MARK = String.raw`<[A-Z_]*REDACTED(?!:query)[^<>\n]{0,80}>`;
/** The user of a URL, who can be a token, and what stands behind a colon and is no port. `git@` is no secret. */
const URL_USER = String.raw`(?<=//)(?!git@)(?:[^\s/?#@"'\`<>]+@|[^\s/?#@:[]*:(?!\d+(?:[/?#\s]|$))(?:[^\s@]{0,500}@|[^\s\d/$]))`;
/** `user:password@host` and `user/password@host` with no `//` ahead. Behind the `@` of a package stands its version. */
const LOGIN = String.raw`(?<![\w.\\{}/-])(?!mailto:)[\w.-]{1,60}(?::|/(?![^\s@/]*@(?:v?\d+(?:\.\d+){0,2}(?:-(?:alpha|beta|rc|next)[.\d]*)?|sha\d+|main|master|latest|next|beta)(?![\w.-]*\w)))[^\s@/]{3,200}@(?=[\w/])`;
/**
 * A word, with the escapes that a key can have in it. It is read whole and once. It begins behind the sign of a quote in
 * an address, `%22`, and not in it: each of a row of these would read the row to its end.
 */
const WORD = String.raw`(?:(?<![\w.\\{}-])(?!(?<=%)2\d)|(?<=%2\d))(?=([\w.\\{}-]+))\1`;
/** What can stand between a name and its sign: quotes, brackets, the marks of Markdown, and a word or two. */
const BETWEEN = [
    String.raw`(?=((?:[\s"'\`“”*\])?]+|&(?:quot|#\d+);|%2\d)*))\2`,
    String.raw`(?:(?:is|was|provided)\s*|(?:for|of|on|at)(?:[ \t]+[\w.'-]{1,40}){1,3}\s*|\([^()\n]{0,60}\)\s*)?`,
].join("");
/** The sign of a value. A list has none: `"--token", "x"`, `"name": "TOKEN", "value": "x"`. */
const SIGN = String.raw`((?:,\s*)?["'\`]?value["'\`]?\s*[:=]|[:=|│：＝]|-?>|%3[ad]|(?<=[ \t])[-\u2013\u2014~](?=\s)|<<|</\w+>\s*<\w+>|(?<=["'\`]\s{0,9})\{|\(\s{0,9}(?=["'\`])|,\s*(?=["'\`]))`;
/** The hash of a password, as the files of a system hold it. */
const HASH = String.raw`\$(?:apr1|argon2\w*|2[abxy]|[156y])\$(?=\S)`;
/** The word for a password in other languages, with a sign or the word that stands for one. */
const OTHER_LANGUAGE = String.raw`(?:パスワード|暗証番号|密码|密碼|비밀번호|пароль|contraseña|mot de passe|senha)(?=["'\`」』”*]*\s*[:：=＝は是])`;
/** The part of an address that lets anybody post to it. */
const WEBHOOK = String.raw`(?<=/services/|/webhooks/)[\w/-]{20,}`;
const PLACE = new RegExp(
    `${MARK}|${URL_USER}|${LOGIN}|${WEBHOOK}|${HASH}|${OTHER_LANGUAGE}|${WORD}(?:${BETWEEN}${SIGN})?`,
    "gi",
);

/** A key of a provider by its first letters, also one that the private masks do not know. */
const PROVIDER_KEY =
    /(?<![A-Za-z0-9])(?:sk-|AGE-SECRET-KEY-|glpat-|npm_|pypi-|dckr_pat_|gsk_|xai-|ya29\.|SG\.)[\w-]{12,}/;
/** A program that takes a password as an option. */
const PROGRAM =
    /(?:^|[^\w.-]|\\[nrt])(?:curl|wget|mysql\w*|mariadb[\w-]*|psql|sshpass|mongo\w*|redis-cli|sqlcmd|smbclient|ldap\w+|https?|login)(?:\.exe)?$/i;
/** A function that takes a user and a password by their places. */
const SIGNS_IN = /(?:^|[._])(?:log_?in|sign_?in|authenticate|connect|networkcredential)$/i;
const TWO_TEXTS = /^(["'`])[^"'`\n]*\1\s*,\s*["'`]/;
/**
 * The end of a command. A backslash, or the sign of another shell for it, carries one over its line, and so does a list of
 * arguments in quotes.
 */
const LINE_END = /(?<![\\`^]|(?:["'],|\[)\s{0,80})\n/;
/** A name that a public text alone takes for one of a secret. */
const SHORT_NAME =
    /^(?:pwd?|creds?|pin|otp|pat|sig|signature|basic|phrase|passwort|kennwort|identified)$|(?<!^(?:by|com|sur|tres))pass$|pw$/;
/**
 * The end of a word, behind each list of words that tell no secret. A sign that is followed by more text ends none, since
 * a secret can begin with such a word: `token-x`, `correct.horse`.
 */
const WORD_ENDS = String.raw`(?=["'\`)\]*]*[.,;:!?]*["'\`)\]*]*(?:\s|$))`;
/** What a sentence goes on with behind the word `Bearer`. */
const NO_BEARER = new RegExp(
    String.raw`^\S|^\s{1,150}(?:tokens?|auth|authentication|authorization|schemes?|headers?|credentials?|values?|keys?|is|was|are|and|or|not|of|in|it|for|with|as|instead)${WORD_ENDS}`,
    "i",
);
/**
 * What stands ahead of a name, and behind it, where a value has no sign: each pair is one form. There is always one more
 * that nobody thought of. A new form goes to README unless a person would really paste it.
 */
type Form = readonly [ahead: RegExp, behind: RegExp];
const WITHOUT_A_SIGN: readonly Form[] = [
    // A text in quotes.
    [/$/, /^\s+(?:by\s+)?\\*["'`]/i],
    // A word with a letter in it and a digit, another sign or two dashes. `pin` is a verb ahead of a version.
    [
        /(?<!\bpin)$/,
        /^(?:\s+(?:is|was|to|as|ist|est|es))?\s+["'`(*]*(?=\S*(?:\d|[!@#$%^&]\S|[^\s-]-[^\s-]+-\w))(?=\S*[a-z])\S{6}/i,
    ],
    // One word alone behind a name that begins its line, or in the line below it, and a table with commas.
    [/\n[ \t]*\S*$/, /^[ \t]+\S+[ \t]*(?:\n|$)/],
    [/$/, /^[ \t]*\n\s*\S+[ \t]*(?:\n|$)/],
    [/(?:^|\n)(?:[\w-]+[,;\t])*[\w-]*$/, /^(?:[,;\t][\w-]+)*\n(?=\S)/],
    // `login bob password x`, `ENV DB_PASSWORD x`.
    [/\b(?:login|user(?:name)?|account)[\s:=]+\S+\s+\S*$/i, /^\s+\S/],
    [/\b(?:env|setenv|setx?|config|configure)\b[^\n]*_\w*$/i, /^[ \t]+\S/],
];
/** What a sentence says of a password without telling it, to its end or to the next clause. */
const SAID_OF_IT = String.raw`(?:(?:not|never|still|now|also|always|too|no|already|only)\s+)*(?:wrong|right|correct|incorrect|invalid|valid|missing|required|needed|empty|set|unset|shown|hidden|masked|asked|stored|sent|read|lost|gone|there|expired|refused|rejected|accepted|ignored|unknown|known|visible|used|there|long|longer|short|shorter|given|typed|entered|new|ok|a|an|the|in|on|at|it|this|that|nothing|anything|something)(?=\s*(?:[.,;:!?)]+["'\`)\]*]*(?:\s|$)|$)|\s+(?:and|but|or|when|where|while|if|in|for|by|with|because|since|on|at|as|after|before|though|to|from|\w+ed)\b)`;
const GOES_WITH_IT = `(?:of|from|for|that|which|is|was|prompt|dialog|manager|field|file|store|hash|policy|reset|check|rule)${WORD_ENDS}`;
const words = (behind: string): RegExp => new RegExp(`^${behind}`, "i");
/** A password that is words. Behind the name of a key or a token such a sentence tells how it is, and here what it is. */
const PASSWORD_IN_WORDS: readonly Form[] = [
    // `the passphrase is …`, `the password that I typed was …`, `it has to be …`.
    [
        /$/,
        words(
            String.raw`(?:\s+(?:that\s+|which\s+)?(?:I|we|you|they|he|she)\s+\w+)?\s+(?:is|was|are|were|reads|equals|became|(?:\w+\s+){1,3}be)\s+(?!${SAID_OF_IT})\S`,
        ),
    ],
    // `I reset the passphrase to …`.
    [
        /\b(?:(?:re)?set|chang\w*|updat\w*|switch\w*|rotat\w*|ma[dk]e)\b[^.!?\n]*$/i,
        words(String.raw`\s+(?:from\s+\S+\s+)?(?:to|as|into)\s+(?!${SAID_OF_IT})\S`),
    ],
    // `the password changed to …`, `the password was reset from … to …`.
    [
        /$/,
        words(
            String.raw`(?:\s+\w+){0,2}\s+(?:(?:re)?set|chang\w*|updat\w*|switch\w*|rotat\w*)\s+(?:from\s+[^.!?\n]{1,80}?\s+)?(?:to|into)\s+(?!${SAID_OF_IT})\S`,
        ),
    ],
    // `it asks for the passphrase and I type …`.
    [
        /$/,
        words(
            String.raw`[^.!\n]{0,60}\b(?:typed?|enter(?:ed)?|answer(?:ed)?(?:\s+with)?|pasted?)\s+(?!${SAID_OF_IT})\S`,
        ),
    ],
    // `with the password …`, `passphrase … … …`, and words with two dashes between them.
    [
        /\b(?:with|using)\s+(?:(?:the|my|a|this)\s+)?\S*$/i,
        words(String.raw`\s+(?!${SAID_OF_IT}|${GOES_WITH_IT})\w`),
    ],
    [/passphrase$/i, words(String.raw`\s+(?!${SAID_OF_IT}|${GOES_WITH_IT})(?:\w+\s+){2}\w`)],
    [/$/, words(String.raw`[\s,(?]+["'(]?[^\s-]+-[^\s-]+-\w`)],
];
/** A value ahead of its name, which ends the text: `"value": "x", "name": "TOKEN"`, `x1y2z3 is my password`. */
const VALUE_AHEAD: readonly (readonly [hint: RegExp, value: RegExp])[] = [
    [/value/i, /(?<=\bvalue["'`]?\s*[:=]\s*)\S(?=[^{}]*name["'`]?\s*[:=]\s*["'`]?[^\s"'`]*$)/i],
    [
        /\d|-\S*-/,
        /(?<!\S)(?=\S*(?:\d|[^\s-]-[^\s-]+-\w))(?=\S*[a-z])\S{6,}(?=(?:\s+(?:is|as|was|be|will|should|must|for|my|the|a|our|your|new|old)){1,4}(?:\s+[\w-]+)?\s+\S*$)/i,
    ],
];
/** `I typed x y as the passphrase`. */
const WORDS_AHEAD =
    /(?<=\b(?:typed?|enter|entered|used?|using|chose|choose|picked?|gave|give|put|set|tried|try|took|take|made|make|sent|pasted?)\s+)\S.*(?=\s(?:as|for)\s+(?:(?:the|my|a|its|our|this)\s+)?(?:[\w-]+\s+)?\S*$)/i;
/** Signs that no reader sees: the colours of a terminal, and what comes along with a text from a page. */
const UNSEEN = new RegExp(
    String.raw`${String.fromCharCode(27)}\[[\d;]*[A-Za-z]|[\u200b\u2060\ufeff]`,
    "g",
);
/** The end of a part whose value goes on behind a blank line. */
const GOES_ON = /(?:[\\,;|+]|[\s,;&"'][\w.-]+\s*=|\b(?:basic|digest|negotiate))\s*$/i;

/** The name that `word` has once its escapes are read. A name is no longer than that. */
const nameOf = (word: string): string => decodeQuotedKey(word.slice(-200).replace(/\\+/g, "\\"));

/** Whether the value at `at` is a switch, or a count of `tokens`, and stands alone up to a comma or the end of its line. */
function tellsNothing(name: string, text: string, at: number): boolean {
    const last = keySegments(name).at(-1) ?? "";
    if (SHORT_NAME.test(last) || !keepsScalarValue(name, "1") || last === "authorization")
        return false;
    const value = last === "tokens" ? String.raw`\d[\d._]*` : "true|false|null|undefined";
    const alone = new RegExp(String.raw`^(?:${value})["'\`)}\];.|]*[ \t]*(?:,|\n|$)`);
    return alone.test(text.slice(at, at + 200));
}

/** Where the value begins that the word of `place` names, if that is the name of a secret. It is no further left than `from`. */
function valueAt(text: string, from: number, place: RegExpExecArray): number | undefined {
    const [full, word, closing, sign] = place;
    const name = nameOf(word);
    const last = keySegments(name).at(-1) ?? "";
    const isFlag = /^--?\w/.test(word);
    const isKey = /^keys?$/.test(last);
    const isNamed =
        SHORT_NAME.test(last) ||
        (isFlag || sign?.startsWith("=") ? textKeyNamesASecret(name) : isSecretKey(name));
    const end = place.index + full.length;
    const rest = text.slice(end, end + 200);
    if (sign?.startsWith("(") && SIGNS_IN.test(word) && TWO_TEXTS.test(rest)) return end;
    if (!isNamed && !isKey) return undefined;
    const ahead = text.slice(Math.max(place.index - 200, from), place.index);
    const upToName = `${ahead}${word.slice(-200)}`;
    const behindName = `${closing ?? ""}${rest}`;
    const has = (forms: readonly Form[]): boolean =>
        forms.some(([before, behind]) => behind.test(behindName) && before.test(upToName));
    const isOfAPassword = SHORT_NAME.test(last) || !keepsScalarValue(name, "1");
    const value =
        VALUE_AHEAD.map(([hint, pattern]) =>
            hint.test(ahead) ? pattern.exec(upToName) : null,
        ).find(Boolean) ??
        (isOfAPassword && /\s(?:as|for)\s/i.test(ahead) ? WORDS_AHEAD.exec(upToName) : null);
    if (value) return place.index - ahead.length + value.index;
    // `auth:login`, `token.ts:12`, `registry/token:latest` and `token::new` are names, and no pair.
    if (sign === ":" && full === `${word}:` && /^\S/.test(rest)) {
        if (/^[:/]/.test(rest) || last === "auth") return undefined;
        if (!isOfAPassword && (ahead.endsWith("/") || !(isKey || isSecretKey(last))))
            return undefined;
    }
    // `API key: x`. A bare `key:` is prose as often: `press any key: go on`.
    const phrase = /(?:[\w-]+[ \t]+){0,2}$/.exec(ahead.slice(-60))?.[0] ?? "";
    const hasValue =
        has(WITHOUT_A_SIGN) ||
        (isOfAPassword && has(PASSWORD_IN_WORDS)) ||
        ((isFlag || sign !== undefined) && (isNamed || isSecretKey(phrase + name)));
    if (!hasValue) return undefined;
    const blank = /[^\s:=|>]/g;
    blank.lastIndex = end;
    const at = blank.exec(text)?.index ?? text.length;
    return tellsNothing(name, text, at) ? undefined : at;
}

/** Where the first secret behind `from` begins, or, where its name ends the text, the end. */
function secretAt(text: string, from: number): number | undefined {
    let read = from;
    let isBehindProgram = false;
    PLACE.lastIndex = from;
    for (let place = PLACE.exec(text); place; place = PLACE.exec(text)) {
        const word: string | undefined = place[1];
        if (word === undefined) return place.index;
        const end = PLACE.lastIndex;
        if (LINE_END.test(text.slice(Math.max(read - 1, 0), place.index))) isBehindProgram = false;
        read = place.index + word.length;
        const key = PROVIDER_KEY.exec(word);
        if (key) return place.index + key.index;
        if (isBehindProgram && /^--?\w/.test(word)) return place.index;
        isBehindProgram ||= place[3] !== ":" && PROGRAM.test(word);
        const isBearer = /(?:^|\W)bearer$/i.test(word) && place[3] === undefined;
        const rest = isBearer ? text.slice(end, end + 200) : "";
        const at = isBearer
            ? NO_BEARER.test(rest)
                ? undefined
                : end + rest.length - rest.trimStart().length
            : valueAt(text, from, place);
        if (at !== undefined) return at;
        PLACE.lastIndex = end;
    }
    return undefined;
}

/** A place at which a cut can end: the line break ahead of it stays. */
interface Stop {
    readonly at: number;
    /** Only a cut that begins behind this place ends there. */
    readonly from: number;
}

/**
 * The blank lines outside a fence of code, where the next text begins at the margin, and the line that closes a fence,
 * for a cut that begins in it. An indented line behind a blank one is more of a list, a block or a header.
 */
function stopsOf(text: string): Stop[] {
    const stops: Stop[] = [];
    let fence: { readonly mark: string; readonly from: number } | undefined;
    let blank: number | undefined;
    let at = 0;
    for (const line of text.split("\n")) {
        const mark = /^[ \t>]*(`{3,}|~{3,})/.exec(line)?.[1];
        if (fence) {
            if (mark?.startsWith(fence.mark) && line.trimEnd().endsWith(mark)) {
                stops.push({ at: at - 1, from: fence.from });
                fence = undefined;
            }
        } else {
            if (blank !== undefined && /^\S/.test(line)) stops.push({ at: blank - 1, from: -1 });
            blank = /\S/.test(line) ? undefined : (blank ?? at);
            if (mark) fence = { mark, from: at };
        }
        at += line.length + 1;
    }
    return stops;
}

/** Whether a name of a secret, or another sign that more comes, stands at the end of `part`. */
function goesOn(part: string): boolean {
    const end = part.slice(-300);
    if (GOES_ON.test(end)) return true;
    let at = secretAt(end, 0);
    while (at !== undefined && at < end.length) at = secretAt(end, at + 1);
    return at !== undefined;
}

const isOdd = (text: string, sign: string): boolean =>
    (text.match(new RegExp(sign, "g"))?.length ?? 0) % 2 === 1;

/**
 * Whether a quote or a bracket is open at the end of `part`, by a plain count. Of a sign that is none of these it says so
 * too. Quotes are counted from the start of the `paragraph`, since a closing one can belong to a text that opens ahead of
 * the name, and by themselves as well where the value begins with one.
 */
function isLeftOpen(part: string, paragraph: string): boolean {
    let depth = 0;
    for (const [bracket] of part.matchAll(/[[\](){}“”«»]/g))
        depth = /[[({“«]/.test(bracket) ? depth + 1 : Math.max(depth - 1, 0);
    // An apostrophe is none. A quote behind a backslash counts in one text and not in another.
    const apostrophe = String.raw`(?!(?<=\w')(?:s|t|re|ve|ll|d|m)\b)`;
    const quotes = [
        `"`,
        String.raw`(?<!\\)"`,
        `"""|'''`,
        `'${apostrophe}`,
        String.raw`(?<!\\)'${apostrophe}`,
    ];
    // One of these that the value begins with. Another closes what Markdown opened ahead of the name.
    if (/^`(?!``)/.test(part)) quotes.push("`");
    const isQuoted = /^[\w$@]{0,2}\\*["'`]/.test(part);
    return (
        depth > 0 ||
        quotes.some((quote) => isOdd(paragraph, quote) || (isQuoted && isOdd(part, quote)))
    );
}

/** No secret, though it stands where one begins. */
const NO_SECRET = /^(?:bearer|basic|digest|negotiate|undefined|redacted)$/i;

/** The words by which the secret at the start of `part` is known again where nothing names it. */
function wordsOf(part: string): string[] {
    const [first = "", second = ""] = part.slice(0, 300).split(/\s+/, 2);
    const pieces = `${first} ${second}`.split(/[\s"'`,;:=@/&?<>(){}[\]|\\]+/).filter(Boolean);
    const whole = first.replace(/^["'`(<[{]+|["'`,;)>\]}.]+$/g, "");
    return [whole, ...pieces.map((piece) => piece.replace(/^-\w?/, ""))].filter(
        (word, index) =>
            word.length >= 6 && (index < 2 || /\d/.test(word)) && !NO_SECRET.test(word),
    );
}

/** Cuts from each secret to the next blank line, in a fence to its end, and to the end of the text where a value is left open. */
function cutSecrets(value: string, found = new Set<string>()): string {
    // The name in a mark would be read as one.
    const text = value.replace(new RegExp(MARK, "g"), PUBLIC_MARK);
    const stops = stopsOf(text);
    let shown = "";
    let copied = 0;
    let next = 0;
    for (let start = secretAt(text, 0); start !== undefined && start < text.length; ) {
        let end = text.length;
        for (; next < stops.length && end === text.length; next++) {
            const { at, from } = stops[next];
            if (at > start && from < start && !goesOn(text.slice(start, at))) end = at;
        }
        const ahead = text.slice(copied, start);
        const part = text.slice(start, end);
        const paragraph = ahead.slice(ahead.lastIndexOf("\n\n") + 1) + part;
        // A part that is a mark and no more was cut before.
        if (part !== PUBLIC_MARK && isLeftOpen(part, paragraph)) end = text.length;
        // One cut can hold several secrets, and each is known again by its own words.
        for (
            let at: number | undefined = start;
            at !== undefined && at < end;
            at = secretAt(text, at + 1)
        )
            for (const word of wordsOf(text.slice(at, end))) found.add(word);
        shown += ahead + PUBLIC_MARK;
        copied = end;
        start = secretAt(text, end);
    }
    return shown + text.slice(copied);
}

/**
 * What a user typed, for an issue that anybody can read. It does not ask where a secret ends, since an end that is read
 * wrongly shows a part of it and cannot be taken back: from the first sign of one everything goes, to the next blank
 * line. The signs are read ahead of the private masks, which could hide one, and once more behind them, since each
 * mark that those write is a sign too. A secret that is said again without its name is known by its first words, where one
 * of them is long enough. So it is in `beside`, the other text of the same issue. Of a text longer than a report its
 * beginning alone is read and shown.
 */
export function sanitizePublicText(value: string, beside = ""): string {
    const isCut = value.length > PUBLIC_READS;
    const plain = (text: string): string =>
        cutAt(text, PUBLIC_READS)
            .replace(/\r\n?/g, "\n")
            .replace(UNSEEN, "")
            .replace(PRIVATE_KEY, PUBLIC_MARK);
    const found = new Set<string>();
    cutSecrets(plain(beside), found);
    let shown = cutSecrets(plain(value), found);
    if (found.size > 0)
        shown = shown.replace(new RegExp([...found].map(escapeRegex).join("|"), "g"), PUBLIC_MARK);
    return `${cutSecrets(sanitizeDiagnosticText(shown))}${isCut ? "…" : ""}`;
}
