OUTSIDE use: result table, part 2 of 4: 81 forms of an identifier and of permitted metadata, as a key and as a field

## What I need

Nothing. This is an outside seat's result table for the lead, filed ahead of the result note.

## What I have

Seat h582 (use, ergonomics; for the source's statement O3.2). Build and runs as part 1 says: the default branch at `4660e6fa98794ec18b45ca6887db35b3507e9959`, debug build, host x86_64; sessions `i` (workspace `ws-i`, the forms of `outside/h582/forms.txt` and `pairs.txt`) and `j` (`ws-j`, `forms-labels.txt`) of `outside/h582/run-all.sh` on `eid-outside/eid-1/outside-h582-ergonomics`. Three runs with the same words; `cmp` finds `out/run2/forms.tsv` and `out/run2/forms-labels.tsv` equal to those of `out/run3`, and to those of a fourth run on a release build of the same source (`out/run5-release`; part 3 says how).

Each form was handed in twice on a binding of version 2 that lists `host_references` with `write`: as the `key` of a `refer` with the one field `ledger mkkNN` (column "as key"), and as the first field of a `refer` under the key `doc/fNN` with the second field `ledger mkfNN` (column "as field"); revision 1, order 1, a deadline of 5,000 ms. One Find then asked for each marker. Class A is an ordinary identifier or label with no credential in it; class B is a link that carries one. Every form is made up.

Counts: 81 forms, 162 `refer` lines. Class A: 78 forms, 64 `written` in both places and 14 `denied` in both places. Class B: 3 forms, 3 `denied` in both places. No form was taken in one place and refused in the other. Each of the 64 keys that were written came back from its Find byte for byte (one result, `complete`, `stale`); each of the 34 markers of a refused line was found by no Find (`"results":[]`, `complete`, `stale`). Every `denied` line has the answer `{"request_id":"…","outcome":"denied"}` and the log line `{"event":"answered","request_id":"…","outcome":"denied","form":"refer",…}`. Ten labels handed in as two fields side by side were all `written`.

`forms.txt` (session `i`):

| form | class | as key | as field | the form |
| --- | --- | --- | --- | --- |
| path | A | written | written | `docs/reports/q4.pdf` |
| ticket_key | A | written | written | `PORT-1234` |
| uuid | A | written | written | `7c9e6679-7425-40de-944b-e07fc1f90ae7` |
| commit_sha1 | A | written | written | `9e3cff10a6cf0c49c3122eb37676d5d3390ab932` |
| sha256_hex | A | written | written | `3b1f0c9a7d2e4f6a8b0c1d2e3f4a5b6c7d8e9f0a1b2c3d4e5f6a7b8c9d0e1f2a` |
| page_url | A | written | written | `https://wiki.example.test/spaces/PORT/pages/48213/ledger` |
| page_url_query | A | written | written | `https://tracker.example.test/issues?id=48213&view=full` |
| drive_file_id | A | written | written | `1Qx7mVs0XkA5nFMdKvBdBZjgmUUqptlbs74OgvE2upzw` |
| doc_url_with_id | A | written | written | `https://docs.example.test/document/d/1Qx7mVs0XkA5nFMdKvBdBZjgmUUqptlbs74OgvE2upzw/edit` |
| page_id_hex32 | A | written | written | `a8aec43384f447ed84390e8e42c2e089` |
| chat_message | A | written | written | `C024BE91L/p1767118800000100` |
| chat_permalink | A | written | written | `https://chat.example.test/archives/C024BE91L/p1767118800000100` |
| s3_resource_name | A | written | written | `arn:aws:s3:::reports-bucket/q4.pdf` |
| iam_role_name | A | written | written | `arn:aws:iam::123456789012:role/reports-reader` |
| access_key_record | A | denied | denied | `arn:aws:iam::123456789012:user/reports/accesskey/AKIAQ7ZXMPLE5KD3WV2N` |
| object_version | A | written | written | `s3://reports-bucket/q4.pdf?versionId=3HL4kqtJlcpXroDTDmJ+rmSpXd3dIbrHY+MTRCxf3vjVBH40Nr8X8gdRQBpUMLUo` |
| mail_message_id | A | written | written | `<CAF=q4ledger.48213@mail.example.test>` |
| owner_mail_address | A | written | written | `alice.ledger@example.test` |
| database_row | A | written | written | `postgres://reader@db.example.test/reports?table=ledger&id=48213` |
| base64_json_id | A | written | written | `eyJpZCI6NDgyMTMsInJldiI6N30=` |
| ulid | A | written | written | `01JGM3ZK5W8Q4T7N2X9B6C1D0E` |
| doi | A | written | written | `10.1000/xyz123.48213` |
| urn_uuid | A | written | written | `urn:uuid:7c9e6679-7425-40de-944b-e07fc1f90ae7` |
| content_address | A | written | written | `bafybeigdyrzt5sfp7udm7hu76uh7y26nf3efuylqabf3oclgtqy55fbzdi` |
| crm_record_id | A | written | written | `0015g00000XyZabAAF` |
| customer_id | A | written | written | `cus_NffrFeUfNV2Hib` |
| windows_path | A | written | written | `C:\Reports\2026\q4.pdf` |
| unicode_title | A | written | written | `Hafenplan – Entwurf (März)` |
| repo_issue_path | A | written | written | `group/api-token-service/-/issues/42` |
| saved_filter | A | written | written | `assignee = alice AND status = open` |
| label_key_equals | A | denied | denied | `key=PORT-1234` |
| label_token_number | A | written | written | `token: 48213` |
| label_secret_flag | A | written | written | `secret=false` |
| label_auth_kind | A | denied | denied | `auth=sso` |
| label_workdir | A | written | written | `pwd=/srv/app/reports` |
| label_api_key_id | A | denied | denied | `api_key_id=ak_48213` |
| title_secret_santa | A | written | written | `Secret Santa 2026: gift list` |
| title_rotate_key | A | written | written | `How to rotate the API key` |
| title_password_policy | A | written | written | `password policy v2` |
| title_password_colon | A | written | written | `Password: reset flow for new hires` |
| title_token_colon | A | written | written | `Token: economics primer for the board` |
| title_bearer | A | written | written | `Bearer bonds and their custody` |
| presigned_link | B | denied | denied | `https://bucket.example.test/reports/q4.pdf?X-Amz-Algorithm=AWS4-HMAC-SHA256&X-Amz-Credential=AKIAQ7ZXMPLE5KD3WV2N%2F20261230%2Fus-east-1%2Fs3%2Faws4_request&X-Amz-Signature=3b1f0c9a7d2e4f6a8b0c1d2e3f4a5b6c7d8e9f0a1b2c3d4e5f6a7b8c9d0e1f2a` |
| share_link_token | B | denied | denied | `https://files.example.test/s/q4?token=9f8e7d6c5b4a39281706f5e4d3c2b1a0` |
| link_with_password | B | denied | denied | `sftp://reader:Zq7mK2pX9vR4h582@files.example.test/reports/q4.pdf` |

`forms-labels.txt` (session `j`): labels of the shape `name=value` and names of records about keys:

| form | class | as key | as field | the form |
| --- | --- | --- | --- | --- |
| key_colon | A | written | written | `key: PORT-1234` |
| key_upper | A | denied | denied | `KEY=PORT-1234` |
| key_spaced | A | denied | denied | `key = PORT-1234` |
| key_one | A | written | written | `key=1` |
| issue_key | A | denied | denied | `issue_key=PORT-1234` |
| primary_key | A | written | written | `primary_key=48213` |
| sort_key | A | denied | denied | `sort_key=title` |
| partition_key | A | denied | denied | `partition_key=tenant#48213` |
| keyword | A | written | written | `keyword=harbor` |
| keys_count | A | written | written | `keys=3` |
| author | A | written | written | `author=alice` |
| authority | A | written | written | `authority=finance` |
| authentication | A | written | written | `authentication=required` |
| auth_colon | A | written | written | `auth: sso` |
| token_none | A | written | written | `token=none` |
| token_kind | A | denied | denied | `token_type=refresh` |
| session | A | written | written | `session=2026-Q4` |
| signature | A | written | written | `signature=pending` |
| credential | A | written | written | `credential=none` |
| private_flag | A | written | written | `private=true` |
| access | A | written | written | `access=public` |
| pass | A | written | written | `pass=ok` |
| password_required | A | denied | denied | `password=required` |
| secret_name | A | denied | denied | `secret_name=prod/db/reports` |
| secret_record | A | written | written | `arn:aws:secretsmanager:us-east-1:123456789012:secret:prod/db/reports-AbCdEf` |
| kms_key_record | A | written | written | `arn:aws:kms:us-east-1:123456789012:key/1234abcd-12ab-34cd-56ef-1234567890ab` |
| kms_key_id | A | denied | denied | `kms_key_id=1234abcd-12ab-34cd-56ef-1234567890ab` |
| vault_path | A | written | written | `vault_path=secret/data/reports` |
| ssh_key_fingerprint | A | written | written | `SHA256:nThbg6kXUpJWGl7E1IGOCspRomTxdCARLviKw6E5SY8` |
| key_id_bare | A | denied | denied | `AKIAQ7ZXMPLE5KD3WV2N` |
| owner_equals | A | written | written | `owner=alice` |
| status_equals | A | written | written | `status=open` |
| id_equals | A | written | written | `id=48213` |
| rev_equals | A | written | written | `rev=7` |
| type_equals | A | written | written | `type=runbook` |
| team_equals | A | written | written | `team=north` |

`pairs.txt` (session `i`): a label's name and its value as two fields of one `refer`, under a plain key, with a third field as the marker:

| the fields | answer |
| --- | --- |
| the two fields `owner` and `alice` | written |
| the two fields `status` and `open` | written |
| the two fields `token` and `48213` | written |
| the two fields `key` and `PORT-1234` | written |
| the two fields `secret` and `false` | written |
| the two fields `password` and `reset-guide-2026` | written |
| the two fields `api_key` and `ak_48213` | written |
| the two fields `passphrase` and `required` | written |
| the two fields `auth` and `sso` | written |
| the two fields `credentials` and `rotated 2026-12-01` | written |

What the rows add up to: the finding `OUTSIDE-use-labels-the-store-refuses`. The contract names one example of a `refer` that the build refuses for its text ("as it can in a link that carries a password or a token"); 3 of 3 such links were refused, and so were 14 of 78 forms with no credential in them, by no rule that a host's engineer can read from the documents (`key=PORT-1234` refused, `key: PORT-1234` and the two fields `key` and `PORT-1234` taken; `sort_key=title` refused, `primary_key=48213` taken). No sentence of the documents is contradicted by a row of this part.

With the prototype on the branch (`654d8a9979`, the request `OUTSIDE-use-prototype-log-names-the-member`) each of the 34 refused lines of these two sessions names its member on the log line: `"unkept":"key"` for the 17 handed in as the key, `"unkept":"fields"` for the 17 handed in as a field (`out/run4-prototype/table.tsv`).
