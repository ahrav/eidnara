import { describe, expect, it } from "bun:test";

import { getEventSession } from "./event-payloads";

describe("getEventSession", () => {
    it("returns the whole record, with or without the event's own session id beside it", () => {
        const info = {
            id: "ses_child",
            parentID: "ses_root",
            projectID: "p",
            time: { created: 1 },
        };

        expect(getEventSession({ info })).toEqual(info);
        expect(getEventSession({ sessionID: "ses_child", info })).toEqual(info);
    });

    it("returns null without a record that carries a string id, and where the event names another session", () => {
        expect(getEventSession(undefined)).toBeNull();
        expect(getEventSession({})).toBeNull();
        expect(getEventSession({ info: "ses_root" })).toBeNull();
        expect(getEventSession({ info: { parentID: "ses_root" } })).toBeNull();
        expect(getEventSession({ info: { id: 42 } })).toBeNull();
        expect(getEventSession({ sessionID: "ses_other", info: { id: "ses_child" } })).toBeNull();
    });
});
