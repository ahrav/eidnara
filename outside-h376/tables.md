
### Run c: OpenCode 1.19.6, clean build, the gateway's cache model with OpenCode's own marks

| cell | calls | scored in | out | uncached | written | read | priced in | USD | scored / none | priced in / none | USD / none |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| fresh/none | 4 | 54523 | 335 | 0 | 326 | 54197 | 3117 | 0.019169 | 1.00 | 1.00 | 1.00 |
| fresh/keyed | 8 | 114856 | 935 | 0 | 877 | 113979 | 6795 | 0.045881 | 2.11 | 2.18 | 2.39 |
| fresh/eidnara | 5 | 112785 | 334 | 0 | 820 | 111965 | 6623 | 0.033173 | 2.06 | 2.12 | 1.73 |
| fresh/eidnara_off | 5 | 110968 | 336 | 0 | 568 | 110400 | 6230 | 0.031640 | 2.03 | 2.00 | 1.65 |
| aged/none | 4 | 54523 | 335 | 0 | 326 | 54197 | 3117 | 0.019169 | 1.00 | 1.00 | 1.00 |
| aged/keyed | 8 | 115208 | 935 | 0 | 928 | 114280 | 6874 | 0.046196 | 2.12 | 2.21 | 2.41 |
| aged/eidnara | 5 | 113471 | 334 | 0 | 1038 | 112433 | 6919 | 0.034357 | 2.07 | 2.22 | 1.79 |
| aged/eidnara_off | 5 | 110968 | 336 | 0 | 568 | 110400 | 6230 | 0.031640 | 2.03 | 2.00 | 1.65 |

The product's own calls behind the same task rows (`upkeep_tokens`):

| cell | calls | scored in | out | uncached | written | read | priced in | USD |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| aged/eidnara | 4 | 21945 | 524 | 0 | 2424 | 19521 | 4006 | 0.026504 |
| fresh/eidnara | 4 | 21340 | 524 | 0 | 1811 | 19529 | 3240 | 0.023441 |

### Run p: Pi (the pinned release), clean build, the gateway's cache model with Pi's own marks

| cell | calls | scored in | out | uncached | written | read | priced in | USD | scored / none | priced in / none | USD / none |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| fresh/none | 4 | 10725 | 335 | 0 | 340 | 10385 | 944 | 0.010477 | 1.00 | 1.00 | 1.00 |
| fresh/eidnara | 5 | 44356 | 334 | 0 | 830 | 43526 | 3214 | 0.019535 | 4.04 | 3.40 | 1.86 |
| fresh/eidnara_off | 5 | 40565 | 336 | 0 | 582 | 39983 | 2727 | 0.017627 | 3.70 | 2.89 | 1.68 |
| aged/none | 4 | 10725 | 335 | 0 | 340 | 10385 | 944 | 0.010477 | 1.00 | 1.00 | 1.00 |
| aged/eidnara | 5 | 45364 | 334 | 0 | 1043 | 44321 | 3520 | 0.020759 | 4.13 | 3.73 | 1.98 |
| aged/eidnara_off | 5 | 40565 | 336 | 0 | 582 | 39983 | 2727 | 0.017627 | 3.70 | 2.89 | 1.68 |

The product's own calls behind the same task rows (`upkeep_tokens`):

| cell | calls | scored in | out | uncached | written | read | priced in | USD |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| aged/eidnara | 4 | 21168 | 524 | 2419 | 0 | 18749 | 3356 | 0.023906 |
| fresh/eidnara | 4 | 20564 | 524 | 1807 | 0 | 18757 | 2745 | 0.021459 |

### Run d: OpenCode, the planted build (a clock line in the agent's system prompt), means `eidnara` alone

| cell | calls | scored in | out | uncached | written | read | priced in | USD | scored / none | priced in / none | USD / none |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| fresh/eidnara | 5 | 112828 | 334 | 0 | 112828 | 0 | 141035 | 0.570820 | - | - | - |
| aged/eidnara | 5 | 113511 | 334 | 0 | 113511 | 0 | 141889 | 0.574235 | - | - | - |

The product's own calls behind the same task rows (`upkeep_tokens`):

| cell | calls | scored in | out | uncached | written | read | priced in | USD |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| aged/eidnara | 4 | 21945 | 524 | 0 | 2424 | 19521 | 4006 | 0.026504 |
| fresh/eidnara | 4 | 21340 | 524 | 0 | 1811 | 19529 | 3240 | 0.023441 |
