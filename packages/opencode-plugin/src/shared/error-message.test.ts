import { describe, expect, it } from "bun:test";
import { clip, cut, describeError, getErrorMessage } from "./error-message";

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

    it("clips ahead of the redaction, and leaves off a word that the cut goes through", () => {
        const token = `${["ghp", "_"].join("")}${"N".repeat(36)}`;
        const marker = "<GITHUB_TOKEN_REDACTED>";
        expect(clip(`for ${token}`, 100)).toBe(`for ${marker}`);
        // 25 characters of the second token stand ahead of the cut, too few to know it by.
        expect(clip(`for ${token} ${token}`, 70)).toBe(`for ${marker} …`);
        expect(clip("one two three", 7)).toBe("one two…");
        // The value is far longer than its marker. What stood behind the cut stays there.
        const early = `password="${"p".repeat(100)}"`;
        const shown = clip(`${early} then api_key="hunter2`, early.length);
        expect(shown).toBe(clip(`${early} and`, early.length));
        expect(shown).toContain("<REDACTED");
        expect(describeError(new Error(`for ${token}`)).brief).toContain(`message="for ${marker}"`);
        // The quote that ends the value stands in the word that the cut goes through.
        expect(clip(`for password='correct horse'${"z".repeat(20)}`, 30)).toBe("for …");
    });

    it("cuts each text of a description from the error's own, and as it is for the log", () => {
        const early = `password="${"p".repeat(188)}"`;
        const text = `${early} LATE_DETAIL ${"more ".repeat(60)}`;
        const thrown = { toString: () => text };
        const shown = describeError(thrown);
        expect(shown.stringForm).toContain("LATE_DETAIL");
        expect(shown.brief).toContain('str="password="<REDACTED:password>" …"');
        expect(shown.brief).not.toContain("LATE_DETAIL");
        const logged = describeError(thrown, cut);
        expect(logged.stringForm).toBe(`${text.slice(0, 400)}…`);
        expect(logged.brief).toContain(`str="${early} …"`);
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
