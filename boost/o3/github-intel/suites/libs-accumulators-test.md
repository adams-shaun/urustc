# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.767974 | 2.423600 | 2.557193 | 0.003573 | 0.003055 | 0.002724 |
| covariance.test | RUN | 1.516012 | 6.111381 | 6.506586 | 0.002938 | 0.003108 | 0.002868 |
| droppable.test | RUN | 0.938899 | 3.286205 | 3.414513 | 0.004162 | 0.002911 | 0.002521 |
| error_of.test | RUN | 1.036194 | 3.245831 | 3.620115 | 0.002883 | 0.002685 | 0.002686 |
| extended_p_square.test | RUN | 1.117781 | 4.085543 | 3.920834 | 0.004687 | 0.004975 | 0.004216 |
| extended_p_square_quantile.test | RUN | 1.436081 | 6.288919 | 5.476256 | 0.009481 | 0.010136 | 0.008457 |
| external_accumulator.test | RUN | 0.916337 | 3.151815 | 3.355808 | 0.003070 | 0.003109 | 0.002807 |
| external_weights.test | RUN | 0.829748 | 2.404040 | 2.689200 | 0.002914 | 0.002740 | 0.002532 |
| kurtosis.test | RUN | 1.206575 | 3.910324 | 4.377660 | 0.004036 | 0.005154 | 0.004092 |
| max.test | RUN | 0.793448 | 2.381420 | 2.597744 | 0.002983 | 0.003054 | 0.002758 |
| mean.test | RUN | 1.014262 | 3.283566 | 3.703784 | 0.002992 | 0.003445 | 0.002812 |
| median.test | RUN | 1.429176 | 6.477175 | 5.534844 | 0.146519 | 0.161281 | 0.132327 |
| min.test | RUN | 0.810753 | 2.358108 | 2.490573 | 0.002611 | 0.002900 | 0.002598 |
| moment.test | RUN | 0.898847 | 2.787156 | 3.029016 | 0.002887 | 0.003023 | 0.002868 |
| p_square_cumul_dist.test | RUN | 1.177162 | 4.678216 | 4.286034 | 1.078212 | 1.188619 | 0.949710 |
| p_square_quantile.test | RUN | 1.023497 | 4.246011 | 3.564806 | 0.028667 | 0.029547 | 0.029185 |
| reference.test | RUN | 0.833339 | 2.598490 | 2.998679 | 0.002916 | 0.002800 | 0.002777 |
| rolling_count.test | RUN | 0.955218 | 3.011916 | 3.107361 | 0.002646 | 0.003186 | 0.002668 |
| rolling_sum.test | RUN | 0.898608 | 2.877987 | 2.971355 | 0.003113 | 0.002796 | 0.002692 |
| rolling_mean.test | RUN | 1.230863 | 5.528524 | 4.969997 | 0.002935 | 0.003230 | 0.002689 |
| rolling_variance.test | RUN | 1.304411 | 6.206991 | 5.661624 | 0.003056 | 0.003010 | 0.002875 |
| rolling_moment.test | RUN | 1.108306 | 3.667523 | 3.852307 | 0.003153 | 0.003201 | 0.003050 |
| skewness.test | RUN | 1.195775 | 3.746614 | 4.170336 | 0.003798 | 0.005372 | 0.003710 |
| sum.test | RUN | 0.803801 | 2.575813 | 2.782445 | 0.002898 | 0.002985 | 0.002734 |
| sum_kahan.test | RUN | 0.891791 | 2.743555 | 2.850269 | 0.014353 | 0.023498 | 0.014091 |
| tail.test | RUN | 0.957033 | 3.790626 | 3.273960 | 0.002772 | 0.003484 | 0.002585 |
| tail_mean.test | RUN | 1.296141 | 4.426485 | 4.842244 | 0.026703 | 0.027792 | 0.025018 |
| tail_quantile.test | RUN | 1.082110 | 3.682984 | 3.700571 | 0.028558 | 0.031260 | 0.027436 |
| variance.test | RUN | 1.027023 | 3.205322 | 3.574847 | 0.003261 | 0.002953 | 0.002803 |
| vector.test | RUN | 1.157161 | 3.999212 | 4.370331 | 0.002899 | 0.003080 | 0.002889 |
| weighted_covariance.test | RUN | 1.488503 | 6.122378 | 6.696633 | 0.002871 | 0.002918 | 0.002620 |
| weighted_extended_p_square.test | RUN | 1.020792 | 3.655705 | 3.396211 | 0.025422 | 0.028898 | 0.022808 |
| weighted_kurtosis.test | RUN | 1.200542 | 3.712239 | 4.184974 | 0.004010 | 0.005655 | 0.003984 |
| weighted_mean.test | RUN | 1.030273 | 3.339442 | 3.624458 | 0.002787 | 0.003252 | 0.002716 |
| weighted_median.test | RUN | 1.292677 | 4.372477 | 4.762047 | 1.342621 | 1.405336 | 1.295812 |
| weighted_moment.test | RUN | 0.822743 | 2.443656 | 2.722558 | 0.003328 | 0.002908 | 0.002539 |
| weighted_p_square_cumul_dist.test | RUN | 1.017913 | 3.707489 | 3.364704 | 0.138409 | 0.158760 | 0.129437 |
| weighted_p_square_quantile.test | RUN | 0.986300 | 3.558184 | 2.837018 | 0.032154 | 0.034986 | 0.029412 |
| weighted_skewness.test | RUN | 1.157769 | 3.529286 | 3.961659 | 0.003451 | 0.005540 | 0.003920 |
| weighted_sum.test | RUN | 0.589916 | 2.009545 | 2.174714 | 0.002752 | 0.002801 | 0.002217 |
| weighted_sum_kahan.test | RUN | 0.779176 | 2.174364 | 2.354286 | 0.008388 | 0.013467 | 0.008373 |
| weighted_variance.test | RUN | 1.220715 | 3.955723 | 4.584487 | 0.003208 | 0.003769 | 0.002888 |
| valarray.test | RUN | 1.117208 | 3.886119 | 4.443413 | 0.002759 | 0.002997 | 0.002697 |
| tail_variate_means.test | RUN | 1.498509 | 6.046239 | 5.947480 | 0.002829 | 0.003255 | 0.002680 |
| pot_quantile.test | RUN | 1.787737 | 6.648046 | 7.081351 | 0.011868 | 0.014004 | 0.011972 |
| weighted_pot_quantile.test | RUN | 1.772636 | 6.555710 | 7.098191 | 0.029496 | 0.034155 | 0.028730 |
| weighted_tail_mean.test | RUN | 1.553409 | 5.174564 | 6.044183 | 0.027020 | 0.028757 | 0.026026 |
| weighted_tail_quantile.test | RUN | 1.510325 | 4.513470 | 5.535524 | 0.020738 | 0.023912 | 0.019811 |
| weighted_tail_variate_means.test | RUN | 1.664809 | 5.410531 | 5.965648 | 0.002081 | 0.002027 | 0.001804 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.117× | 1.112×, 1.123× | 1.002× |
| clang | 0.957× | 0.960×, 0.953× | 0.992× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52452491253).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.002489s | 0.002417s | 0.002391s | byte equality observed |
| covariance.test | 1 | 0.002556s | 0.002473s | 0.002385s | byte equality observed |
| droppable.test | 1 | 0.002456s | 0.002363s | 0.002404s | byte equality observed |
| error_of.test | 5 | 0.002147s | 0.002098s | 0.002071s | byte equality observed |
| extended_p_square.test | 4 | 0.003792s | 0.004086s | 0.003628s | byte equality observed |
| extended_p_square_quantile.test | 3 | 0.008302s | 0.008492s | 0.006975s | byte equality observed |
| external_accumulator.test | 7 | 0.002149s | 0.002104s | 0.002091s | byte equality observed |
| external_weights.test | 6 | 0.002011s | 0.001983s | 0.001984s | byte equality observed |
| kurtosis.test | 4 | 0.003184s | 0.004078s | 0.003080s | byte equality observed |
| max.test | 7 | 0.002132s | 0.002076s | 0.002103s | byte equality observed |
| mean.test | 6 | 0.002135s | 0.002082s | 0.002079s | byte equality observed |
| median.test | 1 | 0.138718s | 0.148504s | 0.130686s | byte equality observed |
| min.test | 6 | 0.002139s | 0.002093s | 0.002059s | byte equality observed |
| moment.test | 8 | 0.002082s | 0.002095s | 0.002058s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.885622s | 1.025779s | 0.804010s | byte equality observed |
| p_square_quantile.test | 1 | 0.028334s | 0.032663s | 0.027544s | byte equality observed |
| pot_quantile.test | 2 | 0.010880s | 0.012598s | 0.010848s | byte equality observed |
| reference.test | 9 | 0.002101s | 0.002119s | 0.002061s | byte equality observed |
| rolling_count.test | 9 | 0.002148s | 0.002120s | 0.002062s | byte equality observed |
| rolling_mean.test | 8 | 0.002255s | 0.002231s | 0.002168s | byte equality observed |
| rolling_moment.test | 9 | 0.002231s | 0.002177s | 0.002103s | byte equality observed |
| rolling_sum.test | 8 | 0.002152s | 0.002145s | 0.002049s | byte equality observed |
| rolling_variance.test | 7 | 0.002235s | 0.002247s | 0.002097s | byte equality observed |
| skewness.test | 5 | 0.003061s | 0.003966s | 0.003026s | byte equality observed |
| sum.test | 8 | 0.002095s | 0.002021s | 0.002024s | byte equality observed |
| sum_kahan.test | 1 | 0.013301s | 0.022231s | 0.013178s | byte equality observed |
| tail.test | 7 | 0.002136s | 0.002062s | 0.002026s | byte equality observed |
| tail_mean.test | 1 | 0.023485s | 0.024600s | 0.024755s | byte equality observed |
| tail_quantile.test | 1 | 0.026617s | 0.030844s | 0.026131s | byte equality observed |
| tail_variate_means.test | 6 | 0.002089s | 0.002044s | 0.002026s | byte equality observed |
| valarray.test | 9 | 0.002042s | 0.002057s | 0.002023s | byte equality observed |
| variance.test | 7 | 0.002068s | 0.002015s | 0.002042s | byte equality observed |
| vector.test | 8 | 0.002047s | 0.001977s | 0.002010s | byte equality observed |
| weighted_covariance.test | 8 | 0.002028s | 0.001979s | 0.001963s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.022130s | 0.028826s | 0.021499s | byte equality observed |
| weighted_kurtosis.test | 4 | 0.003224s | 0.004727s | 0.003252s | byte equality observed |
| weighted_mean.test | 5 | 0.002008s | 0.001988s | 0.001944s | byte equality observed |
| weighted_median.test | 1 | 1.142533s | 1.225896s | 1.131343s | byte equality observed |
| weighted_moment.test | 8 | 0.001983s | 0.001965s | 0.001954s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.139359s | 0.168693s | 0.127530s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.031629s | 0.036012s | 0.030060s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.027857s | 0.030532s | 0.028014s | byte equality observed |
| weighted_skewness.test | 4 | 0.003135s | 0.004835s | 0.003306s | byte equality observed |
| weighted_sum.test | 8 | 0.001972s | 0.001922s | 0.001940s | byte equality observed |
| weighted_sum_kahan.test | 2 | 0.007443s | 0.011934s | 0.007346s | byte equality observed |
| weighted_tail_mean.test | 1 | 0.023774s | 0.025955s | 0.023512s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.024891s | 0.029508s | 0.025282s | byte equality observed |
| weighted_tail_variate_means.test | 8 | 0.002028s | 0.002045s | 0.001937s | byte equality observed |
| weighted_variance.test | 8 | 0.002204s | 0.002398s | 0.002122s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52452491253).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
