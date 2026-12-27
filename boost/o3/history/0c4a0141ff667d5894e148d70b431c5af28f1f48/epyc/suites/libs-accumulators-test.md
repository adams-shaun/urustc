# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.950685 | 2.729725 | 3.457943 | 0.004266 | 0.003803 | 0.004071 |
| covariance.test | RUN | 1.835575 | 6.736009 | 9.054397 | 0.004251 | 0.003845 | 0.004106 |
| droppable.test | RUN | 1.202777 | 3.709242 | 4.605927 | 0.004316 | 0.003803 | 0.004401 |
| error_of.test | RUN | 1.299116 | 3.555109 | 5.188975 | 0.003576 | 0.004046 | 0.003492 |
| extended_p_square.test | RUN | 1.375978 | 4.596182 | 5.257030 | 0.006277 | 0.006038 | 0.005940 |
| extended_p_square_quantile.test | RUN | 1.761593 | 6.833358 | 7.311206 | 0.012413 | 0.011921 | 0.010611 |
| external_accumulator.test | RUN | 1.162467 | 3.480465 | 4.583723 | 0.004201 | 0.003884 | 0.004142 |
| external_weights.test | RUN | 1.043731 | 2.764286 | 3.638561 | 0.003524 | 0.003505 | 0.003817 |
| kurtosis.test | RUN | 1.584180 | 4.468668 | 6.156542 | 0.005040 | 0.006193 | 0.004837 |
| max.test | RUN | 0.972246 | 2.756584 | 3.485232 | 0.004021 | 0.004179 | 0.004017 |
| mean.test | RUN | 1.307257 | 3.641850 | 4.883744 | 0.004113 | 0.003785 | 0.004279 |
| median.test | RUN | 1.761491 | 7.207022 | 7.393103 | 0.171665 | 0.179477 | 0.149072 |
| min.test | RUN | 0.996680 | 2.752936 | 3.528360 | 0.003854 | 0.004322 | 0.003827 |
| moment.test | RUN | 1.091302 | 3.032417 | 4.130174 | 0.003965 | 0.003823 | 0.003740 |
| p_square_cumul_dist.test | RUN | 1.461681 | 5.109737 | 5.739686 | 1.180346 | 1.297521 | 1.061619 |
| p_square_quantile.test | RUN | 1.277368 | 4.589229 | 4.763521 | 0.037526 | 0.038825 | 0.033356 |
| reference.test | RUN | 1.088861 | 3.073970 | 4.191037 | 0.003955 | 0.004136 | 0.003991 |
| rolling_count.test | RUN | 1.061987 | 3.194509 | 3.924534 | 0.003677 | 0.004228 | 0.003498 |
| rolling_sum.test | RUN | 1.117520 | 3.340530 | 4.267664 | 0.004210 | 0.004291 | 0.004260 |
| rolling_mean.test | RUN | 1.516963 | 6.115151 | 6.651665 | 0.004105 | 0.003981 | 0.004309 |
| rolling_variance.test | RUN | 1.695190 | 6.974510 | 7.596901 | 0.004039 | 0.003862 | 0.004146 |
| rolling_moment.test | RUN | 1.398930 | 4.146473 | 5.236789 | 0.003800 | 0.004009 | 0.004365 |
| skewness.test | RUN | 1.516778 | 4.252486 | 5.750279 | 0.005057 | 0.005798 | 0.005580 |
| sum.test | RUN | 1.044719 | 2.906029 | 3.811468 | 0.003970 | 0.004311 | 0.004276 |
| sum_kahan.test | RUN | 1.147286 | 3.115006 | 3.962088 | 0.019440 | 0.031642 | 0.019743 |
| tail.test | RUN | 1.222199 | 4.214144 | 4.438305 | 0.003731 | 0.004371 | 0.004229 |
| tail_mean.test | RUN | 1.682590 | 4.841619 | 6.661080 | 0.027344 | 0.037284 | 0.028199 |
| tail_quantile.test | RUN | 1.354321 | 4.092750 | 5.146630 | 0.031250 | 0.039553 | 0.028670 |
| variance.test | RUN | 1.350059 | 3.778585 | 5.029185 | 0.003669 | 0.003784 | 0.004228 |
| vector.test | RUN | 1.401893 | 4.587760 | 5.932576 | 0.003125 | 0.003937 | 0.003769 |
| weighted_covariance.test | RUN | 1.920817 | 6.825608 | 9.128147 | 0.003814 | 0.004093 | 0.003947 |
| weighted_extended_p_square.test | RUN | 1.303006 | 4.056102 | 4.697699 | 0.030322 | 0.032553 | 0.026866 |
| weighted_kurtosis.test | RUN | 1.519836 | 4.144306 | 5.908699 | 0.005031 | 0.006693 | 0.005167 |
| weighted_mean.test | RUN | 1.293440 | 3.691835 | 5.001376 | 0.003650 | 0.003538 | 0.003896 |
| weighted_median.test | RUN | 1.599893 | 5.094350 | 6.616947 | 1.305160 | 1.392674 | 1.289547 |
| weighted_moment.test | RUN | 1.036734 | 2.704179 | 3.780968 | 0.003827 | 0.004089 | 0.003856 |
| weighted_p_square_cumul_dist.test | RUN | 1.277171 | 4.122772 | 4.290605 | 0.163541 | 0.167430 | 0.137074 |
| weighted_p_square_quantile.test | RUN | 1.211408 | 4.074775 | 4.402496 | 0.037584 | 0.040937 | 0.036062 |
| weighted_skewness.test | RUN | 1.276010 | 3.784471 | 5.390845 | 0.004834 | 0.006453 | 0.005098 |
| weighted_sum.test | RUN | 0.858069 | 2.239375 | 3.063722 | 0.003731 | 0.004077 | 0.003790 |
| weighted_sum_kahan.test | RUN | 0.930976 | 2.466870 | 3.318801 | 0.011554 | 0.017642 | 0.011722 |
| weighted_variance.test | RUN | 1.615873 | 4.561913 | 6.323695 | 0.003671 | 0.004461 | 0.004282 |
| valarray.test | RUN | 1.479471 | 4.351568 | 5.896631 | 0.003608 | 0.004004 | 0.003689 |
| tail_variate_means.test | RUN | 1.863530 | 6.722325 | 7.983144 | 0.003822 | 0.003967 | 0.003780 |
| pot_quantile.test | RUN | 2.275672 | 7.421528 | 9.942556 | 0.014136 | 0.015814 | 0.014110 |
| weighted_pot_quantile.test | RUN | 2.303887 | 7.115859 | 9.854848 | 0.033399 | 0.027470 | 0.033639 |
| weighted_tail_mean.test | RUN | 1.968136 | 5.889676 | 8.479580 | 0.026641 | 0.033592 | 0.029739 |
| weighted_tail_quantile.test | RUN | 2.043842 | 5.353341 | 7.594147 | 0.021948 | 0.028283 | 0.023667 |
| weighted_tail_variate_means.test | RUN | 2.158153 | 6.053874 | 8.221708 | 0.002695 | 0.002741 | 0.002568 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.145× | 1.143×, 1.147× | 1.009× |
| clang | 0.949× | 0.948×, 0.950× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52022797653).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.002903s | 0.003044s | 0.002901s | byte equality observed |
| covariance.test | 1 | 0.003094s | 0.003011s | 0.002956s | byte equality observed |
| droppable.test | 1 | 0.003120s | 0.002992s | 0.002931s | byte equality observed |
| error_of.test | 1 | 0.002921s | 0.002821s | 0.002773s | byte equality observed |
| extended_p_square.test | 4 | 0.004786s | 0.004628s | 0.004356s | byte equality observed |
| extended_p_square_quantile.test | 2 | 0.010390s | 0.010035s | 0.009515s | byte equality observed |
| external_accumulator.test | 4 | 0.002762s | 0.002771s | 0.002720s | byte equality observed |
| external_weights.test | 7 | 0.002582s | 0.002533s | 0.002500s | byte equality observed |
| kurtosis.test | 3 | 0.004180s | 0.004662s | 0.004114s | byte equality observed |
| max.test | 6 | 0.002720s | 0.002637s | 0.002601s | byte equality observed |
| mean.test | 4 | 0.002735s | 0.002687s | 0.002692s | byte equality observed |
| median.test | 1 | 0.166022s | 0.170731s | 0.140026s | byte equality observed |
| min.test | 6 | 0.002720s | 0.002602s | 0.002632s | byte equality observed |
| moment.test | 5 | 0.002679s | 0.002604s | 0.002588s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.977672s | 1.181600s | 0.906229s | byte equality observed |
| p_square_quantile.test | 1 | 0.035294s | 0.035188s | 0.030887s | byte equality observed |
| pot_quantile.test | 2 | 0.012618s | 0.013588s | 0.012110s | byte equality observed |
| reference.test | 4 | 0.002713s | 0.002693s | 0.002609s | byte equality observed |
| rolling_count.test | 7 | 0.002631s | 0.002630s | 0.002541s | byte equality observed |
| rolling_mean.test | 7 | 0.002789s | 0.002721s | 0.002640s | byte equality observed |
| rolling_moment.test | 6 | 0.002790s | 0.002706s | 0.002683s | byte equality observed |
| rolling_sum.test | 7 | 0.002739s | 0.002629s | 0.002562s | byte equality observed |
| rolling_variance.test | 6 | 0.002853s | 0.002747s | 0.002709s | byte equality observed |
| skewness.test | 4 | 0.004062s | 0.004726s | 0.003999s | byte equality observed |
| sum.test | 6 | 0.002611s | 0.002546s | 0.002486s | byte equality observed |
| sum_kahan.test | 1 | 0.018374s | 0.029892s | 0.018207s | byte equality observed |
| tail.test | 7 | 0.002606s | 0.002494s | 0.002505s | byte equality observed |
| tail_mean.test | 1 | 0.024826s | 0.032572s | 0.025557s | byte equality observed |
| tail_quantile.test | 1 | 0.029290s | 0.038659s | 0.028582s | byte equality observed |
| tail_variate_means.test | 7 | 0.002523s | 0.002495s | 0.002603s | byte equality observed |
| valarray.test | 7 | 0.002576s | 0.002485s | 0.002534s | byte equality observed |
| variance.test | 7 | 0.002728s | 0.002608s | 0.002643s | byte equality observed |
| vector.test | 7 | 0.002624s | 0.002620s | 0.002505s | byte equality observed |
| weighted_covariance.test | 7 | 0.002556s | 0.002535s | 0.002439s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.027870s | 0.032146s | 0.025045s | byte equality observed |
| weighted_kurtosis.test | 4 | 0.004064s | 0.005227s | 0.003949s | byte equality observed |
| weighted_mean.test | 6 | 0.002523s | 0.002463s | 0.002456s | byte equality observed |
| weighted_median.test | 1 | 1.145822s | 1.264126s | 1.138567s | byte equality observed |
| weighted_moment.test | 7 | 0.002443s | 0.002400s | 0.002375s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.157315s | 0.182669s | 0.136943s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.034808s | 0.039502s | 0.033045s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.030553s | 0.032397s | 0.029434s | byte equality observed |
| weighted_skewness.test | 4 | 0.003926s | 0.005151s | 0.003864s | byte equality observed |
| weighted_sum.test | 8 | 0.002439s | 0.002372s | 0.002325s | byte equality observed |
| weighted_sum_kahan.test | 2 | 0.010175s | 0.016132s | 0.010125s | byte equality observed |
| weighted_tail_mean.test | 1 | 0.023990s | 0.028594s | 0.024211s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.026909s | 0.035558s | 0.027458s | byte equality observed |
| weighted_tail_variate_means.test | 7 | 0.002606s | 0.002428s | 0.002521s | byte equality observed |
| weighted_variance.test | 6 | 0.002798s | 0.002816s | 0.002666s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52022797653).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
