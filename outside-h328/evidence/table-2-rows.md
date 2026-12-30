| `rm1` | dir:search-families | family_refused ; no_family ; no_family ; no_family | current, admitted | not current in 20 s | intent, refused:no_family, No such file or directory (os error 2) |
| `rm2` | family:search.sqlite | served ; served ; served ; served | current, admitted | current | current, admitted |
| `rm3` | family:search.sqlite-wal | served ; served ; served ; served | current, admitted | current | current, admitted |
| `rm4` | family:search.sqlite-shm | served ; served ; served ; served | current, admitted | current | current, admitted |
| `rm5` | family:bootstrap.json | family_refused ; no_family ; no_family ; no_family | current, admitted | not current in 20 s | intent, refused:no_family, No such file or directory (os error 2) |
| `rm6` | file:.lease | served ; served ; served ; served | current, admitted | current | current, admitted |
| `rm7` | dir:eidnara/lifecycle/generations | family_refused ; served ; served ; served | current, admitted | current | current, admitted |
| `rm8` | seed:search.sqlite | family_refused ; served ; served ; served | current, admitted | not current in 20 s | intent, admitted, every episode of the allowance is consumed, lag 2 |
| `rm9` | seed:manifest.json | family_refused ; served ; served ; served | current, admitted | not current in 20 s | intent, admitted, every episode of the allowance is consumed, lag 2 |
| `rm10` | seed:seed-report.json | family_refused ; served ; served ; served | current, admitted | not current in 20 s | intent, admitted, every episode of the allowance is consumed, lag 2 |
| `rm11` | file:search-lifecycle/intent.json | served ; served ; no_family ; no_family | intent, admitted, source hold names a consumer that is not registered | refused: not_current | intent, refused:no_family, every episode of the allowance is consumed |
| `rm12` | dir:search-lifecycle | served ; served ; no_family ; no_family | intent, admitted, source hold names a consumer that is not registered | refused: not_current | intent, refused:no_family, every episode of the allowance is consumed |
| `rm13` | dir:search-families + dir:eidnara/lifecycle/generations + dir:search-lifecycle | family_refused ; family_refused ; no_family ; no_family | intent, admitted, source hold names a consumer that is not registered | refused: not_current | intent, refused:no_family, every episode of the allowance is consumed |
| `dmg-damage-flip` | damage flip | served ; family_refused ; family_refused ; served ; served ; served | current, admitted | not current in 20 s | intent, admitted, every episode of the allowance is consumed, lag 2 |
| `dmg-damage-swap` | damage swap | served ; family_refused ; family_refused ; served ; served ; served | current, admitted | not current in 20 s | intent, admitted, every episode of the allowance is consumed, lag 2 |
| `dmg-damage-add` | damage add | served ; family_refused ; family_refused ; served ; served ; served | current, admitted | not current in 20 s | intent, admitted, every episode of the allowance is consumed, lag 2 |
| `dmg-remove-seed-search-sqlite` | seed:search.sqlite | served ; family_refused ; family_refused ; served ; served ; served | current, admitted | not current in 20 s | intent, admitted, every episode of the allowance is consumed, lag 2 |
| `dmg-remove-seed-manifest-json` | seed:manifest.json | served ; family_refused ; family_refused ; served ; served ; served | current, admitted | not current in 20 s | intent, admitted, every episode of the allowance is consumed, lag 2 |
| `dmg-remove-seed-seed-report-json` | seed:seed-report.json | served ; family_refused ; family_refused ; served ; served ; served | current, admitted | not current in 20 s | intent, admitted, every episode of the allowance is consumed, lag 2 |
| `dmg-damage-family-flip` | damage family-flip | served ; served ; served ; served ; served ; served | current, admitted | current | current, admitted |
