import { describe, expect, test } from "bun:test";
import {
    bedrockElsewhere,
    bedrockEndpoint,
    bedrockEndpointReport,
    bedrockSettings,
    parseShownEndpoint,
} from "./bedrock";

const STEPS =
    "The daemon keeps what it was started with. To give it this terminal's: " +
    "close every harness, run `eidnara daemon stop`, and start again.";

describe("the address of Pi's Bedrock calls", () => {
    test("follows the order of the AWS SDK in Pi", () => {
        const both = {
            AWS_ENDPOINT_URL_BEDROCK_RUNTIME: "https://bedrock.corp",
            AWS_ENDPOINT_URL: "https://aws.corp",
        };
        expect(bedrockEndpoint(both)).toBe("https://bedrock.corp");
        expect(bedrockEndpoint({ ...both, AWS_ENDPOINT_URL_BEDROCK_RUNTIME: "" })).toBe(
            "https://aws.corp",
        );
        expect(bedrockEndpoint({ ...both, AWS_IGNORE_CONFIGURED_ENDPOINT_URLS: "false" })).toBe(
            "https://bedrock.corp",
        );
        expect(
            bedrockEndpoint({ ...both, AWS_IGNORE_CONFIGURED_ENDPOINT_URLS: "true" }),
        ).toBeUndefined();
        expect(bedrockEndpoint({ AWS_ENDPOINT_URL: "https://aws.corp\r\n" })).toBe(
            "https://aws.corp",
        );
        expect(bedrockEndpoint({ AWS_ENDPOINT_URL: " " })).toBe(" ");
        expect(
            bedrockEndpoint({ AWS_ENDPOINT_URL_BEDROCK_RUNTIME: "", AWS_ENDPOINT_URL: "" }),
        ).toBeUndefined();
        expect(
            bedrockEndpoint({ AWS_ENDPOINT_URL_STS: "https://sts.corp", AWS_REGION: "eu-west-1" }),
        ).toBeUndefined();
    });

    test("goes to the daemon with HTTP/1.1, each without the other, and nothing goes of neither", () => {
        const http1 = { AWS_BEDROCK_FORCE_HTTP1: "1" };
        const address = { AWS_ENDPOINT_URL: "https://aws.corp" };
        expect(bedrockSettings({ ...address, ...http1 })).toEqual({
            endpoint: "https://aws.corp",
            force_http1: true,
        });
        expect(bedrockSettings(address)).toEqual({ endpoint: "https://aws.corp" });
        expect(bedrockSettings(http1)).toEqual({ force_http1: true });
        // Pi asks for `1` and nothing else.
        expect(bedrockSettings({ AWS_BEDROCK_FORCE_HTTP1: "true" })).toBeUndefined();
    });

    test("is taken from a status in the daemon's closed form alone", () => {
        for (const value of ["https://gw.corp:8443", "http://[::1]:8080", "not_shown"]) {
            expect(parseShownEndpoint(value)).toBe(value);
        }
        for (const value of [
            null,
            1,
            "",
            "gw.corp",
            "https://u:p@gw.corp",
            "https://hunter:two",
            "https://gw.corp/v1",
        ]) {
            expect(parseShownEndpoint(value)).toBeUndefined();
        }
    });
});

describe("a Pi session at a daemon that keeps the address of its start", () => {
    test("names an address that the daemon does not call, or has not told", () => {
        const gateway = "https://u:secret@gw.corp/v1";
        const named = { AWS_ENDPOINT_URL: gateway };
        const EU = "https://bedrock-runtime.eu-central-1.amazonaws.com";
        const FIPS = "https://bedrock-runtime-fips.us-east-1.amazonaws.com";
        const publicOf = (region: string, end = "") => ({
            AWS_ENDPOINT_URL: `https://bedrock-runtime.${region}.amazonaws.com${end}`,
        });
        for (const [daemon, session, expected] of [
            ["https://gw.corp", named, undefined],
            ["https://gw.corp:443", named, undefined],
            [null, named, gateway],
            ["https://other.corp", named, gateway],
            ["not_shown", named, gateway],
            [undefined, named, gateway],
            // The public address of the session's region is none of its own, and another host of Amazon's is.
            [null, { ...publicOf("eu-central-1"), AWS_REGION: "eu-central-1" }, undefined],
            [null, { ...publicOf("cn-north-1", ".cn"), AWS_REGION: "cn-north-1" }, undefined],
            [null, { ...publicOf("eu-central-1"), AWS_REGION: "us-east-1" }, EU],
            [null, { AWS_ENDPOINT_URL: FIPS, AWS_REGION: "us-east-1" }, FIPS],
            [EU, { AWS_REGION: "eu-central-1", AWS_ENDPOINT_URL: EU }, undefined],
            // Two gateways of which neither can be shown can be two, and one that both name can be the same.
            [
                "not_shown",
                { AWS_ENDPOINT_URL: "https://gw.corp/@team/v1" },
                "https://gw.corp/@team/v1",
            ],
            ["not_shown", {}, undefined],
            // The AWS SDK of a Pi goes to the FIPS host of its region, and that of the daemon is not told to.
            [null, { AWS_USE_FIPS_ENDPOINT: "true", AWS_REGION: "us-east-1" }, FIPS],
            [null, { AWS_USE_FIPS_ENDPOINT: "true" }, FIPS],
            [undefined, { AWS_USE_FIPS_ENDPOINT: "true", AWS_DEFAULT_REGION: "us-east-1" }, FIPS],
            [FIPS, { AWS_USE_FIPS_ENDPOINT: "true", AWS_REGION: "us-east-1" }, undefined],
            [null, { AWS_USE_FIPS_ENDPOINT: "false", AWS_REGION: "us-east-1" }, undefined],
            ["https://gw.corp", { ...named, AWS_USE_FIPS_ENDPOINT: "true" }, undefined],
            [null, { AWS_ENDPOINT_URL: "gw.corp" }, "gw.corp"],
            // The user has named the address of the daemon to the daemon.
            ["https://gw.corp", {}, undefined],
            [undefined, {}, undefined],
            [null, { ...named, AWS_IGNORE_CONFIGURED_ENDPOINT_URLS: "true" }, undefined],
        ] as const)
            expect([daemon, session, bedrockElsewhere(daemon, session)]).toEqual([
                daemon,
                session,
                expected,
            ]);
    });
});

