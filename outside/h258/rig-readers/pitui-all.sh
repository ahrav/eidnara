#!/bin/bash
S=/data/tsw/tmp/h258.i2UgIP
R=/home/tsw/research/outside/rig
bash $R/pitui.sh r1120b
bash $R/move.sh p npm 1.10.0 > $S/out/move-p-6.txt 2>&1; bash $R/pitui.sh r1100b
bash $R/move.sh p npm 1.7.0 > $S/out/move-p-7.txt 2>&1; bash $R/pitui.sh r170c
echo PITUI-ALL-DONE
