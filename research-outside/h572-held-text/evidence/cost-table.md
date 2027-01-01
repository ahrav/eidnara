tip: a5b8fdde30f3, a5b8fdde30f3, a5b8fdde30f3; prototype: 41583807a21e, 41583807a21e, 41583807a21e
rounds a run: 15; each entry: the least and the greatest of the runs' medians, in milliseconds

| text | n | steady: tip | steady: prototype | held: tip | held: prototype | neighbour: tip | neighbour: prototype | moved: tip | moved: prototype | refresh: tip | refresh: prototype | poll: tip | poll: prototype | poll bytes | moved answer bytes: tip | prototype |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| small | 1 | 0.17 to 0.18 | 0.32 to 0.33 | 0.48 to 0.53 | 0.44 to 0.45 | 0.30 to 0.31 | 1.17 to 1.19 | 0.34 to 0.36 | 1.21 to 1.23 | 1.22 to 1.22 | 0.52 to 0.54 | 0.43 to 0.47 | 0.43 to 0.45 | 303 | 44 | 222 |
| small | 8 | 0.16 to 0.17 | 0.31 to 0.32 | 0.48 to 0.49 | 0.44 to 0.46 | 0.29 to 0.33 | 1.45 to 1.49 | 0.34 to 0.37 | 1.54 to 1.55 | 1.20 to 1.35 | 0.52 to 0.54 | 3.26 to 3.63 | 3.33 to 3.42 | 2435 | 45 | 223 |
| small | 32 | 0.15 to 0.17 | 0.31 to 0.31 | 0.50 to 0.52 | 0.45 to 0.46 | 0.31 to 0.33 | 2.30 to 2.44 | 0.37 to 0.41 | 2.45 to 2.52 | 1.29 to 1.31 | 0.57 to 0.60 | 13.0 to 13.4 | 13.2 to 13.5 | 9564 | 45 | 223 |
| small | 128 | 0.17 to 0.17 | 0.32 to 0.33 | 0.54 to 0.55 | 0.49 to 0.50 | 0.39 to 0.41 | 6.38 to 6.41 | 0.41 to 0.44 | 6.31 to 6.40 | 1.35 to 1.39 | 0.53 to 0.57 | 50.3 to 52.4 | 51.0 to 53.1 | 38284 | 46 | 224 |
| small | 256 | 0.17 to 0.18 | 0.31 to 0.32 | 0.56 to 0.57 | 0.48 to 0.49 | 0.46 to 0.49 | 11.6 to 12.1 | 0.43 to 0.44 | 11.6 to 12.0 | 1.34 to 1.39 | 0.48 to 0.52 | 102 to 105 | 103 to 104 | 76972 | 47 | 225 |
| large | 1 | 0.19 to 0.20 | 0.36 to 0.37 | 1.04 to 1.10 | 1.04 to 1.06 | 0.35 to 0.36 | 1.79 to 1.86 | 0.40 to 0.42 | 2.16 to 2.19 | 2.71 to 2.72 | 1.10 to 1.12 | 0.97 to 1.02 | 1.02 to 1.08 | 100304 | 45 | 223 |
| large | 8 | 0.18 to 0.23 | 0.36 to 0.37 | 1.04 to 1.08 | 1.01 to 1.04 | 0.41 to 0.43 | 5.13 to 5.34 | 0.39 to 0.42 | 5.90 to 6.17 | 2.68 to 2.77 | 1.07 to 1.10 | 8.35 to 8.79 | 7.91 to 8.20 | 802442 | 46 | 224 |
| large | 32 | 0.17 to 0.19 | 0.35 to 0.36 | 1.00 to 1.05 | 0.97 to 0.99 | 0.53 to 0.57 | 11.4 to 11.8 | 0.40 to 0.42 | 15.5 to 16.1 | 2.66 to 2.73 | 1.11 to 1.16 | 30.2 to 31.4 | 30.7 to 31.1 | 3209595 | 46 | 224 |
| large | 128 | 0.19 to 0.20 | 0.33 to 0.35 | 1.02 to 1.03 | 0.78 to 0.99 | 0.84 to 0.87 | 30.6 to 44.2 | 0.41 to 0.44 | 33.6 to 51.1 | 2.67 to 2.74 | 1.10 to 1.30 | 114 to 123 | 87.0 to 119 | 12838395 | 47 | 225 |
| large | 256 | 0.20 to 0.21 | 0.34 to 0.36 | 1.01 to 1.08 | 0.78 to 1.02 | 1.28 to 1.30 | 66.4 to 95.0 | 0.42 to 0.43 | 70.2 to 107 | 2.48 to 2.77 | 1.07 to 1.25 | 236 to 243 | 176 to 238 | 25676949 | 47 | 225 |

