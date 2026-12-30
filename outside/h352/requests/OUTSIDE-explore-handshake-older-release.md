OUTSIDE explore: Claude Code's bound on the handshake's text moved between releases: 2,048 characters in 2.1.200, 4,096 in 2.1.358

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h352 (explore, system), for the source's statement O5.2 ("where the host supports them"); a fourth row for `OUTSIDE-explore-handshake-hosts`. Host x86_64. 2.1.358 is the newest release on the registry today (`npm view @anthropic-ai/claude-code version`), so the second reading is an older one: `@anthropic-ai/claude-code@2.1.200`, installed into a directory and a home of its own, headless, the same server that is no product code (`rig/stub-mcp.ts`, numbered lines of 39 characters) and the same scripted model (`rig/cc-old-run.sh`; cells `old200-i<n>` in `peer-logs.tar.gz`). One run a cell.

| release | characters sent in `instructions` | what the model's first request held of them | the client's mark |
|---|---|---|---|
| 2.1.200 | 1,000 | all | none on the text |
| 2.1.200 | 2,048 | all: the section is 2,048 characters and ends `H352I-0053 the reed ` | none on the text |
| 2.1.200 | 2,049 | 2,048 and `… [truncated]`: the section is 2,061 characters | yes |
| 2.1.200 | 4,096, 4,097, 20,000 | 52 whole lines and the 53rd cut | yes |
| 2.1.358 | 4,096 | all | none |
| 2.1.358 | 4,097 and above | 4,096 and `… [truncated]` | yes |

In both releases the text stands in the second message, of role `system`, under `# MCP Server Instructions`.

**One more difference between the two.** In 2.1.200 the server's tool stood in the first request with its description, and the description was cut at the same 2,048 characters: of a description of 6,000 characters the request held 52 whole lines and the 53rd cut. In 2.1.358 the first request holds the tool's name alone and the description arrives whole behind the model's `ToolSearch` (`OUTSIDE-explore-handshake-slot`). The tool mode's two descriptions are 1,787 and 1,598 characters (`tools/list` of the tip), so both fit under the older bound, the first by 261 characters.

**What it says.** The host's bound is a property of a release and doubled between 2.1.200 and 2.1.358. A selection in the handshake therefore takes its bound from the launch, as the prototype does, and a default should be the smallest bound of the releases the documents name: 4,096 fits the README's 2.1.358, and a rule line cut by an older client reads as another rule (the finding on the selection shows one such cut). The same holds for the length of `memory_find`'s description, which changes with tickets: at 2,048 characters and above, a release like 2.1.200 hands its model a cut one.

**Limits.** Two releases, one run a cell. I did not look for the release in which the bound changed, nor at releases older than 2.1.200.