describe("a doctor on the address of the daemon's Bedrock calls", () => {
    const shell = (address: string) => ({ AWS_ENDPOINT_URL: address });

    test("says nothing where nobody set one, or the daemon does not tell", () => {
        expect(bedrockEndpointReport(null, {})).toBeUndefined();
        expect(bedrockEndpointReport(undefined, shell("https://gw.corp"))).toBeUndefined();
    });

    test("names the host where the two agree, whatever the path and the port of the scheme", () => {
        for (const daemon of ["https://gw.corp", "https://gw.corp:443"]) {
            expect(bedrockEndpointReport(daemon, shell("https://u:hunter-two@GW.corp/v1"))).toEqual(
                {
                    text: `Bedrock calls that the daemon makes through Pi go to ${daemon}.`,
                    differs: false,
                },
            );
        }
    });

    test("names both and the steps where they differ, and no part that can hold a key", () => {
        const lead = "Bedrock calls that the daemon makes through Pi go to";
        const here = "The environment of this terminal names";
        const open = "the public address of the region";
        for (const [daemon, env, text] of [
            [
                "https://gw.corp",
                shell("https://hunter:two@other.corp/hunter?k=hunter"),
                `${lead} https://gw.corp. ${here} https://other.corp. ${STEPS}`,
            ],
            ["https://gw.corp", {}, `${lead} https://gw.corp. ${here} ${open}. ${STEPS}`],
            [null, shell("http://gw:80"), `${lead} ${open}. ${here} http://gw. ${STEPS}`],
            [
                "not_shown",
                {},
                `${lead} an address that cannot be shown safely. ${here} ${open}. ${STEPS}`,
            ],
        ] as const) {
            expect(bedrockEndpointReport(daemon, env)).toEqual({ text, differs: true });
        }
    });

    test("checks Rust's authority vectors before showing an endpoint", () => {
        const hidden = "an address that cannot be shown safely";
        // Vectors from model_execution/bedrock.rs; neither login nor suffix is shown.
        for (const [address, shown] of [
            ["https://gw.corp", "https://gw.corp"],
            [
                "HTTPS://user:hunter-two@GW.corp:8443/hunter/v1?key=hunter#hunter",
                "https://gw.corp:8443",
            ],
            ["http://[::1]:8080/hunter", "http://[::1]:8080"],
            ["http://[FE80::1]", "http://[fe80::1]"],
            ["https://gw.corp:/v1", "https://gw.corp"],
            ["https://gw.corp\\hunter", "https://gw.corp"],
            ["https://hunter:two/three@gw.corp", hidden],
            ["https://hunter?two@gw.corp", hidden],
            ["https://hunter two", hidden],
            ["https://hunter:two", hidden],
            ["https://hunter:two:3", hidden],
            ["https://gw.corp:123456", hidden],
            ["https://[hunter]:443", hidden],
            ["https://[]", hidden],
            ["https:///hunter@gw.corp", hidden],
            ["https://", hidden],
            ["socks5://hunter", hidden],
            ["hunter:two@gw.corp", hidden],
            // Each delimiter can make a login prefix look like a plain host.
            ...["/", "\\", "?", "#"].map(
                (sign) => [`https://prefix${sign}rest@gw.corp`, hidden] as const,
            ),
            ["https://K.example", hidden],
        ] as const) {
            const env = shell(address);
            expect(bedrockSettings(env)?.endpoint).toBe(address);
            expect(bedrockEndpointReport(null, env)).toEqual({
                text:
                    "Bedrock calls that the daemon makes through Pi go to the public address of the region. " +
                    `The environment of this terminal names ${shown}. ${STEPS}`,
                differs: true,
            });
        }
    });

    test("does not call an address different that it cannot compare", () => {
        for (const [daemon, address] of [
            ["not_shown", "https://gw.corp"],
            ["https://gw.corp", "gw.corp"],
        ] as const) {
            expect(bedrockEndpointReport(daemon, shell(address))?.differs).toBe(false);
        }
    });
});
