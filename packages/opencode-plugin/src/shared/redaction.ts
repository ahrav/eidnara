import { homedir, userInfo } from "node:os";

/** The two shapes of a mask that stands for a secret: a copy of `REDACTION_TOKEN_MARKERS` in `crates/context-core/src/redaction.rs`, to be changed with it. */
export const MASK = /<REDACTED:|_REDACTED>/;

/** Escape a literal string for interpolation into a RegExp. */
export function escapeRegex(value: string): string {
    return value.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
}

// Whole-segment match: a key names a secret when one of its segments (split on separators
// and case changes) IS one of these words; `keyboard` and `monkey` have no secret segment.
// `passwd` extends the Rust key gate's `LABEL_WORDS`; `pwd` is excluded because `PWD` and `OLDPWD` identify working directories (`isPwdSecret`).
export const SECRET_WORDS = [
    "key",
    "token",
    "secret",
    "password",
    "passwd",
    "auth",
    "authorization",
    "bearer",
    "credential",
];
// Label words for key matching only; the fixture-pinned `SECRET_WORDS` stays unchanged.
const SECRET_WORD_ALIASES = ["cookie", "passcode", "passphrase"];
/** Words that name a secret at the end of a longer one too, as in `PGPASSWORD` and `clientsecret`; `key` ends `monkey`. */
const JOINED_SECRET_WORD = "(?:password|passwd|passphrase|secret|credential)s?$";
const SECRET_SEGMENT_PATTERN = new RegExp(
    `^(?:${[...SECRET_WORDS, ...SECRET_WORD_ALIASES].map((w) => `${w}s?`).join("|")})$|${JOINED_SECRET_WORD}`,
    "i",
);

/** What a key has to hold before it is read at all; `cookie` is left to the rule for its header. */
const SECRET_WORD_ALTERNATION = [...SECRET_WORDS, "passcode", "passphrase", "pwd"].join("|");
const ASSIGNMENT_KEY_RUN = "[A-Za-z0-9_.-]";
/**
 * A quoted body spans escape pairs so `"a\"b"` is one value rather than a value and a tail. It is read
 * a run at a time: a choice for each letter keeps a way back for each, and where a long value uses up
 * the engine's room the match fails with no error, and with it the masking of all that stands behind.
 * An escape still keeps one, so a value with some hundred thousand escapes uses the room up as before.
 */
const DOUBLE_QUOTED_BODY = String.raw`[^"\\\n]*(?:\\.[^"\\\n]*)*`;
const SINGLE_QUOTED_BODY = String.raw`[^'\\\n]*(?:\\.[^'\\\n]*)*`;
const BACKTICK_QUOTED_BODY = String.raw`[^\`\\\n]*(?:\\.[^\`\\\n]*)*`;
/** A bare value reads escape pairs as one character so `before\ AFTER` is one shell word. */
const BARE_VALUE = String.raw`(?:[^\s'"\`\\]+(?:\\.[^\s'"\`\\]*)*|(?:\\.[^\s'"\`\\]*)+)`;
/** The characters of an HTTP `token`: an auth scheme or parameter name such as `AWS4-HMAC-SHA256` or `Foo+Bar`. */
const HTTP_TOKEN = "[A-Za-z0-9!#$%&*+.^_|~-]+";
/**
 * HTTP authentication schemes whose credential follows as the next word or parameter list: the
 * IANA registry plus the vendor schemes that appear in service logs. Longer names precede their
 * prefixes so `AWS4-HMAC-SHA256` is not read as `AWS`.
 */
const AUTH_SCHEME_NAMES =
    "(?:AWS4-HMAC-SHA256|AWS|Bearer|Basic|Digest|Token|ApiKey|Api-Key|Negotiate|NTLM|Hawk|OAuth|SharedKeyLite|SharedKey|Signature|HMAC-SHA256|HMAC|SCRAM-SHA-256|SCRAM-SHA-1|DPoP|GNAP|HOBA|Mutual|PrivateToken|Concealed|vapid|GoogleLogin|SSWS)";
const AUTH_SCHEME_PATTERN = new RegExp(`^${AUTH_SCHEME_NAMES}$`, "i");
/** One `name=value` parameter of a `Digest`-style header, with the whitespace RFC 7235 allows around `=`; a quoted value reads escape pairs as one character so `username="a\"b"` does not end at the escaped quote. */
const AUTH_PARAM = String.raw`${HTTP_TOKEN}\s*=\s*(?:"${DOUBLE_QUOTED_BODY}"|[^\s,"]+)`;
/** A PEM header with no footer stops the body scan here, or at the next header, instead of reading to the end of the input. */
const PEM_BODY_MAX = 16_384;

/** `separateWords` splits camel case so `apiKey` yields the same segments as `api_key` and preserves acronym runs in `URLToken`. */
function separateWords(key: string): string {
    return key.replace(/([a-z0-9])([A-Z])/g, "$1_$2").replace(/([A-Z])([A-Z][a-z])/g, "$1_$2");
}

export function keySegments(key: string): string[] {
    return separateWords(key)
        .toLowerCase()
        .split(/[^a-z0-9]+/)
        .filter(Boolean);
}

function isLabelWord(segment: string): boolean {
    return SECRET_SEGMENT_PATTERN.test(segment);
}

function isLabelSegment(segment: string): boolean {
    return isLabelWord(segment) || SECRET_QUALIFIERS.has(segment);
}

function redactionTypeForKey(key: string): string {
    const named = (segment: string) => isLabelSegment(segment) || segment === "pwd";
    return keySegments(key).filter(named).join("_") || "secret";
}

// Do not redact numeric, boolean, null, or undefined values solely because their key contains a secret word.
function isNonSecretScalarValue(value: string): boolean {
    const v = value.trim();
    if (v === "true" || v === "false" || v === "null" || v === "undefined") return true;
    return /^[+-]?\d+(?:\.\d+)?(?:[eE][+-]?\d+)?$/.test(v);
}

// A number under one of these words is a PIN or a numeric password; one under `token` or `key` is a
// count (`max_tokens: 4096`). `isSecretKey` alone cannot tell them apart.
const PIN_BEARING_SEGMENT_PATTERN = new RegExp(
    `${JOINED_SECRET_WORD}|^(?:pwd|cookie|pin|pincode|passcode)s?$`,
);

/** Whether `value` is a number under a key that names a password, a PIN, or a secret like them. */
function isSecretNumber(key: string, value: string): boolean {
    return (
        /^[+-]?\d/.test(value.trim()) &&
        isNonSecretScalarValue(value) &&
        keySegments(key).some((segment) => PIN_BEARING_SEGMENT_PATTERN.test(segment))
    );
}

