# g05: one byte of the staged embedding model changed and the check receipts removed
D=$1/d
L=$D/eidnara/lifecycle; GEN=$(dirname $(ls -d $L/generations/*/payload | head -1))
f=$GEN/payload/model/gte-modernbert-base-f32/model.onnx; s=$(stat -c %s $f); printf "\x5a" | dd of=$f bs=1 seek=$((s/2)) count=1 conv=notrunc 2>&1 | tail -1; rm -rf $L/generation-checks; echo "changed byte $((s/2)) of $f and removed generation-checks"
