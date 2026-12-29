# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.558156 | 1.690377 | 1.870311 | 0.002295 | 0.002222 | 0.001982 |
| covariance.test | RUN | 1.111805 | 4.457269 | 4.876482 | 0.002165 | 0.002305 | 0.002144 |
| droppable.test | RUN | 0.713787 | 2.308573 | 2.516436 | 0.002102 | 0.002255 | 0.001985 |
| error_of.test | RUN | 0.764387 | 2.224809 | 2.754131 | 0.002081 | 0.002065 | 0.001804 |
| extended_p_square.test | RUN | 0.816177 | 2.936068 | 2.910864 | 0.003570 | 0.003804 | 0.003172 |
| extended_p_square_quantile.test | RUN | 1.040842 | 4.603028 | 4.038094 | 0.007692 | 0.007796 | 0.006615 |
| external_accumulator.test | RUN | 0.699120 | 2.232820 | 2.410948 | 0.002070 | 0.002274 | 0.002016 |
| external_weights.test | RUN | 0.601759 | 1.681529 | 1.946078 | 0.002097 | 0.002063 | 0.001943 |
| kurtosis.test | RUN | 0.897936 | 2.841555 | 3.298487 | 0.003126 | 0.003633 | 0.002786 |
| max.test | RUN | 0.561250 | 1.712029 | 1.803676 | 0.002202 | 0.002182 | 0.001967 |
| mean.test | RUN | 0.763365 | 2.390238 | 2.706198 | 0.002200 | 0.002469 | 0.001984 |
| median.test | RUN | 1.043407 | 4.800275 | 4.109819 | 0.107127 | 0.121351 | 0.099584 |
| min.test | RUN | 0.567363 | 1.703655 | 1.821035 | 0.002113 | 0.002101 | 0.001970 |
| moment.test | RUN | 0.655698 | 1.928963 | 2.195452 | 0.002244 | 0.002218 | 0.002021 |
| p_square_cumul_dist.test | RUN | 0.868865 | 3.353317 | 3.152493 | 0.806925 | 0.907212 | 0.706188 |
| p_square_quantile.test | RUN | 0.749959 | 3.008040 | 2.600613 | 0.022119 | 0.024047 | 0.020385 |
| reference.test | RUN | 0.642381 | 1.871196 | 2.031702 | 0.001925 | 0.002224 | 0.001778 |
| rolling_count.test | RUN | 0.681507 | 2.146494 | 2.292381 | 0.001943 | 0.002304 | 0.001952 |
| rolling_sum.test | RUN | 0.666550 | 1.998282 | 2.298393 | 0.002116 | 0.002383 | 0.002094 |
| rolling_mean.test | RUN | 0.882783 | 3.934358 | 3.677735 | 0.002478 | 0.002096 | 0.002196 |
| rolling_variance.test | RUN | 1.025000 | 4.531484 | 4.202318 | 0.002369 | 0.002325 | 0.002066 |
| rolling_moment.test | RUN | 0.816603 | 2.625589 | 2.813922 | 0.002213 | 0.002239 | 0.002041 |
| skewness.test | RUN | 0.868147 | 2.696653 | 3.044069 | 0.003129 | 0.003807 | 0.002958 |
| sum.test | RUN | 0.603129 | 1.882505 | 2.047429 | 0.002325 | 0.002258 | 0.002045 |
| sum_kahan.test | RUN | 0.663617 | 1.937468 | 2.111891 | 0.011490 | 0.018644 | 0.011222 |
| tail.test | RUN | 0.719046 | 2.743278 | 2.435294 | 0.002396 | 0.002167 | 0.002059 |
| tail_mean.test | RUN | 0.985921 | 3.175663 | 3.517361 | 0.019814 | 0.021716 | 0.019398 |
| tail_quantile.test | RUN | 0.817035 | 2.633956 | 2.735364 | 0.022086 | 0.025777 | 0.021674 |
| variance.test | RUN | 0.758078 | 2.330155 | 2.700253 | 0.001666 | 0.002259 | 0.001794 |
| vector.test | RUN | 0.841202 | 2.943868 | 3.296396 | 0.002310 | 0.002117 | 0.001898 |
| weighted_covariance.test | RUN | 1.134737 | 4.533816 | 4.930637 | 0.002028 | 0.002341 | 0.001924 |
| weighted_extended_p_square.test | RUN | 0.762534 | 2.652780 | 2.495219 | 0.018848 | 0.020526 | 0.015916 |
| weighted_kurtosis.test | RUN | 0.889689 | 2.614152 | 3.182652 | 0.002862 | 0.004305 | 0.002898 |
| weighted_mean.test | RUN | 0.747375 | 2.372100 | 2.694684 | 0.002076 | 0.002311 | 0.002023 |
| weighted_median.test | RUN | 0.964150 | 3.217682 | 3.560432 | 0.993990 | 1.043011 | 0.974967 |
| weighted_moment.test | RUN | 0.607010 | 1.766007 | 2.026618 | 0.001931 | 0.002157 | 0.001700 |
| weighted_p_square_cumul_dist.test | RUN | 0.748576 | 2.616943 | 2.305167 | 0.106155 | 0.117908 | 0.099872 |
| weighted_p_square_quantile.test | RUN | 0.714600 | 2.627550 | 2.282025 | 0.022675 | 0.025783 | 0.022097 |
| weighted_skewness.test | RUN | 0.816581 | 2.427649 | 2.952684 | 0.003015 | 0.004338 | 0.002789 |
| weighted_sum.test | RUN | 0.438866 | 1.464758 | 1.588921 | 0.002246 | 0.002204 | 0.001910 |
| weighted_sum_kahan.test | RUN | 0.532269 | 1.562838 | 1.727600 | 0.006420 | 0.010664 | 0.006385 |
| weighted_variance.test | RUN | 0.920458 | 2.877002 | 3.363108 | 0.002312 | 0.002527 | 0.002210 |
| valarray.test | RUN | 0.837500 | 2.703601 | 3.175363 | 0.002390 | 0.002103 | 0.001978 |
| tail_variate_means.test | RUN | 1.115134 | 4.422177 | 4.472395 | 0.001891 | 0.002135 | 0.001856 |
| pot_quantile.test | RUN | 1.327555 | 4.883943 | 5.219055 | 0.008724 | 0.011094 | 0.008609 |
| weighted_pot_quantile.test | RUN | 1.331997 | 4.873128 | 5.258467 | 0.018726 | 0.026802 | 0.022397 |
| weighted_tail_mean.test | RUN | 1.177123 | 3.761774 | 4.468135 | 0.018414 | 0.021972 | 0.019337 |
| weighted_tail_quantile.test | RUN | 1.159236 | 3.405221 | 4.037691 | 0.015608 | 0.018309 | 0.015380 |
| weighted_tail_variate_means.test | RUN | 1.305776 | 3.885188 | 4.474895 | 0.001552 | 0.001476 | 0.001414 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.124× | 1.122×, 1.126× | 0.974× |
| clang | 0.955× | 0.957×, 0.954× | 1.011× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52540867917).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.001914s | 0.001772s | 0.001936s | byte equality observed |
| covariance.test | 1 | 0.001865s | 0.001926s | 0.001747s | byte equality observed |
| droppable.test | 1 | 0.001762s | 0.002063s | 0.001885s | byte equality observed |
| error_of.test | 1 | 0.001767s | 0.001781s | 0.001792s | byte equality observed |
| extended_p_square.test | 6 | 0.002874s | 0.002995s | 0.002778s | byte equality observed |
| extended_p_square_quantile.test | 3 | 0.006487s | 0.006534s | 0.005839s | byte equality observed |
| external_accumulator.test | 10 | 0.001595s | 0.001582s | 0.001538s | byte equality observed |
| external_weights.test | 7 | 0.001546s | 0.001495s | 0.001495s | byte equality observed |
| kurtosis.test | 6 | 0.002354s | 0.003074s | 0.002265s | byte equality observed |
| max.test | 10 | 0.001594s | 0.001546s | 0.001566s | byte equality observed |
| mean.test | 7 | 0.001588s | 0.001597s | 0.001579s | byte equality observed |
| median.test | 1 | 0.104880s | 0.113593s | 0.097725s | byte equality observed |
| min.test | 8 | 0.001579s | 0.001564s | 0.001543s | byte equality observed |
| moment.test | 6 | 0.001607s | 0.001571s | 0.001544s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.677959s | 0.794381s | 0.619008s | byte equality observed |
| p_square_quantile.test | 1 | 0.020904s | 0.023820s | 0.020557s | byte equality observed |
| pot_quantile.test | 2 | 0.008097s | 0.009454s | 0.008146s | byte equality observed |
| reference.test | 7 | 0.001545s | 0.001537s | 0.001528s | byte equality observed |
| rolling_count.test | 10 | 0.001592s | 0.001545s | 0.001549s | byte equality observed |
| rolling_mean.test | 10 | 0.001653s | 0.001629s | 0.001617s | byte equality observed |
| rolling_moment.test | 10 | 0.001623s | 0.001609s | 0.001595s | byte equality observed |
| rolling_sum.test | 10 | 0.001585s | 0.001559s | 0.001555s | byte equality observed |
| rolling_variance.test | 9 | 0.001663s | 0.001658s | 0.001631s | byte equality observed |
| skewness.test | 6 | 0.002327s | 0.003100s | 0.002327s | byte equality observed |
| sum.test | 10 | 0.001569s | 0.001549s | 0.001547s | byte equality observed |
| sum_kahan.test | 2 | 0.010433s | 0.017678s | 0.010649s | byte equality observed |
| tail.test | 9 | 0.001570s | 0.001511s | 0.001511s | byte equality observed |
| tail_mean.test | 2 | 0.017879s | 0.018093s | 0.018148s | byte equality observed |
| tail_quantile.test | 1 | 0.020084s | 0.021632s | 0.019611s | byte equality observed |
| tail_variate_means.test | 8 | 0.001581s | 0.001567s | 0.001551s | byte equality observed |
| valarray.test | 8 | 0.001519s | 0.001512s | 0.001497s | byte equality observed |
| variance.test | 10 | 0.001603s | 0.001550s | 0.001544s | byte equality observed |
| vector.test | 9 | 0.001538s | 0.001522s | 0.001478s | byte equality observed |
| weighted_covariance.test | 10 | 0.001523s | 0.001517s | 0.001491s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.015974s | 0.020050s | 0.016353s | byte equality observed |
| weighted_kurtosis.test | 6 | 0.002366s | 0.003555s | 0.002413s | byte equality observed |
| weighted_mean.test | 10 | 0.001487s | 0.001475s | 0.001446s | byte equality observed |
| weighted_median.test | 1 | 0.870341s | 0.925415s | 0.860706s | byte equality observed |
| weighted_moment.test | 10 | 0.001475s | 0.001455s | 0.001440s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.107065s | 0.141051s | 0.101730s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.022888s | 0.026692s | 0.021727s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.021066s | 0.023238s | 0.020852s | byte equality observed |
| weighted_skewness.test | 6 | 0.002290s | 0.003551s | 0.002348s | byte equality observed |
| weighted_sum.test | 10 | 0.001445s | 0.001431s | 0.001424s | byte equality observed |
| weighted_sum_kahan.test | 3 | 0.005733s | 0.009316s | 0.005675s | byte equality observed |
| weighted_tail_mean.test | 2 | 0.017811s | 0.019183s | 0.018297s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.018522s | 0.021277s | 0.018770s | byte equality observed |
| weighted_tail_variate_means.test | 10 | 0.001506s | 0.001487s | 0.001475s | byte equality observed |
| weighted_variance.test | 10 | 0.001624s | 0.001789s | 0.001612s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52540867917).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
