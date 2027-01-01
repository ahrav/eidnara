tip: e5992e8d8dc8, e5992e8d8dc8, e5992e8d8dc8; prototype: 640067f3aef5, 640067f3aef5, 640067f3aef5
rounds a run: 15; each entry: the least and the greatest of the runs' medians, in milliseconds

| text | n | steady: tip | steady: prototype | held: tip | held: prototype | neighbour: tip | neighbour: prototype | moved: tip | moved: prototype | refresh: tip | refresh: prototype | poll: tip | poll: prototype | poll bytes | moved answer bytes: tip | prototype |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| small | 1 | 0.16 to 0.17 | 0.31 to 0.32 | 0.46 to 0.48 | 0.44 to 0.45 | 0.28 to 0.32 | 1.10 to 1.20 | 0.33 to 0.35 | 1.19 to 1.24 | 1.14 to 1.19 | 0.51 to 0.53 | 0.42 to 0.44 | 0.42 to 0.42 | 303 | 44 | 222 |
| small | 8 | 0.15 to 0.16 | 0.31 to 0.32 | 0.44 to 0.47 | 0.43 to 0.45 | 0.31 to 0.31 | 1.40 to 1.49 | 0.34 to 0.35 | 1.51 to 1.54 | 1.14 to 1.19 | 0.52 to 0.53 | 3.16 to 3.76 | 3.17 to 3.35 | 2435 | 45 | 223 |
| small | 32 | 0.15 to 0.16 | 0.30 to 0.31 | 0.47 to 0.49 | 0.43 to 0.46 | 0.29 to 0.33 | 2.25 to 2.34 | 0.36 to 0.38 | 2.30 to 2.38 | 1.23 to 1.28 | 0.56 to 0.59 | 12.6 to 12.7 | 12.6 to 13.2 | 9564 | 45 | 223 |
| small | 128 | 0.16 to 0.17 | 0.31 to 0.32 | 0.49 to 0.52 | 0.46 to 0.50 | 0.37 to 0.40 | 5.86 to 6.02 | 0.42 to 0.43 | 5.84 to 5.90 | 1.26 to 1.35 | 0.48 to 0.55 | 48.9 to 49.9 | 49.2 to 51.7 | 38284 | 46 | 224 |
| small | 256 | 0.16 to 0.18 | 0.31 to 0.32 | 0.50 to 0.55 | 0.46 to 0.48 | 0.44 to 0.47 | 10.9 to 11.2 | 0.42 to 0.45 | 10.6 to 11.0 | 1.26 to 1.38 | 0.47 to 0.49 | 96.6 to 100 | 99.4 to 101 | 76972 | 47 | 225 |
| large | 1 | 0.18 to 0.20 | 0.35 to 0.36 | 0.88 to 0.93 | 0.82 to 0.86 | 0.34 to 0.35 | 1.58 to 1.61 | 0.39 to 0.41 | 1.88 to 1.95 | 2.43 to 2.48 | 0.85 to 0.89 | 0.85 to 0.86 | 0.78 to 0.81 | 100304 | 45 | 223 |
| large | 8 | 0.18 to 0.18 | 0.32 to 0.36 | 0.86 to 0.91 | 0.79 to 0.82 | 0.41 to 0.43 | 3.87 to 4.05 | 0.39 to 0.41 | 4.61 to 4.70 | 2.33 to 2.38 | 0.86 to 0.94 | 6.75 to 7.05 | 6.13 to 6.34 | 802442 | 46 | 224 |
| large | 32 | 0.17 to 0.20 | 0.31 to 0.36 | 0.81 to 0.85 | 0.77 to 0.78 | 0.49 to 0.54 | 9.09 to 9.59 | 0.40 to 0.42 | 11.3 to 11.6 | 2.34 to 2.42 | 0.94 to 0.99 | 24.1 to 25.7 | 22.9 to 24.4 | 3209595 | 46 | 224 |
| large | 128 | 0.18 to 0.19 | 0.33 to 0.33 | 0.87 to 0.92 | 0.76 to 0.79 | 0.86 to 0.87 | 31.4 to 33.9 | 0.43 to 0.44 | 34.7 to 36.8 | 2.43 to 2.49 | 1.04 to 1.12 | 94.0 to 96.3 | 90.2 to 91.3 | 12838395 | 47 | 225 |
| large | 256 | 0.19 to 0.20 | 0.33 to 0.36 | 0.86 to 0.88 | 0.71 to 0.80 | 1.31 to 1.35 | 62.3 to 67.8 | 0.41 to 0.43 | 62.8 to 73.6 | 2.38 to 2.47 | 1.03 to 1.14 | 193 to 194 | 161 to 180 | 25676949 | 47 | 225 |

