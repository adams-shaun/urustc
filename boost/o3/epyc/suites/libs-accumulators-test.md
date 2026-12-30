# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.606046 | 1.766674 | 1.743357 | 0.003400 | 0.003264 | 0.003178 |
| covariance.test | RUN | 1.163902 | 4.498061 | 4.538277 | 0.003527 | 0.003339 | 0.003197 |
| droppable.test | RUN | 0.717372 | 2.265421 | 2.275045 | 0.003528 | 0.003650 | 0.003253 |
| error_of.test | RUN | 0.819732 | 2.269855 | 2.490038 | 0.003213 | 0.003319 | 0.002689 |
| extended_p_square.test | RUN | 0.852091 | 2.874534 | 2.633298 | 0.004876 | 0.004489 | 0.004609 |
| extended_p_square_quantile.test | RUN | 1.104539 | 4.482199 | 4.029750 | 0.006777 | 0.007837 | 0.007018 |
| external_accumulator.test | RUN | 0.743693 | 2.097161 | 2.361508 | 0.003189 | 0.002865 | 0.003329 |
| external_weights.test | RUN | 0.642022 | 1.676514 | 1.972956 | 0.002803 | 0.002969 | 0.003238 |
| kurtosis.test | RUN | 0.960953 | 2.692058 | 3.332979 | 0.003978 | 0.004613 | 0.003959 |
| max.test | RUN | 0.613404 | 1.693989 | 1.819395 | 0.003313 | 0.003338 | 0.003372 |
| mean.test | RUN | 0.805166 | 2.293601 | 2.662199 | 0.003591 | 0.003337 | 0.002927 |
| median.test | RUN | 1.117685 | 4.561133 | 4.184279 | 0.110043 | 0.097947 | 0.094433 |
| min.test | RUN | 0.640608 | 1.574864 | 1.769932 | 0.003293 | 0.003167 | 0.003357 |
| moment.test | RUN | 0.752660 | 1.876079 | 2.181569 | 0.003328 | 0.004857 | 0.003567 |
| p_square_cumul_dist.test | RUN | 0.940405 | 3.211398 | 3.116222 | 0.727754 | 0.774427 | 0.678741 |
| p_square_quantile.test | RUN | 0.807250 | 2.832649 | 2.694699 | 0.021743 | 0.022702 | 0.021735 |
| reference.test | RUN | 0.683021 | 1.798839 | 2.105481 | 0.002905 | 0.003126 | 0.003612 |
| rolling_count.test | RUN | 0.698915 | 2.091155 | 2.228773 | 0.003300 | 0.003196 | 0.003489 |
| rolling_sum.test | RUN | 0.689361 | 2.089301 | 2.311394 | 0.003449 | 0.003241 | 0.003487 |
| rolling_mean.test | RUN | 0.942735 | 3.684113 | 3.802153 | 0.003221 | 0.003172 | 0.003512 |
| rolling_variance.test | RUN | 1.068608 | 4.354987 | 4.377265 | 0.003496 | 0.003374 | 0.003707 |
| rolling_moment.test | RUN | 0.866474 | 2.626743 | 2.895967 | 0.003181 | 0.003468 | 0.003518 |
| skewness.test | RUN | 0.901339 | 2.676778 | 3.188046 | 0.004036 | 0.004987 | 0.004201 |
| sum.test | RUN | 0.624743 | 1.839812 | 2.041574 | 0.003193 | 0.003224 | 0.003384 |
| sum_kahan.test | RUN | 0.701078 | 1.970934 | 2.171869 | 0.013010 | 0.021745 | 0.011620 |
| tail.test | RUN | 0.771075 | 2.631719 | 2.494225 | 0.003349 | 0.003242 | 0.003287 |
| tail_mean.test | RUN | 1.058393 | 3.158196 | 3.572743 | 0.019235 | 0.021269 | 0.019356 |
| tail_quantile.test | RUN | 0.872669 | 2.615461 | 2.744819 | 0.022654 | 0.026727 | 0.021009 |
| variance.test | RUN | 0.834178 | 2.298899 | 2.654300 | 0.003079 | 0.003397 | 0.003423 |
| vector.test | RUN | 0.908392 | 2.898552 | 3.293371 | 0.003235 | 0.003107 | 0.003288 |
| weighted_covariance.test | RUN | 1.181500 | 4.400872 | 4.815492 | 0.002670 | 0.003358 | 0.003087 |
| weighted_extended_p_square.test | RUN | 0.809077 | 2.530242 | 2.447166 | 0.019221 | 0.021127 | 0.016875 |
| weighted_kurtosis.test | RUN | 0.929863 | 2.595353 | 3.081883 | 0.003613 | 0.005063 | 0.003984 |
| weighted_mean.test | RUN | 0.780975 | 2.192640 | 2.669287 | 0.002536 | 0.003118 | 0.002943 |
| weighted_median.test | RUN | 0.999032 | 3.087039 | 3.551699 | 0.964188 | 0.983294 | 0.938289 |
| weighted_moment.test | RUN | 0.637238 | 1.631922 | 1.951249 | 0.003239 | 0.003412 | 0.003191 |
| weighted_p_square_cumul_dist.test | RUN | 0.778575 | 2.596129 | 2.349247 | 0.104811 | 0.133285 | 0.099773 |
| weighted_p_square_quantile.test | RUN | 0.740262 | 2.552017 | 2.260218 | 0.021827 | 0.026538 | 0.021373 |
| weighted_skewness.test | RUN | 0.897453 | 2.481061 | 3.040458 | 0.003748 | 0.005200 | 0.003898 |
| weighted_sum.test | RUN | 0.501462 | 1.441459 | 1.595899 | 0.002992 | 0.003177 | 0.003042 |
| weighted_sum_kahan.test | RUN | 0.597566 | 1.569046 | 1.693797 | 0.007750 | 0.012505 | 0.007308 |
| weighted_variance.test | RUN | 1.000945 | 2.887155 | 3.399422 | 0.003386 | 0.003352 | 0.003366 |
| valarray.test | RUN | 0.947514 | 2.710544 | 3.236772 | 0.003311 | 0.003074 | 0.003156 |
| tail_variate_means.test | RUN | 1.206395 | 4.405463 | 4.493047 | 0.003187 | 0.003143 | 0.003086 |
| pot_quantile.test | RUN | 1.462222 | 4.772970 | 5.237582 | 0.010133 | 0.011214 | 0.009627 |
| weighted_pot_quantile.test | RUN | 1.483368 | 4.671387 | 5.273379 | 0.018283 | 0.025085 | 0.022613 |
| weighted_tail_mean.test | RUN | 1.264984 | 3.584342 | 4.304539 | 0.019715 | 0.023257 | 0.020404 |
| weighted_tail_quantile.test | RUN | 1.312472 | 3.289378 | 4.008222 | 0.017455 | 0.019111 | 0.016445 |
| weighted_tail_variate_means.test | RUN | 1.491973 | 3.877809 | 4.597638 | 0.002561 | 0.002226 | 0.002311 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.102× | 1.103×, 1.100× | 0.991× |
| clang | 0.980× | 0.987×, 0.973× | 0.984× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52757045225).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.002508s | 0.002511s | 0.002554s | byte equality observed |
| covariance.test | 1 | 0.002507s | 0.002411s | 0.002602s | byte equality observed |
| droppable.test | 1 | 0.002517s | 0.002301s | 0.002633s | byte equality observed |
| error_of.test | 1 | 0.002495s | 0.002344s | 0.002518s | byte equality observed |
| extended_p_square.test | 5 | 0.003166s | 0.003377s | 0.003240s | byte equality observed |
| extended_p_square_quantile.test | 3 | 0.005812s | 0.006298s | 0.005686s | byte equality observed |
| external_accumulator.test | 4 | 0.002092s | 0.002098s | 0.002018s | byte equality observed |
| external_weights.test | 5 | 0.001959s | 0.001974s | 0.001899s | byte equality observed |
| kurtosis.test | 4 | 0.002797s | 0.003547s | 0.002653s | byte equality observed |
| max.test | 6 | 0.002061s | 0.002063s | 0.002004s | byte equality observed |
| mean.test | 8 | 0.002077s | 0.002080s | 0.002087s | byte equality observed |
| median.test | 1 | 0.096192s | 0.101826s | 0.091642s | byte equality observed |
| min.test | 8 | 0.002014s | 0.002109s | 0.002006s | byte equality observed |
| moment.test | 5 | 0.002031s | 0.002074s | 0.002031s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.668168s | 0.772892s | 0.632286s | byte equality observed |
| p_square_quantile.test | 1 | 0.021380s | 0.022906s | 0.020042s | byte equality observed |
| pot_quantile.test | 2 | 0.008410s | 0.010665s | 0.008583s | byte equality observed |
| reference.test | 7 | 0.002106s | 0.002249s | 0.002098s | byte equality observed |
| rolling_count.test | 6 | 0.002077s | 0.002189s | 0.002091s | byte equality observed |
| rolling_mean.test | 6 | 0.002152s | 0.002245s | 0.002060s | byte equality observed |
| rolling_moment.test | 6 | 0.002190s | 0.002246s | 0.002078s | byte equality observed |
| rolling_sum.test | 6 | 0.002066s | 0.002066s | 0.001995s | byte equality observed |
| rolling_variance.test | 7 | 0.002140s | 0.002143s | 0.002098s | byte equality observed |
| skewness.test | 5 | 0.002707s | 0.003620s | 0.002733s | byte equality observed |
| sum.test | 8 | 0.002066s | 0.002014s | 0.001996s | byte equality observed |
| sum_kahan.test | 1 | 0.011817s | 0.021134s | 0.010312s | byte equality observed |
| tail.test | 8 | 0.002023s | 0.002054s | 0.002004s | byte equality observed |
| tail_mean.test | 1 | 0.017987s | 0.020142s | 0.018370s | byte equality observed |
| tail_quantile.test | 1 | 0.020650s | 0.023503s | 0.019741s | byte equality observed |
| tail_variate_means.test | 7 | 0.002016s | 0.001980s | 0.001874s | byte equality observed |
| valarray.test | 7 | 0.001940s | 0.001925s | 0.001880s | byte equality observed |
| variance.test | 6 | 0.002034s | 0.002083s | 0.002025s | byte equality observed |
| vector.test | 6 | 0.001939s | 0.001929s | 0.001908s | byte equality observed |
| weighted_covariance.test | 7 | 0.001946s | 0.001922s | 0.001960s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.016184s | 0.019319s | 0.015418s | byte equality observed |
| weighted_kurtosis.test | 4 | 0.002752s | 0.004131s | 0.002655s | byte equality observed |
| weighted_mean.test | 6 | 0.001940s | 0.001939s | 0.001883s | byte equality observed |
| weighted_median.test | 1 | 0.850516s | 0.930670s | 0.845090s | byte equality observed |
| weighted_moment.test | 7 | 0.001947s | 0.001938s | 0.001900s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.101284s | 0.111004s | 0.089200s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.021093s | 0.027828s | 0.020873s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.021820s | 0.024323s | 0.021234s | byte equality observed |
| weighted_skewness.test | 4 | 0.003179s | 0.004592s | 0.003020s | byte equality observed |
| weighted_sum.test | 7 | 0.002141s | 0.002246s | 0.002039s | byte equality observed |
| weighted_sum_kahan.test | 2 | 0.007081s | 0.011782s | 0.006221s | byte equality observed |
| weighted_tail_mean.test | 1 | 0.018879s | 0.020798s | 0.019554s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.019656s | 0.023879s | 0.019824s | byte equality observed |
| weighted_tail_variate_means.test | 7 | 0.002143s | 0.002150s | 0.002124s | byte equality observed |
| weighted_variance.test | 3 | 0.002159s | 0.002353s | 0.002081s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52757045225).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
