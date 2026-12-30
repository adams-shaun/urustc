# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.583388 | 1.641716 | 1.689000 | 0.003200 | 0.003161 | 0.002611 |
| covariance.test | RUN | 1.154978 | 4.302539 | 4.519621 | 0.003298 | 0.003245 | 0.003259 |
| droppable.test | RUN | 0.707531 | 2.238681 | 2.261489 | 0.003253 | 0.003243 | 0.002901 |
| error_of.test | RUN | 0.782282 | 2.186950 | 2.434573 | 0.002945 | 0.002957 | 0.002550 |
| extended_p_square.test | RUN | 0.831861 | 2.738436 | 2.633047 | 0.004404 | 0.004418 | 0.004312 |
| extended_p_square_quantile.test | RUN | 1.078916 | 4.361968 | 3.739045 | 0.006917 | 0.007622 | 0.006475 |
| external_accumulator.test | RUN | 0.714077 | 2.087558 | 2.249988 | 0.003233 | 0.003327 | 0.002718 |
| external_weights.test | RUN | 0.617158 | 1.663029 | 1.777608 | 0.003132 | 0.003069 | 0.002842 |
| kurtosis.test | RUN | 0.933345 | 2.706426 | 2.993111 | 0.004003 | 0.004593 | 0.003873 |
| max.test | RUN | 0.577299 | 1.545984 | 1.699590 | 0.002906 | 0.003068 | 0.003138 |
| mean.test | RUN | 0.774019 | 2.324277 | 2.486916 | 0.003428 | 0.003326 | 0.003072 |
| median.test | RUN | 1.062820 | 4.474507 | 3.815679 | 0.095644 | 0.104604 | 0.089090 |
| min.test | RUN | 0.591419 | 1.595567 | 1.684394 | 0.003151 | 0.003295 | 0.003006 |
| moment.test | RUN | 0.656442 | 1.823870 | 1.983063 | 0.003354 | 0.003045 | 0.003010 |
| p_square_cumul_dist.test | RUN | 0.856410 | 3.111689 | 2.897464 | 0.714592 | 0.772461 | 0.656468 |
| p_square_quantile.test | RUN | 0.778062 | 2.716774 | 2.357778 | 0.021045 | 0.022863 | 0.020433 |
| reference.test | RUN | 0.648800 | 1.795295 | 1.972814 | 0.003020 | 0.003028 | 0.003206 |
| rolling_count.test | RUN | 0.690306 | 2.006087 | 2.075554 | 0.003221 | 0.002941 | 0.003102 |
| rolling_sum.test | RUN | 0.679878 | 2.017808 | 1.953748 | 0.003713 | 0.003057 | 0.003103 |
| rolling_mean.test | RUN | 0.942273 | 3.601589 | 3.380389 | 0.003244 | 0.003287 | 0.003192 |
| rolling_variance.test | RUN | 1.032599 | 4.271292 | 3.861710 | 0.003531 | 0.003341 | 0.003214 |
| rolling_moment.test | RUN | 0.838449 | 2.435738 | 2.543098 | 0.003494 | 0.002688 | 0.003338 |
| skewness.test | RUN | 0.893269 | 2.510365 | 2.836821 | 0.004021 | 0.004751 | 0.003936 |
| sum.test | RUN | 0.616960 | 1.739477 | 1.858158 | 0.003359 | 0.003136 | 0.003058 |
| sum_kahan.test | RUN | 0.664414 | 1.893789 | 1.918474 | 0.012705 | 0.021089 | 0.011226 |
| tail.test | RUN | 0.727612 | 2.516441 | 2.241480 | 0.003032 | 0.003234 | 0.003047 |
| tail_mean.test | RUN | 1.001392 | 2.933257 | 3.339954 | 0.019182 | 0.023322 | 0.017538 |
| tail_quantile.test | RUN | 0.823540 | 2.478358 | 2.569204 | 0.020804 | 0.024371 | 0.018853 |
| variance.test | RUN | 0.773481 | 2.240352 | 2.465150 | 0.003083 | 0.003091 | 0.003034 |
| vector.test | RUN | 0.848616 | 2.811512 | 2.990836 | 0.003075 | 0.003153 | 0.002948 |
| weighted_covariance.test | RUN | 1.132128 | 4.346559 | 4.521923 | 0.002686 | 0.003026 | 0.002712 |
| weighted_extended_p_square.test | RUN | 0.774829 | 2.507419 | 2.275177 | 0.017080 | 0.020574 | 0.016495 |
| weighted_kurtosis.test | RUN | 0.906185 | 2.510837 | 2.831540 | 0.003745 | 0.005160 | 0.003790 |
| weighted_mean.test | RUN | 0.775248 | 2.240792 | 2.516817 | 0.002802 | 0.003018 | 0.002763 |
| weighted_median.test | RUN | 0.975578 | 2.982042 | 3.163114 | 0.916115 | 0.957928 | 0.902773 |
| weighted_moment.test | RUN | 0.616115 | 1.622088 | 1.823423 | 0.003046 | 0.003022 | 0.002996 |
| weighted_p_square_cumul_dist.test | RUN | 0.755239 | 2.524883 | 2.251775 | 0.096812 | 0.104729 | 0.089108 |
| weighted_p_square_quantile.test | RUN | 0.706542 | 2.451051 | 2.052902 | 0.020682 | 0.027322 | 0.020878 |
| weighted_skewness.test | RUN | 0.837021 | 2.417575 | 2.572414 | 0.003504 | 0.004953 | 0.003745 |
| weighted_sum.test | RUN | 0.517712 | 1.445964 | 1.499997 | 0.002913 | 0.002824 | 0.002832 |
| weighted_sum_kahan.test | RUN | 0.514238 | 1.540001 | 1.607559 | 0.007669 | 0.012271 | 0.006981 |
| weighted_variance.test | RUN | 0.933622 | 2.720867 | 3.092571 | 0.003132 | 0.003352 | 0.002948 |
| valarray.test | RUN | 0.874075 | 2.652507 | 2.902883 | 0.002914 | 0.002968 | 0.002704 |
| tail_variate_means.test | RUN | 1.127440 | 4.183898 | 3.949730 | 0.003074 | 0.003009 | 0.002834 |
| pot_quantile.test | RUN | 1.372446 | 4.558592 | 4.764319 | 0.011469 | 0.010436 | 0.009014 |
| weighted_pot_quantile.test | RUN | 1.398723 | 4.460799 | 4.720320 | 0.021916 | 0.025295 | 0.021227 |
| weighted_tail_mean.test | RUN | 1.222988 | 3.515056 | 4.017083 | 0.018429 | 0.021690 | 0.016203 |
| weighted_tail_quantile.test | RUN | 1.195353 | 3.105415 | 3.627429 | 0.016081 | 0.018481 | 0.015992 |
| weighted_tail_variate_means.test | RUN | 1.372662 | 3.787797 | 4.082104 | 0.002419 | 0.002125 | 0.002156 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.114× | 1.116×, 1.113× | 1.012× |
| clang | 0.959× | 0.949×, 0.969× | 0.976× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52744780904).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.002412s | 0.002461s | 0.002450s | byte equality observed |
| covariance.test | 1 | 0.002458s | 0.002427s | 0.002440s | byte equality observed |
| droppable.test | 1 | 0.002495s | 0.002489s | 0.002529s | byte equality observed |
| error_of.test | 1 | 0.002405s | 0.002357s | 0.002334s | byte equality observed |
| extended_p_square.test | 5 | 0.003122s | 0.003159s | 0.003083s | byte equality observed |
| extended_p_square_quantile.test | 4 | 0.005729s | 0.006246s | 0.005337s | byte equality observed |
| external_accumulator.test | 6 | 0.002015s | 0.002001s | 0.001947s | byte equality observed |
| external_weights.test | 4 | 0.001868s | 0.001845s | 0.001811s | byte equality observed |
| kurtosis.test | 5 | 0.002641s | 0.003412s | 0.002544s | byte equality observed |
| max.test | 8 | 0.001956s | 0.001871s | 0.001923s | byte equality observed |
| mean.test | 5 | 0.001997s | 0.001924s | 0.001989s | byte equality observed |
| median.test | 1 | 0.094872s | 0.100605s | 0.089572s | byte equality observed |
| min.test | 7 | 0.001960s | 0.001941s | 0.001918s | byte equality observed |
| moment.test | 5 | 0.001968s | 0.001927s | 0.001946s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.669425s | 0.762981s | 0.619950s | byte equality observed |
| p_square_quantile.test | 1 | 0.021253s | 0.021784s | 0.020011s | byte equality observed |
| pot_quantile.test | 2 | 0.008109s | 0.009850s | 0.008136s | byte equality observed |
| reference.test | 8 | 0.002008s | 0.001965s | 0.002011s | byte equality observed |
| rolling_count.test | 9 | 0.001966s | 0.001923s | 0.001969s | byte equality observed |
| rolling_mean.test | 6 | 0.002052s | 0.002017s | 0.002051s | byte equality observed |
| rolling_moment.test | 9 | 0.002077s | 0.002022s | 0.002033s | byte equality observed |
| rolling_sum.test | 8 | 0.001985s | 0.001916s | 0.001939s | byte equality observed |
| rolling_variance.test | 6 | 0.002043s | 0.001987s | 0.002031s | byte equality observed |
| skewness.test | 5 | 0.002660s | 0.003426s | 0.002720s | byte equality observed |
| sum.test | 8 | 0.001949s | 0.001913s | 0.001933s | byte equality observed |
| sum_kahan.test | 1 | 0.011468s | 0.020151s | 0.010243s | byte equality observed |
| tail.test | 5 | 0.001965s | 0.001906s | 0.001951s | byte equality observed |
| tail_mean.test | 2 | 0.017544s | 0.019537s | 0.017890s | byte equality observed |
| tail_quantile.test | 1 | 0.020255s | 0.023439s | 0.019439s | byte equality observed |
| tail_variate_means.test | 7 | 0.001913s | 0.001827s | 0.001879s | byte equality observed |
| valarray.test | 9 | 0.001883s | 0.001828s | 0.001843s | byte equality observed |
| variance.test | 9 | 0.001975s | 0.001925s | 0.001911s | byte equality observed |
| vector.test | 7 | 0.001871s | 0.001832s | 0.001829s | byte equality observed |
| weighted_covariance.test | 8 | 0.001880s | 0.001826s | 0.001822s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.016042s | 0.020263s | 0.015305s | byte equality observed |
| weighted_kurtosis.test | 5 | 0.002656s | 0.003834s | 0.002586s | byte equality observed |
| weighted_mean.test | 8 | 0.001860s | 0.001819s | 0.001800s | byte equality observed |
| weighted_median.test | 1 | 0.847923s | 0.904748s | 0.842220s | byte equality observed |
| weighted_moment.test | 8 | 0.001855s | 0.001798s | 0.001788s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.100774s | 0.119484s | 0.094315s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.020701s | 0.025890s | 0.020852s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.021191s | 0.022812s | 0.020844s | byte equality observed |
| weighted_skewness.test | 5 | 0.002920s | 0.004024s | 0.002889s | byte equality observed |
| weighted_sum.test | 10 | 0.001910s | 0.001849s | 0.001844s | byte equality observed |
| weighted_sum_kahan.test | 2 | 0.006654s | 0.011170s | 0.005937s | byte equality observed |
| weighted_tail_mean.test | 2 | 0.017887s | 0.020417s | 0.018646s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.019089s | 0.022502s | 0.018722s | byte equality observed |
| weighted_tail_variate_means.test | 5 | 0.001965s | 0.001964s | 0.001889s | byte equality observed |
| weighted_variance.test | 7 | 0.001998s | 0.002108s | 0.001970s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52744780904).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