/** `PWD=/srv` is a working directory and `Pwd=hunter2` a password, so the value decides: a directory starts as a path does, and `$` or `<` starts a reference. */
const DIRECTORY_START_PATTERN = /^["'`]?(?:$|[/~.$%<]|[A-Za-z]:[\\/]|\\\\)/;

/** Whether `key` ends in the word `pwd` and `value`, or its first characters, is no directory. */
function isPwdSecret(key: string, value: string): boolean {
    return keySegments(key).at(-1) === "pwd" && !DIRECTORY_START_PATTERN.test(value);
}

/** Whether `value` is a secret under a key that `isSecretKey` does not take for one. */
export function isSecretScalar(key: string, value: string): boolean {
    return isSecretNumber(key, value) || isPwdSecret(key, value);
}

/** Whether a scalar under a secret-shaped key stays visible: booleans and null always, numbers unless the key names a password-like secret. */
export function keepsScalarValue(key: string, value: string): boolean {
    return isNonSecretScalarValue(value) && !isSecretNumber(key, value);
}

export const SECRET_QUALIFIERS = new Set([
    "api",
    "access",
    "signing",
    "signature",
    "webhook",
    "encryption",
    "hmac",
    "master",
    "refresh",
    "private",
    "client",
    "auth",
    "authorization",
    "secret",
    "bearer",
    "session",
    "service",
    "x",
    "openai",
    "anthropic",
    "google",
    "github",
    "huggingface",
    "aws",
    "azure",
    "db",
    "database",
    "admin",
    "root",
    "app",
    "application",
    "consumer",
    "oauth",
    "jwt",
    "shared",
    "user",
    "vault",
    "gcp",
    "gitlab",
    "slack",
    "stripe",
    "twilio",
]);

/** Words that follow a label word without qualifying it, so `key_value` and `keyid` reduce to the bare `key` label. */
const LABEL_AFFIXES = new Set([
    "b64",
    "base64",
    "data",
    "env",
    "file",
    "hash",
    "hex",
    "id",
    "name",
    "path",
    "plain",
    "prefix",
    "ref",
    "string",
    "text",
    "value",
]);

/** Segments that mark a key as published rather than secret, as in `public_key`. */
const NON_SECRET_KEY_MARKERS = new Set(["public", "pubkey", "publishable"]);

/** Bounds separator-free cover spans to the longest vocabulary word plus a plural suffix. */
const MAX_VOCABULARY_WORD_LENGTH = "authorization".length + 1;

function isBareKeyLabel(label: string): boolean {
    return label === "key" || label === "keys";
}

function namesAVocabularyWord(word: string): boolean {
    const stem = word.endsWith("s") ? word.slice(0, -1) : word;
    return (
        isLabelWord(word) ||
        SECRET_QUALIFIERS.has(word) ||
        LABEL_AFFIXES.has(word) ||
        LABEL_AFFIXES.has(stem)
    );
}

function vocabularyReach(joined: string, reverse: boolean): boolean[] {
    const reach = new Array<boolean>(joined.length + 1).fill(false);
    reach[reverse ? joined.length : 0] = true;
    for (let step = 0; step <= joined.length; step++) {
        const at = reverse ? joined.length - step : step;
        if (!reach[at]) continue;
        for (let span = 1; span <= MAX_VOCABULARY_WORD_LENGTH; span++) {
            const start = reverse ? at - span : at;
            const end = reverse ? at : at + span;
            if (start < 0 || end > joined.length) break;
            if (namesAVocabularyWord(joined.slice(start, end))) {
                reach[reverse ? start : end] = true;
            }
        }
    }
    return reach;
}

/** A separator-free name (`apikey`, `OPENAIAPIKEY`) is a credential when vocabulary words cover the whole name and the cover holds a label word plus a label segment other than `key`; `keyvalue` reduces to the bare key and `monkey` has no cover. */
function undelimitedNamesACredential(joined: string): boolean {
    const fromStart = vocabularyReach(joined, false);
    const toEnd = vocabularyReach(joined, true);
    if (!fromStart[joined.length]) return false;
    let namesALabel = false;
    let namesAQualifiedSegment = false;
    for (let start = 0; start < joined.length; start++) {
        if (!fromStart[start]) continue;
        const last = Math.min(start + MAX_VOCABULARY_WORD_LENGTH, joined.length);
        for (let end = start + 1; end <= last; end++) {
            if (!toEnd[end]) continue;
            const word = joined.slice(start, end);
            if (!namesAVocabularyWord(word)) continue;
            namesALabel ||= isLabelWord(word);
            namesAQualifiedSegment ||= isLabelSegment(word) && !isBareKeyLabel(word);
        }
    }
    return namesALabel && namesAQualifiedSegment;
}

/** `isSecretKey` mirrors `secret_shaped_json_key` in `crates/context-core/src/redaction.rs`, whose vocabulary lists `SECRET_QUALIFIERS` and `LABEL_AFFIXES` copy: a label-word segment marks the key unless a public marker is present or the label reduces to the bare `key`, which names a map entry (`target_key`, `key_id`) rather than a credential. It takes `passcode`, `passphrase`, and `JOINED_SECRET_WORD` beyond that vocabulary. */
export function isSecretKey(key: string): boolean {
    const segments = keySegments(key);
    if (segments.length === 0) return false;
    if (segments.some((segment) => NON_SECRET_KEY_MARKERS.has(segment))) return false;
    if (segments.some(isLabelWord)) {
        return !isBareKeyLabel(redactionTypeForKey(key));
    }
    return undelimitedNamesACredential(segments.join(""));
}

/** `isSecretKey` without the bare-`key` carve-out: `key=` in a log line has no map to be an entry of, while `author` and `monkey` hold no label segment and stay visible. */
export function textKeyNamesASecret(key: string): boolean {
    const segments = keySegments(key);
    if (segments.some((segment) => NON_SECRET_KEY_MARKERS.has(segment))) return false;
    return segments.some(isLabelWord) || undelimitedNamesACredential(segments.join(""));
}

/**
 * The `key: value` form is prose as often as YAML, so it keeps the bare-`key` carve-out of
 * `isSecretKey` (`key: press any`), and an `Authorization` header is left to the header rule,
 * which has already rewritten its credential.
 */
function colonSeparatedKeyNamesASecret(key: string, separator: string): boolean {
    if (keySegments(key).includes("authorization")) return false;
    if (!separator.includes(":")) return textKeyNamesASecret(key);
    return isSecretKey(key);
}

/** A value in quotes, or one with a digit near its start that is not a port, a position, or a version. */
const CREDENTIAL_SHAPE_PATTERN = /["'`]|(?!\d[\d.]*(?![\w-]))[^\s,;)}\]"'`]{0,256}?\d/y;

/**
 * Whether the assignment of `key`, which starts at `keyStart`, gives a secret at `valueStart`. Without
 * a space behind its colon a pair is as often a name (`auth:login`, `token.ts:12`) or the host of a
 * URL, so there the last word of the key has to be the label, and the value of any but a
 * password-like key has to look like a credential. So has the value in `pwd: command not found`.
 */
function assignsASecret(
    text: string,
    keyStart: number,
    key: string,
    separator: string,
    valueStart: number,
): boolean {
    const looksLikeACredential = () => {
        CREDENTIAL_SHAPE_PATTERN.lastIndex = valueStart;
        return CREDENTIAL_SHAPE_PATTERN.test(text);
    };
    if (isPwdSecret(key, text.slice(valueStart, valueStart + 4))) {
        return !separator.includes(":") || keySegments(key).length > 1 || looksLikeACredential();
    }
    if (!colonSeparatedKeyNamesASecret(key, separator)) return false;
    if (separator !== ":") return true;
    if (text.startsWith("//", keyStart - 2)) return false;
    const last = keySegments(key).at(-1) ?? "";
    return isLabelWord(last) && (PIN_BEARING_SEGMENT_PATTERN.test(last) || looksLikeACredential());
}

/** Role account names are not redacted: they occur in ordinary text and name no person. */
const ROLE_ACCOUNT_NAMES = new Set(["root", "nobody", "unknown", "user"]);

/**
 * Returns empty strings if the process cannot read the home directory or username.
 * `userInfo()` throws when the current uid has no passwd entry.
 */
function hostIdentity(): { home: string; username: string } {
    let home = "";
    let username = "";
    try {
        home = homedir().replace(/[\\/]+$/, "");
    } catch {}
    try {
        username = userInfo().username;
    } catch {}
    return { home, username };
}

/** Whether `home` names a directory below a filesystem or drive root, such as `/home/x` or `C:\Users\x`. */
function isRedactableHome(home: string): boolean {
    return /^(?:[A-Za-z]:)?[\\/][^\\/]+/.test(home);
}

const IDENTIFIER_CHAR = "[A-Za-z0-9_]";
/** The end of a path segment. A letter, a digit, `_` or `-` continues the segment, alone or behind dots. */
const PATH_END = String.raw`(?![\w-]|\.+[\w-])`;
/** A home-directory segment: everything up to a separator, without trailing punctuation. */
const HOME_SEGMENT = String.raw`[^/\\\s"'\`]*[^/\\\s"'\`.,;:)\]]`;
/** A home-directory name that may hold spaces (`John Doe`), read only when a separator follows its last word; the words exclude the characters Windows forbids in a name so a run cannot cross into a second path. */
const SPACED_HOME_SEGMENT = String.raw`[^\\/:*?"<>|\s]+(?: [^\\/:*?"<>|\s]+)*(?=[\\/])`;
const HOME_NAME = `(?:${SPACED_HOME_SEGMENT}|${HOME_SEGMENT})`;

export function sanitizePathString(value: string): string {
    const { home, username } = hostIdentity();
    let sanitized = value;
    if (isRedactableHome(home)) {
        // Only a whole path prefix is the home directory: `/home/zed/x` is, `/home/zedd` is not.
        // A drive path compares case-insensitively because Windows paths do.
        sanitized = sanitized.replace(
            new RegExp(
                `(^|(?!${IDENTIFIER_CHAR}).)${escapeRegex(home)}${PATH_END}`,
                /^[A-Za-z]:/.test(home) ? "gi" : "g",
            ),
            "$1~",
        );
    }
    // The drive and UNC form goes first: `C:/Users/John Doe/x` also matches `/Users/John`, which
    // would leave ` Doe` behind.
    sanitized = sanitized
        .replace(
            new RegExp(`((?:[A-Za-z]:|\\\\\\\\[^\\\\/\\s]+)[\\\\/]Users[\\\\/])${HOME_NAME}`, "gi"),
            "$1<USER>",
        )
        .replace(new RegExp(`/Users/${HOME_NAME}`, "gi"), "/Users/<USER>")
        .replace(new RegExp(`/home/${HOME_NAME}`, "gi"), "/home/<USER>");
    if (username && !ROLE_ACCOUNT_NAMES.has(username.toLowerCase())) {
        // Only a whole word is the username: `zed's` is, `zedd` is not.
        sanitized = sanitized.replace(
            new RegExp(
                `(^|(?!${IDENTIFIER_CHAR}).)${escapeRegex(username)}(?!${IDENTIFIER_CHAR})`,
                "g",
            ),
            "$1<USER>",
        );
    }
    return sanitized;
}

function authorizationReplacement(
    _full: string,
    prefix: string,
    scheme: string | undefined,
    space: string | undefined,
): string {
    return scheme !== undefined && space !== undefined
        ? `${prefix}${scheme}${space}<REDACTED:${scheme.toLowerCase()}>`
        : `${prefix}<REDACTED:authorization>`;
}

function quotedAwareAuthorizationReplacement(
    full: string,
    prefix: string,
    scheme: string | undefined,
    space: string | undefined,
    quote: string | undefined,
): string {
    return quote !== undefined
        ? `${prefix}${quote}<REDACTED:authorization>${quote}`
        : authorizationReplacement(full, prefix, scheme, space);
}

const QUOTED_ARGUMENT = `"${DOUBLE_QUOTED_BODY}"|'[^'\\n]*'`;

/** A gap between two signs of JSON, also where that stands in a string and a line break is written out. */
const JSON_GAP = String.raw`(?:\s|\\+[nrt])*`;

/** The key of a connection to the daemon is a list of bytes in its file. A few numbers under a `key` are none. */
const KEY_BYTES = String.raw`(keys?(?:\\*["'\`])?${JSON_GAP}[:=]${JSON_GAP})\[(?:${JSON_GAP}\d{1,3}${JSON_GAP},){7,}(?:${JSON_GAP}\d{1,3})?${JSON_GAP}\]?`;
const HOLDS_KEY_BYTES = new RegExp(KEY_BYTES, "i");

type TextPattern = {
    readonly pattern: RegExp;
    readonly replacement: string | ((match: string, ...groups: string[]) => string);
};

const SECRET_TEXT_PATTERNS: readonly TextPattern[] = [
    {
        pattern: new RegExp(KEY_BYTES, "gi"),
        replacement: "$1[<REDACTED:key>]",
    },
    {
        pattern: new RegExp(
            `-----BEGIN[ A-Z0-9_-]{0,100}PRIVATE KEY(?: BLOCK)?-----(?:(?!-----BEGIN)[\\s\\S]){0,${PEM_BODY_MAX}}?-----END[ A-Z0-9_-]{0,100}PRIVATE KEY(?: BLOCK)?-----`,
            "gi",
        ),
        replacement: "<PRIVATE_KEY_REDACTED>",
    },
    {
        pattern: /\bsk-ant-(?:api03-)?[A-Za-z0-9_-]{32,}/g,
        replacement: "<ANTHROPIC_API_KEY_REDACTED>",
    },
    {
        pattern: /\bsk-(?:proj-)?[A-Za-z0-9_-]{32,}/g,
        replacement: "<OPENAI_API_KEY_REDACTED>",
    },
    {
        pattern: /\bgithub_pat_[A-Za-z0-9_]{20,}/g,
        replacement: "<GITHUB_PAT_REDACTED>",
    },
    {
        pattern: /\b(?:gh[opsu]|ghr)_[A-Za-z0-9]{30,}/g,
        replacement: "<GITHUB_TOKEN_REDACTED>",
    },
    {
        pattern: /\bhf_[A-Za-z0-9]{30,}/g,
        replacement: "<HUGGINGFACE_TOKEN_REDACTED>",
    },
    {
        pattern: /\b(?:AKIA|ASIA)[0-9A-Z]{16}(?![A-Za-z0-9])/g,
        replacement: "<AWS_ACCESS_KEY_ID_REDACTED>",
    },
    {
        pattern: /\b(?:xoxe\.xox[bp]|xox[abceoprsuv]|xapp)-[A-Za-z0-9-]{10,}/g,
        replacement: "<SLACK_TOKEN_REDACTED>",
    },
    {
        pattern: /\bAIza[A-Za-z0-9_-]{35}(?![A-Za-z0-9])/g,
        replacement: "<GOOGLE_API_KEY_REDACTED>",
    },
    {
        pattern: /\b(?:sk|rk)_(?:test|live|prod)_[A-Za-z0-9]{10,99}(?![A-Za-z0-9])/g,
        replacement: "<STRIPE_KEY_REDACTED>",
    },
    {
        // Header form. A known scheme is kept and the credential after it is replaced, whether it
        // is one opaque token (`Bearer`, `Basic`) or a `name=value` list (`Digest`). The credential
        // has no minimum length once the header names it: `Basic YTpi` encodes `a:b`. The gap
        // after the scheme stays on the header line so the next header's name is not consumed.
        // A quoted value (`Authorization: "Bearer x"` in YAML or JSON-like text) is replaced whole
        // inside its quotes. Any other value is a credential with no scheme and is redacted up to
        // the next field: a `,` or `;`, a line end, or a following `name:`/`name=`.
        pattern: new RegExp(
            `\\b(Authorization\\s*:\\s*)(?:(${AUTH_SCHEME_NAMES})([ \\t]+)(?:${AUTH_PARAM}(?:\\s*,\\s*${AUTH_PARAM})*|[A-Za-z0-9._~+/=-]+)|(["'])(?:${DOUBLE_QUOTED_BODY}|[^'\\n]*)\\4|(?!${AUTH_SCHEME_NAMES}(?![A-Za-z0-9._~+/=-]))[A-Za-z0-9._~+/=-]+(?:[ \\t]+(?![A-Za-z][A-Za-z0-9_-]*[ \\t]*[:=])[^\\s,;]+)*)`,
            "gi",
        ),
        replacement: quotedAwareAuthorizationReplacement,
    },
    {
        // Assignment form (`Authorization=Bearer x` in an environment dump). Only a known scheme
        // takes the following token or parameter list as its credential; any other first token is
        // the credential itself and ends at whitespace, so `Authorization=abc123 OTHER=v` keeps `OTHER=v`.
        pattern: new RegExp(
            `\\b(Authorization\\s*=\\s*)(?:(${AUTH_SCHEME_NAMES})([ \\t]+)(?:${AUTH_PARAM}(?:\\s*,\\s*${AUTH_PARAM})*|[A-Za-z0-9._~+/=-]+)|(["'])(?:${DOUBLE_QUOTED_BODY}|[^'\\n]*)\\4|[^\\s]+)`,
            "gi",
        ),
        replacement: quotedAwareAuthorizationReplacement,
    },
    {
        // `Cookie` carries `name=value` pairs and every value is a credential; `Set-Cookie`
        // carries one pair followed by attributes (`Path=/`), so only its first value goes.
        pattern: /\b(Set-Cookie|Cookie)(\s*:[ \t]*)([^\r\n]+)/gi,
        replacement: (_full: string, header: string, separator: string, cookies: string) =>
            `${header}${separator}${
                header.toLowerCase() === "cookie"
                    ? cookies.replace(/=[^;]*/g, "=<REDACTED:cookie>")
                    : cookies.replace(/^([^=;]+=)[^;]*/, "$1<REDACTED:cookie>")
            }`,
    },
    {
        // The parts are read as one run, since a dash ahead of an `eyJ` could begin a token too.
        pattern: /(?<![A-Za-z0-9_-])[A-Za-z0-9_-]+(?:\.[A-Za-z0-9_-]+){2,}/g,
        replacement: (run: string) => {
            const parts = run.split(".");
            for (let at = 0; at + 2 < parts.length; at += 1) {
                const from = parts[at].search(/\beyJ./);
                if (from >= 0) parts.splice(at, 3, `${parts[at].slice(0, from)}<JWT_REDACTED>`);
            }
            return parts.join(".");
        },
    },
    {
        // URL userinfo, in a full or protocol-relative (`//user:pw@host`) URL: the user name,
        // which may be empty, stays to identify the account; the password goes.
        // The password runs to the last `@` before the host so a password containing `@` is
        // redacted whole.
        pattern: /(\/\/[^\s/:@"'`]*:)[^\s/"'`]+@/g,
        replacement: "$1<REDACTED:password>@",
    },
];

/** The rest of an argument without quotes. A blank behind a backslash is a part of it. */
const BARE_REST = String.raw`[^\s\\]*(?:\\[\s\S][^\s\\]*)*`;

/**
 * The secret behind an option. Without quotes it goes to the next blank, so it can take in the name of a secret behind it,
 * as in `-px;DB_PWD="y z"`. That one is masked ahead of these, or its end would stay with no name.
 */
const OPTION_PATTERNS: readonly TextPattern[] = [
    // `--api-key abc` / `--password "a b"`: the value after a secret-bearing flag; a value beginning
    // with `-` is the next flag. The flag is read once: a long one can hold many of these words.
    {
        pattern: new RegExp(
            String.raw`(^|\s)(--?(?=[A-Za-z0-9_-]*(?:${SECRET_WORD_ALTERNATION}|cookie))(?=([A-Za-z0-9_-]+))\3)(\s+)(?:"(${DOUBLE_QUOTED_BODY})"|'([^'\n]*)'|((?:[^\s"'\\-]|\\[\s\S])${BARE_REST}))`,
            "gi",
        ),
        replacement: (
            full: string,
            lead: string,
            flag: string,
            _name: string,
            space: string,
            doubleQuoted: string | undefined,
            singleQuoted: string | undefined,
            bare: string | undefined,
        ) => {
            const key = flag.replace(/^--?/, "");
            const value = doubleQuoted ?? singleQuoted ?? bare ?? "";
            if (!(textKeyNamesASecret(key) || isPwdSecret(key, value))) return full;
            if (keepsScalarValue(key, value)) return full;
            const q = doubleQuoted !== undefined ? '"' : singleQuoted !== undefined ? "'" : "";
            return `${lead}${flag}${space}${q}<REDACTED:${redactionTypeForKey(key)}>${q}`;
        },
    },
    // The two programs that take a password behind a letter, where it stands on their line: `mysql -p`, with nothing
    // between, and `curl -u name:password`.
    {
        pattern: new RegExp(
            String.raw`\b((?:mysql|mariadb)[\w.-]{0,20}[ \t](?:[^\n|;&]{0,254}[ \t])??-p)(?:${QUOTED_ARGUMENT}|(?:[^\s"'$|;&\\-]|\\[\s\S])${BARE_REST})`,
            "g",
        ),
        replacement: "$1<REDACTED:password>",
    },
    {
        pattern: new RegExp(
            String.raw`\b(curl(?:\.exe)?[ \t](?:[^\n|;]{0,1000}[ \t])??(?:-[A-Za-z]{0,20}[uU]|--(?:proxy-)?user)[ \t=]?)(?:${QUOTED_ARGUMENT}|[^\s"':]*:(?=\S)${BARE_REST})`,
            "g",
        ),
        replacement: "$1<REDACTED:password>",
    },
];

const BARE_WORD_PATTERN = /[A-Za-z0-9_][A-Za-z0-9_.-]*/y;

function isWordStart(code: number): boolean {
    return (
        (code >= 48 && code <= 57) || // 0-9
        (code >= 65 && code <= 90) || // A-Z
        (code >= 97 && code <= 122) || // a-z
        code === 95 // _
    );
}

/**
 * Reads the `[…]` or `{…}` value opening at `start` under `key`: the index just past its closing
 * bracket and whether it carries text. A value nothing closes runs to the end of the text and counts
 * as text, so a credential that cannot be inspected is redacted rather than shown. Text is a
 * non-empty quoted string or a bare word that is neither a key (followed by `:`) nor a scalar that
 * stays under `key`: `{"input": 100, "output": 200}` under `tokens` holds counts, `[1234]` under
 * `credentials` and `{"value": "hunter2"}` are credentials.
 */
function structuredValue(
    text: string,
    start: number,
    key: string,
): { end: number; carriesText: boolean } {
    let depth = 0;
    let carriesText = false;
    const isKey = (from: number): boolean => {
        let at = from;
        while (at < text.length && /[ \t\r\n]/.test(text[at])) at++;
        return text[at] === ":";
    };
    for (let at = start; at < text.length; at++) {
        const code = text.charCodeAt(at);
        if (code === 34 || code === 39) {
            // `"` or `'`
            const close = quotedStringEnd(text, at);
            if (close < 0) return { end: text.length, carriesText: true };
            if (!carriesText && close - at > 2 && !isKey(close)) carriesText = true;
            at = close - 1;
        } else if (!carriesText && isWordStart(code)) {
            // Once text is found only the brackets matter, so words are no longer classified.
            BARE_WORD_PATTERN.lastIndex = at;
            const word = BARE_WORD_PATTERN.exec(text)?.[0] ?? text[at];
            const after = at + word.length;
            if (!isKey(after) && !keepsScalarValue(key, word)) carriesText = true;
            at = after - 1;
        } else if (code === 91 || code === 123) {
            // `[` or `{`
            depth++;
        } else if (code === 93 || code === 125) {
            // `]` or `}`
            depth--;
            if (depth === 0) return { end: at + 1, carriesText };
        }
    }
    return { end: text.length, carriesText: true };
}

/**
 * The mark that stands in JSON for `value` where the name `key` makes a secret of it, by the rules for a text that has the
 * two behind each other. `undefined` where it can be shown: a switch, a count, or a list or a record of these.
 */
export function markUnderKey(key: string, value: unknown): string | undefined {
    const isNamed = textKeyNamesASecret(key);
    let isSecret: boolean;
    if (value !== null && typeof value === "object") {
        const text = isNamed ? JSON.stringify(value) : "";
        isSecret =
            isNamed &&
            (structuredValue(text, 0, key).carriesText || HOLDS_KEY_BYTES.test(`${key}=${text}`));
    } else {
        const text = String(value);
        isSecret = isSecretScalar(key, text) || (isNamed && !keepsScalarValue(key, text));
    }
    return isSecret ? `<REDACTED:${redactionTypeForKey(key)}>` : undefined;
}

/** The index just past the quote closing the string that opens at `start`, or -1 when none does; escape pairs are one character. */
function quotedStringEnd(text: string, start: number): number {
    const quote = text[start];
    for (let at = start + 1; at < text.length; at++) {
        if (text[at] === "\\") at++;
        else if (text[at] === quote) return at + 1;
    }
    return -1;
}

/**
 * Returns the index of the line break that ends a YAML block scalar whose indicator ends at
 * `indicatorEnd`: the body is every following line that is blank or indented deeper than
 * `keyIndent`. Returns the text length when the block runs to the end.
 */
function blockScalarEnd(text: string, indicatorEnd: number, keyIndent: number): number {
    let end = text.indexOf("\n", indicatorEnd);
    if (end < 0) return text.length;
    while (end < text.length) {
        const lineStart = end + 1;
        const lineEnd = text.indexOf("\n", lineStart);
        const line = text.slice(lineStart, lineEnd < 0 ? text.length : lineEnd);
        if (line.trim() !== "" && line.length - line.trimStart().length <= keyIndent) return end;
        if (lineEnd < 0) return text.length;
        end = lineEnd;
    }
    return end;
}

const SIMPLE_ESCAPES: Record<string, string> = {
    n: "\n",
    r: "\r",
    t: "\t",
    b: "\b",
    f: "\f",
    v: "\v",
    "0": "\0",
};

/**
 * The name that a quoted key has once it is read: it decodes JavaScript's string escapes and takes line
 * continuations out. Only to judge the key: what is shown of it stays as it was written.
 */
export function decodeQuotedKey(raw: string): string {
    return raw.replace(
        /\\(?:(\r\n|[\n\r\u2028\u2029])|u\{([0-9A-Fa-f]{1,6})\}|u([0-9A-Fa-f]{4})|x([0-9A-Fa-f]{2})|(.))/g,
        (match, lineBreak?: string, braced?: string, u4?: string, x2?: string, ch?: string) => {
            if (lineBreak !== undefined) return "";
            if (braced !== undefined) {
                const codePoint = Number.parseInt(braced, 16);
                return codePoint <= 0x10ffff ? String.fromCodePoint(codePoint) : match;
            }
            if (u4 !== undefined) return String.fromCharCode(Number.parseInt(u4, 16));
            if (x2 !== undefined) return String.fromCharCode(Number.parseInt(x2, 16));
            return SIMPLE_ESCAPES[ch ?? ""] ?? ch ?? "";
        },
    );
}

/**
 * A quoted key and its separator. Every quoted `key: value` pair is read whole and classified
 * afterwards, so a key of any length or with the other quote character inside it
 * (`"client's_api_key"`) is seen. An escaped quote opens no key here; `redactEscapedKeys` reads those.
 */
const QUOTED_KEY_PATTERN = new RegExp(
    `(?<!\\\\)(?:"(${DOUBLE_QUOTED_BODY})"|'(${SINGLE_QUOTED_BODY})')(\\s*:\\s*)`,
    "g",
);
/**
 * The key and separator of a `key=value` or `key: value` assignment. The key is one whole run of
 * key characters from where the run starts, so a key of any length is read once; the lookahead
 * admits only a run holding a vocabulary word. The optional `>` matches a provider marker
 * standing where the key was, such as `<HUGGINGFACE_TOKEN_REDACTED>=v` after the token pattern
 * absorbed a trailing `key` run. The separator takes in the marks of Markdown around a key
 * (`**password:** x`). A colon with no space behind it does not stand ahead of the end of a phrase,
 * of `::`, or of `://`.
 */
const ASSIGNMENT_KEY_PATTERN = new RegExp(
    `(?<!${ASSIGNMENT_KEY_RUN})(?=${ASSIGNMENT_KEY_RUN}*(?:${SECRET_WORD_ALTERNATION}))(${ASSIGNMENT_KEY_RUN}+>?)([*\`]{0,3}(?:\\s*=\\s*|:[*\`]{0,3}[ \\t]+)|:(?![\\s:=*)\\]},;.]|//|["'\`](?:[\\s,;)\\]}]|$)))`,
    "gi",
);
/** A TOML multi-line string spans lines; the lazy body stops at the first closing triple quote. */
const TRIPLE_QUOTED_SEGMENT = String.raw`"""[\s\S]*?"""|'''[\s\S]*?'''`;
const QUOTED_SEGMENT = `${TRIPLE_QUOTED_SEGMENT}|"${DOUBLE_QUOTED_BODY}"|'${SINGLE_QUOTED_BODY}'|\`${BACKTICK_QUOTED_BODY}\``;
/**
 * The value of an assignment, read at the position the key pattern stopped: one shell word,
 * so adjacent segments (`'before''AFTER'`, `$'x'`) are one value. A bare run may follow a
 * quoted segment only when it does not open with list or pair punctuation, so `"x", "y"` and
 * `"x":"y"` stay two values.
 */
const SHELL_WORD_PATTERN = new RegExp(
    `(?:${QUOTED_SEGMENT}|${BARE_VALUE})(?:${QUOTED_SEGMENT}|(?![,;:)\\]}])${BARE_VALUE})*`,
    "y",
);
const SINGLE_SEGMENT_PATTERN = new RegExp(`^(?:${QUOTED_SEGMENT})$`);
/**
 * A YAML plain scalar runs to the end of its line, so `password: correct horse` is one value;
 * it stops before a comment, before a flow separator (`, ` or `: `), and before a flow closer,
 * so `{api_key: process.env.KEY, other: 1}` keeps its second field.
 */
const YAML_PLAIN_SCALAR_PATTERN = /(?:(?![,:]\s|\s#|[}\]])[^\n])+/y;
const BLOCK_SCALAR_INDICATOR = /^[|>][-+0-9]*$/;
/** After a block indicator only whitespace or a comment may follow on the line; `token: | then` is prose. */
const REST_OF_LINE_IS_BLANK = /^[ \t]*(?:#.*)?$/;

function lineEndAfter(text: string, from: number): number {
    const lineEnd = text.indexOf("\n", from);
    return lineEnd < 0 ? text.length : lineEnd;
}

function unquoteSegment(segment: string): string {
    const width = /^(?:"""|''')/.test(segment) ? 3 : 1;
    return segment.slice(width, -width);
}

/**
 * Reads the value that follows the credential key `key` at `valueStart` and returns where it ends and
 * what replaces it; the replacement is null for a scalar that stays, and the result is null when
 * nothing is there. Callers resume after the value in both cases. A `[…]`
 * or `{…}` value is read to its close. In the YAML `key: value` form a block indicator that
 * ends its line takes the indented lines after it, and a bare value is a plain scalar running
 * to the end of the line; otherwise a bare value is one shell word. A quoted value keeps its
 * quotes so `.env`, shell, and JSON stay parseable. One that nothing closes runs to the end of the text.
 */
function keyedValue(
    text: string,
    valueStart: number,
    key: string,
    yaml: boolean,
    keyStart: number,
): { end: number; replacement: string | null } | null {
    const marker = `<REDACTED:${redactionTypeForKey(key)}>`;
    const first = text[valueStart];
    if (first === "[" || first === "{") {
        // A value with no text holds no secret, so the scan skips it whole either way.
        const structured = structuredValue(text, valueStart, key);
        return { end: structured.end, replacement: structured.carriesText ? `"${marker}"` : null };
    }
    SHELL_WORD_PATTERN.lastIndex = valueStart;
    const wordMatch = SHELL_WORD_PATTERN.exec(text);
    const wordEnd = wordMatch ? SHELL_WORD_PATTERN.lastIndex : valueStart;
    // A quote that nothing closes: its other end was cut off, or stands in another line.
    const isLeftOpen = /^["'`]/.test(text.slice(wordEnd, wordEnd + 1));
    if (!wordMatch) return isLeftOpen ? { end: text.length, replacement: marker } : null;
    const word = wordMatch[0];
    if (yaml && !/^["'`]/.test(word)) {
        if (
            BLOCK_SCALAR_INDICATOR.test(word) &&
            REST_OF_LINE_IS_BLANK.test(text.slice(wordEnd, lineEndAfter(text, wordEnd)))
        ) {
            // Asked for here alone, since it reads back to the start of the line.
            const indent = keyIndentAt(text, keyStart);
            return { end: blockScalarEnd(text, wordEnd, indent), replacement: marker };
        }
        YAML_PLAIN_SCALAR_PATTERN.lastIndex = valueStart;
        const scalar = (YAML_PLAIN_SCALAR_PATTERN.exec(text)?.[0] ?? word).trimEnd();
        const end = valueStart + scalar.length;
        return { end, replacement: keepsScalarValue(key, scalar) ? null : marker };
    }
    if (isLeftOpen) return { end: text.length, replacement: marker };
    if (SINGLE_SEGMENT_PATTERN.test(word)) {
        const quoted = `${word[0]}${marker}${word[0]}`;
        return {
            end: wordEnd,
            replacement: keepsScalarValue(key, unquoteSegment(word)) ? null : quoted,
        };
    }
    if (/^["'`]/.test(word)) return { end: wordEnd, replacement: `${word[0]}${marker}${word[0]}` };
    if (AUTH_SCHEME_PATTERN.test(word)) {
        // `auth=Bearer abc`: the scheme is a label, and the credential is the following word.
        SHELL_WORD_PATTERN.lastIndex = wordEnd;
        const credential = /^[ \t]+/.exec(text.slice(wordEnd));
        if (credential) {
            SHELL_WORD_PATTERN.lastIndex = wordEnd + credential[0].length;
            const credentialMatch = SHELL_WORD_PATTERN.exec(text);
            if (credentialMatch && !/^-/.test(credentialMatch[0])) {
                return {
                    end: SHELL_WORD_PATTERN.lastIndex,
                    replacement: `${word}${credential[0]}<REDACTED:${word.toLowerCase()}>`,
                };
            }
        }
    }
    return { end: wordEnd, replacement: keepsScalarValue(key, word) ? null : marker };
}

function keyIndentAt(text: string, keyStart: number): number {
    return keyStart - (text.lastIndexOf("\n", keyStart) + 1);
}

/**
 * Redacts the value under a quoted credential key, whether it is a quoted string, a `[…]`/`{…}`
 * value whose nested text would otherwise stay visible (`{"credentials":{"value":"x"}}`), or a
 * YAML plain or block scalar (`"password": hunter2`).
 */
function redactQuotedKeys(text: string): string {
    QUOTED_KEY_PATTERN.lastIndex = 0;
    let out = "";
    let copied = 0;
    for (let match = QUOTED_KEY_PATTERN.exec(text); match; match = QUOTED_KEY_PATTERN.exec(text)) {
        const [, doubleQuotedKey, singleQuotedKey, separator] = match;
        const written = doubleQuotedKey ?? singleQuotedKey ?? "";
        const key = decodeQuotedKey(written);
        const valueStart = QUOTED_KEY_PATTERN.lastIndex;
        const start = text.slice(valueStart, valueStart + 4);
        if (!(textKeyNamesASecret(key) || isPwdSecret(key, start))) continue;
        const value = keyedValue(
            text,
            valueStart,
            key,
            /^\s*:[ \t]+$/.test(separator),
            match.index,
        );
        if (!value) continue;
        QUOTED_KEY_PATTERN.lastIndex = value.end;
        if (value.replacement === null) continue;
        const keyQuote = doubleQuotedKey === undefined ? "'" : '"';
        out += `${text.slice(copied, match.index)}${keyQuote}${written}${keyQuote}${separator}${value.replacement}`;
        copied = value.end;
    }
    return out + text.slice(copied);
}

/**
 * The value is read only once the key is known to name a secret, so a run of non-secret keys
 * (`author=…`) costs one key match each rather than one scan of everything to the next space,
 * and the scan then resumes at the value so an assignment inside it (`AUTHOR=https://x?api_key=v`)
 * is still seen.
 */
function redactKeyedAssignments(text: string): string {
    ASSIGNMENT_KEY_PATTERN.lastIndex = 0;
    let out = "";
    let copied = 0;
    for (
        let match = ASSIGNMENT_KEY_PATTERN.exec(text);
        match;
        match = ASSIGNMENT_KEY_PATTERN.exec(text)
    ) {
        const [, key, separator] = match;
        const valueStart = ASSIGNMENT_KEY_PATTERN.lastIndex;
        if (!assignsASecret(text, match.index, key, separator, valueStart)) continue;
        const value = keyedValue(text, valueStart, key, /:.*[ \t]$/.test(separator), match.index);
        if (!value) continue;
        ASSIGNMENT_KEY_PATTERN.lastIndex = value.end;
        if (value.replacement === null) continue;
        out += `${text.slice(copied, match.index)}${key}${separator}${value.replacement}`;
        copied = value.end;
    }
    return out + text.slice(copied);
}

/**
 * A quoted key in serialized JSON, where each quote has the same run of backslashes ahead of it. A run that no
 * quote follows is an escape in the key.
 */
const ESCAPED_KEY_PATTERN = /(?<!\\)(\\+)"((?:[^"\\\n]|\\+(?!["\\]))*)\1"([ \t]*:[ \t]*)/g;

/**
 * The name of a key of `ESCAPED_KEY_PATTERN`. Behind quotes with `width` backslashes an escape has one more, and
 * a backslash that belongs to the name twice as many as that.
 */
function decodeEscapedKey(written: string, width: number): string {
    const once = (run: string): string => "\\".repeat(Math.ceil(run.length / (width + 1)));
    return decodeQuotedKey(written.replace(/\\+/g, once));
}

/**
 * The index just past the string or the bracketed value that opens at `start` in serialized text
 * whose quotes have `width` backslashes. A longer run stands ahead of a quote inside a string. A
 * shorter one ends the text that this text is serialized in, and the value with it; so does a line.
 */
function escapedValueEnd(text: string, start: number, width: number): number {
    let depth = 0;
    let quoted = false;
    for (let at = start; at < text.length; at++) {
        const opened = at;
        while (text[at] === "\\") at++;
        const char = text[at];
        if (char === "\n") return at;
        if (char === '"') {
            if (at - opened < width) return opened;
            if (at - opened > width) continue;
            quoted = !quoted;
            if (!quoted && depth === 0) return at + 1;
        } else if (!quoted && (char === "[" || char === "{")) {
            depth++;
        } else if (!quoted && (char === "]" || char === "}")) {
            depth--;
            if (depth <= 0) return at + 1;
        }
    }
    return text.length;
}

/** Redacts the value of a credential key in serialized JSON, `{\"password\":\"x\"}`, at any depth. */
function redactEscapedKeys(text: string): string {
    ESCAPED_KEY_PATTERN.lastIndex = 0;
    let out = "";
    let copied = 0;
    for (
        let match = ESCAPED_KEY_PATTERN.exec(text);
        match;
        match = ESCAPED_KEY_PATTERN.exec(text)
    ) {
        const [, slashes, written] = match;
        const key = decodeEscapedKey(written, slashes.length);
        const valueStart = ESCAPED_KEY_PATTERN.lastIndex;
        const opening = `${slashes}"`;
        const isString = text.startsWith(opening, valueStart);
        if (!isString && !/[[{]/.test(text[valueStart] ?? "")) continue;
        const bodyStart = valueStart + (isString ? opening.length : 0);
        const start = text.slice(bodyStart, bodyStart + 4);
        if (!(textKeyNamesASecret(key) || (isString && isPwdSecret(key, start)))) continue;
        const end = escapedValueEnd(text, valueStart, slashes.length);
        ESCAPED_KEY_PATTERN.lastIndex = end;
        const value = text.slice(valueStart, end).split(opening).join('"');
        const stays = isString
            ? value === '""' || keepsScalarValue(key, value.slice(1, -1))
            : !structuredValue(value, 0, key).carriesText;
        if (stays) continue;
        out += `${text.slice(copied, valueStart)}${opening}<REDACTED:${redactionTypeForKey(key)}>${opening}`;
        copied = end;
    }
    return out + text.slice(copied);
}

const SECRET_NUMBER_MARKER = "<REDACTED:number>";
/**
 * A key that is no host of a URL, or a flag, and the digits right behind it. A run of key characters is read once from its
 * start. Digits that go on as a word or as a version (`20.04`) are not digits alone.
 */
const NUMBER_BEHIND_KEY_PATTERN = new RegExp(
    String.raw`(?<!${ASSIGNMENT_KEY_RUN}|//)(?:(${ASSIGNMENT_KEY_RUN}+(?: (?:code|number))?)([\\"'\`* \t]*[:=][\\"'\`* \t]*)|(-${ASSIGNMENT_KEY_RUN}+)([ \t]+["'\`]?))\d+(?:[ -]\d+)*(?!\w|\.\d)`,
    "gi",
);

/** Whether the last word of `key` names a PIN or a password, so the line in `pin.ts:12` and the port in `secrets.internal:443` stay. */
function endsInPinWord(key: string): boolean {
    const segments = keySegments(key);
    if (/^(?:code|number|value)$/.test(segments.at(-1) ?? "")) segments.pop();
    return PIN_BEARING_SEGMENT_PATTERN.test(segments.at(-1) ?? "");
}

/**
 * Redacts digits where the rules for keyed values pass them over: under `pin`, which names a secret
 * ahead of digits alone (`pin: 1.2.3` is a version), and in serialized text (`\"password\":1234`).
 */
function redactSecretNumbers(text: string): string {
    return text.replace(
        NUMBER_BEHIND_KEY_PATTERN,
        (full, key?: string, separator?: string, flag?: string, space?: string) =>
            endsInPinWord(key ?? flag ?? "")
                ? `${key ?? flag}${separator ?? space}${SECRET_NUMBER_MARKER}`
                : full,
    );
}

function applyPatterns(text: string, patterns: readonly TextPattern[]): string {
    let redacted = text;
    for (const { pattern, replacement } of patterns) {
        if (typeof replacement === "string") {
            redacted = redacted.replace(pattern, replacement);
        } else {
            redacted = redacted.replace(
                pattern,
                replacement as (match: string, ...groups: string[]) => string,
            );
        }
    }
    return redacted;
}

export function redactSecretText(value: string): string {
    const known = applyPatterns(value, SECRET_TEXT_PATTERNS);
    const named = redactKeyedAssignments(redactQuotedKeys(redactEscapedKeys(known)));
    return redactSecretNumbers(applyPatterns(named, OPTION_PATTERNS));
}

/**
 * URL queries and fragments can contain tokens under arbitrary parameter names, so diagnostic output replaces them with
 * `<REDACTED:query>`. `run` has no blank and no quote. It is read once, also where it holds many addresses.
 */
function hideUrlQuery(run: string): string {
    for (let at = run.indexOf("://"); at >= 0; at = run.indexOf("://", at + 1)) {
        const base = /[?#]/.exec(run.slice(at + 3))?.index;
        if (base === undefined) return run;
        if (base > 0 && /[a-z0-9+.-]/i.test(run.charAt(at - 1)))
            return `${run.slice(0, at + 3 + base)}?<REDACTED:query>`;
    }
    return run;
}

export function sanitizeDiagnosticText(value: string): string {
    return sanitizePathString(redactSecretText(value)).replace(/[^\s"'`]+/g, hideUrlQuery);
}

// `sanitizeDiagnosticText` excludes shareability-only patterns.
const SHAREABILITY_SENSITIVE_PATTERNS: RegExp[] = [
    /\b[A-Za-z]:[\\/]Users[\\/][^\\/\s]+/i,
    /(?:^|\s)~\/[^\s]+/,
    // `sanitizeDiagnosticText` redacts inline `key: value` and `key=value` secrets because keyed redaction only processes config object keys.
    /\b(?:api[_-]?key|secret|token|password|passwd|client[_-]?secret|access[_-]?key)\b\s*[:=]\s*\S+/i,
    // Redact local and private endpoints because they identify the environment.
    // The bracketed arm handles `[::1]` because `\b` does not match before `[` at the start of input or after a non-word character.
    // The bare IPv6 loopback arm requires a non-word, non-colon, non-dot prefix to avoid matching suffixes of addresses such as `2001:db8::1`.
    /(?:\b(?:localhost|127\.0\.0\.1|0\.0\.0\.0)\b|\[::1\]|(?:^|[^\w:.])::1\b)(?::\d+)?/i,
    // Every other spelling of the IPv6 loopback address: all eight groups written out, or zero
    // groups on either side of one `::`. The lookarounds keep `2001:0:0::1` from matching on its
    // tail.
    /(?<![0-9a-f:])(?:(?:0{1,4}:){7}|(?:0{1,4}:){1,6}:(?:0{1,4}:){0,6}|::(?:0{1,4}:){1,6})0{0,3}1(?![0-9a-f:])/i,
    /\b(?:10|127)\.\d{1,3}\.\d{1,3}\.\d{1,3}\b/,
    /\b192\.168\.\d{1,3}\.\d{1,3}\b/,
    /\b172\.(?:1[6-9]|2\d|3[01])\.\d{1,3}\.\d{1,3}\b/,
    // The redactor removes IPv4 link-local (APIPA), IPv6 unique-local (`fc00::/7`), and IPv6 link-local (`fe80::/10`) addresses because they identify the environment.
    /\b169\.254\.\d{1,3}\.\d{1,3}\b/,
    /(?:^|[\s"'`=([])\[?(?:f[cd][0-9a-f]{2}|fe[89ab][0-9a-f]):[0-9a-f:]*[0-9a-f\]]/i,
];

export function hasShareabilitySensitiveText(text: string): boolean {
    try {
        if (sanitizeDiagnosticText(text) !== text) return true;
        return SHAREABILITY_SENSITIVE_PATTERNS.some((pattern) => pattern.test(text));
    } catch {
        return true;
    }
}

// Prompt fields hold arbitrary private prose; a shareable report keeps only presence and length.
const PROMPT_KEY_PATTERN =
    /^(?:prompt|system_prompt|template|description|tool_descriptions|skip_signatures)$/;
const PROSE_MARKER_PATTERN = /^<REDACTED \d+ chars>$/;

/** Idempotent: a value already reduced to its marker keeps the original length. */
export function describeProseLength(text: string): string {
    return PROSE_MARKER_PATTERN.test(text) ? text : `<REDACTED ${text.length} chars>`;
}

function redactProse(value: unknown): unknown {
    if (typeof value === "string") return describeProseLength(value);
    if (Array.isArray(value)) return value.map(redactProse);
    if (value && typeof value === "object") {
        // Record keys under a prompt field (`tool_descriptions`) are user data as well.
        return Object.fromEntries(
            Object.entries(value).map(([entryKey, entry]) => [
                sanitizeDiagnosticText(entryKey),
                redactProse(entry),
            ]),
        );
    }
    return value;
}

export function sanitizeConfigValue(value: unknown, keyPath: string[] = []): unknown {
    const key = keyPath.at(-1) ?? "";
    if (PROMPT_KEY_PATTERN.test(key)) return redactProse(value);
    if (value === null || typeof value === "boolean") return value;
    // The issue report is public, so it hides a number that the Rust key gate keeps at rest.
    const scalar = typeof value === "number" || typeof value === "string" ? String(value) : "";
    const secretNumber = isSecretNumber(key, scalar);
    if (typeof value === "number" && !secretNumber) return value;
    if (key && (isSecretKey(key) || isPwdSecret(key, scalar))) {
        return `<REDACTED:${redactionTypeForKey(key)}>`;
    }
    if (secretNumber) return SECRET_NUMBER_MARKER;
    if (typeof value === "string") return sanitizeDiagnosticText(value);
    if (Array.isArray(value)) {
        return value.map((entry, index) => sanitizeConfigValue(entry, [...keyPath, String(index)]));
    }
    if (value && typeof value === "object") {
        // Record keys are user data too (`permission.bash` maps command patterns, which can carry
        // paths or credentials), so they pass through the same text sanitizer as values.
        return Object.fromEntries(
            Object.entries(value).map(([entryKey, entry]) => [
                sanitizeDiagnosticText(entryKey),
                sanitizeConfigValue(entry, [...keyPath, entryKey]),
            ]),
        );
    }
    return value;
}
