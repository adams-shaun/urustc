# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.820580 | 2.426846 | 2.628517 | 0.003234 | 0.003154 | 0.002932 |
| covariance.test | RUN | 1.592602 | 6.240924 | 6.721783 | 0.003270 | 0.003028 | 0.003133 |
| droppable.test | RUN | 0.988576 | 3.296881 | 3.571107 | 0.003333 | 0.003279 | 0.002797 |
| error_of.test | RUN | 1.067678 | 3.189116 | 3.833946 | 0.003094 | 0.003062 | 0.002887 |
| extended_p_square.test | RUN | 1.179617 | 4.198400 | 3.997365 | 0.004933 | 0.005301 | 0.004823 |
| extended_p_square_quantile.test | RUN | 1.461757 | 6.362359 | 5.675029 | 0.009562 | 0.010057 | 0.008546 |
| external_accumulator.test | RUN | 0.969419 | 3.060602 | 3.489622 | 0.003226 | 0.003312 | 0.002875 |
| external_weights.test | RUN | 0.836755 | 2.465536 | 2.790249 | 0.002850 | 0.002931 | 0.002869 |
| kurtosis.test | RUN | 1.285778 | 4.018139 | 4.615338 | 0.004220 | 0.005281 | 0.004188 |
| max.test | RUN | 0.808014 | 2.371253 | 2.602180 | 0.003178 | 0.003113 | 0.002999 |
| mean.test | RUN | 1.072497 | 3.449010 | 3.819424 | 0.003088 | 0.003036 | 0.003018 |
| median.test | RUN | 1.502456 | 6.529137 | 5.812253 | 0.156346 | 0.162047 | 0.141111 |
| min.test | RUN | 0.835612 | 2.412991 | 2.635183 | 0.002837 | 0.003169 | 0.002835 |
| moment.test | RUN | 0.931120 | 2.695808 | 3.056184 | 0.003005 | 0.003017 | 0.002647 |
| p_square_cumul_dist.test | RUN | 1.247127 | 4.729596 | 4.318998 | 1.081453 | 1.189946 | 0.953573 |
| p_square_quantile.test | RUN | 1.091840 | 4.186144 | 3.712991 | 0.031400 | 0.034202 | 0.029326 |
| reference.test | RUN | 0.917896 | 2.708598 | 2.930762 | 0.003278 | 0.002877 | 0.002784 |
| rolling_count.test | RUN | 0.956716 | 2.919876 | 3.213577 | 0.002840 | 0.003221 | 0.003012 |
| rolling_sum.test | RUN | 0.963212 | 3.030003 | 3.226763 | 0.003165 | 0.003181 | 0.003105 |
| rolling_mean.test | RUN | 1.242214 | 5.479159 | 5.168311 | 0.003168 | 0.003313 | 0.003169 |
| rolling_variance.test | RUN | 1.426364 | 6.211900 | 5.956510 | 0.003197 | 0.003175 | 0.003204 |
| rolling_moment.test | RUN | 1.168098 | 3.761077 | 3.897728 | 0.003548 | 0.003175 | 0.003063 |
| skewness.test | RUN | 1.201660 | 3.772758 | 4.318484 | 0.004313 | 0.005389 | 0.004357 |
| sum.test | RUN | 0.868676 | 2.556142 | 2.897205 | 0.002960 | 0.003229 | 0.002972 |
| sum_kahan.test | RUN | 0.911447 | 2.758036 | 3.008099 | 0.014381 | 0.023776 | 0.014468 |
| tail.test | RUN | 1.006770 | 3.851182 | 3.458671 | 0.003253 | 0.003137 | 0.002995 |
| tail_mean.test | RUN | 1.414253 | 4.471335 | 4.944770 | 0.028031 | 0.026488 | 0.023689 |
| tail_quantile.test | RUN | 1.158071 | 3.642915 | 3.865655 | 0.028975 | 0.032686 | 0.028117 |
| variance.test | RUN | 1.090198 | 3.329310 | 3.758708 | 0.003051 | 0.002999 | 0.003036 |
| vector.test | RUN | 1.215668 | 4.048107 | 4.657517 | 0.003000 | 0.003105 | 0.002897 |
| weighted_covariance.test | RUN | 1.576932 | 6.239923 | 6.930872 | 0.002867 | 0.003023 | 0.002817 |
| weighted_extended_p_square.test | RUN | 1.095674 | 3.645527 | 3.514410 | 0.025566 | 0.029278 | 0.023317 |
| weighted_kurtosis.test | RUN | 1.255190 | 3.682773 | 4.322767 | 0.004279 | 0.005808 | 0.004157 |
| weighted_mean.test | RUN | 1.075130 | 3.331270 | 3.745833 | 0.002830 | 0.002990 | 0.002891 |
| weighted_median.test | RUN | 1.343300 | 4.447498 | 4.858823 | 1.374591 | 1.434427 | 1.322118 |
| weighted_moment.test | RUN | 0.857277 | 2.427062 | 2.872368 | 0.002877 | 0.002829 | 0.002953 |
| weighted_p_square_cumul_dist.test | RUN | 1.057736 | 3.778367 | 3.194501 | 0.143571 | 0.153146 | 0.131484 |
| weighted_p_square_quantile.test | RUN | 1.003724 | 3.663394 | 3.222708 | 0.031737 | 0.036359 | 0.030888 |
| weighted_skewness.test | RUN | 1.173071 | 3.273109 | 4.159122 | 0.004209 | 0.005802 | 0.003958 |
| weighted_sum.test | RUN | 0.730870 | 2.075464 | 2.255941 | 0.002720 | 0.002942 | 0.002818 |
| weighted_sum_kahan.test | RUN | 0.669427 | 2.214480 | 2.451538 | 0.008256 | 0.013355 | 0.008554 |
| weighted_variance.test | RUN | 1.276511 | 4.054867 | 4.737088 | 0.003193 | 0.003515 | 0.003031 |
| valarray.test | RUN | 1.199806 | 3.869173 | 4.477061 | 0.002937 | 0.002943 | 0.002826 |
| tail_variate_means.test | RUN | 1.571916 | 6.003135 | 6.191650 | 0.003054 | 0.002827 | 0.002862 |
| pot_quantile.test | RUN | 1.905322 | 6.724564 | 7.303826 | 0.012196 | 0.014672 | 0.012102 |
| weighted_pot_quantile.test | RUN | 1.869412 | 6.474381 | 7.349759 | 0.021657 | 0.035250 | 0.029732 |
| weighted_tail_mean.test | RUN | 1.644322 | 5.227458 | 6.047019 | 0.026204 | 0.029369 | 0.026175 |
| weighted_tail_quantile.test | RUN | 1.678718 | 4.338306 | 5.511150 | 0.020554 | 0.024292 | 0.020591 |
| weighted_tail_variate_means.test | RUN | 1.795337 | 5.455849 | 6.255013 | 0.002108 | 0.002067 | 0.002052 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.111× | 1.104×, 1.118× | 1.008× |
| clang | 0.947× | 0.948×, 0.947× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52760970501).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.002612s | 0.002457s | 0.002459s | byte equality observed |
| covariance.test | 1 | 0.002558s | 0.002549s | 0.002563s | byte equality observed |
| droppable.test | 1 | 0.002521s | 0.002424s | 0.002468s | byte equality observed |
| error_of.test | 5 | 0.002134s | 0.002123s | 0.002178s | byte equality observed |
| extended_p_square.test | 3 | 0.003976s | 0.004113s | 0.003746s | byte equality observed |
| extended_p_square_quantile.test | 3 | 0.008300s | 0.008604s | 0.007253s | byte equality observed |
| external_accumulator.test | 7 | 0.002200s | 0.002152s | 0.002142s | byte equality observed |
| external_weights.test | 6 | 0.002076s | 0.002039s | 0.002024s | byte equality observed |
| kurtosis.test | 4 | 0.003167s | 0.004239s | 0.003189s | byte equality observed |
| max.test | 4 | 0.002137s | 0.002194s | 0.002166s | byte equality observed |
| mean.test | 4 | 0.002178s | 0.002141s | 0.002179s | byte equality observed |
| median.test | 1 | 0.148790s | 0.162670s | 0.135734s | byte equality observed |
| min.test | 7 | 0.002196s | 0.002117s | 0.002105s | byte equality observed |
| moment.test | 6 | 0.002180s | 0.002112s | 0.002123s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.895458s | 1.027079s | 0.813182s | byte equality observed |
| p_square_quantile.test | 1 | 0.031956s | 0.033020s | 0.028366s | byte equality observed |
| pot_quantile.test | 2 | 0.011147s | 0.012986s | 0.011189s | byte equality observed |
| reference.test | 8 | 0.002205s | 0.002156s | 0.002085s | byte equality observed |
| rolling_count.test | 8 | 0.002210s | 0.002154s | 0.002146s | byte equality observed |
| rolling_mean.test | 8 | 0.002308s | 0.002245s | 0.002251s | byte equality observed |
| rolling_moment.test | 5 | 0.002268s | 0.002231s | 0.002201s | byte equality observed |
| rolling_sum.test | 9 | 0.002208s | 0.002157s | 0.002142s | byte equality observed |
| rolling_variance.test | 7 | 0.002311s | 0.002253s | 0.002225s | byte equality observed |
| skewness.test | 3 | 0.003286s | 0.004203s | 0.003232s | byte equality observed |
| sum.test | 7 | 0.002142s | 0.002092s | 0.002097s | byte equality observed |
| sum_kahan.test | 1 | 0.013728s | 0.023038s | 0.013820s | byte equality observed |
| tail.test | 8 | 0.002175s | 0.002036s | 0.002133s | byte equality observed |
| tail_mean.test | 1 | 0.023995s | 0.024365s | 0.024889s | byte equality observed |
| tail_quantile.test | 1 | 0.027383s | 0.030430s | 0.027269s | byte equality observed |
| tail_variate_means.test | 8 | 0.002121s | 0.002058s | 0.002050s | byte equality observed |
| valarray.test | 8 | 0.002084s | 0.002095s | 0.002044s | byte equality observed |
| variance.test | 8 | 0.002154s | 0.002108s | 0.002128s | byte equality observed |
| vector.test | 9 | 0.002085s | 0.002086s | 0.002065s | byte equality observed |
| weighted_covariance.test | 9 | 0.002089s | 0.002070s | 0.002037s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.022796s | 0.026439s | 0.021256s | byte equality observed |
| weighted_kurtosis.test | 4 | 0.003206s | 0.004853s | 0.003298s | byte equality observed |
| weighted_mean.test | 6 | 0.002068s | 0.002023s | 0.002011s | byte equality observed |
| weighted_median.test | 1 | 1.172702s | 1.239848s | 1.147463s | byte equality observed |
| weighted_moment.test | 8 | 0.002031s | 0.002018s | 0.001922s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.140097s | 0.185647s | 0.134419s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.032524s | 0.036663s | 0.028500s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.028731s | 0.031425s | 0.027717s | byte equality observed |
| weighted_skewness.test | 4 | 0.003316s | 0.004988s | 0.003260s | byte equality observed |
| weighted_sum.test | 6 | 0.002042s | 0.002022s | 0.001914s | byte equality observed |
| weighted_sum_kahan.test | 2 | 0.007603s | 0.012254s | 0.007510s | byte equality observed |
| weighted_tail_mean.test | 1 | 0.024796s | 0.025444s | 0.024694s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.025974s | 0.028562s | 0.025469s | byte equality observed |
| weighted_tail_variate_means.test | 8 | 0.002126s | 0.002096s | 0.002046s | byte equality observed |
| weighted_variance.test | 7 | 0.002266s | 0.002490s | 0.002226s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52760970501).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
