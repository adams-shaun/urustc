# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.923835 | 2.576999 | 2.801484 | 0.004880 | 0.004251 | 0.003832 |
| covariance.test | RUN | 1.937255 | 6.708530 | 7.506418 | 0.004855 | 0.004052 | 0.004514 |
| droppable.test | RUN | 1.196639 | 3.490253 | 4.074360 | 0.004790 | 0.004407 | 0.004657 |
| error_of.test | RUN | 1.307020 | 3.384086 | 4.309725 | 0.004336 | 0.004170 | 0.003696 |
| extended_p_square.test | RUN | 1.421290 | 4.292671 | 4.264027 | 0.006154 | 0.006249 | 0.006268 |
| extended_p_square_quantile.test | RUN | 1.827670 | 6.804956 | 6.206386 | 0.012018 | 0.011050 | 0.009553 |
| external_accumulator.test | RUN | 1.191896 | 3.328888 | 3.768188 | 0.004742 | 0.004063 | 0.004248 |
| external_weights.test | RUN | 1.064466 | 2.524284 | 2.952095 | 0.004124 | 0.003954 | 0.003826 |
| kurtosis.test | RUN | 1.638975 | 4.176115 | 5.078653 | 0.005594 | 0.006304 | 0.005511 |
| max.test | RUN | 0.997057 | 2.493510 | 2.734031 | 0.003953 | 0.004435 | 0.004503 |
| mean.test | RUN | 1.307100 | 3.466730 | 4.163123 | 0.004196 | 0.004600 | 0.004465 |
| median.test | RUN | 1.793538 | 6.970113 | 6.229620 | 0.166874 | 0.155373 | 0.146011 |
| min.test | RUN | 0.984854 | 2.559306 | 2.762115 | 0.004227 | 0.004415 | 0.004471 |
| moment.test | RUN | 1.119008 | 2.801400 | 3.328579 | 0.004491 | 0.004170 | 0.004056 |
| p_square_cumul_dist.test | RUN | 1.454261 | 4.824443 | 4.642269 | 1.110412 | 1.243471 | 0.956763 |
| p_square_quantile.test | RUN | 1.253250 | 4.208658 | 3.968682 | 0.031021 | 0.032968 | 0.027851 |
| reference.test | RUN | 1.075319 | 2.832624 | 3.408768 | 0.004534 | 0.004003 | 0.003723 |
| rolling_count.test | RUN | 1.118765 | 3.210580 | 3.362635 | 0.004029 | 0.003992 | 0.003693 |
| rolling_sum.test | RUN | 1.108358 | 3.241171 | 3.275732 | 0.004754 | 0.004260 | 0.004511 |
| rolling_mean.test | RUN | 1.557781 | 5.671459 | 5.756394 | 0.004493 | 0.004988 | 0.004770 |
| rolling_variance.test | RUN | 1.674178 | 6.669670 | 6.608064 | 0.004815 | 0.004211 | 0.004351 |
| rolling_moment.test | RUN | 1.351086 | 3.847199 | 4.307166 | 0.004805 | 0.004456 | 0.004602 |
| skewness.test | RUN | 1.469884 | 4.022357 | 4.809437 | 0.005616 | 0.006499 | 0.005308 |
| sum.test | RUN | 1.005830 | 2.725679 | 3.155864 | 0.004426 | 0.004176 | 0.004666 |
| sum_kahan.test | RUN | 1.086855 | 2.903184 | 3.235270 | 0.021916 | 0.032644 | 0.020407 |
| tail.test | RUN | 1.179844 | 3.995320 | 3.741444 | 0.004352 | 0.004550 | 0.004554 |
| tail_mean.test | RUN | 1.633896 | 4.596742 | 5.684205 | 0.025928 | 0.034496 | 0.026133 |
| tail_quantile.test | RUN | 1.370794 | 3.810504 | 4.281775 | 0.028150 | 0.038523 | 0.028012 |
| variance.test | RUN | 1.295008 | 3.449679 | 4.110671 | 0.004509 | 0.004792 | 0.004324 |
| vector.test | RUN | 1.302510 | 4.248422 | 5.049860 | 0.003836 | 0.004049 | 0.003964 |
| weighted_covariance.test | RUN | 1.855222 | 6.650116 | 7.441858 | 0.004012 | 0.003872 | 0.003934 |
| weighted_extended_p_square.test | RUN | 1.250459 | 3.841537 | 3.860482 | 0.025000 | 0.030703 | 0.026299 |
| weighted_kurtosis.test | RUN | 1.456338 | 3.851978 | 4.775596 | 0.005423 | 0.006555 | 0.005288 |
| weighted_mean.test | RUN | 1.214764 | 3.432141 | 4.072373 | 0.003659 | 0.004204 | 0.003664 |
| weighted_median.test | RUN | 1.603434 | 4.634164 | 5.245550 | 1.322900 | 1.362676 | 1.274655 |
| weighted_moment.test | RUN | 1.029696 | 2.496208 | 3.087714 | 0.004026 | 0.004197 | 0.004136 |
| weighted_p_square_cumul_dist.test | RUN | 1.239949 | 3.929110 | 3.742866 | 0.146210 | 0.157505 | 0.131237 |
| weighted_p_square_quantile.test | RUN | 1.189181 | 3.625244 | 3.148733 | 0.032643 | 0.035719 | 0.029431 |
| weighted_skewness.test | RUN | 1.312628 | 3.574485 | 4.497348 | 0.005052 | 0.007208 | 0.005370 |
| weighted_sum.test | RUN | 0.860072 | 2.225901 | 2.463965 | 0.003649 | 0.004163 | 0.003976 |
| weighted_sum_kahan.test | RUN | 0.919040 | 2.359667 | 2.640947 | 0.011787 | 0.019032 | 0.011808 |
| weighted_variance.test | RUN | 1.510302 | 4.108618 | 5.252599 | 0.004301 | 0.004612 | 0.004733 |
| valarray.test | RUN | 1.413352 | 3.910983 | 4.907788 | 0.004469 | 0.004234 | 0.004122 |
| tail_variate_means.test | RUN | 1.814379 | 6.514557 | 6.715008 | 0.004340 | 0.003872 | 0.003626 |
| pot_quantile.test | RUN | 2.238820 | 7.313354 | 8.026248 | 0.013122 | 0.015735 | 0.012727 |
| weighted_pot_quantile.test | RUN | 2.172484 | 6.979662 | 8.169169 | 0.032919 | 0.026547 | 0.030444 |
| weighted_tail_mean.test | RUN | 1.964613 | 5.734275 | 7.010843 | 0.026614 | 0.031755 | 0.023358 |
| weighted_tail_quantile.test | RUN | 1.960344 | 4.936726 | 6.334423 | 0.024953 | 0.026399 | 0.025897 |
| weighted_tail_variate_means.test | RUN | 2.116802 | 6.090724 | 7.721842 | 0.003241 | 0.002766 | 0.003210 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.158× | 1.172×, 1.145× | 0.974× |
| clang | 0.964× | 0.960×, 0.967× | 1.010× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52801906385).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.003261s | 0.002873s | 0.003083s | byte equality observed |
| covariance.test | 1 | 0.003245s | 0.002906s | 0.003398s | byte equality observed |
| droppable.test | 1 | 0.003214s | 0.002928s | 0.003122s | byte equality observed |
| error_of.test | 4 | 0.002561s | 0.002449s | 0.002685s | byte equality observed |
| extended_p_square.test | 4 | 0.004206s | 0.004429s | 0.004228s | byte equality observed |
| extended_p_square_quantile.test | 2 | 0.009020s | 0.009438s | 0.008299s | byte equality observed |
| external_accumulator.test | 5 | 0.002605s | 0.002606s | 0.002593s | byte equality observed |
| external_weights.test | 5 | 0.002398s | 0.002478s | 0.002474s | byte equality observed |
| kurtosis.test | 3 | 0.003790s | 0.004567s | 0.003858s | byte equality observed |
| max.test | 3 | 0.002593s | 0.002533s | 0.002675s | byte equality observed |
| mean.test | 4 | 0.002595s | 0.002639s | 0.002680s | byte equality observed |
| median.test | 1 | 0.147321s | 0.163725s | 0.128677s | byte equality observed |
| min.test | 7 | 0.002541s | 0.002456s | 0.002557s | byte equality observed |
| moment.test | 6 | 0.002533s | 0.002571s | 0.002563s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.939477s | 1.124823s | 0.854609s | byte equality observed |
| p_square_quantile.test | 1 | 0.030725s | 0.033294s | 0.028044s | byte equality observed |
| pot_quantile.test | 2 | 0.011461s | 0.013996s | 0.011296s | byte equality observed |
| reference.test | 6 | 0.002560s | 0.002637s | 0.002494s | byte equality observed |
| rolling_count.test | 6 | 0.002521s | 0.002569s | 0.002425s | byte equality observed |
| rolling_mean.test | 7 | 0.002632s | 0.002687s | 0.002532s | byte equality observed |
| rolling_moment.test | 7 | 0.002636s | 0.002568s | 0.002528s | byte equality observed |
| rolling_sum.test | 7 | 0.002528s | 0.002496s | 0.002443s | byte equality observed |
| rolling_variance.test | 6 | 0.002638s | 0.002609s | 0.002580s | byte equality observed |
| skewness.test | 5 | 0.003617s | 0.004518s | 0.003614s | byte equality observed |
| sum.test | 6 | 0.002471s | 0.002465s | 0.002406s | byte equality observed |
| sum_kahan.test | 1 | 0.017938s | 0.030746s | 0.018232s | byte equality observed |
| tail.test | 4 | 0.002547s | 0.002336s | 0.002382s | byte equality observed |
| tail_mean.test | 1 | 0.023598s | 0.026056s | 0.025578s | byte equality observed |
| tail_quantile.test | 1 | 0.026967s | 0.031511s | 0.027870s | byte equality observed |
| tail_variate_means.test | 4 | 0.002464s | 0.002256s | 0.002357s | byte equality observed |
| valarray.test | 6 | 0.002394s | 0.002347s | 0.002330s | byte equality observed |
| variance.test | 6 | 0.002530s | 0.002470s | 0.002477s | byte equality observed |
| vector.test | 8 | 0.002351s | 0.002384s | 0.002311s | byte equality observed |
| weighted_covariance.test | 6 | 0.002361s | 0.002377s | 0.002312s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.025270s | 0.027433s | 0.022794s | byte equality observed |
| weighted_kurtosis.test | 3 | 0.003531s | 0.005062s | 0.003610s | byte equality observed |
| weighted_mean.test | 8 | 0.002323s | 0.002366s | 0.002265s | byte equality observed |
| weighted_median.test | 1 | 1.135478s | 1.284396s | 1.150550s | byte equality observed |
| weighted_moment.test | 4 | 0.002342s | 0.002321s | 0.002306s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.144193s | 0.201826s | 0.135670s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.030527s | 0.038680s | 0.029611s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.028547s | 0.032063s | 0.026895s | byte equality observed |
| weighted_skewness.test | 4 | 0.003748s | 0.004879s | 0.003615s | byte equality observed |
| weighted_sum.test | 7 | 0.002324s | 0.002233s | 0.002223s | byte equality observed |
| weighted_sum_kahan.test | 2 | 0.010424s | 0.016239s | 0.009989s | byte equality observed |
| weighted_tail_mean.test | 1 | 0.023580s | 0.026235s | 0.023287s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.026034s | 0.029767s | 0.025170s | byte equality observed |
| weighted_tail_variate_means.test | 7 | 0.002435s | 0.002320s | 0.002277s | byte equality observed |
| weighted_variance.test | 6 | 0.002678s | 0.002709s | 0.002522s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52801906385).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
