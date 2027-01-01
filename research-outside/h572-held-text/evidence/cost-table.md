tip: a5b8fdde30f3, a5b8fdde30f3, a5b8fdde30f3; prototype: 4440687071d4, 4440687071d4, 4440687071d4
rounds a run: 15; each entry: the least and the greatest of the runs' medians, in milliseconds

| text | n | steady: tip | steady: prototype | held: tip | held: prototype | neighbour: tip | neighbour: prototype | moved: tip | moved: prototype | refresh: tip | refresh: prototype | poll: tip | poll: prototype | poll bytes | moved answer bytes: tip | prototype |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| small | 1 | 0.17 to 0.18 | 0.33 to 0.33 | 0.48 to 0.53 | 0.46 to 0.48 | 0.30 to 0.31 | 1.17 to 1.20 | 0.34 to 0.36 | 1.23 to 1.26 | 1.22 to 1.22 | 0.53 to 0.55 | 0.43 to 0.47 | 0.45 to 0.45 | 303 | 44 | 222 |
| small | 8 | 0.16 to 0.17 | 0.32 to 0.32 | 0.48 to 0.49 | 0.45 to 0.46 | 0.29 to 0.33 | 1.45 to 1.52 | 0.34 to 0.37 | 1.54 to 1.62 | 1.20 to 1.35 | 0.52 to 0.55 | 3.26 to 3.63 | 3.35 to 3.45 | 2435 | 45 | 223 |
| small | 32 | 0.15 to 0.17 | 0.31 to 0.32 | 0.50 to 0.52 | 0.45 to 0.46 | 0.31 to 0.33 | 2.37 to 2.42 | 0.37 to 0.41 | 2.46 to 2.46 | 1.29 to 1.31 | 0.56 to 0.59 | 13.0 to 13.4 | 13.3 to 13.5 | 9564 | 45 | 223 |
| small | 128 | 0.17 to 0.17 | 0.31 to 0.32 | 0.54 to 0.55 | 0.48 to 0.49 | 0.39 to 0.41 | 6.28 to 6.37 | 0.41 to 0.44 | 6.31 to 6.37 | 1.35 to 1.39 | 0.53 to 0.56 | 50.3 to 52.4 | 50.8 to 52.4 | 38284 | 46 | 224 |
| small | 256 | 0.17 to 0.18 | 0.32 to 0.33 | 0.56 to 0.57 | 0.48 to 0.49 | 0.46 to 0.49 | 11.7 to 11.8 | 0.43 to 0.44 | 11.5 to 11.6 | 1.34 to 1.39 | 0.51 to 0.53 | 102 to 105 | 104 to 106 | 76972 | 47 | 225 |
| large | 1 | 0.19 to 0.20 | 0.35 to 0.38 | 1.04 to 1.10 | 1.01 to 1.07 | 0.35 to 0.36 | 1.84 to 1.87 | 0.40 to 0.42 | 2.16 to 2.19 | 2.71 to 2.72 | 1.10 to 1.12 | 0.97 to 1.02 | 0.99 to 1.02 | 100304 | 45 | 223 |
| large | 8 | 0.18 to 0.23 | 0.37 to 0.38 | 1.04 to 1.08 | 1.03 to 1.05 | 0.41 to 0.43 | 4.94 to 5.14 | 0.39 to 0.42 | 5.80 to 6.16 | 2.68 to 2.77 | 1.09 to 1.11 | 8.35 to 8.79 | 7.86 to 8.29 | 802442 | 46 | 224 |
| large | 32 | 0.17 to 0.19 | 0.34 to 0.37 | 1.00 to 1.05 | 0.96 to 0.97 | 0.53 to 0.57 | 11.5 to 11.7 | 0.40 to 0.42 | 15.6 to 15.9 | 2.66 to 2.73 | 1.09 to 1.14 | 30.2 to 31.4 | 30.2 to 30.7 | 3209595 | 46 | 224 |
| large | 128 | 0.19 to 0.20 | 0.35 to 0.36 | 1.02 to 1.03 | 0.80 to 1.03 | 0.84 to 0.87 | 34.1 to 43.7 | 0.41 to 0.44 | 36.5 to 52.2 | 2.67 to 2.74 | 1.18 to 1.31 | 114 to 123 | 92.6 to 119 | 12838395 | 47 | 225 |
| large | 256 | 0.20 to 0.21 | 0.35 to 0.40 | 1.01 to 1.08 | 0.90 to 1.02 | 1.28 to 1.30 | 76.4 to 95.4 | 0.42 to 0.43 | 72.0 to 105 | 2.48 to 2.77 | 1.15 to 1.24 | 236 to 243 | 185 to 237 | 25676949 | 47 | 225 |

