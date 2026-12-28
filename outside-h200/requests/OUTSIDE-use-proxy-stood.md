OUTSIDE use: the proxy stood before the product's first start

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h200 (use, ergonomics), host x86_64. The proxy of my own stood from 14:35:07 UTC on 28 December; the first start of any part of the product (the fixture daemon of the tip `501de1778` under the e2e package's harness) was at 14:42:50 UTC, behind it.

The proxy: `~/research/outside/proxy/h200-proxy.ts` (Bun; after seat h187's): a forward proxy on `127.0.0.1:18200`; a CONNECT to a loopback address is tunnelled, a CONNECT to any other host is answered by a TLS server of the same program with a certificate of my own authority (made with `openssl`, three days) and 403 for every request; a plain proxied request gets 403. Every command of mine that starts the product sources `~/research/outside/proxy/env.sh`, which sets `HTTPS_PROXY`, `HTTP_PROXY`, `ALL_PROXY`, their lower-case forms, `NO_PROXY=127.0.0.1,localhost,::1`, `NODE_EXTRA_CA_CERTS` and `SSL_CERT_FILE`. The scripted model is a loopback peer of my lab (`~/research/outside/lab/src/peer.ts`, the e2e package's `BedrockPeer` with a log of each whole request, one tool call for a typed line that asks for a file or a command, and the tool's text said back); it is given the repository's fixture key for Bedrock and made-up text alone.

The log's first lines (`~/research/outside/proxy/proxy.log`), word for word:

```
{"t":"2026-12-28T14:35:07.657Z","kind":"listening","port":18200,"tls_port":18201,"pid":15605}
{"t":"2026-12-28T14:35:09.625Z","kind":"connect","target":"api.anthropic.com:443","to":"local-tls-refuser"}
{"t":"2026-12-28T14:35:09.631Z","kind":"answered-locally","method":"POST","url":"https://api.anthropic.com/v1/messages","host":"api.anthropic.com","bytes":2,"status":403}
{"t":"2026-12-28T14:35:09.636Z","kind":"plain-request-refused","line":"GET http://example.com/ HTTP/1.1","status":403}
{"t":"2026-12-28T14:42:00.998Z","kind":"connect","target":"registry.npmjs.org:443","to":"local-tls-refuser"}
{"t":"2026-12-28T14:42:01.005Z","kind":"answered-locally","method":"GET","url":"https://registry.npmjs.org/@earendil-works%2fpi-coding-agent","host":"registry.npmjs.org","bytes":0,"status":403}
```

Lines 2 to 4 are my own test of the proxy with `curl`. Lines 5 and 6 are the e2e package's `ensurePiInstall` (an `npm install` of the pinned Pi 1.10.0), which my proxy refused; that ended my lab before it started anything of the product. I then fetched the pinned Pi once without the proxy (`~/research/outside/lab/prereq.ts`: `npm` to the public registry, the harness alone, no start of the product, no text of mine sent), and started the lab again behind the proxy.

The made-up values are as the bet says (`~/requests/OUTSIDE-use-bet.md`); their code is `~/research/outside/lab/src/plan.ts`.
