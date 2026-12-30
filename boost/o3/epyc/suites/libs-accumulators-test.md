# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.577247 | 1.616916 | 1.752898 | 0.003186 | 0.003242 | 0.003056 |
| covariance.test | RUN | 1.150954 | 4.040740 | 4.632591 | 0.006653 | 0.003188 | 0.003193 |
| droppable.test | RUN | 0.706698 | 2.177788 | 2.477859 | 0.003241 | 0.003238 | 0.002730 |
| error_of.test | RUN | 0.778296 | 2.014840 | 2.710074 | 0.002851 | 0.003060 | 0.002358 |
| extended_p_square.test | RUN | 0.818823 | 2.705305 | 2.702056 | 0.004615 | 0.004625 | 0.004091 |
| extended_p_square_quantile.test | RUN | 1.077795 | 4.182395 | 3.783841 | 0.006934 | 0.007876 | 0.006705 |
| external_accumulator.test | RUN | 0.734732 | 2.115966 | 2.272564 | 0.003267 | 0.003024 | 0.002812 |
| external_weights.test | RUN | 0.595962 | 1.619228 | 1.799674 | 0.003234 | 0.002941 | 0.002789 |
| kurtosis.test | RUN | 0.898958 | 2.611922 | 3.161412 | 0.003920 | 0.004553 | 0.003941 |
| max.test | RUN | 0.544798 | 1.654028 | 1.634114 | 0.003278 | 0.002895 | 0.003120 |
| mean.test | RUN | 0.742126 | 2.181020 | 2.515641 | 0.003273 | 0.003288 | 0.003095 |
| median.test | RUN | 1.000760 | 4.406716 | 3.840915 | 0.099480 | 0.119029 | 0.088674 |
| min.test | RUN | 0.556112 | 1.586629 | 1.751931 | 0.002722 | 0.003145 | 0.002786 |
| moment.test | RUN | 0.623689 | 1.821294 | 1.958059 | 0.003092 | 0.003083 | 0.002837 |
| p_square_cumul_dist.test | RUN | 0.839619 | 3.080058 | 2.828530 | 0.707746 | 0.796304 | 0.651817 |
| p_square_quantile.test | RUN | 0.785536 | 2.700128 | 2.385930 | 0.021042 | 0.022137 | 0.020415 |
| reference.test | RUN | 0.666682 | 1.783081 | 1.909887 | 0.003216 | 0.003185 | 0.003449 |
| rolling_count.test | RUN | 0.704351 | 1.930258 | 2.109031 | 0.002899 | 0.003149 | 0.003366 |
| rolling_sum.test | RUN | 0.684503 | 1.971854 | 2.109954 | 0.002870 | 0.003374 | 0.003052 |
| rolling_mean.test | RUN | 0.921548 | 3.567503 | 3.512776 | 0.003119 | 0.003358 | 0.004240 |
| rolling_variance.test | RUN | 1.033431 | 4.170198 | 3.982674 | 0.003009 | 0.002867 | 0.003043 |
| rolling_moment.test | RUN | 0.807114 | 2.420248 | 2.562754 | 0.003433 | 0.003116 | 0.003143 |
| skewness.test | RUN | 0.875086 | 2.426026 | 2.792115 | 0.003922 | 0.004314 | 0.003448 |
| sum.test | RUN | 0.606656 | 1.698275 | 1.858841 | 0.003243 | 0.003237 | 0.002981 |
| sum_kahan.test | RUN | 0.662092 | 1.837972 | 1.918938 | 0.012580 | 0.021463 | 0.010825 |
| tail.test | RUN | 0.708053 | 2.464986 | 2.173709 | 0.003148 | 0.003155 | 0.002957 |
| tail_mean.test | RUN | 0.960357 | 2.870030 | 3.190632 | 0.018394 | 0.022702 | 0.018049 |
| tail_quantile.test | RUN | 0.811870 | 2.334124 | 2.401864 | 0.020509 | 0.026289 | 0.020090 |
| variance.test | RUN | 0.758896 | 2.086999 | 2.374659 | 0.003137 | 0.003162 | 0.003012 |
| vector.test | RUN | 0.823921 | 2.579259 | 2.928137 | 0.002959 | 0.002983 | 0.002829 |
| weighted_covariance.test | RUN | 1.132641 | 4.009025 | 4.416482 | 0.002956 | 0.003147 | 0.002547 |
| weighted_extended_p_square.test | RUN | 0.749056 | 2.352419 | 2.208038 | 0.016764 | 0.020420 | 0.015657 |
| weighted_kurtosis.test | RUN | 0.864285 | 2.379969 | 2.723004 | 0.003874 | 0.005045 | 0.003702 |
| weighted_mean.test | RUN | 0.761560 | 2.109339 | 2.384273 | 0.003068 | 0.002961 | 0.002442 |
| weighted_median.test | RUN | 0.976619 | 2.842365 | 3.098700 | 0.898673 | 0.949460 | 0.898367 |
| weighted_moment.test | RUN | 0.621312 | 1.562337 | 1.760388 | 0.002953 | 0.002986 | 0.002870 |
| weighted_p_square_cumul_dist.test | RUN | 0.743401 | 2.371722 | 2.187752 | 0.099858 | 0.103789 | 0.088241 |
| weighted_p_square_quantile.test | RUN | 0.701213 | 2.279032 | 2.001667 | 0.020318 | 0.025477 | 0.020216 |
| weighted_skewness.test | RUN | 0.823776 | 2.215335 | 2.502068 | 0.003793 | 0.004752 | 0.003245 |
| weighted_sum.test | RUN | 0.509917 | 1.346830 | 1.480415 | 0.002908 | 0.002919 | 0.002765 |
| weighted_sum_kahan.test | RUN | 0.514807 | 1.442020 | 1.544981 | 0.007554 | 0.011988 | 0.006679 |
| weighted_variance.test | RUN | 0.881173 | 2.541754 | 2.996716 | 0.002932 | 0.003207 | 0.002994 |
| valarray.test | RUN | 0.834063 | 2.455626 | 2.804867 | 0.002819 | 0.003027 | 0.002822 |
| tail_variate_means.test | RUN | 1.088728 | 3.939226 | 3.893069 | 0.002939 | 0.002726 | 0.002846 |
| pot_quantile.test | RUN | 1.311030 | 4.340116 | 4.562071 | 0.011580 | 0.010575 | 0.008520 |
| weighted_pot_quantile.test | RUN | 1.312268 | 4.122572 | 4.634851 | 0.021450 | 0.018831 | 0.020361 |
| weighted_tail_mean.test | RUN | 1.170964 | 3.409833 | 3.948367 | 0.020787 | 0.022576 | 0.017817 |
| weighted_tail_quantile.test | RUN | 1.167901 | 3.024299 | 3.543784 | 0.015430 | 0.018751 | 0.015085 |
| weighted_tail_variate_means.test | RUN | 1.242879 | 3.690081 | 3.966233 | 0.002165 | 0.002141 | 0.001966 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.087× | 1.103×, 1.070× | 1.002× |
| clang | 0.934×† | 0.910×, 0.958× | 1.034× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52746381823).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.002443s | 0.002419s | 0.002369s | byte equality observed |
| covariance.test | 1 | 0.002469s | 0.002347s | 0.002216s | byte equality observed |
| droppable.test | 5 | 0.002114s | 0.002056s | 0.002037s | byte equality observed |
| error_of.test | 1 | 0.002368s | 0.002136s | 0.001937s | byte equality observed |
| extended_p_square.test | 6 | 0.003133s | 0.003255s | 0.002916s | byte equality observed |
| extended_p_square_quantile.test | 3 | 0.005875s | 0.006471s | 0.005215s | byte equality observed |
| external_accumulator.test | 5 | 0.002008s | 0.001970s | 0.001877s | byte equality observed |
| external_weights.test | 5 | 0.001861s | 0.001882s | 0.001749s | byte equality observed |
| kurtosis.test | 5 | 0.002669s | 0.003467s | 0.002617s | byte equality observed |
| max.test | 6 | 0.001952s | 0.001921s | 0.001868s | byte equality observed |
| mean.test | 7 | 0.002005s | 0.001913s | 0.001874s | byte equality observed |
| median.test | 1 | 0.098987s | 0.098375s | 0.086448s | byte equality observed |
| min.test | 6 | 0.002001s | 0.001925s | 0.001893s | byte equality observed |
| moment.test | 5 | 0.001997s | 0.001940s | 0.001889s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.672408s | 0.724329s | 0.608681s | byte equality observed |
| p_square_quantile.test | 1 | 0.021125s | 0.022013s | 0.019501s | byte equality observed |
| pot_quantile.test | 2 | 0.008332s | 0.010232s | 0.007928s | byte equality observed |
| reference.test | 5 | 0.002103s | 0.002145s | 0.001922s | byte equality observed |
| rolling_count.test | 6 | 0.002030s | 0.002053s | 0.001894s | byte equality observed |
| rolling_mean.test | 9 | 0.002130s | 0.002089s | 0.001980s | byte equality observed |
| rolling_moment.test | 6 | 0.002106s | 0.002092s | 0.001959s | byte equality observed |
| rolling_sum.test | 7 | 0.001985s | 0.001950s | 0.001874s | byte equality observed |
| rolling_variance.test | 5 | 0.002072s | 0.002071s | 0.001913s | byte equality observed |
| skewness.test | 5 | 0.002651s | 0.003573s | 0.002649s | byte equality observed |
| sum.test | 8 | 0.001983s | 0.001986s | 0.001857s | byte equality observed |
| sum_kahan.test | 1 | 0.011519s | 0.020650s | 0.009906s | byte equality observed |
| tail.test | 6 | 0.001936s | 0.001953s | 0.001841s | byte equality observed |
| tail_mean.test | 1 | 0.017835s | 0.020348s | 0.017494s | byte equality observed |
| tail_quantile.test | 1 | 0.020238s | 0.022389s | 0.019243s | byte equality observed |
| tail_variate_means.test | 7 | 0.001937s | 0.001864s | 0.001801s | byte equality observed |
| valarray.test | 8 | 0.001933s | 0.001819s | 0.001816s | byte equality observed |
| variance.test | 6 | 0.001994s | 0.001939s | 0.001955s | byte equality observed |
| vector.test | 6 | 0.001925s | 0.001840s | 0.001801s | byte equality observed |
| weighted_covariance.test | 4 | 0.001920s | 0.001840s | 0.001811s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.015741s | 0.018691s | 0.014841s | byte equality observed |
| weighted_kurtosis.test | 5 | 0.002701s | 0.003904s | 0.002569s | byte equality observed |
| weighted_mean.test | 6 | 0.001891s | 0.001828s | 0.001763s | byte equality observed |
| weighted_median.test | 1 | 0.854355s | 0.888773s | 0.830680s | byte equality observed |
| weighted_moment.test | 7 | 0.001888s | 0.001809s | 0.001768s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.100247s | 0.133604s | 0.090898s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.020831s | 0.025898s | 0.020244s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.021234s | 0.023019s | 0.020811s | byte equality observed |
| weighted_skewness.test | 5 | 0.002950s | 0.004015s | 0.002783s | byte equality observed |
| weighted_sum.test | 10 | 0.001948s | 0.001828s | 0.001805s | byte equality observed |
| weighted_sum_kahan.test | 2 | 0.006780s | 0.011403s | 0.005888s | byte equality observed |
| weighted_tail_mean.test | 2 | 0.018266s | 0.019919s | 0.018430s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.018934s | 0.021691s | 0.019299s | byte equality observed |
| weighted_tail_variate_means.test | 5 | 0.002084s | 0.001930s | 0.001908s | byte equality observed |
| weighted_variance.test | 8 | 0.002028s | 0.002188s | 0.001900s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52746381823).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
