# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.678265 | 1.986510 | 2.292872 | 0.003446 | 0.003574 | 0.003211 |
| covariance.test | RUN | 1.329965 | 5.142709 | 6.134933 | 0.003489 | 0.003520 | 0.003444 |
| droppable.test | RUN | 0.865598 | 2.752607 | 3.205010 | 0.003184 | 0.003600 | 0.003095 |
| error_of.test | RUN | 0.946896 | 2.637105 | 3.575625 | 0.003122 | 0.003262 | 0.002977 |
| extended_p_square.test | RUN | 1.005270 | 3.366055 | 3.604242 | 0.004755 | 0.005123 | 0.004754 |
| extended_p_square_quantile.test | RUN | 1.244014 | 5.172627 | 5.187225 | 0.009396 | 0.009442 | 0.007986 |
| external_accumulator.test | RUN | 0.853467 | 2.648771 | 3.144543 | 0.003076 | 0.003428 | 0.003598 |
| external_weights.test | RUN | 0.713922 | 2.040787 | 2.498267 | 0.002881 | 0.002988 | 0.003088 |
| kurtosis.test | RUN | 1.133240 | 3.280206 | 4.168105 | 0.004228 | 0.005248 | 0.004381 |
| max.test | RUN | 0.712898 | 1.994178 | 2.363138 | 0.003383 | 0.002836 | 0.003517 |
| mean.test | RUN | 0.914425 | 2.689691 | 3.429910 | 0.003400 | 0.003272 | 0.003302 |
| median.test | RUN | 1.275540 | 5.324057 | 5.150621 | 0.130408 | 0.135383 | 0.110281 |
| min.test | RUN | 0.711345 | 1.988322 | 2.325156 | 0.003208 | 0.003469 | 0.003348 |
| moment.test | RUN | 0.815273 | 2.169741 | 2.787429 | 0.003355 | 0.003457 | 0.003114 |
| p_square_cumul_dist.test | RUN | 1.049555 | 3.788680 | 3.887986 | 0.906247 | 1.039271 | 0.806012 |
| p_square_quantile.test | RUN | 0.921306 | 3.396171 | 3.251544 | 0.026894 | 0.029371 | 0.024586 |
| reference.test | RUN | 0.782272 | 2.131753 | 2.764045 | 0.003269 | 0.003171 | 0.003005 |
| rolling_count.test | RUN | 0.816492 | 2.427887 | 2.677070 | 0.003011 | 0.003505 | 0.003007 |
| rolling_sum.test | RUN | 0.818711 | 2.397168 | 2.855649 | 0.003503 | 0.003470 | 0.003324 |
| rolling_mean.test | RUN | 1.086477 | 4.441494 | 4.618996 | 0.003201 | 0.003607 | 0.003490 |
| rolling_variance.test | RUN | 1.244318 | 5.113611 | 5.259317 | 0.003454 | 0.003389 | 0.003483 |
| rolling_moment.test | RUN | 0.970567 | 3.008858 | 3.503593 | 0.003478 | 0.003376 | 0.003603 |
| skewness.test | RUN | 1.091170 | 3.111369 | 3.907329 | 0.004300 | 0.004605 | 0.004506 |
| sum.test | RUN | 0.762517 | 2.106508 | 2.569187 | 0.003268 | 0.003394 | 0.003166 |
| sum_kahan.test | RUN | 0.804264 | 2.283065 | 2.727975 | 0.017138 | 0.027973 | 0.016862 |
| tail.test | RUN | 0.873034 | 3.133242 | 3.073270 | 0.003203 | 0.003469 | 0.003238 |
| tail_mean.test | RUN | 1.203287 | 3.692020 | 4.480051 | 0.020347 | 0.028820 | 0.022601 |
| tail_quantile.test | RUN | 0.970962 | 3.005695 | 3.443862 | 0.023158 | 0.029554 | 0.023877 |
| variance.test | RUN | 0.919307 | 2.694929 | 3.363804 | 0.003155 | 0.003580 | 0.002806 |
| vector.test | RUN | 1.018917 | 3.310742 | 4.035424 | 0.003189 | 0.003299 | 0.003032 |
| weighted_covariance.test | RUN | 1.393279 | 5.005299 | 6.219878 | 0.003156 | 0.003177 | 0.002711 |
| weighted_extended_p_square.test | RUN | 0.964118 | 2.992965 | 3.188273 | 0.021945 | 0.025201 | 0.020447 |
| weighted_kurtosis.test | RUN | 1.101833 | 3.004643 | 3.999849 | 0.003749 | 0.005550 | 0.004071 |
| weighted_mean.test | RUN | 0.916432 | 2.681159 | 3.431974 | 0.003009 | 0.003292 | 0.002950 |
| weighted_median.test | RUN | 1.203156 | 3.599286 | 4.274842 | 1.086945 | 1.195171 | 1.103814 |
| weighted_moment.test | RUN | 0.758392 | 1.990907 | 2.515354 | 0.002716 | 0.003294 | 0.003138 |
| weighted_p_square_cumul_dist.test | RUN | 0.930775 | 3.067259 | 3.134372 | 0.120243 | 0.181254 | 0.109647 |
| weighted_p_square_quantile.test | RUN | 0.902320 | 3.113048 | 2.896062 | 0.025166 | 0.030438 | 0.025725 |
| weighted_skewness.test | RUN | 0.936684 | 2.922690 | 3.422791 | 0.003932 | 0.005387 | 0.003992 |
| weighted_sum.test | RUN | 0.631686 | 1.658019 | 2.018294 | 0.002655 | 0.003257 | 0.002667 |
| weighted_sum_kahan.test | RUN | 0.668613 | 1.798104 | 2.200120 | 0.009902 | 0.015395 | 0.009901 |
| weighted_variance.test | RUN | 1.132567 | 3.378828 | 4.296489 | 0.003359 | 0.003731 | 0.003300 |
| valarray.test | RUN | 1.018696 | 3.161269 | 4.033701 | 0.003046 | 0.003216 | 0.003147 |
| tail_variate_means.test | RUN | 1.350991 | 5.049007 | 5.529571 | 0.003186 | 0.003406 | 0.003185 |
| pot_quantile.test | RUN | 1.645894 | 5.543354 | 6.704827 | 0.010731 | 0.013040 | 0.010958 |
| weighted_pot_quantile.test | RUN | 1.707962 | 5.399244 | 6.797113 | 0.025376 | 0.030335 | 0.025558 |
| weighted_tail_mean.test | RUN | 1.413324 | 4.342081 | 5.712575 | 0.021279 | 0.027853 | 0.022512 |
| weighted_tail_quantile.test | RUN | 1.476475 | 3.841101 | 5.099562 | 0.019000 | 0.022457 | 0.019628 |
| weighted_tail_variate_means.test | RUN | 1.575276 | 4.808476 | 5.815539 | 0.002488 | 0.002448 | 0.002318 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.178× | 1.180×, 1.176× | 1.014× |
| clang | 0.971× | 0.969×, 0.973× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52804612523).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.002677s | 0.002648s | 0.002606s | byte equality observed |
| covariance.test | 1 | 0.002700s | 0.002580s | 0.002546s | byte equality observed |
| droppable.test | 1 | 0.002689s | 0.002507s | 0.002576s | byte equality observed |
| error_of.test | 1 | 0.002562s | 0.002447s | 0.002416s | byte equality observed |
| extended_p_square.test | 4 | 0.003574s | 0.003633s | 0.003481s | byte equality observed |
| extended_p_square_quantile.test | 2 | 0.007501s | 0.007806s | 0.006654s | byte equality observed |
| external_accumulator.test | 5 | 0.002220s | 0.002168s | 0.002179s | byte equality observed |
| external_weights.test | 5 | 0.002069s | 0.002012s | 0.001975s | byte equality observed |
| kurtosis.test | 3 | 0.003228s | 0.003813s | 0.003043s | byte equality observed |
| max.test | 8 | 0.002145s | 0.002094s | 0.002092s | byte equality observed |
| mean.test | 8 | 0.002165s | 0.002124s | 0.002132s | byte equality observed |
| median.test | 1 | 0.124192s | 0.135609s | 0.113662s | byte equality observed |
| min.test | 5 | 0.002150s | 0.002133s | 0.002094s | byte equality observed |
| moment.test | 8 | 0.002133s | 0.002061s | 0.002065s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.819713s | 1.019610s | 0.757983s | byte equality observed |
| p_square_quantile.test | 1 | 0.026545s | 0.028256s | 0.023757s | byte equality observed |
| pot_quantile.test | 2 | 0.009848s | 0.011307s | 0.009444s | byte equality observed |
| reference.test | 8 | 0.002164s | 0.002112s | 0.002114s | byte equality observed |
| rolling_count.test | 9 | 0.002148s | 0.002065s | 0.002110s | byte equality observed |
| rolling_mean.test | 8 | 0.002234s | 0.002159s | 0.002171s | byte equality observed |
| rolling_moment.test | 8 | 0.002256s | 0.002192s | 0.002177s | byte equality observed |
| rolling_sum.test | 9 | 0.002151s | 0.002068s | 0.002112s | byte equality observed |
| rolling_variance.test | 7 | 0.002239s | 0.002143s | 0.002190s | byte equality observed |
| skewness.test | 4 | 0.003151s | 0.003739s | 0.003082s | byte equality observed |
| sum.test | 7 | 0.002129s | 0.002032s | 0.002074s | byte equality observed |
| sum_kahan.test | 1 | 0.015668s | 0.026387s | 0.015692s | byte equality observed |
| tail.test | 6 | 0.002108s | 0.002036s | 0.002060s | byte equality observed |
| tail_mean.test | 1 | 0.020260s | 0.022675s | 0.020483s | byte equality observed |
| tail_quantile.test | 1 | 0.022519s | 0.025909s | 0.022337s | byte equality observed |
| tail_variate_means.test | 6 | 0.002077s | 0.001956s | 0.002107s | byte equality observed |
| valarray.test | 8 | 0.002026s | 0.001962s | 0.001997s | byte equality observed |
| variance.test | 7 | 0.002151s | 0.002084s | 0.002097s | byte equality observed |
| vector.test | 8 | 0.002027s | 0.001987s | 0.001968s | byte equality observed |
| weighted_covariance.test | 8 | 0.002008s | 0.001971s | 0.001961s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.021324s | 0.022994s | 0.019480s | byte equality observed |
| weighted_kurtosis.test | 4 | 0.003149s | 0.004309s | 0.003026s | byte equality observed |
| weighted_mean.test | 8 | 0.002015s | 0.001972s | 0.001954s | byte equality observed |
| weighted_median.test | 1 | 0.987162s | 1.129060s | 1.010810s | byte equality observed |
| weighted_moment.test | 7 | 0.001987s | 0.001948s | 0.001927s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.127287s | 0.139421s | 0.113214s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.026691s | 0.033687s | 0.025816s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.024758s | 0.027002s | 0.023893s | byte equality observed |
| weighted_skewness.test | 5 | 0.003174s | 0.004253s | 0.003145s | byte equality observed |
| weighted_sum.test | 9 | 0.001998s | 0.001931s | 0.001913s | byte equality observed |
| weighted_sum_kahan.test | 2 | 0.008762s | 0.013942s | 0.008810s | byte equality observed |
| weighted_tail_mean.test | 1 | 0.019689s | 0.024569s | 0.021166s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.021684s | 0.027438s | 0.023136s | byte equality observed |
| weighted_tail_variate_means.test | 9 | 0.002046s | 0.001974s | 0.002030s | byte equality observed |
| weighted_variance.test | 7 | 0.002217s | 0.002349s | 0.002183s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52804612523).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
