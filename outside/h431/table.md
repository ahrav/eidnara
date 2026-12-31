| case | request | version | the answer's reports | results | the log line |
| --- | --- | --- | --- | --- | --- |
| s01 | f1 | 1 | memory: complete current; host_records: complete current | 4 memory, 2 host_records | `complete` |
| s02 | f1 | 2 | memory: complete current; host_records: complete current | 4 memory, 2 host_records | `complete` |
| s02 | f2 | 2 | host_records: complete current; memory: complete current | 2 host_records, 4 memory | `complete` |
| s03 | f1 | 1 | memory: complete current; host_records: complete current | 4 memory, 1 host_records | `complete` |
| s04 | f1, f2 | 1 | memory: complete current; host_records: complete current | 4 memory, 0 host_records | `complete` |
| s04 | f3 | 1 | host_records: complete current | 0 host_records | `complete` |
| s05 | f1 | 2 | memory: complete current; host_records: unavailable | 4 memory, 0 host_records | `unavailable` |
| s05 | f2 | 2 | memory: complete current; host_records: complete current | 4 memory, 0 host_records | `complete` |
| s05 | f3 | 2 | host_records: unavailable | 0 host_records | `unavailable` |
| s06 | f1 | 1 | memory: complete current; host_records: complete current | 3 memory, 0 host_records | `complete` |
| s06 | f2 | 1 | memory: complete current; host_records: complete current | 4 memory, 0 host_records | `complete` |
| s06 | f3 | 1 | memory: complete current; host_records: complete current | 4 memory, 1 host_records | `complete` |
| s06 | f4 | 1 | host_records: complete current | 3 host_records | `complete` |
| s06v2 | f1 | 2 | host_records: complete current; memory: complete current | 0 host_records, 3 memory | `complete` |
| s06v2 | f2 | 2 | host_records: complete current; memory: complete current | 5 host_records, 4 memory | `complete` |
| s07 | f1, f2, f3 | 2 | refused: `malformed_request` | | `malformed_request` `{"what":"unknown_member"}` |
| s08 | at-1024-entries | 2 | memory: complete current; host_records: complete current | 3 memory, 0 host_records | `complete` |
| s08 | at-1025-entries | 2 | refused: `malformed_request` | | `malformed_request` `{"what":"out_of_range"}` |
| s08 | fields-4096-bytes | 2 | memory: complete current; host_records: complete current | 3 memory, 0 host_records | `complete` |
| s08 | fields-4097-bytes | 2 | refused: `malformed_request` | | `malformed_request` `{"what":"out_of_range","member":"candidates"}` |
| s08 | fields-16 | 2 | memory: complete current; host_records: complete current | 3 memory, 0 host_records | `complete` |
| s08 | fields-17 | 2 | refused: `malformed_request` | | `malformed_request` `{"what":"out_of_range","member":"candidates"}` |
| s08 | key-512-bytes | 2 | memory: complete current; host_records: complete current | 3 memory, 0 host_records | `complete` |
| s08 | key-513-bytes | 2 | refused: `malformed_request` | | `malformed_request` `{"what":"out_of_range","member":"candidates"}` |
| s08 | revision-2^53-1 | 2 | memory: complete current; host_records: complete current | 3 memory, 0 host_records | `complete` |
| s08 | revision-2^53 | 2 | refused: `malformed_request` | | `malformed_request` `{"what":"out_of_range","member":"candidates"}` |
| s08 | limit-33 | 2 | refused: `malformed_request` | | `malformed_request` `{"what":"out_of_range","member":"limit"}` |
| s09 | long-key-among-300 … repeated-key-among-600 (4) | 2 | refused: `malformed_request` | | `malformed_request` `{"what":"out_of_range","member":"candidates"}` |
| s09 | text-revision-among-300 | 2 | refused: `malformed_request` | | `malformed_request` `{"what":"wrong_type","member":"candidates"}` |
| s09 | text-revision-among-600 | 2 | refused: `malformed_request` | | `malformed_request` `{"what":"wrong_type"}` |
| s09 | no-fields-among-300, no-fields-among-600 | 2 | refused: `malformed_request` | | `malformed_request` `{"what":"missing_member"}` |
| s09 | limit-33-beside-600 | 2 | refused: `malformed_request` | | `malformed_request` `{"what":"out_of_range","member":"limit"}` |
| s10 | no-deadline-at-65536-bytes | 2 | refused: `malformed_request` | | `malformed_request` `{"what":"missing_member","member":"deadline_ms"}` |
| s10 | no-deadline-at-65537-bytes | 2 | refused: `malformed_request` | | `malformed_request` `{"what":"missing_member"}` |
| s11 | f1 | 1 | refused: `malformed_request` | | `malformed_request` `{"what":"out_of_range","member":"candidates"}` |
| s11 | f2 | 1 | refused: `malformed_request` | | `malformed_request` `{"what":"not_served","member":"candidates"}` |
| s11 | f3 | 1 | refused: `malformed_request` | | `malformed_request` `{"what":"out_of_range","member":"candidates"}` |
| s11 | f4 | 1 | refused: `malformed_request` | | `malformed_request` `{"what":"not_served","member":"candidates"}` |
| s11 | f5 | 1 | refused: `malformed_request` | | `malformed_request` `{"what":"out_of_range","member":"candidates"}` |
| s11 | f6, f7 | 1 | refused: `malformed_request` | | `malformed_request` `{"what":"wrong_type","member":"candidates"}` |
| s11 | f8 | 1 | refused: `malformed_request` | | `malformed_request` `{"what":"missing_member"}` |
| s14 | f1, f2 | 2 | memory: complete current; host_records: denied | 3 memory, 0 host_records | `complete` |
| s15 | f1 | 2 | memory: complete current; host_records: complete current | 0 memory, 2 host_records | `complete` |
| s15 | f2 | 2 | memory: complete current | 0 memory | `complete` |
| s16 | f1 | 2 | memory: partial scan_bound current; host_records: complete current | 2 memory, 2 host_records | `partial` |
| s16 | f2 | 2 | memory: partial scan_bound current; host_records: unavailable | 2 memory, 0 host_records | `unavailable` |
| s17 | f1, f2 | 2 | memory: partial deadline current; host_records: complete current | 0 memory, 2 host_records | `partial` |
| s17 | f3 | 2 | memory: complete current; host_records: complete current | 4 memory, 2 host_records | `complete` |
| s18 | f0-daemon-up | 2 | memory: complete current; host_records: complete current | 4 memory, 2 host_records | `complete` |
| s18 | f1-records-alone | 2 | host_records: complete current | 2 host_records | `complete` |
| s18 | f2-both | 2 | memory: unavailable; host_records: unavailable | 0 memory, 0 host_records | `unavailable` |
| s18b | b1 | ? | refused: `daemon_unreachable` | | `daemon_unreachable` cause `discovery_failed` |
| s18b | f1-records-alone | ? | host_records: denied | 0 host_records | `denied` |
| s19 | f1 | 2 | memory: complete current; host_records: complete current; host_references: denied | 4 memory, 2 host_records, 0 host_references | `complete` |
| s20 | call-1 | 2 | memory: complete current; host_records: denied | 4 memory, 0 host_records | `complete` |
| s20 | call-2 | 2 | host_records: denied | 0 host_records | `denied` |
| s20 | call-3 | 2 | refused: `malformed_request` | | `malformed_request` `{"what":"not_served","member":"candidates"}` |
| s20 | call-4 | 2 | memory: complete current | 4 memory | `complete` |
| s21 | f1-keys-out-of-order, f2-matching | 1 | host_records: complete current | 4 host_records | `complete` |
| s21 | f3-no-term, f4-no-match | 1 | memory: complete current; host_records: complete current | 0 memory, 0 host_records | `complete` |
| s21v2 | f1-keys-out-of-order | 2 | host_records: complete current | 4 host_records | `complete` |
| s22 | heavy-escaping-600 | 2 | memory: complete current; host_records: complete current | 4 memory, 4 host_records | `complete` |
| s22 | (none) | 2 | refused: `malformed_request` | | `malformed_request` `{"what":"unread"}` |
| s22 | after-it | 2 | memory: complete current; host_records: complete current | 4 memory, 2 host_records | `complete` |
| s23 | 1024x4096-deadline-5000, 1024x4096-deadline-20 | 2 | memory: complete current; host_records: complete current | 4 memory, 4 host_records | `complete` |
| s23 | 1024x4096-deadline-5 | 2 | memory: unavailable; host_records: complete current | 0 memory, 8 host_records | `unavailable` |
| s23 | 1024x4096-deadline-1 | 2 | memory: unavailable; host_records: unavailable | 0 memory, 0 host_records | `unavailable` |
| s23 | 100x4096-deadline-1 | 2 | memory: partial deadline current; host_records: complete current | 0 memory, 4 host_records | `partial` |
| s23 | 2-small-deadline-1 | 2 | memory: complete current; host_records: complete current | 4 memory, 2 host_records | `complete` |
| s24 | f1-limit-1 | 2 | memory: complete current; host_records: complete current | 1 memory, 0 host_records | `complete` |
| s24 | f2-limit-2 | 2 | host_records: complete current; memory: complete current | 1 host_records, 1 memory | `complete` |
| s24 | f3-one-term-limit-4 | 2 | host_records: complete current; memory: complete current | 0 host_records, 4 memory | `complete` |
| s24 | f4-one-term-limit-5 | 2 | host_records: complete current; memory: complete current | 1 host_records, 4 memory | `complete` |
| s25 | f1-unknown-handle-good-candidates | 2 | memory: denied; host_records: denied | 0 memory, 0 host_records | `denied` |
| s25 | f2-unknown-handle-entry-of-memory | 2 | refused: `malformed_request` | | `malformed_request` `{"what":"not_served","member":"candidates"}` |
| s25 | f3-empty-key | 2 | refused: `malformed_request` | | `malformed_request` `{"what":"out_of_range","member":"candidates"}` |
| s25 | f4-no-fields-entry | 2 | host_records: complete current | 0 host_records | `complete` |
| s26 | upper-ascii, upper-latin1, lower-latin1-asked-upper | 2 | memory: complete current; host_records: complete current | 1 memory, 1 host_records | `complete` |
| s26 | greek-upper | 2 | memory: complete current; host_records: complete current | 0 memory, 0 host_records | `complete` |
| s26 | cyrillic-upper, longer-word, inside-word | 2 | memory: complete current; host_records: complete current | 1 memory, 1 host_records | `complete` |
| s26 | nfd-text-nfc-term, sharp-s-upper, fullwidth | 2 | memory: complete current; host_records: complete current | 0 memory, 0 host_records | `complete` |
| s26 | digits-inside … hyphen (4) | 2 | memory: complete current; host_records: complete current | 1 memory, 1 host_records | `complete` |
| s26 | dotted-capital-i | 2 | memory: complete current; host_records: complete current | 0 memory, 0 host_records | `complete` |
| s27 | call-1 | 2 | memory: complete current; host_records: denied | 0 memory, 0 host_records | `complete` |
| s27 | call-2 | 2 | memory: complete current | 0 memory | `complete` |
| s27 | call-3 | 2 | memory: complete current; host_references: denied | 2 memory, 0 host_references | `complete` |
| s28 | f0 … f39 (40) | 2 | memory: complete current; host_records: complete current | 4 memory, 2 host_records | `complete` |
| s28b | f0 … f39 (40) | 2 | memory: complete current; host_records: complete current | 4 memory, 2 host_records | `complete` |
| s30 | f1-with-candidates, f2-empty-candidates | 1 | refused: `malformed_request` | | `malformed_request` `{"what":"not_served","member":"candidates"}` |
| s30 | f3-no-candidates | 1 | memory: complete current; host_records: denied | 1 memory, 0 host_records | `complete` |
| s31 | (none) | 2 | refused: `malformed_request` | | `malformed_request` `{"what":"not_json"}` |
| s31 | no-operation | 2 | refused: `malformed_request` | | `malformed_request` `{"what":"no_operation"}` |
| s31 | limit-twice | 2 | refused: `malformed_request` | | `malformed_request` `{"what":"repeated_member","member":"limit"}` |
| s31 | candidates-twice | 2 | refused: `malformed_request` | | `malformed_request` `{"what":"repeated_member","member":"candidates"}` |
| s31 | key-twice-in-an-entry | 2 | refused: `malformed_request` | | `malformed_request` `{"what":"repeated_member"}` |
| s31 | candidates-null … field-not-text (4) | 2 | refused: `malformed_request` | | `malformed_request` `{"what":"wrong_type","member":"candidates"}` |
| s32 | f1-before, f2-after-the-correction | 2 | memory: complete current; host_records: complete current | 1 memory, 1 host_records | `complete` |
| s33 | f1-may-read | 2 | memory: complete current; host_records: complete current | 4 memory, 1 host_records | `complete` |
| s33 | f2-named-with-no-candidates | 2 | memory: complete current; host_records: unavailable | 4 memory, 0 host_records | `unavailable` |
| s33 | f3-named-with-an-empty-list | 2 | memory: complete current; host_records: complete current | 4 memory, 0 host_records | `complete` |
| s33 | f4-not-named | 2 | memory: complete current | 4 memory | `complete` |
| s33 | f5-behind-the-end | 2 | memory: denied; host_records: denied | 0 memory, 0 host_records | `denied` |
| s34 | f1-one-term-largest-limit | 2 | host_records: complete current; memory: complete current | 0 host_records, 32 memory | `complete` |
| s34 | f2-two-terms-largest-limit | 2 | host_records: complete current; memory: complete current | 1 host_records, 31 memory | `complete` |
| s34 | f3-the-live-source-alone | 2 | host_records: complete current | 3 host_records | `complete` |
| s34 | f4-memory-alone | 2 | memory: complete current | 32 memory | `complete` |

Finds answered with reports: 167. Finds refused with `malformed_request`: 43. Freshness words in the reports: {"current":297}.

The log's one word, and the different answers it stood for:
- `complete` (6):
  - host_records=complete/current
  - host_records=complete/current; host_references=denied; memory=complete/current
  - host_records=complete/current; memory=complete/current
  - host_records=denied; memory=complete/current
  - host_references=denied; memory=complete/current
  - memory=complete/current
- `unavailable` (5):
  - host_records=complete/current; memory=unavailable
  - host_records=unavailable
  - host_records=unavailable; memory=complete/current
  - host_records=unavailable; memory=partial/scan_bound/current
  - host_records=unavailable; memory=unavailable
- `partial` (2):
  - host_records=complete/current; memory=partial/deadline/current
  - host_records=complete/current; memory=partial/scan_bound/current
- `denied` (2):
  - host_records=denied
  - host_records=denied; memory=denied
