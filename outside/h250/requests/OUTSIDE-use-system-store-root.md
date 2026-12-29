OUTSIDE use: a company's root that Pi trusts by `NODE_USE_SYSTEM_CA` is not trusted by the daemon's own Pi calls, and the status and the doctor blame the model's name, the account or the credit

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

**Corrected at 10:20 UTC on 29 December (the first text stood from 09:52).** The first text gave this finding for Pi and OpenCode alike. The OpenCode half does not carry to a real machine: a later check (`strace` of `bun` with no certificate variable set) shows that Bun opens `/etc/ssl/cert.pem` and looks into `/etc/ssl/certs` by itself, and the daemon's OpenCode is a Bun program. My stand-in for the system's store was the variable `SSL_CERT_FILE`, which the daemon does not hand on; a root in the real store would probably be trusted by the daemon's OpenCode without any variable. So the OpenCode cells below show only that `SSL_CERT_FILE` is not handed on. The Pi half stands on Node.js, which reads the system's store under a switch alone (`UNABLE_TO_VERIFY_LEAF_SIGNATURE` without it), and that switch is not handed on. Two counts were wrong as well and are put right below.

Seat h250 (use, ergonomics), condition 1 of the work laptop: every outbound connection goes through a proxy that the environment names, and the proxy answers with a certificate of the company's own authority. Build: `origin/main` at `532923fca776c43ba5387160766a2edce79a460a`, installed by the README's Install block, Pi 1.12.0, OpenCode 1.19.6, Node.js 24.24.0, Bun 1.3.14, host x86_64.

**The condition.** A proxy of the seat's own on loopback opens every CONNECT with a certificate that "Acme Corp Inspection Root CA" issues for the asked host and sends the request on; Amazon Bedrock's host is answered by a scripted model. The person's programs had no route out but loopback (a preloaded shim of the seat's refuses `connect()` elsewhere with ENETUNREACH; strace on the daemon's tree for the programs that the daemon starts without the person's environment).

**Part 1, which holds: the README's own way.** With `HTTPS_PROXY`, `HTTP_PROXY`, `NO_PROXY` and `NODE_EXTRA_CA_CERTS=<the company's root>` in the environment, the whole walk worked as written: all 17 steps from `bun install` to the rule found in OpenCode, 0 refused direct connections (shim log empty), 1,636 requests through the proxy between the first line and the last session (cargo 763, npm 578, Bun 284 with the 577 MB of `inputs:fetch` among them, Pi and OpenCode 11). The daemon's own calls followed: in a Pi session of 16 long turns the daemon's Pi made 6 summarizer calls, in an OpenCode session of 16 turns the daemon's OpenCode made 6; `strace -f -e trace=connect` on the daemon's tree showed 6 connects to `127.0.0.1:18300` (the proxy) and 6 to the daemon's own socket each time, and none elsewhere. The README's sentence "The daemon passes the starter's network settings to the harnesses that make its model calls" held.

**Part 2, the finding: the other common way.** On a company machine the root usually stands in the system's store, and a Node.js or Bun program is told to use that store: `NODE_USE_SYSTEM_CA=1` (or `--use-system-ca` in `NODE_OPTIONS`) for Node.js 24, `SSL_CERT_FILE` for Bun. I made that with `NODE_EXTRA_CA_CERTS` unset, `NODE_USE_SYSTEM_CA=1`, and `SSL_CERT_FILE` naming the system's bundle plus the company's root (it stands in for the system's store, which the seat may not write; Node.js reads it under that switch and Bun reads it by itself: `node` with `SSL_CERT_FILE` alone answered `UNABLE_TO_VERIFY_LEAF_SIGNATURE`, with the switch 200; `bun` with `SSL_CERT_FILE` alone 200). Same proxy, same install, a fresh data root, daemon stopped first.

| | README's way (`NODE_EXTRA_CA_CERTS`) | system's store (`NODE_USE_SYSTEM_CA=1`, `SSL_CERT_FILE`) |
|---|---|---|
| Pi: conversation turns answered | 16 of 16 | 16 of 16 |
| Pi: capture calls that reached the model | 16 | 16 (rule stored, `Memories: 1`) |
| Pi: the daemon's summarizer calls that reached the model | 6 | 0 (two sessions of 16 turns: 0 and 0) |
| Pi: `/eidnara-status` behind turn 16 | folds made | `Usage: 177,342 / 150,000 tokens`, `HistorySegments: 0`, `Context: 177.3k / 150k usable (118.2%)` |
| OpenCode: conversation turns answered | 16 of 16 | 16 of 16 |
| OpenCode: the daemon's summarizer calls that reached the model | 6 | 0 |
| proxy log, Bedrock's host | requests alone | Pi run: 1 `closed-without-request` (the client ended the TLS handshake); OpenCode run: 1 `handshake-failed` and 1 `closed-without-request` |
| connects of the daemon's tree (strace) | to the proxy | 1, to `127.0.0.1:18300`: the proxy was used, its certificate was not trusted |

What each surface said in the second column, word for word:

- Pi, `/eidnara-status`: `⚠ HistorySummarizer: The last try to summarize this session failed. The call to `amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0` was refused, and so is each further one until the cause is gone. Check the model's name in eidnara.jsonc, which is written `provider/model`, that your account has access to it, and that it has credit left and is under its spending limit. Or choose another model with `eidnara setup`.`
- `eidnara doctor --harness pi`: `WARN The last try to summarize a session of Pi failed. The call to ... was refused, and so is each further one until the cause is gone. Check the model's name in eidnara.jsonc ... that your account has access to it, and that it has credit left ...` and `Summary: PASS 9 / WARN 1 / FAIL 0`.
- `eidnara daemon doctor`: `Summarizer: last try failed for pi, by the place in the model chain: model 1 (refused)` and `Proxy and certificate settings of the daemon's model calls: HTTPS_PROXY, HTTP_PROXY, NO_PROXY, http_proxy, https_proxy, no_proxy`.
- OpenCode, `/eidnara-status`: `⚠ HistorySummarizer: The last try to summarize this session failed. The call to `amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0` failed. The daemon log has the reason.`
- The daemon log, for Pi: `daemon: history_summarizer firing failed for <session>: producer: run model_execution-...-1 failed: pi assistant stopped with reason "error"`; for OpenCode: `... failed: opencode reported a fault of its own without a reason; it can end so for a model name that it does not know before it exited with status 1`.
- Unasked, in 16 turns of Pi and 16 of OpenCode: nothing. The README's notice "Where one side has a proxy or certificate setting and the other has none" does not come, since the session and the daemon have the same settings: the proxy, and no `NODE_EXTRA_CA_CERTS`.