the widest spread of one build's runs in any entry: 19 percent of the least
told of the moved pair by the probe's answer (each cell, each run): tip 0/15 0/15 0/15 0/15 0/15 0/15 0/15 0/15 0/15 0/15 ; 0/15 0/15 0/15 0/15 0/15 0/15 0/15 0/15 0/15 0/15 ; 0/15 0/15 0/15 0/15 0/15 0/15 0/15 0/15 0/15 0/15
prototype 15/15 15/15 15/15 15/15 15/15 15/15 15/15 15/15 15/15 15/15 ; 15/15 15/15 15/15 15/15 15/15 15/15 15/15 15/15 15/15 15/15 ; 15/15 15/15 15/15 15/15 15/15 15/15 15/15 15/15 15/15 15/15
lines of the refresh a round: tip 2, prototype 1
widest spread of the tip's runs, small texts: 19 percent (poll at n=8)
widest spread of the tip's runs, large texts: 13 percent (steady at n=32)
widest spread of the prototype's runs, small texts: 15 percent (refresh at n=128)
widest spread of the prototype's runs, large texts: 17 percent (moved at n=256)

control 640067f3aef5 bound without watch, one run, beside the tip's least and greatest:
| text | n | steady: control | tip | held: control | tip | neighbour: control | tip | moved: control | tip | refresh: control | tip | poll: control | tip | told |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| small | 1 | 0.17 | 0.16 to 0.17 | 0.47 | 0.46 to 0.48 | 0.29 | 0.28 to 0.32 | 0.36 | 0.33 to 0.35 | 1.15 | 1.14 to 1.19 | 0.43 | 0.42 to 0.44 | 0/15 |
| small | 8 | 0.17 | 0.15 to 0.16 | 0.47 | 0.44 to 0.47 | 0.32 | 0.31 to 0.31 | 0.36 | 0.34 to 0.35 | 1.18 | 1.14 to 1.19 | 3.09 | 3.16 to 3.76 | 0/15 |
| small | 32 | 0.15 | 0.15 to 0.16 | 0.48 | 0.47 to 0.49 | 0.31 | 0.29 to 0.33 | 0.37 | 0.36 to 0.38 | 1.18 | 1.23 to 1.28 | 12.4 | 12.6 to 12.7 | 0/15 |
| small | 128 | 0.16 | 0.16 to 0.17 | 0.50 | 0.49 to 0.52 | 0.38 | 0.37 to 0.40 | 0.41 | 0.42 to 0.43 | 1.16 | 1.26 to 1.35 | 47.2 | 48.9 to 49.9 | 0/15 |
| small | 256 | 0.16 | 0.16 to 0.18 | 0.52 | 0.50 to 0.55 | 0.46 | 0.44 to 0.47 | 0.44 | 0.42 to 0.45 | 1.19 | 1.26 to 1.38 | 94.2 | 96.6 to 100 | 0/15 |
| large | 1 | 0.17 | 0.18 to 0.20 | 0.82 | 0.88 to 0.93 | 0.32 | 0.34 to 0.35 | 0.36 | 0.39 to 0.41 | 2.24 | 2.43 to 2.48 | 0.73 | 0.85 to 0.86 | 0/15 |
| large | 8 | 0.16 | 0.18 to 0.18 | 0.77 | 0.86 to 0.91 | 0.40 | 0.41 to 0.43 | 0.39 | 0.39 to 0.41 | 2.10 | 2.33 to 2.38 | 6.16 | 6.75 to 7.05 | 0/15 |
| large | 32 | 0.18 | 0.17 to 0.20 | 0.82 | 0.81 to 0.85 | 0.54 | 0.49 to 0.54 | 0.38 | 0.40 to 0.42 | 2.16 | 2.34 to 2.42 | 23.9 | 24.1 to 25.7 | 0/15 |
| large | 128 | 0.17 | 0.18 to 0.19 | 0.85 | 0.87 to 0.92 | 0.87 | 0.86 to 0.87 | 0.42 | 0.43 to 0.44 | 2.18 | 2.43 to 2.49 | 90.9 | 94.0 to 96.3 | 0/15 |
| large | 256 | 0.16 | 0.19 to 0.20 | 0.74 | 0.86 to 0.88 | 1.23 | 1.31 to 1.35 | 0.38 | 0.41 to 0.43 | 1.89 | 2.38 to 2.47 | 168 | 193 to 194 | 0/15 |
