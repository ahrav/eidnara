# g06: the staged embedding model cut to 0 bytes
D=$1/d
L=$D/eidnara/lifecycle; GEN=$(dirname $(ls -d $L/generations/*/payload | head -1))
f=$GEN/payload/model/gte-modernbert-base-f32/model.onnx; : > $f; ls -la $f
