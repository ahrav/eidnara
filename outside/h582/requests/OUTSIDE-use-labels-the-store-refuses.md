OUTSIDE use: fourteen of 78 ordinary names and labels are refused as a key or a field of a reference, and the documents name a link with a password alone

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h582 (use, ergonomics; for the source's statement O3.2). Build: the default branch at `4660e6fa98794ec18b45ca6887db35b3507e9959`, debug build of `eidnara-host`, host x86_64, a daemon over a development payload under a data root of its own, `eidnara-host gateway` on a binding of version 2 that lists `host_references` with `write`. Runs: `outside/h582/run-all.sh` on `eid-outside/eid-1/outside-h582-ergonomics`, sessions `i` (the forms of `outside/h582/forms.txt` and `pairs.txt`) and `j` (`forms-labels.txt`); three runs, equal line for line (`cmp` of `out/run2/forms.tsv`, `out/run2/forms-labels.tsv` with those of `run3`; the first run by hand gave the same words). Every form is made up.

**What I did.** I handed in 81 forms that a host's records carry, each once as the `key` of a `refer` (with one plain field) and once as a field (under a plain key), 162 `refer` lines, and asked one Find for each. 78 forms hold no credential (class A: a path, a ticket key, a UUID, two hashes, page and document addresses, a chat permalink, resource names, a message id, a mail address, a ULID, a DOI, titles, and labels of the shape `name=value`); 3 are links that carry one (class B: a signed link, a share link with a token, a link with a password). I also handed in ten labels as two fields side by side (`key` and `PORT-1234`).

**What I saw.**

| | forms | `written` as key and as field | `denied` as key and as field |
| --- | --- | --- | --- |
| class A, `forms.txt` | 42 | 38 | 4 |
| class A, `forms-labels.txt` | 36 | 26 | 10 |
| class B (a link with a credential) | 3 | 0 | 3 |
| a label as two fields, `pairs.txt` | 10 | 10 | 0 |

No form was taken in one place and refused in the other. Each of the 64 keys that were written came back from a Find byte for byte (`same` in the fifth column of the two tables), a Windows path, a title with letters outside ASCII and a message id in angle brackets among them; each marker of a refused hand-in was found by no Find (`"results":[]`, `complete`, `stale`). The answer to each refused line is `{"request_id":"…","outcome":"denied"}` and its log line `{"event":"answered","request_id":"…","outcome":"denied","form":"refer",…}`: neither says that the text was the cause, nor which member (the finding `OUTSIDE-use-one-word-for-twelve-causes` has the eleven other causes behind the same two lines).

The fourteen of class A that were refused, each beside a neighbour that was taken:

| refused (`denied`) | taken (`written`) |
| --- | --- |
| `key=PORT-1234`, `KEY=PORT-1234`, `key = PORT-1234`, `issue_key=PORT-1234` | `key: PORT-1234`, `key=1`, `primary_key=48213`, the two fields `key` and `PORT-1234` |
| `sort_key=title`, `partition_key=tenant#48213` | `keyword=harbor`, `keys=3` |
| `auth=sso` | `auth: sso`, `authentication=required`, `author=alice`, the two fields `auth` and `sso` |
| `token_type=refresh` | `token=none`, `token: 48213`, the two fields `token` and `48213` |
| `password=required` | `password policy v2`, `Password: reset flow for new hires`, `pass=ok`, the two fields `password` and `reset-guide-2026` |
| `secret_name=prod/db/reports` (the name of a secret, not its value) | `secret=false`, `arn:aws:secretsmanager:us-east-1:123456789012:secret:prod/db/reports-AbCdEf`, `vault_path=secret/data/reports` |
| `api_key_id=ak_48213`, `kms_key_id=1234abcd-12ab-34cd-56ef-1234567890ab` (ids of keys, not keys) | `arn:aws:kms:us-east-1:123456789012:key/1234abcd-12ab-34cd-56ef-1234567890ab`, the two fields `api_key` and `ak_48213` |
| `AKIAQ7ZXMPLE5KD3WV2N` and `arn:aws:iam::123456789012:user/reports/accesskey/AKIAQ7ZXMPLE5KD3WV2N` (the id half of a made-up cloud key pair, as a record of such keys is named) | `arn:aws:iam::123456789012:role/reports-reader` |

What this does to one host: a ticket tracker whose records carry the label `issue_key=PORT-1234` among sixteen has every such record refused whole, and none of them is ever a result. `outside/h582/bisect.sh` with `record-port-1234.txt` shows it and what the engineer has to send to learn the member (7 further `write` lines; `out/run2/m.table.tsv`).

**The sentences of the documents that the run stands beside.** `docs/portable-contract.md`, under what the default branch's build serves: "It answers `denied` to a `refer` in whose key, in one of whose fields or in whose fields side by side as it stores them its scanner reads a secret, as it can in a link that carries a password or a token". The one example is a link with a credential, and 3 of 3 such links were refused. The sentence does not prepare a host's engineer for the 14 of 78 forms with no credential in them, nor for the rule that the table above shows no pattern of: `key=PORT-1234` is refused and `key: PORT-1234` is taken, `sort_key=title` is refused and `primary_key=48213` is taken. The README's one paragraph for such a host ("A host that hands in references to records of its own finds them by the words of the fields it handed in ...") does not say that a hand-in can be refused for its words at all. No sentence of either document is contradicted; the gap is what they leave a host to find out.

**Where it stands in the code.** `crates/daemon/src/kernel_routes/reference.rs`, `Refer::is_taken` (the key, each field and the stored form `[revision,[fields]]` must pass `kernel::is_clean_identity`); `crates/kernel/src/redaction.rs`, `is_clean_identity`; `crates/context-core/src/redaction/scanner.rs` (the keyed rules `magic-keyed-assignment…` and the provider rule `magic-aws-access-key-id`); `crates/portable-gateway/src/write.rs`, `hand_in` (the daemon's `invalid_input` becomes `denied`).

**What I would change, small.** I do not propose to loosen the scan: a host "hands in no field that holds content", and a refusal of the whole hand-in keeps the store to what was sent or to nothing (the search of the finding `OUTSIDE-use-result-table-1` finds 0 bytes of every refused form). Two words instead, and one thing seen:

1. In the contract's sentence above, a second example and the way round that the runs showed (the wording is that of the addition at this request's end, which a grid of 704 labels corrected; my first wording named a colon as a way round, and it is none): "..., and as it does in a label of the shape `name=value` whose name holds `key`, `token`, `auth`, `password`, `secret`, `credential` or `bearer` and whose value is a word; this build took every such label with a space in the place of the `=`, and with the name and the value as two fields." The lead may prefer the shorter "a host that is refused for a label hands its name and its value in as two fields".
2. The member on the log line, as the other finding proposes (`key`, `fields` or `principal`, and no text).

**For the statement.** O3.2 says that a reference-only source leaves identifiers and permitted metadata in the store. For 14 of the 78 ordinary forms the store takes neither the identifier nor the metadata, whole record by whole record, and says `denied`. Whether that is a case in which the statement is not met, or the price of keeping secrets out, is the lead's ruling; the count and the two lines are above.

Seen beside it: no published case file holds a `refer` that is refused for its text (`grep` over the twelve files `reference-*.json` of `crates/portable-conformance/fixtures-version-2` finds no link with a password, no `token`, `secret` or `password` and no key id in them; the eleven `denied` that they expect are of a form, of a source and of a binding of version 1), so a host's developer meets this answer first in production.

**Added at 21:10 UTC: the rule, mapped, and a correction of my first proposal.** The table above made me write "no pattern"; a grid shows one. Session `q` (`outside/h582/mk-grid.sh`, run by `run-one.sh` on the release build of the prototype's commit, which differs from the default branch's in the gateway's log line alone; two runs with equal tables, `out/run-q-1-release/grid.txt`): 704 labels, each the one field of a `refer` under a plain key, made of 22 names, 4 separators (`=`, ` = `, `: `, a space) and 8 values (`PORT-1234`, `title`, `48213`, `true`, `none`, `alice`, `a1b2c3d4e5f6`, `prod/db/reports`). 182 of the 704 were `denied`:

| | `denied` |
| --- | --- |
| separator `=` | 83 of 176 |
| separator ` = ` | 78 of 176 |
| separator `: ` | 21 of 176 |
| a space | 0 of 176 |
| the value `true`, the value `none` | 0 of 88 each |
| the value `48213` | 9 of 88 (behind `password`, `passphrase`, `secret` alone) |
| a value that is a word (`title`, `alice`) | 31 of 88 each |
| a value with a digit or a slash in a word (`PORT-1234`, `a1b2c3d4e5f6`, `prod/db/reports`) | 37 of 88 each |
| the names `pwd`, `session`, `signature`, `cert`, `owner`, `status` | 0 of 32 each |
| the names `key`, `issue_key`, `sort_key`, `private_key`, `token_type`, `auth`, `authorization`, `secret_name`, `credential`, `bearer` | 10 of 32 each (every word value behind `=` and ` = `, none behind `: `) |
| the names `api_key`, `access_key`, `token` | 13 of 32 each (those, and three values behind `: `) |
| the names `passphrase`, `password`, `secret` | 11, 16 and 16 of 32 |

So, for a host's engineer: a label whose name holds `key`, `token`, `auth`, `password`, `passphrase`, `secret`, `credential` or `bearer`, written with `=` and a value that is a word, is refused; the same label with a space between the name and the value was taken 176 of 176 times, and as two fields 10 of 10. A colon is no way round, as my first wording of the proposal had it: behind `: ` six names still refuse some values (21 of 176; `api_key: PORT-1234`, `token: PORT-1234`, `password: 48213`). The sentence I would now put into the contract beside "as it can in a link that carries a password or a token": "..., and as it does in a label of the shape `name=value` whose name holds `key`, `token`, `auth`, `password`, `secret`, `credential` or `bearer` and whose value is a word; this build took every such label with a space in the place of the `=`, and with the name and the value as two fields." The prototype named `"unkept":"fields"` on the log line of 182 of these 182 refused hand-ins.

**Added at 21:18 UTC: the same rule over the address of a record, which is an identifier.** Session `u` (`outside/h582/forms-addresses.txt`, 20 forms, each as the key and as a field; two runs on the debug build of the default branch, equal; `out/run-u-1/forms-addresses.tsv`). Refused in both places, 9 of 20: the addresses `https://tracker.example.test/issues?key=PORT-1234`, `https://tracker.example.test/browse?issue_key=PORT-1234&view=full`, `https://wiki.example.test/page?id=48213&auth=sso`, `https://app.example.test/view?doc=48213&token_type=refresh`, `https://app.example.test/list?sort_key=title&page=2` and `https://tracker.example.test/issues#key=PORT-1234`; the query string `project=PORT&key=PORT-1234&status=open`; and a field written as JSON, `"key":"PORT-1234"` and `{"key":"PORT-1234","status":"open"}`. Taken in both places, 11 of 20, each key given back byte for byte: `https://tracker.example.test/issues?id=48213&view=full`, `https://tracker.example.test/key/PORT-1234`, `key:PORT-1234`, `key/PORT-1234`, `key#PORT-1234`, `key|PORT-1234`, `key -> PORT-1234`, `[key] PORT-1234`, `issue_key: PORT-1234`, `key,PORT-1234` and the name and the value with a tab between them. So a tracker whose record's address carries `?key=` has no key to hand in but another name of its own for the record, and a host that hands its fields in as JSON has every such field refused; this is the part of the count that speaks of identifiers and not of labels.
