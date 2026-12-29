import { describe, expect, it } from "bun:test";
import { bedrockBeyond } from "./bedrock";
import { networkSettings } from "./host-lifecycle/network-settings";
import {
    certificatesNotice,
    type NetworkReport,
    networkLines,
    networkNotice,
    networkNoticeTitle,
    parseNetworkReport,
} from "./network-report";

const report = {
    taken: ["HTTPS_PROXY", "NO_PROXY"],
    left_out: { NODE_EXTRA_CA_CERTS: "file_missing" },
} as const;

const STEPS =
    "To give it this terminal's: Close every harness, run `eidnara daemon stop`, and start again.";
const DOCTOR = "See `eidnara daemon doctor`.";

function told(
    network: NetworkReport,
    session: Record<string, string | undefined>,
): string | undefined {
    return networkNotice({ network }, session, "opencode");
}

describe("the daemon's network settings", () => {
    it("are read from a closed block alone", () => {
        expect(parseNetworkReport(report)).toEqual(report);
        expect(parseNetworkReport({ taken: [], left_out: {} })).toEqual({
            taken: [],
            left_out: {},
        });
        for (const other of [
            null,
            [],
            { taken: [] },
            { ...report, taken: ["http://user:canary@proxy"] },
            { ...report, taken: new Array(10).fill("NO_PROXY") },
            { ...report, left_out: { NO_PROXY: "canary" } },
            { ...report, left_out: { NO_PROXY: "toString" } },
            { ...report, left_out: { PATH: "file_missing" } },
            { ...report, address: "canary" },
        ]) {
            expect(parseNetworkReport(other)).toBeNull();
        }
    });

    it("rejects non-string reasons without coercing them", () => {
        for (const reason of [["value_too_long"], { toString: null }]) {
            expect(parseNetworkReport({ taken: [], left_out: { HTTPS_PROXY: reason } })).toBeNull();
        }
    });

    it("are told by name, with the reason and the steps where something is missing", () => {
        const shell = { HTTPS_PROXY: "http://user:hunter-two@proxy", NO_PROXY: "a" };
        expect(networkLines(report, shell)).toEqual([
            "Proxy and certificate settings of the daemon's model calls: HTTPS_PROXY, NO_PROXY",
            certificatesNotice("file_missing"),
        ]);
        expect(certificatesNotice("file_missing")).toContain("trust the usual roots alone");
        expect(networkLines({ taken: [], left_out: {} }, {})).toEqual([
            "Proxy and certificate settings of the daemon's model calls: none",
        ]);
    });

    it("differ from the terminal by presence, in both directions, and no line holds a value", () => {
        const shell = { http_proxy: "http://user:hunter-two@proxy", NO_PROXY: "a", HTTP_PROXY: "" };
        const lines = networkLines(report, shell);
        expect(lines.at(-1)).toStartWith(
            "The two differ: this terminal has http_proxy and the daemon has not; " +
                "the daemon has HTTPS_PROXY and this terminal has not. ",
        );
        expect(lines.at(-1)).toContain("run `eidnara daemon stop`");
        expect(lines.join()).not.toContain("hunter-two");
        // A setting that was left out is told once, as that.
        const certificates = { HTTPS_PROXY: "p", NO_PROXY: "a", NODE_EXTRA_CA_CERTS: "/corp.pem" };
        expect(networkLines(report, certificates)).toHaveLength(2);
    });

    it("tell a session what follows where they are not its own, for each of the four cases", () => {
        const none = { taken: [], left_out: {} };
        const both = { taken: ["https_proxy", "NODE_EXTRA_CA_CERTS"], left_out: {} };
        const corp = {
            ALL_PROXY: "http://user:hunter-two@proxy",
            NODE_EXTRA_CA_CERTS: "/corp.pem",
        };
        const lacking = told(none, corp) ?? "";
        const beyond = told(both, { NO_PROXY: "a", HTTPS_PROXY: "" }) ?? "";
        expect(lacking).toContain(
            "the daemon's model calls do not get this terminal's proxy and can fail where the network needs one; ",
        );
        expect(lacking).toContain(
            "the daemon's model calls do not trust this terminal's certificates and can fail where the network needs them. ",
        );
        expect(beyond).toContain(
            "when this session's history is folded, it can go through the daemon's proxy, and this terminal sets none; ",
        );
        expect(beyond).toContain(
            "the calls that fold this session's history trust certificates that this terminal does not name. ",
        );
        for (const notice of [lacking, beyond]) {
            expect(notice).toContain(DOCTOR);
            expect(notice).toEndWith(STEPS);
            expect(notice).not.toContain("hunter-two");
            expect(networkNoticeTitle(notice)).toBe("Eidnara's daemon has other network settings");
            // The toast of OpenCode shows no more than this.
            expect(notice.length).toBeLessThanOrEqual(512);
        }
        expect(told(none, { HTTPS_PROXY: "p" })).not.toContain("certificates");
        expect(told({ taken: ["HTTP_PROXY"], left_out: {} }, {})).not.toContain("certificates");
    });

    it("tells Pi which calls read ALL_PROXY without claiming that a request used it", () => {
        const daemon = { network: { taken: ["ALL_PROXY"], left_out: {} } };
        const own = { all_proxy: "http://proxy.invalid" };
        for (const notice of [
            networkNotice(daemon, {}, "pi"),
            networkNotice({ network: { taken: [], left_out: {} } }, own, "pi"),
        ]) {
            expect(notice).toContain(
                "with only ALL_PROXY, Pi uses it for Bedrock and Codex; set HTTPS_PROXY for its other model calls",
            );
            expect(notice).toContain(DOCTOR);
            expect(notice).not.toContain("proxy.invalid");
        }
        expect(networkNotice(daemon, {}, "opencode")).not.toContain("Bedrock and Codex");
    });

    it("leaves the word on ALL_PROXY out beside another proxy, and first where the notice is full", () => {
        const word = "Bedrock and Codex";
        const none = { taken: [], left_out: {} };
        const all = { ALL_PROXY: "http://proxy.invalid" };
        for (const own of [{ HTTPS_PROXY: "p" }, { ...all, HTTPS_PROXY: "p" }]) {
            expect(networkNotice({ network: none }, own, "pi")).not.toContain(word);
        }
        for (const taken of [["HTTP_PROXY"], ["ALL_PROXY", "HTTPS_PROXY"]]) {
            const network = { taken, left_out: {} };
            expect(networkNotice({ network }, {}, "pi")).not.toContain(word);
        }
        const terminal = { ...all, NODE_EXTRA_CA_CERTS: "/corp.pem" };
        const gateway = { network: none, bedrock_endpoint: "https://gw.corp" };
        const full = networkNotice(gateway, terminal, "pi") ?? "";
        expect(full.length).toBeLessThanOrEqual(512);
        expect(full).not.toContain(word);
        expect(full).toContain("this terminal's proxy");
        expect(full).toContain("this terminal's certificates");
        expect(full).toContain("Pi Bedrock address differs");
        expect(full).toEndWith(STEPS);
    });

    it("tell a Pi session, and no other, that its text goes to an address of the daemon's which it does not name", () => {
        const network = { taken: [], left_out: {} };
        const daemon = { network, bedrock_endpoint: "https://gw.corp" };
        const beyond = networkNotice(daemon, {}, "pi") ?? "";
        expect(beyond).toContain(
            "calls to https://gw.corp and this terminal names the public address of the region, so where a Bedrock model " +
                "folds this session's history, its text goes to the daemon's address",
        );
        expect(beyond).toEndWith(STEPS);
        expect(networkNotice(daemon, {}, "opencode")).toBeUndefined();
        // A daemon that did not tell one of the two is not taken for one that has none.
        expect(networkNotice({ network }, {}, "pi")).toBeUndefined();
        expect(
            networkNotice({ bedrock_endpoint: "https://gw.corp" }, { ALL_PROXY: "p" }, "pi"),
        ).toBe(beyond);
        // Certificates that were left out keep the first place and hide nothing.
        const both = networkNotice({ ...daemon, network: report }, {}, "pi") ?? "";
        expect(both).toStartWith(`${certificatesNotice("file_missing")} Beside that, the daemon `);
        expect(both).toContain("calls to https://gw.corp and ");
        expect(both).toEndWith(DOCTOR);
    });

    it("leave the address that a Pi names itself to the notice about its route, which says what the session goes without", () => {
        const network = { taken: [], left_out: {} };
        const [gateway, other] = ["https://gw.corp", "https://other.corp"].map((address) => ({
            AWS_ENDPOINT_URL: address,
        }));
        const fips = { AWS_USE_FIPS_ENDPOINT: "true" };
        for (const daemon of [null, "https://gw.corp", "https://gw.corp:443", "not_shown"])
            for (const [started, live] of [
                [gateway, gateway],
                [other, other],
                [fips, fips],
                // An extension can name one behind Pi's start, and take one away.
                [{}, other],
                [other, {}],
            ]) {
                const told = networkNotice(
                    { network, bedrock_endpoint: daemon },
                    started ?? {},
                    "pi",
                    live,
                );
                expect([daemon, started, live, told]).toEqual([daemon, started, live, undefined]);
            }
        // What else differs is told all the same.
        const proxied = { ...other, HTTPS_PROXY: "p" };
        const notice = networkNotice({ network, bedrock_endpoint: null }, proxied, "pi") ?? "";
        expect(notice).toContain("the daemon's model calls do not get this terminal's proxy");
        expect(notice).not.toContain("Bedrock");
    });

    it("keeps the doctor command when it is the line that pushes the detail over 512", () => {
        const endpoint = `https://${"x".repeat(40)}.corp`;
        const address = bedrockBeyond(endpoint, [{}]);
        const primary = certificatesNotice("file_missing");
        const unadvised = `${primary} Beside that, ${address}.`;
        expect(unadvised.length).toBeLessThanOrEqual(512);
        expect(`${unadvised} ${DOCTOR}`.length).toBeGreaterThan(512);
        expect(networkNotice({ network: report, bedrock_endpoint: endpoint }, {}, "pi")).toBe(
            `${primary} The Pi Bedrock address also differs. ${DOCTOR}`,
        );
    });

    it("keeps primary reasons and doctor within the toast bound with long endpoints", () => {
        const endpoint = (letter: string) =>
            `https://${Array.from({ length: 4 }, () => letter.repeat(60)).join(".")}`;
        const shell = { HTTPS_PROXY: "http://proxy.invalid" };
        const cases: readonly [NetworkReport, readonly string[]][] = [
            [{ taken: [], left_out: {} }, ["the Pi Bedrock address differs"]],
            [
                {
                    taken: ["HTTPS_PROXY"],
                    left_out: {
                        NODE_EXTRA_CA_CERTS: "file_too_large",
                        NO_PROXY: "value_too_long",
                    },
                },
                ["NODE_EXTRA_CA_CERTS (file_too_large)", "longer than 16 KiB"],
            ],
            [
                {
                    taken: ["HTTP_PROXY"],
                    left_out: { HTTPS_PROXY: "no_room", NO_PROXY: "value_too_long" },
                },
                ["HTTPS_PROXY (no_room)", "NO_PROXY (value_too_long)"],
            ],
        ];
        for (const [network, expected] of cases) {
            const notice =
                networkNotice({ network, bedrock_endpoint: endpoint("a") }, shell, "pi") ?? "";
            expect(notice.length).toBeLessThanOrEqual(512);
            expect(notice).toContain(DOCTOR);
            for (const reason of expected) expect(notice).toContain(reason);
            expect(notice).not.toContain(endpoint("a"));
            expect(notice).not.toContain(shell.HTTPS_PROXY);
        }
    });

    it("tell a session nothing where both sides have a proxy or neither, whatever its address", () => {
        const own = { http_proxy: "http://other", NODE_EXTRA_CA_CERTS: "/other.pem" };
        const taken = ["HTTPS_PROXY", "NODE_EXTRA_CA_CERTS"];
        expect(told({ taken, left_out: {} }, own)).toBeUndefined();
        expect(told({ taken: [], left_out: {} }, { NO_PROXY: "a" })).toBeUndefined();
        expect(told({ taken: ["NO_PROXY"], left_out: {} }, {})).toBeUndefined();
        const notice = told(report, {});
        expect(notice).toBe(`${certificatesNotice("file_missing")} ${DOCTOR}`);
        expect(networkNoticeTitle(notice ?? "")).toBe("Eidnara's daemon lacks certificates");
        expect(networkNoticeTitle("Eidnara is off in this process")).toBeUndefined();
        expect(certificatesNotice("not_certificates").length).toBeLessThanOrEqual(512);
    });

    it("explains a left-out proxy without counting it as taken", () => {
        const rejected = {
            taken: ["NO_PROXY"],
            left_out: { HTTPS_PROXY: "value_too_long" },
        } as const;
        const terminal = { HTTPS_PROXY: "http://proxy.invalid:8080" };
        const omitted = told(rejected, terminal) ?? "";
        expect(omitted).toContain("do not get this terminal's proxy and can fail");
        expect(omitted).toContain(DOCTOR);
        expect(omitted).toContain("left out HTTPS_PROXY (value_too_long)");
        expect(omitted).toContain("its value is longer than 4 KiB");
        expect(omitted).toContain("Correct the setting before starting it again");
        expect(omitted).not.toContain(terminal.HTTPS_PROXY);
        expect(omitted.length).toBeLessThanOrEqual(512);
        expect(told(rejected, {})).toBeUndefined();

        const another = told({ ...rejected, taken: ["HTTP_PROXY"] }, terminal) ?? "";
        expect(another).toContain(
            "some of the daemon's model calls can go without this terminal's proxy",
        );
        expect(another).not.toContain("do not get this terminal's proxy");
        expect(another).toContain("left out HTTPS_PROXY (value_too_long)");
    });

    it("accepts a 16 KiB bypass list and explains a larger one left out beside a taken proxy", () => {
        const at = "é".repeat(8_192);
        for (const name of ["NO_PROXY", "no_proxy"]) {
            expect(networkSettings({ [name]: at })).toEqual({ variables: { [name]: at } });
            expect(networkSettings({ [name]: `${at}x` })).toEqual({
                left_out: { [name]: "value_too_long" },
            });
        }
        expect(networkSettings({ HTTPS_PROXY: "x".repeat(4_097) })).toEqual({
            left_out: { HTTPS_PROXY: "value_too_long" },
        });
        const rejected = {
            taken: ["HTTPS_PROXY"],
            left_out: { NO_PROXY: "value_too_long" },
        } as const;
        // Even where the client has no proxy to compare, the daemon still has one without this list.
        const notice = told(rejected, {}) ?? "";
        expect(notice).toContain("it can go through the daemon's proxy");
        expect(notice).toContain(DOCTOR);
        expect(notice).toContain(
            "left out NO_PROXY (value_too_long): its value is longer than 16 KiB",
        );
        expect(notice.length).toBeLessThanOrEqual(512);
        expect(told(rejected, { HTTPS_PROXY: "p" })).toContain(
            "the daemon's model calls can use the proxy for hosts that were to be left out; the daemon left out NO_PROXY",
        );
        expect(told({ ...rejected, taken: [] }, {})).toBeUndefined();
        expect(networkLines(rejected, {}).join()).toContain("its value is longer than 16 KiB");
    });
});
