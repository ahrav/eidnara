OUTSIDE use: the documents say that a user of its own keeps an organization's daemon apart and give no line that starts one; every line they give sets the variable under the reader's own login

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h480 (use, ergonomics; statement O2.3), host x86_64, default branch at `ea0815e01d`. This finding is about the documents; its run is the walk of my other requests, which stands in the arrangement that the documents' own lines produce.

**What the documents say.** README, on two organizations: "What keeps two organizations apart is a data root each, served by a daemon that runs as a user of that organization alone, as the contract's section Deployment gives it." `docs/portable-contract.md`, Deployment: "a host that serves two organizations gives each a data root of its own, served by a daemon that runs as a user of that organization alone", and behind it: "every process that runs as the daemon's user can read the daemon's key and with it reach every workspace and every existing project under that root, also where that user runs the daemon of another organization's data root."

**What they give the operator to type.** Counted at the tip:

```
README.md: 0 lines with sudo, systemd, runuser or su -
docs/portable-contract.md: 0 lines with sudo, systemd, runuser or su -
packages/cli/README.md: 0 lines with sudo, systemd, runuser or su -
README lines that set XDG_DATA_HOME in a command: 4
1042: host() { XDG_DATA_HOME="$contract/data" "$contract/build/payload/bin/eidnara-host" "$@"; }
1213: XDG_DATA_HOME="$contract/data" "$contract/build/reference_client" ws-1 harbor "$contract/build/payload/bin/eidnara-host" gateway
1330: `XDG_DATA_HOME="<the data root>" "<the unpacked build>/build/build/payload/bin/eidnara-host" stop`
1469: claude mcp add eidnara --scope local --env XDG_DATA_HOME="<data root>" -- "<eidnara-host>" gateway --tools '<bind>'
```

(`grep -c -i -E 'sudo|systemd|runuser|su -'` and `grep -n 'XDG_DATA_HOME='` over the files of `ea0815e01d`.) Each of the four runs under the reader's own login. No sentence says how a daemon is started as another user, how the operator's `workspace` commands or a host's gateway are then run as that user, or that the README's own lines, taken twice for two organizations, give two roots under one user.

**What following the lines gives.** Two data roots under one uid, which is the arrangement of my walk: `stat -c '%U %a %n'` reads `tsw 700 acme/data`, `tsw 700 globex/data`, and the same for `eidnara` and `eidnara/run` under each. There the contract's second sentence holds in full: one variable in one command reaches the other organization's daemon. My runs of it, each a request: a slipped restart that leaves the other root served under my `HOME` (`OUTSIDE-use-restart-under-the-slip-serves-the-other-root-under-my-home`), an erase, a delete, an archive and an export of the other organization's memory of the equal name (`OUTSIDE-use-workspace-commands-name-the-root-behind-the-deed`), a `stop` and a `--seed` (`OUTSIDE-use-sixteen-commands-name-no-data-root`). The README does say this of two people ("Under one login this keeps the memories and sessions of the two from mixing, and each can still read the other's files", Two people on one machine); the paragraph on organizations does not send its reader there.

**For the statement.** Where each organization has a user, the product's files are closed to the other by mode (every directory I looked at is 0700; the seat h239 read every file 0600), so a slipped variable under the wrong user would meet a refusal of the operating system. I could not run that: this host gives me one uid.

**What I would change.** A block of three lines under the paragraph on organizations, with the user in each: the daemon's start as the organization's user (`sudo -u <user> env HOME=… XDG_DATA_HOME=… eidnara daemon start`, or the service unit that does the same), one `workspace` command as that user, and a gateway's launch as that user; and one sentence: "two data roots under one login are kept apart by `XDG_DATA_HOME` alone: a command with the other root in it acts on the other organization." Whether `sudo -u` is the product's intended road is the lead's to say; no document names one.

Limits: no run under a second user; the count is of three documents (the README, the contract, the CLI's README) at `ea0815e01d`.
