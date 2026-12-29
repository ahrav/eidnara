# Seat h280 (outside, use, ergonomics): the person presses stop

Campaign eid-1, 29 December 2026. The programs and the records of the seat's bet. The findings and the table are
requests to the campaign's lead (`OUTSIDE-use-*`); nothing here is a product change.

The runs were made in a tree of the default branch at `11970e18a` with a release `direct_host_fixture` daemon and the
pinned harness closures (Pi 1.10.0 under Node 24.24.0, OpenCode 1.19.6), Bun 1.3.14, on x86_64. This branch is cut
from the seat's checkout, which stands at an older commit: to run a cell, copy `outside-h280/` into a tree of
`11970e18a`, build `direct_host_fixture` (release, feature `direct-host-fixture`), the TypeScript packages and the
shared-memory addon there, and start from that tree's root. Every text is made up and no request left the host.

## What a cell is

One harness's own terminal interface in a tmux window of the seat's own tmux server (150 by 45), with a fixture
daemon, a data root and a supplier of its own. Keys are typed with `tmux send-keys`, the screen is read with
`tmux capture-pane`. A person's act falls at a moment where one of the product's own model calls stands at the
supplier.

- `meter.mjs` (Node 24): the supplier. Seat h244's meter (`outside-h244/meter.mjs` on
  `eid-outside/eid-1/outside-h244-system`) with one addition, `netDown` in its control file: while it is true, a
  request that arrives or whose answer falls due gets no byte, and when it turns false the silent streams are reset.
- `stage.ts` (Bun): what `outside-h244/day.ts` sets up (the daemon, the meter's doors, an isolated home for the
  harness), with no session driven from it. It writes `launch.sh`, which starts the harness's terminal interface, and
  serves a local control door for the readings a screen does not give (`session.status`, `memory.capture.status`,
  the plugins' own status lines) and for the daemon's stop and start. `--with-tui` registers the OpenCode package as
  `eidnara setup` does, so that its terminal plugin (the sidebar, the dialogs) is there.
- `cell-up.sh`, `cell-down.sh`: a cell's start, and its end with its data cleared.
- `cell.sh <pi|opencode> <F|X|A|R|S|W> <act> <base-port> [nap-seconds] [name-suffix]`: one cell from its lead-up to
  its end. Moments: F a fold's summary, X capture's extraction, A `/eidnara-aug`, R a session review, W the wait
  for a summary that the README names (the supplier then states a request's size as its usage), S the
  standing-or-remark sorting. Acts: `wait`
  (nothing), `esc`, `ctrlc`, `close`, `kill`, `kill9`, `new`, `model`, `sleep`, `net`, `daemonstop`, `late-esc`,
  `late-kill`, and `none` (set up and leave standing for the hand).
- `h.sh`: the helpers for a cell driven by hand. `digest.sh <cell>...`: a cell in a few lines. `summ.sh <cell>`: the
  same, longer. `sig.sh <cell>`: a cell's outcome as one line, to hold two runs against each other. `pack.sh`: the
  small records copied into this tree.

## The records (`runs/`)

One directory a cell, `<harness>-<moment>-<act>`: `meter.jsonl` (the supplier's ledger), `timeline.txt` (what the
driver did, with the act's time in `act-time.txt`), `screen-*.txt` (the screen before the act, 3 s behind it, when
settled, when the harness was opened again, and at the next thing the person did), `ledger-settled.json` and
`ledger-later.json` (the daemon's own account), `processes-*.txt`, `sessions-*.json`.

- no suffix: the first run of a cell. `-r2`: the second run of the same cell (Pi; OpenCode without its terminal
  plugin, as in the first run).
- `-tui`: OpenCode with its terminal plugin registered, the arrangement a person has behind `eidnara setup`; these
  are the cells the table's OpenCode screens are read from.
- `-fast`: `/eidnara-aug` with a researcher that answers in 12 s.
- `-hand3`, `-status`, `-tui` with `none`: cells driven on by hand (26 more turns behind a fold; `/eidnara-status`
  during and behind a fold; the sidebar during a fold).
- `-proto`, `-proto-fast`: Pi with `pi-aug-escape.patch` built in (see below).
- `agree.sh`: the second and third runs held against the first (135 pairs, the same calls and outcomes, every end
  time within 2 s). `tui.sh <cell>...`: what OpenCode's sidebar and toasts said at each shot of a cell.

A screen is kept without the filler words of the lead-up turns and without trailing blanks, so in OpenCode's
screens the sidebar stands further left than on the terminal.

## The prototype (`pi-aug-escape.patch`)

A patch against the default branch at `11970e18a`, not applied on this branch: while `/eidnara-aug` waits for its
researcher in Pi, an overlay of the command's own takes Escape, ends the researcher and keeps the prompt back. The
request `OUTSIDE-use-aug-stop-key-prototype` says what it was run on and what it does not do.

## Tries that brought nothing about

- `-over`, `-big`, `-huge` (and `-over-tui`, `-big-tui`, `-huge-tui`): the moment F with the supplier stating 33,000
  input tokens for the turn that fills a window of 30,000, and with lead-up turns of 21 KB and 35 KB of text
  (`FILL_OVERRIDE`, `BALLAST_REPEAT`), to bring about the one wait for which the README names Escape ("Where the
  next request would pass the model's limit while a summary is being made, it waits for that summary, for 90 seconds
  at most"). It did not occur: requests of up to 298 KB went out within 2.5 s of the summary call. The scripted
  supplier's stated usage does not follow a request's size, so the runs do not say whether that is the product's
  doing. The cells otherwise behave as the F cells of the table. The moment `W` then brought the wait about in
  OpenCode, with a supplier that states a request's own size as its usage (`opencode-W-*-tui`, the table's part 4).
