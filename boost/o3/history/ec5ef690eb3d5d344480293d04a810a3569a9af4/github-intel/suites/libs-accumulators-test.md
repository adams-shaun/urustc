# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.853000 | 2.505254 | 2.742796 | 0.003135 | 0.002889 | 0.002803 |
| covariance.test | RUN | 1.689461 | 6.380967 | 7.094577 | 0.003107 | 0.002973 | 0.002896 |
| droppable.test | RUN | 1.070787 | 3.422780 | 3.736929 | 0.003030 | 0.002960 | 0.002715 |
| error_of.test | RUN | 1.165223 | 3.383040 | 4.159630 | 0.002880 | 0.002762 | 0.002098 |
| extended_p_square.test | RUN | 1.211201 | 4.253348 | 4.206237 | 0.004717 | 0.004760 | 0.004280 |
| extended_p_square_quantile.test | RUN | 1.580330 | 6.444666 | 5.921157 | 0.010505 | 0.010553 | 0.009328 |
| external_accumulator.test | RUN | 1.039037 | 3.171828 | 3.662058 | 0.003209 | 0.002912 | 0.002878 |
| external_weights.test | RUN | 0.922682 | 2.502921 | 2.955879 | 0.002868 | 0.002705 | 0.002648 |
| kurtosis.test | RUN | 1.361565 | 4.092224 | 4.881890 | 0.004278 | 0.004808 | 0.004251 |
| max.test | RUN | 0.867218 | 2.417882 | 2.744356 | 0.002999 | 0.002879 | 0.002744 |
| mean.test | RUN | 1.159628 | 3.460277 | 3.954395 | 0.003029 | 0.002914 | 0.002665 |
| median.test | RUN | 1.579650 | 6.658146 | 5.949391 | 0.152921 | 0.161011 | 0.139535 |
| min.test | RUN | 0.851354 | 2.394195 | 2.776952 | 0.002910 | 0.002908 | 0.002581 |
| moment.test | RUN | 0.994621 | 2.842367 | 3.257531 | 0.003091 | 0.002981 | 0.002600 |
| p_square_cumul_dist.test | RUN | 1.271388 | 4.775700 | 4.617406 | 1.093344 | 1.237360 | 0.991684 |
| p_square_quantile.test | RUN | 1.135189 | 4.296301 | 3.838037 | 0.029722 | 0.034730 | 0.027395 |
| reference.test | RUN | 0.984953 | 2.694642 | 3.216453 | 0.003008 | 0.002828 | 0.002510 |
| rolling_count.test | RUN | 1.011914 | 3.130307 | 3.299993 | 0.003118 | 0.002899 | 0.002706 |
| rolling_sum.test | RUN | 0.998583 | 3.172938 | 3.223238 | 0.002994 | 0.002998 | 0.002718 |
| rolling_mean.test | RUN | 1.382702 | 5.524480 | 5.488369 | 0.003122 | 0.003162 | 0.002603 |
| rolling_variance.test | RUN | 1.519202 | 6.333710 | 6.144869 | 0.003282 | 0.003072 | 0.002851 |
| rolling_moment.test | RUN | 1.195953 | 3.776796 | 4.081815 | 0.003167 | 0.002954 | 0.002937 |
| skewness.test | RUN | 1.309742 | 3.879977 | 4.631344 | 0.004177 | 0.004549 | 0.004084 |
| sum.test | RUN | 0.917813 | 2.686838 | 3.036664 | 0.002798 | 0.002993 | 0.002728 |
| sum_kahan.test | RUN | 0.985754 | 2.833549 | 3.215632 | 0.023837 | 0.029363 | 0.021823 |
| tail.test | RUN | 1.063003 | 3.992074 | 3.589427 | 0.003018 | 0.002998 | 0.002695 |
| tail_mean.test | RUN | 1.470479 | 4.609233 | 5.224911 | 0.022902 | 0.026122 | 0.022751 |
| tail_quantile.test | RUN | 1.219876 | 3.725720 | 4.111211 | 0.027047 | 0.031246 | 0.025212 |
| variance.test | RUN | 1.162941 | 3.374947 | 3.995782 | 0.003177 | 0.002936 | 0.002694 |
| vector.test | RUN | 1.254206 | 4.134587 | 4.813620 | 0.002966 | 0.002720 | 0.002518 |
| weighted_covariance.test | RUN | 1.710496 | 6.151335 | 7.310395 | 0.002956 | 0.002670 | 0.002526 |
| weighted_extended_p_square.test | RUN | 1.140092 | 3.792199 | 3.720782 | 0.025239 | 0.030172 | 0.024829 |
| weighted_kurtosis.test | RUN | 1.343597 | 3.769778 | 4.607778 | 0.004153 | 0.005376 | 0.003946 |
| weighted_mean.test | RUN | 1.138172 | 3.398100 | 3.990417 | 0.002690 | 0.002895 | 0.002529 |
| weighted_median.test | RUN | 1.438711 | 4.601198 | 5.149761 | 1.286424 | 1.333044 | 1.273998 |
| weighted_moment.test | RUN | 0.924131 | 2.468621 | 2.998893 | 0.002781 | 0.002716 | 0.002489 |
| weighted_p_square_cumul_dist.test | RUN | 1.133533 | 3.779041 | 3.671997 | 0.155252 | 0.162720 | 0.130438 |
| weighted_p_square_quantile.test | RUN | 1.061432 | 3.801720 | 3.462620 | 0.035193 | 0.038695 | 0.032802 |
| weighted_skewness.test | RUN | 1.290878 | 3.506417 | 4.096279 | 0.004209 | 0.005283 | 0.004229 |
| weighted_sum.test | RUN | 0.818774 | 2.124901 | 2.383863 | 0.002769 | 0.002719 | 0.002625 |
| weighted_sum_kahan.test | RUN | 0.789913 | 2.292791 | 2.579452 | 0.012488 | 0.015982 | 0.012097 |
| weighted_variance.test | RUN | 1.389750 | 4.139950 | 4.994659 | 0.002949 | 0.003140 | 0.002887 |
| valarray.test | RUN | 1.288464 | 3.936684 | 4.628329 | 0.003035 | 0.002792 | 0.002513 |
| tail_variate_means.test | RUN | 1.648149 | 6.064382 | 6.462170 | 0.002915 | 0.002744 | 0.002506 |
| pot_quantile.test | RUN | 2.034185 | 6.785204 | 7.620633 | 0.013315 | 0.013404 | 0.010578 |
| weighted_pot_quantile.test | RUN | 2.065957 | 6.312624 | 7.700985 | 0.031041 | 0.022845 | 0.028127 |
| weighted_tail_mean.test | RUN | 1.770223 | 5.293753 | 6.670354 | 0.023767 | 0.026170 | 0.022862 |
| weighted_tail_quantile.test | RUN | 1.775657 | 4.728353 | 5.730591 | 0.018402 | 0.021619 | 0.018112 |
| weighted_tail_variate_means.test | RUN | 1.879963 | 5.437869 | 6.498203 | 0.002084 | 0.001788 | 0.001737 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.086× | 1.077×, 1.094× | 0.992× |
| clang | 0.950× | 0.956×, 0.943× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1359 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52742335248).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.002543s | 0.002568s | 0.002430s | byte equality observed |
| covariance.test | 1 | 0.002668s | 0.002794s | 0.002655s | byte equality observed |
| droppable.test | 1 | 0.002439s | 0.002715s | 0.002813s | byte equality observed |
| error_of.test | 1 | 0.002261s | 0.002156s | 0.002193s | byte equality observed |
| extended_p_square.test | 4 | 0.003812s | 0.003984s | 0.003714s | byte equality observed |
| extended_p_square_quantile.test | 2 | 0.008976s | 0.009563s | 0.008322s | byte equality observed |
| external_accumulator.test | 6 | 0.002177s | 0.002149s | 0.002095s | byte equality observed |
| external_weights.test | 7 | 0.002085s | 0.001995s | 0.002031s | byte equality observed |
| kurtosis.test | 5 | 0.003250s | 0.003929s | 0.003413s | byte equality observed |
| max.test | 7 | 0.002133s | 0.002086s | 0.002002s | byte equality observed |
| mean.test | 6 | 0.002149s | 0.002133s | 0.002082s | byte equality observed |
| median.test | 1 | 0.149535s | 0.156340s | 0.134792s | byte equality observed |
| min.test | 7 | 0.002137s | 0.002046s | 0.002073s | byte equality observed |
| moment.test | 8 | 0.002145s | 0.002102s | 0.002089s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.891623s | 0.982324s | 0.812086s | byte equality observed |
| p_square_quantile.test | 1 | 0.030891s | 0.035039s | 0.029440s | byte equality observed |
| pot_quantile.test | 2 | 0.012280s | 0.011863s | 0.012056s | byte equality observed |
| reference.test | 4 | 0.002148s | 0.002095s | 0.002079s | byte equality observed |
| rolling_count.test | 8 | 0.002165s | 0.002091s | 0.002110s | byte equality observed |
| rolling_mean.test | 8 | 0.002283s | 0.002224s | 0.002191s | byte equality observed |
| rolling_moment.test | 8 | 0.002226s | 0.002167s | 0.002172s | byte equality observed |
| rolling_sum.test | 8 | 0.002177s | 0.002097s | 0.002100s | byte equality observed |
| rolling_variance.test | 8 | 0.002303s | 0.002231s | 0.002208s | byte equality observed |
| skewness.test | 4 | 0.003373s | 0.003968s | 0.003450s | byte equality observed |
| sum.test | 5 | 0.002124s | 0.002004s | 0.002016s | byte equality observed |
| sum_kahan.test | 1 | 0.022725s | 0.028722s | 0.021137s | byte equality observed |
| tail.test | 9 | 0.002107s | 0.002023s | 0.002043s | byte equality observed |
| tail_mean.test | 1 | 0.021735s | 0.021924s | 0.021396s | byte equality observed |
| tail_quantile.test | 1 | 0.025409s | 0.029225s | 0.024299s | byte equality observed |
| tail_variate_means.test | 9 | 0.002071s | 0.002012s | 0.002036s | byte equality observed |
| valarray.test | 8 | 0.002015s | 0.002014s | 0.001984s | byte equality observed |
| variance.test | 8 | 0.002097s | 0.002070s | 0.002040s | byte equality observed |
| vector.test | 9 | 0.002012s | 0.002028s | 0.001988s | byte equality observed |
| weighted_covariance.test | 8 | 0.002026s | 0.001947s | 0.002005s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.026304s | 0.028736s | 0.024638s | byte equality observed |
| weighted_kurtosis.test | 5 | 0.003275s | 0.004593s | 0.003615s | byte equality observed |
| weighted_mean.test | 9 | 0.002033s | 0.001982s | 0.001931s | byte equality observed |
| weighted_median.test | 1 | 1.090197s | 1.152940s | 1.082008s | byte equality observed |
| weighted_moment.test | 8 | 0.002052s | 0.001967s | 0.001931s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.154039s | 0.181775s | 0.139943s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.035597s | 0.038444s | 0.033518s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.029413s | 0.029754s | 0.027961s | byte equality observed |
| weighted_skewness.test | 5 | 0.003396s | 0.004551s | 0.003609s | byte equality observed |
| weighted_sum.test | 3 | 0.002056s | 0.001983s | 0.001959s | byte equality observed |
| weighted_sum_kahan.test | 2 | 0.012184s | 0.015083s | 0.011442s | byte equality observed |
| weighted_tail_mean.test | 1 | 0.022185s | 0.022769s | 0.022878s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.023580s | 0.026071s | 0.024951s | byte equality observed |
| weighted_tail_variate_means.test | 9 | 0.002077s | 0.002016s | 0.001959s | byte equality observed |
| weighted_variance.test | 8 | 0.002281s | 0.002416s | 0.002259s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52742335248).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
