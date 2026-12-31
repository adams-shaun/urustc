# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.924284 | 2.647457 | 3.405697 | 0.004986 | 0.004222 | 0.003918 |
| covariance.test | RUN | 1.920602 | 6.536365 | 8.831040 | 0.004089 | 0.004204 | 0.004095 |
| droppable.test | RUN | 1.204785 | 3.664328 | 4.575950 | 0.003835 | 0.004451 | 0.004167 |
| error_of.test | RUN | 1.262754 | 3.513458 | 4.884374 | 0.003851 | 0.003858 | 0.003876 |
| extended_p_square.test | RUN | 1.290811 | 4.384770 | 5.313664 | 0.006283 | 0.006056 | 0.005642 |
| extended_p_square_quantile.test | RUN | 1.777099 | 6.632027 | 7.209749 | 0.011707 | 0.011988 | 0.010971 |
| external_accumulator.test | RUN | 1.162966 | 3.380031 | 4.414400 | 0.004300 | 0.003854 | 0.003882 |
| external_weights.test | RUN | 1.006810 | 2.787320 | 3.518039 | 0.003762 | 0.003569 | 0.003908 |
| kurtosis.test | RUN | 1.533488 | 4.372818 | 6.113094 | 0.005468 | 0.006208 | 0.005248 |
| max.test | RUN | 0.943654 | 2.630665 | 3.258050 | 0.004057 | 0.003651 | 0.004140 |
| mean.test | RUN | 1.230074 | 3.639365 | 4.762873 | 0.004228 | 0.004098 | 0.004233 |
| median.test | RUN | 1.676329 | 7.018233 | 7.422780 | 0.167781 | 0.162905 | 0.147197 |
| min.test | RUN | 0.957807 | 2.525577 | 3.353596 | 0.003527 | 0.004057 | 0.003647 |
| moment.test | RUN | 1.106738 | 3.039964 | 3.982411 | 0.003560 | 0.003750 | 0.003325 |
| p_square_cumul_dist.test | RUN | 1.410625 | 5.024423 | 5.572983 | 1.185503 | 1.283025 | 1.075096 |
| p_square_quantile.test | RUN | 1.243710 | 4.534198 | 4.801573 | 0.035295 | 0.037533 | 0.033021 |
| reference.test | RUN | 1.062388 | 3.012064 | 3.915813 | 0.003400 | 0.003810 | 0.003465 |
| rolling_count.test | RUN | 1.046943 | 3.098439 | 4.075789 | 0.003806 | 0.003753 | 0.004154 |
| rolling_sum.test | RUN | 1.083285 | 3.304823 | 3.773475 | 0.004196 | 0.003585 | 0.003977 |
| rolling_mean.test | RUN | 1.456084 | 5.799988 | 6.612960 | 0.002911 | 0.003814 | 0.004249 |
| rolling_variance.test | RUN | 1.503360 | 6.676242 | 7.517363 | 0.003806 | 0.003954 | 0.004051 |
| rolling_moment.test | RUN | 1.352141 | 3.908738 | 5.020930 | 0.004323 | 0.003880 | 0.003850 |
| skewness.test | RUN | 1.469810 | 4.185398 | 5.607469 | 0.005040 | 0.006160 | 0.004805 |
| sum.test | RUN | 0.994189 | 2.737742 | 3.706568 | 0.003740 | 0.004199 | 0.003690 |
| sum_kahan.test | RUN | 1.049909 | 2.936322 | 3.984628 | 0.020493 | 0.031405 | 0.019519 |
| tail.test | RUN | 1.143466 | 4.326253 | 4.472403 | 0.003949 | 0.004110 | 0.003707 |
| tail_mean.test | RUN | 1.579968 | 4.859319 | 6.458527 | 0.026956 | 0.037032 | 0.027510 |
| tail_quantile.test | RUN | 1.313518 | 3.974243 | 5.128733 | 0.030016 | 0.041150 | 0.030803 |
| variance.test | RUN | 1.266850 | 3.576571 | 4.932752 | 0.004040 | 0.003743 | 0.004130 |
| vector.test | RUN | 1.389843 | 4.336548 | 5.823032 | 0.004667 | 0.003830 | 0.003607 |
| weighted_covariance.test | RUN | 1.859554 | 6.816281 | 9.049045 | 0.003509 | 0.003275 | 0.003273 |
| weighted_extended_p_square.test | RUN | 1.232889 | 3.947462 | 4.625731 | 0.029036 | 0.032829 | 0.026877 |
| weighted_kurtosis.test | RUN | 1.458060 | 3.956294 | 5.590184 | 0.005364 | 0.006384 | 0.005332 |
| weighted_mean.test | RUN | 1.291640 | 3.637108 | 4.924633 | 0.003618 | 0.003502 | 0.003339 |
| weighted_median.test | RUN | 1.605951 | 4.753509 | 6.446107 | 1.334911 | 1.384607 | 1.284878 |
| weighted_moment.test | RUN | 0.997326 | 2.676777 | 3.720330 | 0.003828 | 0.003526 | 0.003969 |
| weighted_p_square_cumul_dist.test | RUN | 1.276690 | 3.730722 | 4.669554 | 0.150012 | 0.175553 | 0.136169 |
| weighted_p_square_quantile.test | RUN | 1.130854 | 4.128005 | 3.840954 | 0.033088 | 0.041132 | 0.035623 |
| weighted_skewness.test | RUN | 1.365535 | 3.939370 | 5.424097 | 0.003908 | 0.006427 | 0.005451 |
| weighted_sum.test | RUN | 0.736112 | 2.232356 | 2.921635 | 0.003380 | 0.003437 | 0.003348 |
| weighted_sum_kahan.test | RUN | 0.936640 | 2.324627 | 3.172796 | 0.011404 | 0.017185 | 0.010951 |
| weighted_variance.test | RUN | 1.477303 | 4.430152 | 6.323039 | 0.004080 | 0.003994 | 0.004121 |
| valarray.test | RUN | 1.430341 | 4.194231 | 5.805003 | 0.003636 | 0.003486 | 0.003730 |
| tail_variate_means.test | RUN | 1.753734 | 6.493117 | 7.993079 | 0.003712 | 0.003932 | 0.003442 |
| pot_quantile.test | RUN | 2.204802 | 7.353318 | 9.598475 | 0.013539 | 0.014068 | 0.013837 |
| weighted_pot_quantile.test | RUN | 2.191994 | 7.070670 | 9.702371 | 0.027507 | 0.040742 | 0.031122 |
| weighted_tail_mean.test | RUN | 1.995770 | 5.606874 | 8.143782 | 0.026930 | 0.033486 | 0.027941 |
| weighted_tail_quantile.test | RUN | 2.035640 | 5.152733 | 7.414702 | 0.022232 | 0.028333 | 0.022961 |
| weighted_tail_variate_means.test | RUN | 2.097330 | 5.602986 | 8.288437 | 0.002697 | 0.002638 | 0.002638 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.142× | 1.145×, 1.140× | 1.000× |
| clang | 0.957× | 0.953×, 0.960× | 1.008× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52806522475).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.002968s | 0.002939s | 0.002926s | byte equality observed |
| covariance.test | 1 | 0.003102s | 0.002884s | 0.003040s | byte equality observed |
| droppable.test | 1 | 0.002910s | 0.003174s | 0.002998s | byte equality observed |
| error_of.test | 1 | 0.002855s | 0.002646s | 0.002843s | byte equality observed |
| extended_p_square.test | 4 | 0.004546s | 0.004710s | 0.004228s | byte equality observed |
| extended_p_square_quantile.test | 2 | 0.010144s | 0.010597s | 0.009207s | byte equality observed |
| external_accumulator.test | 6 | 0.002681s | 0.002655s | 0.002690s | byte equality observed |
| external_weights.test | 4 | 0.002524s | 0.002491s | 0.002510s | byte equality observed |
| kurtosis.test | 4 | 0.004124s | 0.004641s | 0.003868s | byte equality observed |
| max.test | 6 | 0.002692s | 0.002622s | 0.002560s | byte equality observed |
| mean.test | 5 | 0.002717s | 0.002657s | 0.002645s | byte equality observed |
| median.test | 1 | 0.166051s | 0.170416s | 0.142079s | byte equality observed |
| min.test | 4 | 0.002633s | 0.002550s | 0.002549s | byte equality observed |
| moment.test | 4 | 0.002617s | 0.002540s | 0.002554s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.974822s | 1.157672s | 0.908735s | byte equality observed |
| p_square_quantile.test | 1 | 0.034465s | 0.034951s | 0.030733s | byte equality observed |
| pot_quantile.test | 2 | 0.011709s | 0.013400s | 0.011929s | byte equality observed |
| reference.test | 4 | 0.002608s | 0.002577s | 0.002541s | byte equality observed |
| rolling_count.test | 6 | 0.002587s | 0.002544s | 0.002489s | byte equality observed |
| rolling_mean.test | 7 | 0.002717s | 0.002730s | 0.002617s | byte equality observed |
| rolling_moment.test | 7 | 0.002713s | 0.002720s | 0.002614s | byte equality observed |
| rolling_sum.test | 7 | 0.002635s | 0.002561s | 0.002526s | byte equality observed |
| rolling_variance.test | 6 | 0.002757s | 0.002627s | 0.002621s | byte equality observed |
| skewness.test | 4 | 0.003929s | 0.004621s | 0.003853s | byte equality observed |
| sum.test | 6 | 0.002556s | 0.002561s | 0.002445s | byte equality observed |
| sum_kahan.test | 1 | 0.018058s | 0.029634s | 0.018465s | byte equality observed |
| tail.test | 6 | 0.002616s | 0.002520s | 0.002484s | byte equality observed |
| tail_mean.test | 1 | 0.024221s | 0.034309s | 0.026197s | byte equality observed |
| tail_quantile.test | 1 | 0.028976s | 0.037517s | 0.029659s | byte equality observed |
| tail_variate_means.test | 7 | 0.002576s | 0.002367s | 0.002356s | byte equality observed |
| valarray.test | 7 | 0.002495s | 0.002487s | 0.002528s | byte equality observed |
| variance.test | 7 | 0.002693s | 0.002527s | 0.002682s | byte equality observed |
| vector.test | 7 | 0.002559s | 0.002471s | 0.002509s | byte equality observed |
| weighted_covariance.test | 8 | 0.002489s | 0.002422s | 0.002390s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.026578s | 0.031343s | 0.025388s | byte equality observed |
| weighted_kurtosis.test | 4 | 0.003871s | 0.005119s | 0.003861s | byte equality observed |
| weighted_mean.test | 8 | 0.002432s | 0.002352s | 0.002412s | byte equality observed |
| weighted_median.test | 1 | 1.151293s | 1.253078s | 1.140020s | byte equality observed |
| weighted_moment.test | 6 | 0.002387s | 0.002331s | 0.002317s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.151216s | 0.198362s | 0.141195s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.033584s | 0.039122s | 0.032932s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.029555s | 0.032151s | 0.028906s | byte equality observed |
| weighted_skewness.test | 4 | 0.003849s | 0.005042s | 0.003739s | byte equality observed |
| weighted_sum.test | 7 | 0.002390s | 0.002314s | 0.002309s | byte equality observed |
| weighted_sum_kahan.test | 2 | 0.010084s | 0.015776s | 0.009949s | byte equality observed |
| weighted_tail_mean.test | 1 | 0.023050s | 0.027020s | 0.024845s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.026528s | 0.032400s | 0.027368s | byte equality observed |
| weighted_tail_variate_means.test | 7 | 0.002511s | 0.002358s | 0.002450s | byte equality observed |
| weighted_variance.test | 5 | 0.002642s | 0.002810s | 0.002644s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52806522475).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