the widest spread of one build's runs in any entry: 53 percent of the least
told of the moved pair by the probe's answer (each cell, each run): tip 0/15 0/15 0/15 0/15 0/15 0/15 0/15 0/15 0/15 0/15 ; 0/15 0/15 0/15 0/15 0/15 0/15 0/15 0/15 0/15 0/15 ; 0/15 0/15 0/15 0/15 0/15 0/15 0/15 0/15 0/15 0/15
prototype 15/15 15/15 15/15 15/15 15/15 15/15 15/15 15/15 15/15 15/15 ; 15/15 15/15 15/15 15/15 15/15 15/15 15/15 15/15 15/15 15/15 ; 15/15 15/15 15/15 15/15 15/15 15/15 15/15 15/15 15/15 15/15
lines of the refresh a round: tip 2, prototype 1
widest spread of the tip's runs, small texts: 14 percent (neighbour at n=8)
widest spread of the tip's runs, large texts: 23 percent (steady at n=8)
widest spread of the prototype's runs, small texts: 10 percent (refresh at n=256)
widest spread of the prototype's runs, large texts: 53 percent (moved at n=256)

control 41583807a21e bound without watch, one run, beside the tip's least and greatest:
| text | n | steady: control | tip | held: control | tip | neighbour: control | tip | moved: control | tip | refresh: control | tip | poll: control | tip | told |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| small | 1 | 0.17 | 0.17 to 0.18 | 0.46 | 0.48 to 0.53 | 0.31 | 0.30 to 0.31 | 0.34 | 0.34 to 0.36 | 1.16 | 1.22 to 1.22 | 0.44 | 0.43 to 0.47 | 0/15 |
| small | 8 | 0.15 | 0.16 to 0.17 | 0.43 | 0.48 to 0.49 | 0.28 | 0.29 to 0.33 | 0.34 | 0.34 to 0.37 | 1.13 | 1.20 to 1.35 | 3.12 | 3.26 to 3.63 | 0/15 |
| small | 32 | 0.16 | 0.15 to 0.17 | 0.46 | 0.50 to 0.52 | 0.32 | 0.31 to 0.33 | 0.38 | 0.37 to 0.41 | 1.22 | 1.29 to 1.31 | 13.3 | 13.0 to 13.4 | 0/15 |
| small | 128 | 0.16 | 0.17 to 0.17 | 0.48 | 0.54 to 0.55 | 0.35 | 0.39 to 0.41 | 0.44 | 0.41 to 0.44 | 1.28 | 1.35 to 1.39 | 50.3 | 50.3 to 52.4 | 0/15 |
| small | 256 | 0.17 | 0.17 to 0.18 | 0.52 | 0.56 to 0.57 | 0.41 | 0.46 to 0.49 | 0.43 | 0.43 to 0.44 | 1.26 | 1.34 to 1.39 | 102 | 102 to 105 | 0/15 |
| large | 1 | 0.19 | 0.19 to 0.20 | 1.08 | 1.04 to 1.10 | 0.33 | 0.35 to 0.36 | 0.40 | 0.40 to 0.42 | 2.67 | 2.71 to 2.72 | 0.99 | 0.97 to 1.02 | 0/15 |
| large | 8 | 0.18 | 0.18 to 0.23 | 0.95 | 1.04 to 1.08 | 0.39 | 0.41 to 0.43 | 0.39 | 0.39 to 0.42 | 2.47 | 2.68 to 2.77 | 7.55 | 8.35 to 8.79 | 0/15 |
| large | 32 | 0.18 | 0.17 to 0.19 | 0.96 | 1.00 to 1.05 | 0.53 | 0.53 to 0.57 | 0.42 | 0.40 to 0.42 | 2.63 | 2.66 to 2.73 | 30.5 | 30.2 to 31.4 | 0/15 |
| large | 128 | 0.19 | 0.19 to 0.20 | 1.00 | 1.02 to 1.03 | 0.89 | 0.84 to 0.87 | 0.43 | 0.41 to 0.44 | 2.64 | 2.67 to 2.74 | 118 | 114 to 123 | 0/15 |
| large | 256 | 0.20 | 0.20 to 0.21 | 1.07 | 1.01 to 1.08 | 1.28 | 1.28 to 1.30 | 0.41 | 0.42 to 0.43 | 2.64 | 2.48 to 2.77 | 238 | 236 to 243 | 0/15 |
