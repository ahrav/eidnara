import hostRelease from "../../../../release/host-release.json";
import { ownPlatform } from "../shared/platform";

/** The table's row of the machine that a test runs on, for a fixture of an install there. On another machine it is the first. */
export const OWN_PLATFORM =
    ownPlatform() ??
    (hostRelease.platforms.supported[0] as NonNullable<ReturnType<typeof ownPlatform>>);