the widest spread of one build's runs in any entry: 46 percent of the least
told of the moved pair by the probe's answer (each cell, each run): tip 0/15 0/15 0/15 0/15 0/15 0/15 0/15 0/15 0/15 0/15 ; 0/15 0/15 0/15 0/15 0/15 0/15 0/15 0/15 0/15 0/15 ; 0/15 0/15 0/15 0/15 0/15 0/15 0/15 0/15 0/15 0/15
prototype 15/15 15/15 15/15 15/15 15/15 15/15 15/15 15/15 15/15 15/15 ; 15/15 15/15 15/15 15/15 15/15 15/15 15/15 15/15 15/15 15/15 ; 15/15 15/15 15/15 15/15 15/15 15/15 15/15 15/15 15/15 15/15
lines of the refresh a round: tip 2, prototype 1
widest spread of the tip's runs, small texts: 14 percent (neighbour at n=8)
widest spread of the tip's runs, large texts: 23 percent (steady at n=8)
widest spread of the prototype's runs, small texts: 6 percent (refresh at n=128)
widest spread of the prototype's runs, large texts: 46 percent (moved at n=256)

control 4440687071d4 bound without watch, one run, beside the tip's least and greatest:
| text | n | steady: control | tip | held: control | tip | neighbour: control | tip | moved: control | tip | refresh: control | tip | poll: control | tip | told |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| small | 1 | 0.17 | 0.17 to 0.18 | 0.48 | 0.48 to 0.53 | 0.30 | 0.30 to 0.31 | 0.33 | 0.34 to 0.36 | 1.14 | 1.22 to 1.22 | 0.44 | 0.43 to 0.47 | 0/15 |
| small | 8 | 0.16 | 0.16 to 0.17 | 0.48 | 0.48 to 0.49 | 0.30 | 0.29 to 0.33 | 0.33 | 0.34 to 0.37 | 1.20 | 1.20 to 1.35 | 3.15 | 3.26 to 3.63 | 0/15 |
| small | 32 | 0.16 | 0.15 to 0.17 | 0.47 | 0.50 to 0.52 | 0.31 | 0.31 to 0.33 | 0.34 | 0.37 to 0.41 | 1.27 | 1.29 to 1.31 | 12.9 | 13.0 to 13.4 | 0/15 |
| small | 128 | 0.16 | 0.17 to 0.17 | 0.51 | 0.54 to 0.55 | 0.40 | 0.39 to 0.41 | 0.38 | 0.41 to 0.44 | 1.33 | 1.35 to 1.39 | 50.0 | 50.3 to 52.4 | 0/15 |
| small | 256 | 0.17 | 0.17 to 0.18 | 0.56 | 0.56 to 0.57 | 0.44 | 0.46 to 0.49 | 0.44 | 0.43 to 0.44 | 1.39 | 1.34 to 1.39 | 104 | 102 to 105 | 0/15 |
| large | 1 | 0.19 | 0.19 to 0.20 | 1.12 | 1.04 to 1.10 | 0.33 | 0.35 to 0.36 | 0.40 | 0.40 to 0.42 | 2.71 | 2.71 to 2.72 | 0.99 | 0.97 to 1.02 | 0/15 |
| large | 8 | 0.22 | 0.18 to 0.23 | 1.04 | 1.04 to 1.08 | 0.38 | 0.41 to 0.43 | 0.40 | 0.39 to 0.42 | 2.60 | 2.68 to 2.77 | 8.35 | 8.35 to 8.79 | 0/15 |
| large | 32 | 0.19 | 0.17 to 0.19 | 1.03 | 1.00 to 1.05 | 0.54 | 0.53 to 0.57 | 0.42 | 0.40 to 0.42 | 2.66 | 2.66 to 2.73 | 30.8 | 30.2 to 31.4 | 0/15 |
| large | 128 | 0.20 | 0.19 to 0.20 | 1.03 | 1.02 to 1.03 | 0.83 | 0.84 to 0.87 | 0.44 | 0.41 to 0.44 | 2.71 | 2.67 to 2.74 | 119 | 114 to 123 | 0/15 |
| large | 256 | 0.20 | 0.20 to 0.21 | 1.09 | 1.01 to 1.08 | 1.28 | 1.28 to 1.30 | 0.45 | 0.42 to 0.43 | 2.65 | 2.48 to 2.77 | 239 | 236 to 243 | 0/15 |
