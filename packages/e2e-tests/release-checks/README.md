# Standalone release checks

Run each file alone from `packages/e2e-tests` on the check host. Record the candidate and earlier release commits, the built artifacts used, and the actual Node, Pi, and OpenCode versions. Count a run only if the named cases run; `SKIPPED` and `NOT READ` are not passes.

| Check | Inputs and command |
| --- | --- |
| [Release return](release-return.test.ts) | Set the fixture variables below; run `bun test --timeout 300000 release-checks/release-return.test.ts` separately with `EIDNARA_E2E_FROM_RELEASE=contract-release-1` and `EIDNARA_E2E_FROM_RELEASE=eidnara-2026.12.27`. Each run opens one disposable store with the earlier release, candidate, earlier release, and candidate, in order. |
| [Old transcript copies](r2-copy-cleanup.test.ts) | Set the fixture variables with `EIDNARA_E2E_FROM_RELEASE=eidnara-2026.12.27`; run `bun test --timeout 600000 release-checks/r2-copy-cleanup.test.ts`. The candidate removes the copies in the background and both releases read the same summaries. |
| [Open session across an update](open-session-update.test.ts) | Set both install variables below, with `openssl` on `PATH`; run `bun test --timeout 1500000 release-checks/open-session-update.test.ts`. Use the second release or a qualified successor for the earlier install, not `contract-release-1`. Run the same test with the earlier install in both variables as the control: the assertions that the open session's new messages are not read for memory before reopening must fail. |
| [Gateway with installed packages](gateway.test.ts) | Set `EIDNARA_E2E_UPDATE_TO` to the candidate install and `EIDNARA_E2E_BEFORE_GATEWAY` to the `eidnara-2026.12.27` install; run `bun test --timeout 900000 release-checks/gateway.test.ts`. The second install supplies two positive controls that call past a configured gateway. If the pinned Pi version changes, qualify a matching Pi control before relying on that case. |

**Fixture variables:** `EIDNARA_E2E_REQUIRE_RELEASE=1`; `EIDNARA_E2E_RELEASE_FIXTURE` points to the earlier release's built `direct_host_fixture`, and `EIDNARA_E2E_RELEASE_PI_PLUGIN` to its `packages/pi-plugin` directory with `dist/index.js`. Set `EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN` to the candidate's separately built fixture. Build the candidate's Pi plugin in the test tree; the RPC runner uses that tree's pinned Pi CLI.

**Install variables:** `EIDNARA_E2E_UPDATE_FROM` and `EIDNARA_E2E_UPDATE_TO` point to the directories where `npm install` installed each release's tarballs. The checks use private data roots and do not replace the supplied installs. The open-session check copies the install before replacing packages.

Have the pinned Node and OpenCode binaries and `npm` on `PATH`, the pinned Pi package available as for `installed-start`, and the candidate Pi plugin built. These checks cover their scripted sessions, not a live downgrade procedure or physical erasure of old storage bytes.
