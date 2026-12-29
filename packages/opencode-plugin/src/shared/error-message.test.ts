import { describe, expect, it } from "bun:test";
import { plain } from "../testing/plain";
import { CLIP_READS, clip, describeError, getErrorMessage } from "./error-message";

describe("describeError", () => {
    it("extracts name and message from standard Error", () => {
        const err = new TypeError("boom");
        const desc = describeError(err);
        expect(desc.name).toBe("TypeError");
        expect(desc.message).toBe("boom");
        expect(desc.brief).toContain("TypeError");
        expect(desc.brief).toContain('message="boom"');
    });

    it("surfaces class name when message is empty (NotFoundError case)", () => {
        class NotFoundError extends Error {
            constructor() {
                super("");
                this.name = "NotFoundError";
            }
        }
        const err = new NotFoundError();
        const desc = describeError(err);
        expect(desc.name).toBe("NotFoundError");
        expect(desc.message).toBe("");
        expect(desc.brief).toContain("NotFoundError");
    });

    it("falls back to constructor.name when .name is missing", () => {
        const err = Object.assign(new Error("x"), { name: "" });
        const desc = describeError(err);
        expect(desc.name).toBe("Error");
    });

    it("extracts status/code fields from HTTP-style errors", () => {
        const err = Object.assign(new Error("not found"), {
            status: 404,
            code: "ENOTFOUND",
        });
        const desc = describeError(err);
        expect(desc.status).toBe("404");
        expect(desc.code).toBe("ENOTFOUND");
        expect(desc.brief).toContain("status=404");
        expect(desc.brief).toContain("code=ENOTFOUND");
    });

    it("captures first stack frames in stackHead", () => {
        const err = new Error("with stack");
        const desc = describeError(err);
        expect(desc.stackHead).toBeDefined();
        expect(desc.stackHead?.length).toBeGreaterThan(0);
    });

    it("handles non-Error thrown values", () => {
        const desc = describeError("plain string");
        expect(desc.brief).toContain("plain string");
        expect(desc.stringForm).toContain("plain string");
    });

    it("handles objects without .message", () => {
        const desc = describeError({ name: "WeirdError" });
        expect(desc.name).toBe("WeirdError");
        expect(desc.message).toBe("");
        expect(desc.brief).toContain("WeirdError");
    });

    it("handles undefined/null", () => {
        expect(describeError(undefined).brief).toBeTruthy();
        expect(describeError(null).brief).toBeTruthy();
    });

    it("surfaces cause name when present", () => {
        const cause = new TypeError("inner");
        const outer = new Error("outer");
        (outer as unknown as { cause: unknown }).cause = cause;
        const desc = describeError(outer);
        expect(desc.causeName).toBe("TypeError");
        expect(desc.brief).toContain("cause=TypeError");
    });

    it("redacts ahead of the cut, and leaves off a word that the cut goes through", () => {
        const token = `${["ghp", "_"].join("")}${"N".repeat(36)}`;
        const marker = "<GITHUB_TOKEN_REDACTED>";
        expect(clip(`for ${token}`, 100)).toBe(`for ${marker}`);
        // The second token goes on behind the 70 characters, and the two markers are shorter.
        expect(clip(`for ${token} ${token}`, 70)).toBe(`for ${marker} ${marker}`);
        expect(clip(`for ${token} ${token}`, 40)).toBe(`for ${marker} …`);
        expect(clip("one two three", 7)).toBe("one two…");
        expect(describeError(new Error(`for ${token}`)).brief).toContain(`message="for ${marker}"`);
        // The quote that ends the value stands in the word that the cut goes through.
        expect(clip(`for password='correct horse'${"z".repeat(20)}`, 30)).toBe("for …");
    });

    it.each(
        plain([
            ["double quotes", 'password¦="', '"'],
            ["single quotes", "password¦='", "'"],
            ["backticks", "password¦=`", "`"],
            ["three quotes", 'password¦="""', '"""'],
            ["the quotes of JSON", '{"password¦": "', '"}'],
            ["the quotes behind a flag", '--password "', '"'],
            ["a private key", "-----BEGIN ¦PRIVATE KEY-----\n", "\n-----END ¦PRIVATE KEY-----"],
        ]),
    )("shows no word of a secret in %s, wherever a cut goes through it", (_, open, close) => {
        const hidden = /ALPHA|BRAVO|CHARLIE/;
        const text = `refused for ${open}ALPHA BRAVO CHARLIE${close} at the end`;
        expect(clip(text, 200)).toMatch(/^refused for .*REDACTED.* at the end$/s);
        for (let at = "refused for ".length; at < text.length; at += 1) {
            expect(clip(text, at)).toStartWith("refused for ");
            expect(clip(text, at)).not.toMatch(hidden);
        }
    });

    it("redacts the beginning of a very long text alone", () => {
        const begun = performance.now();
        expect(clip("word ".repeat(4_000_000), 200)).toBe(`${"word ".repeat(40)}…`);
        // Without the first cut it takes seconds.
        expect(performance.now() - begun).toBeLessThan(1_000);
    });

    it("leaves no word off where the redacted text is shorter than the excerpt", () => {
        // The end of what is read is a blank here, so its last word is whole.
        const named = plain('password¦="x x" ');
        const text = `${named.repeat(CLIP_READS)}`.slice(0, CLIP_READS - 5).concat(" last goes on");
        expect(text.charAt(CLIP_READS)).toBe(" ");
        for (const max of [Number.POSITIVE_INFINITY, 10 * CLIP_READS])
            expect(clip(text, max)).toEndWith(" last…");
        expect(clip("all of it", Number.POSITIVE_INFINITY)).toBe("all of it");
    });

    it("shows no word of a value whose other quote stands behind what is read", () => {
        const text = plain(`it says password¦="Zq1 ${"Zq2 ".repeat(CLIP_READS / 4)}" and more`);
        expect(text.indexOf('" and')).toBeGreaterThan(CLIP_READS);
        expect(clip(text, 500)).toBe(plain("it says password¦=<REDACTED:password>…"));
    });

    it("redacts each text of a description ahead of its cut", () => {
        for (const [shown, max] of [
            ["stringForm", 400],
            ["brief", 200],
        ] as const) {
            const words = "y ".repeat(max / 2 - 10);
            const text = plain(`${words}password¦="ALPHA ${"b ".repeat(60)}"`);
            const described = describeError({ toString: () => text });
            expect(described[shown]).toContain(`${words}…`);
            expect(JSON.stringify(described)).not.toContain("ALPHA");
        }
    });

    it("redacts each field of the brief text", () => {
        const minted = `${["ghp", "_"].join("")}${"N".repeat(36)}`;
        const marker = "<GITHUB_TOKEN_REDACTED>";
        const named = (name: string) => Object.assign(new Error("closed"), { name });
        const error = Object.assign(named(`E ${minted}`), {
            status: `s ${minted}`,
            code: `c ${minted}`,
            cause: named(`C ${minted}`),
        });
        expect(describeError(error).brief).toBe(
            `E ${marker} message="closed" status=s ${marker} code=c ${marker} cause=C ${marker}`,
        );
    });

    it("clips very long messages in brief", () => {
        const long = "x".repeat(1000);
        const err = new Error(long);
        const desc = describeError(err);
        expect(desc.brief.length).toBeLessThan(500);
    });

    it("getErrorMessage returns the message for Errors and strings and stringifies a non-string message field", () => {
        expect(getErrorMessage(new Error("foo"))).toBe("foo");
        expect(getErrorMessage("bar")).toBe("bar");
        const err = Object.assign(new Error(), { message: 42 as unknown as string });
        expect(getErrorMessage(err)).toBe("42");
    });

    it("getErrorMessage does not throw on values that cannot be stringified", () => {
        expect(getErrorMessage(Object.create(null))).toBe("<unstringifiable>");
        expect(
            getErrorMessage({
                toString() {
                    throw new Error("nope");
                },
            }),
        ).toBe("<unstringifiable>");
        expect(getErrorMessage(Symbol("s"))).toBe("Symbol(s)");
    });

    it("keeps name and causeName as strings when constructor.name is not a string", () => {
        const desc = describeError({ constructor: { name: 404 } });
        expect(typeof desc.name).toBe("string");
        expect(desc.name).toBe("404");

        const withObjectCtorName = describeError({ constructor: { name: { nested: true } } });
        expect(withObjectCtorName.name).toBe("Error");

        const withCause = describeError({ message: "m", cause: { constructor: { name: 404 } } });
        expect(typeof withCause.causeName).toBe("string");
        expect(withCause.causeName).toBe("404");

        const withObjectCause = describeError({
            message: "m",
            cause: { constructor: { name: { nested: true } } },
        });
        expect(withObjectCause.causeName).toBeUndefined();
    });

    it("describes a null-prototype object without throwing", () => {
        const desc = describeError(Object.create(null));
        expect(desc.name).toBe("Error");
        expect(desc.stringForm).toBe("<unstringifiable>");
    });

    it("survives throwing property getters on the error", () => {
        const err = new Error("base");
        Object.defineProperty(err, "message", {
            get() {
                throw new Error("message getter");
            },
        });
        Object.defineProperty(err, "name", {
            get() {
                throw new Error("name getter");
            },
        });
        expect(getErrorMessage(err)).toBe("<unstringifiable>");
        const desc = describeError(err);
        expect(desc.name).toBe("Error");
        expect(desc.message).toBe("");
        expect(desc.brief).toBeTruthy();

        const proxied = new Proxy(new Error("proxied"), {
            get() {
                throw new Error("trap");
            },
        });
        expect(getErrorMessage(proxied)).toBe("<unstringifiable>");
        expect(describeError(proxied).brief).toBeTruthy();
    });

    it("survives a proxy whose getPrototypeOf trap throws during the instanceof check", () => {
        const proxied = new Proxy(
            {},
            {
                getPrototypeOf() {
                    throw new Error("proto trap");
                },
            },
        );
        expect(getErrorMessage(proxied)).toBe("[object Object]");
        const desc = describeError(proxied);
        expect(desc.name).toBe("Error");
        expect(desc.stringForm).toBe("[object Object]");
        expect(desc.brief).toBeTruthy();
    });
});
