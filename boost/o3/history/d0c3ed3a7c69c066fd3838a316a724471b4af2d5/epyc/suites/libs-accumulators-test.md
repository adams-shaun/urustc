# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.556525 | 1.589151 | 1.560469 | 0.003229 | 0.003173 | 0.002671 |
| covariance.test | RUN | 1.096165 | 4.582693 | 4.073179 | 0.003425 | 0.003233 | 0.002758 |
| droppable.test | RUN | 0.699075 | 2.350359 | 2.208362 | 0.003317 | 0.003099 | 0.002443 |
| error_of.test | RUN | 0.774716 | 2.358392 | 2.288517 | 0.002890 | 0.003151 | 0.002562 |
| extended_p_square.test | RUN | 0.833955 | 2.824175 | 2.337459 | 0.004755 | 0.004778 | 0.003851 |
| extended_p_square_quantile.test | RUN | 1.075380 | 4.749870 | 3.459181 | 0.007323 | 0.007909 | 0.006141 |
| external_accumulator.test | RUN | 0.726426 | 2.281056 | 2.061046 | 0.003070 | 0.003355 | 0.002811 |
| external_weights.test | RUN | 0.602611 | 1.676439 | 1.707588 | 0.003320 | 0.002702 | 0.002525 |
| kurtosis.test | RUN | 0.946383 | 2.915891 | 2.814610 | 0.004188 | 0.004685 | 0.003580 |
| max.test | RUN | 0.594014 | 1.786330 | 1.548174 | 0.002825 | 0.002930 | 0.002883 |
| mean.test | RUN | 0.767915 | 2.407665 | 2.323538 | 0.003204 | 0.003291 | 0.002557 |
| median.test | RUN | 1.028155 | 4.804514 | 3.528973 | 0.092767 | 0.102187 | 0.086346 |
| min.test | RUN | 0.565481 | 1.668171 | 1.584979 | 0.003195 | 0.003216 | 0.002814 |
| moment.test | RUN | 0.641095 | 1.952105 | 1.818771 | 0.003386 | 0.003367 | 0.002660 |
| p_square_cumul_dist.test | RUN | 0.851452 | 3.208805 | 2.581817 | 0.725071 | 0.769167 | 0.630121 |
| p_square_quantile.test | RUN | 0.754049 | 2.879985 | 2.233869 | 0.021231 | 0.021986 | 0.019320 |
| reference.test | RUN | 0.640241 | 1.901278 | 1.871735 | 0.003160 | 0.003363 | 0.002759 |
| rolling_count.test | RUN | 0.657572 | 2.088464 | 1.943131 | 0.003111 | 0.003097 | 0.002897 |
| rolling_sum.test | RUN | 0.661063 | 2.156388 | 1.840013 | 0.003261 | 0.003321 | 0.002738 |
| rolling_mean.test | RUN | 0.911688 | 3.928205 | 3.137389 | 0.003054 | 0.003109 | 0.002994 |
| rolling_variance.test | RUN | 0.995732 | 4.555908 | 3.620804 | 0.003429 | 0.003023 | 0.002651 |
| rolling_moment.test | RUN | 0.821524 | 2.680666 | 2.322907 | 0.003165 | 0.003278 | 0.003089 |
| skewness.test | RUN | 0.846487 | 2.727070 | 2.644212 | 0.003782 | 0.004879 | 0.003462 |
| sum.test | RUN | 0.602447 | 1.909255 | 1.691285 | 0.003463 | 0.003529 | 0.002794 |
| sum_kahan.test | RUN | 0.681955 | 2.022023 | 1.785626 | 0.012727 | 0.021793 | 0.010978 |
| tail.test | RUN | 0.728031 | 2.859008 | 2.087041 | 0.002763 | 0.003512 | 0.002712 |
| tail_mean.test | RUN | 0.986525 | 3.277434 | 2.990040 | 0.017762 | 0.021739 | 0.017571 |
| tail_quantile.test | RUN | 0.808671 | 2.482669 | 2.331257 | 0.019644 | 0.023271 | 0.018714 |
| variance.test | RUN | 0.766118 | 2.241123 | 2.280016 | 0.003373 | 0.003316 | 0.002790 |
| vector.test | RUN | 0.832722 | 2.746809 | 2.771373 | 0.002910 | 0.002959 | 0.002688 |
| weighted_covariance.test | RUN | 1.107506 | 4.225268 | 4.244136 | 0.002643 | 0.003092 | 0.002495 |
| weighted_extended_p_square.test | RUN | 0.760188 | 2.515917 | 2.106044 | 0.016331 | 0.019974 | 0.015186 |
| weighted_kurtosis.test | RUN | 0.858252 | 2.482083 | 2.590525 | 0.003787 | 0.005310 | 0.003594 |
| weighted_mean.test | RUN | 0.712305 | 2.289854 | 2.266353 | 0.002861 | 0.003195 | 0.002745 |
| weighted_median.test | RUN | 0.937736 | 3.141434 | 2.977795 | 0.881917 | 0.975994 | 0.855442 |
| weighted_moment.test | RUN | 0.592742 | 1.799291 | 1.733215 | 0.002522 | 0.003342 | 0.002590 |
| weighted_p_square_cumul_dist.test | RUN | 0.733108 | 2.694140 | 1.956762 | 0.091156 | 0.129892 | 0.084376 |
| weighted_p_square_quantile.test | RUN | 0.681577 | 2.515505 | 1.916335 | 0.021049 | 0.025596 | 0.019557 |
| weighted_skewness.test | RUN | 0.814164 | 2.385221 | 2.538334 | 0.003465 | 0.004925 | 0.003301 |
| weighted_sum.test | RUN | 0.469726 | 1.393011 | 1.403002 | 0.002586 | 0.003221 | 0.002468 |
| weighted_sum_kahan.test | RUN | 0.543903 | 1.526716 | 1.478877 | 0.007486 | 0.012110 | 0.006342 |
| weighted_variance.test | RUN | 0.888348 | 2.704077 | 2.852221 | 0.003127 | 0.003467 | 0.002772 |
| valarray.test | RUN | 0.851109 | 2.662957 | 2.618633 | 0.003206 | 0.003111 | 0.002688 |
| tail_variate_means.test | RUN | 1.090731 | 4.226302 | 3.693471 | 0.003020 | 0.003056 | 0.002726 |
| pot_quantile.test | RUN | 1.307437 | 4.562899 | 4.365683 | 0.009458 | 0.011198 | 0.008414 |
| weighted_pot_quantile.test | RUN | 1.321146 | 4.523885 | 4.473946 | 0.020417 | 0.025131 | 0.019989 |
| weighted_tail_mean.test | RUN | 1.183815 | 3.482705 | 3.728897 | 0.021142 | 0.043540 | 0.014995 |
| weighted_tail_quantile.test | RUN | 1.174191 | 3.301413 | 3.332124 | 0.016291 | 0.017355 | 0.015071 |
| weighted_tail_variate_means.test | RUN | 1.342303 | 3.848617 | 3.849199 | 0.002308 | 0.002303 | 0.001962 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.109× | 1.119×, 1.099× | 0.994× |
| clang | 0.948× | 0.947×, 0.950× | 0.998× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52429661755).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.002355s | 0.002410s | 0.002439s | byte equality observed |
| covariance.test | 1 | 0.002430s | 0.002286s | 0.002475s | byte equality observed |
| droppable.test | 1 | 0.002452s | 0.002397s | 0.002482s | byte equality observed |
| error_of.test | 5 | 0.001909s | 0.001895s | 0.001930s | byte equality observed |
| extended_p_square.test | 5 | 0.002973s | 0.003133s | 0.003007s | byte equality observed |
| extended_p_square_quantile.test | 3 | 0.005541s | 0.006134s | 0.005245s | byte equality observed |
| external_accumulator.test | 8 | 0.001929s | 0.001905s | 0.001917s | byte equality observed |
| external_weights.test | 6 | 0.001809s | 0.001773s | 0.001773s | byte equality observed |
| kurtosis.test | 5 | 0.002596s | 0.003298s | 0.002596s | byte equality observed |
| max.test | 6 | 0.001884s | 0.001870s | 0.001855s | byte equality observed |
| mean.test | 8 | 0.001864s | 0.001870s | 0.001854s | byte equality observed |
| median.test | 1 | 0.090007s | 0.104175s | 0.088528s | byte equality observed |
| min.test | 7 | 0.001875s | 0.001859s | 0.001845s | byte equality observed |
| moment.test | 7 | 0.001886s | 0.001820s | 0.001870s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.654494s | 0.717203s | 0.593725s | byte equality observed |
| p_square_quantile.test | 1 | 0.020332s | 0.019551s | 0.019353s | byte equality observed |
| pot_quantile.test | 2 | 0.008174s | 0.009407s | 0.008059s | byte equality observed |
| reference.test | 8 | 0.001953s | 0.001885s | 0.001897s | byte equality observed |
| rolling_count.test | 8 | 0.001972s | 0.001835s | 0.001886s | byte equality observed |
| rolling_mean.test | 8 | 0.002022s | 0.001929s | 0.001903s | byte equality observed |
| rolling_moment.test | 7 | 0.002029s | 0.001975s | 0.001968s | byte equality observed |
| rolling_sum.test | 7 | 0.001908s | 0.001814s | 0.001827s | byte equality observed |
| rolling_variance.test | 4 | 0.001991s | 0.001935s | 0.001957s | byte equality observed |
| skewness.test | 6 | 0.002574s | 0.003247s | 0.002679s | byte equality observed |
| sum.test | 9 | 0.001902s | 0.001847s | 0.001886s | byte equality observed |
| sum_kahan.test | 1 | 0.011075s | 0.019721s | 0.009874s | byte equality observed |
| tail.test | 7 | 0.001932s | 0.001803s | 0.001906s | byte equality observed |
| tail_mean.test | 2 | 0.016947s | 0.018156s | 0.017711s | byte equality observed |
| tail_quantile.test | 1 | 0.020029s | 0.022813s | 0.019489s | byte equality observed |
| tail_variate_means.test | 8 | 0.001866s | 0.001762s | 0.001819s | byte equality observed |
| valarray.test | 8 | 0.001842s | 0.001747s | 0.001806s | byte equality observed |
| variance.test | 8 | 0.001890s | 0.001830s | 0.001860s | byte equality observed |
| vector.test | 7 | 0.001788s | 0.001724s | 0.001764s | byte equality observed |
| weighted_covariance.test | 7 | 0.001822s | 0.001756s | 0.001791s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.015549s | 0.018726s | 0.015161s | byte equality observed |
| weighted_kurtosis.test | 5 | 0.002568s | 0.003687s | 0.002468s | byte equality observed |
| weighted_mean.test | 9 | 0.001787s | 0.001713s | 0.001751s | byte equality observed |
| weighted_median.test | 1 | 0.815378s | 0.872576s | 0.808423s | byte equality observed |
| weighted_moment.test | 6 | 0.001765s | 0.001699s | 0.001750s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.092146s | 0.115846s | 0.091891s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.020798s | 0.025100s | 0.019829s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.020499s | 0.021926s | 0.019699s | byte equality observed |
| weighted_skewness.test | 5 | 0.002679s | 0.003784s | 0.002548s | byte equality observed |
| weighted_sum.test | 8 | 0.001810s | 0.001757s | 0.001739s | byte equality observed |
| weighted_sum_kahan.test | 2 | 0.006389s | 0.010696s | 0.005735s | byte equality observed |
| weighted_tail_mean.test | 1 | 0.017359s | 0.018788s | 0.017980s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.018576s | 0.021384s | 0.018376s | byte equality observed |
| weighted_tail_variate_means.test | 4 | 0.001892s | 0.001839s | 0.001840s | byte equality observed |
| weighted_variance.test | 8 | 0.001863s | 0.002045s | 0.001908s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52429661755).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