Count: 7 surfaces, 0 that name a certificate; 2 (Pi's status and `eidnara doctor`) name the model's name, the account or the credit as what to check, 1 (the daemon log for OpenCode) names "a model name that it does not know", 1 (`eidnara daemon doctor`) says `refused`. The person's conversation works and their rules are stored, so nothing shows that the fault is the network; the session grows past its usable window with no fold (118% at turn 16 with a scripted model; what a real model answers at its limit was not run).

**The cure, which no word leads to.** Name the company's root in `NODE_EXTRA_CA_CERTS` where the harness starts, run `eidnara daemon stop`, open the harness: part 1 is that state.

**Where in the code it stands.** `crates/host-runtime/src/model_execution/network.rs`: `PROXY_VARIABLES` (eight names) and `EXTRA_CA_VARIABLE = "NODE_EXTRA_CA_CERTS"` are all that the daemon's children take; `packages/opencode-plugin/src/shared/host-lifecycle/network-settings.ts` holds the same two lists for the start. `rg 'NODE_USE_SYSTEM_CA|use-system-ca|SSL_CERT_FILE|SSL_CERT_DIR|use-openssl-ca'` over `crates`, `packages/*/src`, `README.md` and `docs` finds 0 lines. The daemon starts its harness copies with an environment of its own making, so a switch in the person's environment does not reach them.

**The commands.** In the person's shell of condition 1, with `env-sysca.sh` (unset `NODE_EXTRA_CA_CERTS`; `NODE_USE_SYSTEM_CA=1`; a data root of its own):

```
eidnara daemon stop
bun rig/session.ts pi c1b-fold  "$P" "$C/peer" $'Tell me about the unit1 module.\nFILL 48 unit1' ... (16 lines) '/eidnara-status'
bun rig/session.ts pi c1b-fold2 "$P" "$C/peer" ... (16 lines) '/eidnara-status'     # with strace -f -e trace=connect on the daemon
bun rig/session.ts oc c1b-ocfold "$P" "$C/peer" ... (16 lines) '/eidnara-status'
eidnara daemon doctor; eidnara doctor --harness pi
```

Records on the seat's host under `~/research/outside/evidence/c1/` (part 1: `proxy.jsonl`, `c1-daemon.strace`, `c1-daemon-oc.strace`, `c1-fold.out`, `c1-ocfold.out`) and `evidence/c1b/` (`c1b-fold.txt`, `c1b-fold2.txt`, `c1b-ocfold.txt`, `c1b-daemon.strace`, `daemon.log`); the proxy is `rig/corp-proxy.mjs`, the shim `rig/h250shim.c`.

**Limits.** A scripted model. Pi in the second column: two sessions of 16 turns; every other cell one. The OpenCode cell was run twice: during the first run a session of mine for another check wrote into the same log, so I deleted that run's session record and ran it again; the daemon log keeps the first run's failure (09:49:11), with the same words as the second's (09:50:06). The system's store is stood in for by `SSL_CERT_FILE`; a machine whose root stands in the real store was not available. `AWS_CA_BUNDLE` alone was tried too: Pi itself does not follow it (no answer, 3 handshakes ended), so it is no case of this finding. Setup's fetch of the Pi runner through npm was not reached under this condition (the person's Pi and Node.js were the pinned ones), and the daemon's renewal of an SSO or role profile was not reached (no account); `aws_helper.rs` names the proxy and the certificates for it.

**What I would change.** (1) Hand the daemon's Pi the switches by which a person's Node.js trusts a company root, or their effect: `NODE_USE_SYSTEM_CA`, and `--use-system-ca` in `NODE_OPTIONS` (the second by the README of Node.js, not run with the product). `SSL_CERT_FILE` and `SSL_CERT_DIR` matter where a person has their store under another path. (2) Where they are not handed on, say so at the start: the notice that today compares proxy and certificate settings of the two sides can name a switch of the session that the daemon does not follow. (3) Give a model run that ends at the TLS handshake a reason of its own, and in place of "check the model's name, your account and your credit" say that the daemon's call did not trust the certificate it was shown, and that `NODE_EXTRA_CA_CERTS` is the setting it follows. (4) One sentence in the README beside "a copy of the certificates from `NODE_EXTRA_CA_CERTS`": it is the only certificate setting the daemon follows.
