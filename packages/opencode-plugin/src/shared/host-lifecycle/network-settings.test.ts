import { describe, expect, it } from "bun:test";
import { networkSettings } from "./network-settings";

describe("the user's network settings", () => {
    it("omits unset names and an empty certificate path", () => {
        expect(networkSettings({})).toBeUndefined();
        expect(networkSettings({ NODE_EXTRA_CA_CERTS: "" })).toBeUndefined();
    });

    it("keeps both spellings and nothing that turns a check off or loads code", () => {
        const env = {
            HTTPS_PROXY: "http://upper.proxy.invalid",
            https_proxy: "http://other",
            all_proxy: "socks5://s",
            NO_PROXY: "intern.corp",
            NODE_EXTRA_CA_CERTS: "/etc/corp.pem",
            NODE_TLS_REJECT_UNAUTHORIZED: "0",
            NODE_OPTIONS: "--require x",
        };
        expect(networkSettings(env)).toEqual({
            variables: {
                HTTPS_PROXY: "http://upper.proxy.invalid",
                https_proxy: "http://other",
                all_proxy: "socks5://s",
                NO_PROXY: "intern.corp",
            },
            extra_ca_file: "/etc/corp.pem",
        });
    });

    it("hands on defined empty proxy values without choosing their case", () => {
        const upper = { HTTPS_PROXY: "http://proxy.invalid:8080", NO_PROXY: "*" };
        expect(networkSettings(upper)).toEqual({ variables: upper });
        const both = { ...upper, https_proxy: "", no_proxy: "" };
        expect(networkSettings(both)).toEqual({ variables: both });
        expect(networkSettings({ ALL_PROXY: "", NODE_EXTRA_CA_CERTS: "" })).toEqual({
            variables: { ALL_PROXY: "" },
        });
    });

    it("name what does not fit and keep the rest", () => {
        expect(
            networkSettings({
                HTTPS_PROXY: "http://proxy.corp",
                NO_PROXY: "é".repeat(8_193),
                NODE_EXTRA_CA_CERTS: "corp.pem",
            }),
        ).toEqual({
            variables: { HTTPS_PROXY: "http://proxy.corp" },
            left_out: { NO_PROXY: "value_too_long", NODE_EXTRA_CA_CERTS: "path_not_absolute" },
        });
        expect(networkSettings({ NODE_EXTRA_CA_CERTS: `/${"a".repeat(4_096)}` })).toEqual({
            left_out: { NODE_EXTRA_CA_CERTS: "value_too_long" },
        });
    });
});
