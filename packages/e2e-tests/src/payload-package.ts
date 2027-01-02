/** The payload's package by the names that the tests meet: of this machine's platform, and of all. */
import { ownPlatform } from "@eidnara/opencode/shared/platform";
import hostRelease from "../../../release/host-release.json";

/** The package's directory, in `packages/` and below the scope of an install. None has the name on another machine. */
export const PAYLOAD_PACKAGE = (ownPlatform()?.package ?? "@eidnara/host-of-no-platform").slice(
    "@eidnara/".length,
);

/** The targets that are supported, for a text. */
export const SUPPORTED_TARGETS = hostRelease.platforms.supported
    .map(({ target }) => target)
    .join(" or ");
