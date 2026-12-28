# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.551266 | 1.704457 | 1.881418 | 0.002284 | 0.002214 | 0.002351 |
| covariance.test | RUN | 1.102373 | 4.436417 | 4.886602 | 0.002369 | 0.002250 | 0.002503 |
| droppable.test | RUN | 0.707207 | 2.294047 | 2.700438 | 0.002134 | 0.002063 | 0.002045 |
| error_of.test | RUN | 0.752420 | 2.201389 | 2.790529 | 0.002054 | 0.001996 | 0.002035 |
| extended_p_square.test | RUN | 0.824913 | 2.880879 | 2.991301 | 0.003495 | 0.003783 | 0.003799 |
| extended_p_square_quantile.test | RUN | 1.039270 | 4.554105 | 4.301677 | 0.007128 | 0.007507 | 0.006888 |
| external_accumulator.test | RUN | 0.699219 | 2.132396 | 2.578693 | 0.002326 | 0.002262 | 0.002252 |
| external_weights.test | RUN | 0.586259 | 1.729027 | 2.019495 | 0.002034 | 0.002188 | 0.002117 |
| kurtosis.test | RUN | 0.904089 | 2.794839 | 3.337557 | 0.003061 | 0.003756 | 0.002985 |
| max.test | RUN | 0.547361 | 1.654696 | 1.991266 | 0.002455 | 0.002132 | 0.002238 |
| mean.test | RUN | 0.734415 | 2.375256 | 2.779259 | 0.002165 | 0.002157 | 0.002407 |
| median.test | RUN | 1.054198 | 4.724270 | 4.287493 | 0.110131 | 0.117703 | 0.101645 |
| min.test | RUN | 0.559475 | 1.642965 | 1.918732 | 0.002017 | 0.002263 | 0.002356 |
| moment.test | RUN | 0.652352 | 1.945283 | 2.271152 | 0.002193 | 0.002133 | 0.002044 |
| p_square_cumul_dist.test | RUN | 0.860020 | 3.315409 | 3.192024 | 0.802263 | 0.902635 | 0.717669 |
| p_square_quantile.test | RUN | 0.754250 | 2.934124 | 2.702669 | 0.021315 | 0.023663 | 0.021845 |
| reference.test | RUN | 0.633973 | 1.831388 | 2.241429 | 0.002352 | 0.001771 | 0.002173 |
| rolling_count.test | RUN | 0.633188 | 2.151254 | 2.341554 | 0.002132 | 0.002435 | 0.002362 |
| rolling_sum.test | RUN | 0.672031 | 2.156966 | 2.204897 | 0.002462 | 0.002072 | 0.002326 |
| rolling_mean.test | RUN | 0.850502 | 3.825347 | 3.921486 | 0.002468 | 0.002254 | 0.002663 |
| rolling_variance.test | RUN | 1.012239 | 4.483732 | 4.414713 | 0.002314 | 0.002353 | 0.002430 |
| rolling_moment.test | RUN | 0.796263 | 2.589367 | 2.885810 | 0.002392 | 0.002029 | 0.002455 |
| skewness.test | RUN | 0.860646 | 2.681995 | 3.233703 | 0.003019 | 0.003781 | 0.003222 |
| sum.test | RUN | 0.586855 | 1.789102 | 2.145569 | 0.002237 | 0.002314 | 0.002344 |
| sum_kahan.test | RUN | 0.636731 | 1.956137 | 2.226480 | 0.011081 | 0.018308 | 0.011384 |
| tail.test | RUN | 0.703197 | 2.701749 | 2.502365 | 0.002226 | 0.002148 | 0.002290 |
| tail_mean.test | RUN | 0.968428 | 3.110044 | 3.722751 | 0.019469 | 0.021791 | 0.019200 |
| tail_quantile.test | RUN | 0.798203 | 2.557727 | 2.850545 | 0.021939 | 0.023967 | 0.021285 |
| variance.test | RUN | 0.765499 | 2.313664 | 2.873464 | 0.002295 | 0.002275 | 0.002363 |
| vector.test | RUN | 0.837558 | 2.874026 | 3.391682 | 0.002359 | 0.002241 | 0.002263 |
| weighted_covariance.test | RUN | 1.125903 | 4.460867 | 5.101253 | 0.002205 | 0.002196 | 0.002188 |
| weighted_extended_p_square.test | RUN | 0.766890 | 2.630059 | 2.631702 | 0.019667 | 0.021661 | 0.018231 |
| weighted_kurtosis.test | RUN | 0.888440 | 2.587781 | 3.211699 | 0.003043 | 0.004374 | 0.003108 |
| weighted_mean.test | RUN | 0.742734 | 2.302276 | 2.738887 | 0.002087 | 0.002050 | 0.002302 |
| weighted_median.test | RUN | 0.963971 | 3.163861 | 3.592932 | 1.002175 | 1.058305 | 0.980659 |
| weighted_moment.test | RUN | 0.597944 | 1.731378 | 2.112010 | 0.002330 | 0.002080 | 0.002028 |
| weighted_p_square_cumul_dist.test | RUN | 0.734704 | 2.519555 | 2.332234 | 0.104068 | 0.144472 | 0.096740 |
| weighted_p_square_quantile.test | RUN | 0.686995 | 2.624649 | 2.344480 | 0.022611 | 0.027074 | 0.023288 |
| weighted_skewness.test | RUN | 0.742817 | 2.480485 | 3.076463 | 0.002645 | 0.004341 | 0.003034 |
| weighted_sum.test | RUN | 0.498767 | 1.449470 | 1.620394 | 0.002073 | 0.002006 | 0.002335 |
| weighted_sum_kahan.test | RUN | 0.540857 | 1.577939 | 1.742581 | 0.006645 | 0.010113 | 0.006823 |
| weighted_variance.test | RUN | 0.870455 | 2.889879 | 3.527608 | 0.002360 | 0.002681 | 0.002473 |
| valarray.test | RUN | 0.837431 | 2.787884 | 3.302328 | 0.002299 | 0.002199 | 0.002205 |
| tail_variate_means.test | RUN | 1.112670 | 4.377028 | 4.554451 | 0.002145 | 0.002247 | 0.002267 |
| pot_quantile.test | RUN | 1.329398 | 4.892724 | 5.407291 | 0.008821 | 0.010679 | 0.009195 |
| weighted_pot_quantile.test | RUN | 1.331127 | 4.666373 | 5.498245 | 0.022880 | 0.019174 | 0.022858 |
| weighted_tail_mean.test | RUN | 1.143859 | 3.827201 | 4.568112 | 0.019823 | 0.023083 | 0.019590 |
| weighted_tail_quantile.test | RUN | 1.129014 | 3.424777 | 4.126532 | 0.015523 | 0.018230 | 0.015659 |
| weighted_tail_variate_means.test | RUN | 1.222043 | 4.238619 | 4.703116 | 0.001554 | 0.001563 | 0.001588 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.126× | 1.134×, 1.119× | 0.998× |
| clang | 0.968× | 0.971×, 0.965× | 0.998× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52360571449).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.002012s | 0.001890s | 0.001918s | byte equality observed |
| covariance.test | 1 | 0.001973s | 0.001847s | 0.002071s | byte equality observed |
| droppable.test | 1 | 0.001984s | 0.001906s | 0.001840s | byte equality observed |
| error_of.test | 1 | 0.001894s | 0.001917s | 0.001770s | byte equality observed |
| extended_p_square.test | 6 | 0.002884s | 0.002981s | 0.002782s | byte equality observed |
| extended_p_square_quantile.test | 3 | 0.006319s | 0.006429s | 0.005772s | byte equality observed |
| external_accumulator.test | 8 | 0.001601s | 0.001564s | 0.001538s | byte equality observed |
| external_weights.test | 8 | 0.001535s | 0.001512s | 0.001503s | byte equality observed |
| kurtosis.test | 6 | 0.002334s | 0.003117s | 0.002330s | byte equality observed |
| max.test | 8 | 0.001589s | 0.001560s | 0.001533s | byte equality observed |
| mean.test | 8 | 0.001599s | 0.001578s | 0.001575s | byte equality observed |
| median.test | 1 | 0.106551s | 0.131271s | 0.097689s | byte equality observed |
| min.test | 8 | 0.001570s | 0.001552s | 0.001534s | byte equality observed |
| moment.test | 9 | 0.001583s | 0.001552s | 0.001536s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.683677s | 0.797138s | 0.637068s | byte equality observed |
| p_square_quantile.test | 1 | 0.021782s | 0.023491s | 0.020757s | byte equality observed |
| pot_quantile.test | 3 | 0.008182s | 0.009640s | 0.008159s | byte equality observed |
| reference.test | 10 | 0.001566s | 0.001543s | 0.001503s | byte equality observed |
| rolling_count.test | 10 | 0.001578s | 0.001537s | 0.001540s | byte equality observed |
| rolling_mean.test | 10 | 0.001657s | 0.001597s | 0.001616s | byte equality observed |
| rolling_moment.test | 10 | 0.001622s | 0.001589s | 0.001589s | byte equality observed |
| rolling_sum.test | 10 | 0.001588s | 0.001512s | 0.001518s | byte equality observed |
| rolling_variance.test | 10 | 0.001659s | 0.001636s | 0.001627s | byte equality observed |
| skewness.test | 6 | 0.002301s | 0.003038s | 0.002306s | byte equality observed |
| sum.test | 9 | 0.001586s | 0.001544s | 0.001498s | byte equality observed |
| sum_kahan.test | 2 | 0.010318s | 0.017731s | 0.010511s | byte equality observed |
| tail.test | 9 | 0.001572s | 0.001469s | 0.001502s | byte equality observed |
| tail_mean.test | 2 | 0.018314s | 0.017620s | 0.018707s | byte equality observed |
| tail_quantile.test | 1 | 0.020857s | 0.022246s | 0.020903s | byte equality observed |
| tail_variate_means.test | 9 | 0.001570s | 0.001507s | 0.001487s | byte equality observed |
| valarray.test | 8 | 0.001542s | 0.001506s | 0.001510s | byte equality observed |
| variance.test | 10 | 0.001578s | 0.001554s | 0.001547s | byte equality observed |
| vector.test | 10 | 0.001524s | 0.001480s | 0.001474s | byte equality observed |
| weighted_covariance.test | 10 | 0.001518s | 0.001496s | 0.001460s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.017198s | 0.019395s | 0.015768s | byte equality observed |
| weighted_kurtosis.test | 5 | 0.002265s | 0.003530s | 0.002369s | byte equality observed |
| weighted_mean.test | 10 | 0.001499s | 0.001459s | 0.001440s | byte equality observed |
| weighted_median.test | 1 | 0.872223s | 0.930459s | 0.867779s | byte equality observed |
| weighted_moment.test | 10 | 0.001469s | 0.001458s | 0.001429s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.106876s | 0.144216s | 0.100398s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.021281s | 0.026335s | 0.021943s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.021124s | 0.023554s | 0.021059s | byte equality observed |
| weighted_skewness.test | 6 | 0.002256s | 0.003564s | 0.002383s | byte equality observed |
| weighted_sum.test | 10 | 0.001461s | 0.001449s | 0.001417s | byte equality observed |
| weighted_sum_kahan.test | 3 | 0.005790s | 0.009333s | 0.005720s | byte equality observed |
| weighted_tail_mean.test | 2 | 0.018107s | 0.019323s | 0.018676s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.018621s | 0.021397s | 0.019741s | byte equality observed |
| weighted_tail_variate_means.test | 7 | 0.001510s | 0.001458s | 0.001525s | byte equality observed |
| weighted_variance.test | 8 | 0.001644s | 0.001807s | 0.001563s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52360571449).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
