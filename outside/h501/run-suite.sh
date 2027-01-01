# run-suite.sh: the whole version 2 directory through the seat's client, then at the interface, then version 1's through the client.
. /data/tsw/tmp/h501.VQAItW/env.sh
cd $S/second
common="TIP_PACKAGE=$S/tip/package TIP_DIGEST=$(cat $S/tip/digest.txt) SEAT_HOME=$S/home3 SEAT_CONFIG=$S/cfg3 SEAT_CLIENT=$S/client/notes-client.pl CARGO_TARGET_DIR=/data/tsw/checkout/target"
( time env $common REPORT=$S/reports/v2-through.json cargo test --test through -- --nocapture ) > $S/logs/second-v2-through.log 2>&1
( time env $common NO_CLIENT=1 REPORT=$S/reports/v2-interface.json cargo test --test through -- --nocapture ) > $S/logs/second-v2-interface.log 2>&1
V1=$(ls -d ~/.cargo/git/checkouts/eidnara-*/afc17cd/crates/portable-conformance/fixtures | head -1)
( time env $common CASES=$V1 REPORT=$S/reports/v1-through.json cargo test --test through -- --nocapture ) > $S/logs/second-v1-through.log 2>&1
echo done > $S/logs/suite.done
