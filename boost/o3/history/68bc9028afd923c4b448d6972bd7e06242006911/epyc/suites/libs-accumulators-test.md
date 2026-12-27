# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.546907 | 1.650055 | 1.625181 | 0.003267 | 0.003172 | 0.003214 |
| covariance.test | RUN | 1.060274 | 4.285790 | 4.722368 | 0.003074 | 0.003274 | 0.003238 |
| droppable.test | RUN | 0.671640 | 2.278432 | 2.505879 | 0.003223 | 0.003422 | 0.003218 |
| error_of.test | RUN | 0.738230 | 2.069135 | 2.736515 | 0.003033 | 0.002949 | 0.002540 |
| extended_p_square.test | RUN | 0.798973 | 2.783466 | 2.705627 | 0.004354 | 0.004363 | 0.004294 |
| extended_p_square_quantile.test | RUN | 1.058162 | 4.470289 | 3.933042 | 0.007108 | 0.007464 | 0.006747 |
| external_accumulator.test | RUN | 0.676567 | 2.175106 | 2.371955 | 0.003073 | 0.002935 | 0.003165 |
| external_weights.test | RUN | 0.612946 | 1.588479 | 1.867297 | 0.002988 | 0.002900 | 0.002732 |
| kurtosis.test | RUN | 0.911308 | 2.698324 | 3.173474 | 0.003674 | 0.004350 | 0.003858 |
| max.test | RUN | 0.568346 | 1.622418 | 1.779613 | 0.002959 | 0.003076 | 0.003259 |
| mean.test | RUN | 0.744930 | 2.245986 | 2.552088 | 0.002883 | 0.003231 | 0.002927 |
| median.test | RUN | 1.013300 | 4.592238 | 3.766070 | 0.095310 | 0.096772 | 0.088056 |
| min.test | RUN | 0.546821 | 1.581726 | 1.667870 | 0.002645 | 0.003111 | 0.002776 |
| moment.test | RUN | 0.622081 | 1.839345 | 1.876451 | 0.002866 | 0.003156 | 0.002812 |
| p_square_cumul_dist.test | RUN | 0.844145 | 3.131282 | 2.738239 | 0.686432 | 0.756136 | 0.639462 |
| p_square_quantile.test | RUN | 0.734040 | 2.774483 | 2.251639 | 0.020620 | 0.021596 | 0.019653 |
| reference.test | RUN | 0.622014 | 1.827111 | 1.962394 | 0.003084 | 0.002785 | 0.003066 |
| rolling_count.test | RUN | 0.645900 | 1.977420 | 1.941657 | 0.002570 | 0.003117 | 0.002839 |
| rolling_sum.test | RUN | 0.653027 | 2.011535 | 1.997387 | 0.003152 | 0.003297 | 0.002984 |
| rolling_mean.test | RUN | 0.887900 | 3.575448 | 3.376551 | 0.003142 | 0.003384 | 0.003159 |
| rolling_variance.test | RUN | 0.941794 | 4.225914 | 3.822940 | 0.003069 | 0.003135 | 0.003156 |
| rolling_moment.test | RUN | 0.793097 | 2.451399 | 2.486150 | 0.003372 | 0.003150 | 0.003058 |
| skewness.test | RUN | 0.861079 | 2.477150 | 2.885185 | 0.003525 | 0.004497 | 0.003579 |
| sum.test | RUN | 0.603281 | 1.738673 | 1.781245 | 0.002932 | 0.003248 | 0.002869 |
| sum_kahan.test | RUN | 0.661013 | 1.847005 | 1.897356 | 0.012381 | 0.020409 | 0.010597 |
| tail.test | RUN | 0.700297 | 2.547924 | 2.090234 | 0.003044 | 0.002998 | 0.003038 |
| tail_mean.test | RUN | 0.980531 | 3.009887 | 3.190627 | 0.017119 | 0.022727 | 0.018316 |
| tail_quantile.test | RUN | 0.818078 | 2.507199 | 2.396960 | 0.020939 | 0.023835 | 0.019083 |
| variance.test | RUN | 0.770709 | 2.239967 | 2.344849 | 0.002983 | 0.003390 | 0.002943 |
| vector.test | RUN | 0.829322 | 2.771047 | 2.917648 | 0.002893 | 0.007334 | 0.002873 |
| weighted_covariance.test | RUN | 1.113773 | 4.349182 | 4.333598 | 0.003077 | 0.002928 | 0.002543 |
| weighted_extended_p_square.test | RUN | 0.737350 | 2.547205 | 2.193369 | 0.016170 | 0.019348 | 0.016058 |
| weighted_kurtosis.test | RUN | 0.848347 | 2.527467 | 2.766668 | 0.003558 | 0.005070 | 0.003586 |
| weighted_mean.test | RUN | 0.734981 | 2.166729 | 2.399032 | 0.002837 | 0.002992 | 0.002866 |
| weighted_median.test | RUN | 1.011806 | 2.961450 | 3.072746 | 0.871573 | 0.905397 | 0.891123 |
| weighted_moment.test | RUN | 0.646846 | 1.642239 | 1.775809 | 0.002968 | 0.003042 | 0.002737 |
| weighted_p_square_cumul_dist.test | RUN | 0.734697 | 2.480311 | 2.133039 | 0.094188 | 0.110415 | 0.086293 |
| weighted_p_square_quantile.test | RUN | 0.689428 | 2.469689 | 2.001246 | 0.020594 | 0.024517 | 0.019870 |
| weighted_skewness.test | RUN | 0.845750 | 2.258843 | 2.386678 | 0.003394 | 0.005108 | 0.003509 |
| weighted_sum.test | RUN | 0.534486 | 1.367538 | 1.410250 | 0.002684 | 0.002779 | 0.002684 |
| weighted_sum_kahan.test | RUN | 0.504283 | 1.500926 | 1.486081 | 0.006866 | 0.011449 | 0.006690 |
| weighted_variance.test | RUN | 0.907867 | 2.662512 | 2.914872 | 0.002996 | 0.003339 | 0.002856 |
| valarray.test | RUN | 0.839671 | 2.613907 | 2.746510 | 0.002925 | 0.003018 | 0.002739 |
| tail_variate_means.test | RUN | 1.072872 | 4.092940 | 3.829773 | 0.002977 | 0.002935 | 0.002699 |
| pot_quantile.test | RUN | 1.311920 | 4.554123 | 4.547576 | 0.009474 | 0.010480 | 0.008774 |
| weighted_pot_quantile.test | RUN | 1.310103 | 4.346349 | 4.567506 | 0.020642 | 0.018373 | 0.020841 |
| weighted_tail_mean.test | RUN | 1.187524 | 3.556492 | 3.855582 | 0.018450 | 0.022308 | 0.020400 |
| weighted_tail_quantile.test | RUN | 1.171693 | 3.256678 | 3.663087 | 0.015309 | 0.018099 | 0.015736 |
| weighted_tail_variate_means.test | RUN | 1.334364 | 4.034862 | 4.095911 | 0.002204 | 0.002236 | 0.002049 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.086× | 1.088×, 1.084× | 1.024× |
| clang | 0.949× | 0.957×, 0.941× | 0.991× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52160933178).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.002327s | 0.002333s | 0.002145s | byte equality observed |
| covariance.test | 1 | 0.002292s | 0.002301s | 0.002233s | byte equality observed |
| droppable.test | 1 | 0.002355s | 0.002240s | 0.002282s | byte equality observed |
| error_of.test | 1 | 0.002282s | 0.002145s | 0.002137s | byte equality observed |
| extended_p_square.test | 4 | 0.002824s | 0.002933s | 0.002787s | byte equality observed |
| extended_p_square_quantile.test | 3 | 0.005331s | 0.005751s | 0.004855s | byte equality observed |
| external_accumulator.test | 7 | 0.001847s | 0.001843s | 0.001761s | byte equality observed |
| external_weights.test | 5 | 0.001727s | 0.001683s | 0.001658s | byte equality observed |
| kurtosis.test | 6 | 0.002497s | 0.003148s | 0.002370s | byte equality observed |
| max.test | 7 | 0.001811s | 0.001790s | 0.001750s | byte equality observed |
| mean.test | 8 | 0.001820s | 0.001775s | 0.001777s | byte equality observed |
| median.test | 1 | 0.084233s | 0.094237s | 0.080650s | byte equality observed |
| min.test | 7 | 0.001806s | 0.001797s | 0.001743s | byte equality observed |
| moment.test | 4 | 0.001801s | 0.001816s | 0.001783s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.639469s | 0.684161s | 0.582314s | byte equality observed |
| p_square_quantile.test | 1 | 0.019149s | 0.020203s | 0.018368s | byte equality observed |
| pot_quantile.test | 3 | 0.007698s | 0.009191s | 0.007400s | byte equality observed |
| reference.test | 9 | 0.001845s | 0.001837s | 0.001803s | byte equality observed |
| rolling_count.test | 9 | 0.001819s | 0.001808s | 0.001792s | byte equality observed |
| rolling_mean.test | 9 | 0.001868s | 0.001879s | 0.001850s | byte equality observed |
| rolling_moment.test | 9 | 0.001897s | 0.001876s | 0.001836s | byte equality observed |
| rolling_sum.test | 6 | 0.001821s | 0.001778s | 0.001764s | byte equality observed |
| rolling_variance.test | 7 | 0.001900s | 0.001851s | 0.001806s | byte equality observed |
| skewness.test | 5 | 0.002464s | 0.003170s | 0.002449s | byte equality observed |
| sum.test | 8 | 0.001813s | 0.001787s | 0.001776s | byte equality observed |
| sum_kahan.test | 2 | 0.010284s | 0.018816s | 0.009341s | byte equality observed |
| tail.test | 9 | 0.001798s | 0.001748s | 0.001760s | byte equality observed |
| tail_mean.test | 2 | 0.016497s | 0.017584s | 0.016664s | byte equality observed |
| tail_quantile.test | 1 | 0.019235s | 0.020456s | 0.018492s | byte equality observed |
| tail_variate_means.test | 9 | 0.001736s | 0.001678s | 0.001701s | byte equality observed |
| valarray.test | 9 | 0.001733s | 0.001681s | 0.001680s | byte equality observed |
| variance.test | 9 | 0.001836s | 0.001750s | 0.001752s | byte equality observed |
| vector.test | 10 | 0.001724s | 0.001669s | 0.001640s | byte equality observed |
| weighted_covariance.test | 8 | 0.001739s | 0.001674s | 0.001669s | byte equality observed |
| weighted_extended_p_square.test | 2 | 0.015412s | 0.016401s | 0.013712s | byte equality observed |
| weighted_kurtosis.test | 6 | 0.002410s | 0.003550s | 0.002333s | byte equality observed |
| weighted_mean.test | 10 | 0.001708s | 0.001661s | 0.001648s | byte equality observed |
| weighted_median.test | 1 | 0.789891s | 0.832371s | 0.775486s | byte equality observed |
| weighted_moment.test | 8 | 0.001695s | 0.001642s | 0.001638s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.084298s | 0.117266s | 0.083511s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.019731s | 0.024172s | 0.018973s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.019270s | 0.020839s | 0.018658s | byte equality observed |
| weighted_skewness.test | 5 | 0.002470s | 0.003611s | 0.002376s | byte equality observed |
| weighted_sum.test | 9 | 0.001710s | 0.001685s | 0.001658s | byte equality observed |
| weighted_sum_kahan.test | 2 | 0.005996s | 0.010625s | 0.005459s | byte equality observed |
| weighted_tail_mean.test | 2 | 0.016730s | 0.018762s | 0.016757s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.017819s | 0.020500s | 0.017782s | byte equality observed |
| weighted_tail_variate_means.test | 6 | 0.001770s | 0.001739s | 0.001704s | byte equality observed |
| weighted_variance.test | 6 | 0.001815s | 0.001973s | 0.001758s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52160933178).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
