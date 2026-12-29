# g07: the staged tokenizer.json changed by one byte
D=$1/d
L=$D/eidnara/lifecycle; GEN=$(dirname $(ls -d $L/generations/*/payload | head -1))
f=$GEN/payload/model/gte-modernbert-base-f32/tokenizer.json; s=$(stat -c %s $f); printf "Z" | dd of=$f bs=1 seek=$((s/2)) count=1 conv=notrunc 2>&1 | tail -1; echo "changed byte $((s/2)) of $f ($s bytes)"
