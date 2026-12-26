# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.577908 | 1.766095 | 1.883088 | 0.002300 | 0.002534 | 0.002307 |
| covariance.test | RUN | 1.136410 | 4.582969 | 5.039755 | 0.002318 | 0.002425 | 0.002357 |
| droppable.test | RUN | 0.709121 | 2.382932 | 2.546076 | 0.002529 | 0.002439 | 0.002185 |
| error_of.test | RUN | 0.786344 | 2.331180 | 2.790732 | 0.002154 | 0.002060 | 0.002449 |
| extended_p_square.test | RUN | 0.832637 | 2.983327 | 2.928017 | 0.003830 | 0.003918 | 0.003654 |
| extended_p_square_quantile.test | RUN | 1.076283 | 4.705233 | 4.163133 | 0.007039 | 0.007892 | 0.006356 |
| external_accumulator.test | RUN | 0.694623 | 2.288082 | 2.538515 | 0.002480 | 0.002405 | 0.002157 |
| external_weights.test | RUN | 0.608152 | 1.701717 | 2.023692 | 0.002270 | 0.002259 | 0.002098 |
| kurtosis.test | RUN | 0.935509 | 2.859196 | 3.420202 | 0.003030 | 0.003738 | 0.003061 |
| max.test | RUN | 0.579888 | 1.741056 | 1.863789 | 0.002374 | 0.002202 | 0.002205 |
| mean.test | RUN | 0.771239 | 2.418878 | 2.813141 | 0.002258 | 0.002437 | 0.002211 |
| median.test | RUN | 1.088890 | 4.933037 | 4.285712 | 0.112662 | 0.117674 | 0.098541 |
| min.test | RUN | 0.591701 | 1.704111 | 1.851325 | 0.001948 | 0.002432 | 0.002104 |
| moment.test | RUN | 0.661132 | 1.958666 | 2.242171 | 0.002258 | 0.002262 | 0.002389 |
| p_square_cumul_dist.test | RUN | 0.884801 | 3.434454 | 3.247669 | 0.800404 | 0.902027 | 0.700709 |
| p_square_quantile.test | RUN | 0.776277 | 3.019023 | 2.673884 | 0.023656 | 0.024528 | 0.021026 |
| reference.test | RUN | 0.649899 | 1.920268 | 2.109295 | 0.002202 | 0.002388 | 0.002020 |
| rolling_count.test | RUN | 0.667552 | 2.199356 | 2.384319 | 0.002110 | 0.002450 | 0.002216 |
| rolling_sum.test | RUN | 0.676809 | 2.069940 | 2.368420 | 0.002298 | 0.002384 | 0.002307 |
| rolling_mean.test | RUN | 0.895025 | 3.997165 | 3.803827 | 0.002534 | 0.002575 | 0.002426 |
| rolling_variance.test | RUN | 1.028967 | 4.607751 | 4.342042 | 0.002259 | 0.002557 | 0.002508 |
| rolling_moment.test | RUN | 0.838057 | 2.704500 | 2.899404 | 0.002624 | 0.002417 | 0.002395 |
| skewness.test | RUN | 0.893552 | 2.715646 | 3.163199 | 0.003105 | 0.004032 | 0.003090 |
| sum.test | RUN | 0.604210 | 1.888165 | 2.095992 | 0.002085 | 0.002336 | 0.002164 |
| sum_kahan.test | RUN | 0.664863 | 1.984638 | 2.151319 | 0.011422 | 0.019388 | 0.011230 |
| tail.test | RUN | 0.718977 | 2.785587 | 2.481786 | 0.002345 | 0.002417 | 0.002083 |
| tail_mean.test | RUN | 0.990894 | 3.256706 | 3.628041 | 0.019358 | 0.020668 | 0.019548 |
| tail_quantile.test | RUN | 0.823876 | 2.663916 | 2.803908 | 0.021777 | 0.026569 | 0.021707 |
| variance.test | RUN | 0.766461 | 2.400565 | 2.735046 | 0.002259 | 0.002356 | 0.002336 |
| vector.test | RUN | 0.854145 | 2.926474 | 3.374521 | 0.002123 | 0.002354 | 0.002252 |
| weighted_covariance.test | RUN | 1.169293 | 4.534577 | 4.966794 | 0.002389 | 0.002250 | 0.002183 |
| weighted_extended_p_square.test | RUN | 0.782800 | 2.633861 | 2.552950 | 0.019101 | 0.021553 | 0.015906 |
| weighted_kurtosis.test | RUN | 0.888840 | 2.634597 | 3.175212 | 0.002910 | 0.004456 | 0.003103 |
| weighted_mean.test | RUN | 0.746639 | 2.339015 | 2.735898 | 0.002086 | 0.002373 | 0.002221 |
| weighted_median.test | RUN | 1.005027 | 3.231821 | 3.636823 | 0.994348 | 1.041917 | 0.977119 |
| weighted_moment.test | RUN | 0.616776 | 1.727835 | 2.030583 | 0.002114 | 0.002159 | 0.002206 |
| weighted_p_square_cumul_dist.test | RUN | 0.769751 | 2.716851 | 2.530921 | 0.105246 | 0.117807 | 0.095796 |
| weighted_p_square_quantile.test | RUN | 0.709462 | 2.519525 | 2.144803 | 0.021797 | 0.026421 | 0.021796 |
| weighted_skewness.test | RUN | 0.762370 | 2.542933 | 3.045764 | 0.002590 | 0.004428 | 0.003069 |
| weighted_sum.test | RUN | 0.515488 | 1.467523 | 1.643314 | 0.002093 | 0.002314 | 0.001982 |
| weighted_sum_kahan.test | RUN | 0.559667 | 1.559153 | 1.726663 | 0.006657 | 0.010704 | 0.006605 |
| weighted_variance.test | RUN | 0.943470 | 2.917987 | 3.455031 | 0.002289 | 0.002679 | 0.002229 |
| valarray.test | RUN | 0.830497 | 2.746558 | 3.245327 | 0.002307 | 0.002345 | 0.002166 |
| tail_variate_means.test | RUN | 1.138896 | 4.429945 | 4.477294 | 0.002059 | 0.002144 | 0.002046 |
| pot_quantile.test | RUN | 1.356303 | 4.911574 | 5.373555 | 0.008851 | 0.010571 | 0.008723 |
| weighted_pot_quantile.test | RUN | 1.383252 | 4.828532 | 5.330673 | 0.023174 | 0.026671 | 0.022618 |
| weighted_tail_mean.test | RUN | 1.199294 | 3.821922 | 4.447829 | 0.019359 | 0.021739 | 0.019503 |
| weighted_tail_quantile.test | RUN | 1.177087 | 3.433037 | 4.082916 | 0.015441 | 0.018086 | 0.015445 |
| weighted_tail_variate_means.test | RUN | 1.287332 | 3.984094 | 4.632359 | 0.001736 | 0.001512 | 0.001462 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.124× | 1.114×, 1.134× | 0.995× |
| clang | 0.962× | 0.958×, 0.967× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52015012447).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.001894s | 0.001779s | 0.001919s | byte equality observed |
| covariance.test | 1 | 0.002049s | 0.001844s | 0.001817s | byte equality observed |
| droppable.test | 1 | 0.001969s | 0.001882s | 0.001877s | byte equality observed |
| error_of.test | 1 | 0.001877s | 0.001994s | 0.001789s | byte equality observed |
| extended_p_square.test | 5 | 0.002936s | 0.002967s | 0.002819s | byte equality observed |
| extended_p_square_quantile.test | 3 | 0.006459s | 0.006573s | 0.005974s | byte equality observed |
| external_accumulator.test | 5 | 0.001598s | 0.001549s | 0.001511s | byte equality observed |
| external_weights.test | 9 | 0.001512s | 0.001493s | 0.001487s | byte equality observed |
| kurtosis.test | 6 | 0.002318s | 0.003100s | 0.002340s | byte equality observed |
| max.test | 10 | 0.001576s | 0.001537s | 0.001535s | byte equality observed |
| mean.test | 8 | 0.001597s | 0.001553s | 0.001562s | byte equality observed |
| median.test | 1 | 0.108568s | 0.114143s | 0.099281s | byte equality observed |
| min.test | 8 | 0.001586s | 0.001531s | 0.001517s | byte equality observed |
| moment.test | 10 | 0.001550s | 0.001517s | 0.001506s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.669550s | 0.792523s | 0.618115s | byte equality observed |
| p_square_quantile.test | 1 | 0.022318s | 0.023536s | 0.020772s | byte equality observed |
| pot_quantile.test | 2 | 0.008239s | 0.009389s | 0.008182s | byte equality observed |
| reference.test | 10 | 0.001555s | 0.001528s | 0.001499s | byte equality observed |
| rolling_count.test | 10 | 0.001565s | 0.001526s | 0.001536s | byte equality observed |
| rolling_mean.test | 10 | 0.001649s | 0.001621s | 0.001575s | byte equality observed |
| rolling_moment.test | 10 | 0.001617s | 0.001572s | 0.001592s | byte equality observed |
| rolling_sum.test | 10 | 0.001586s | 0.001538s | 0.001541s | byte equality observed |
| rolling_variance.test | 9 | 0.001654s | 0.001609s | 0.001638s | byte equality observed |
| skewness.test | 6 | 0.002311s | 0.003035s | 0.002256s | byte equality observed |
| sum.test | 9 | 0.001563s | 0.001536s | 0.001537s | byte equality observed |
| sum_kahan.test | 2 | 0.010497s | 0.017140s | 0.010447s | byte equality observed |
| tail.test | 10 | 0.001541s | 0.001527s | 0.001477s | byte equality observed |
| tail_mean.test | 2 | 0.017988s | 0.019049s | 0.018370s | byte equality observed |
| tail_quantile.test | 1 | 0.020611s | 0.023075s | 0.020560s | byte equality observed |
| tail_variate_means.test | 10 | 0.001556s | 0.001498s | 0.001496s | byte equality observed |
| valarray.test | 10 | 0.001538s | 0.001484s | 0.001517s | byte equality observed |
| variance.test | 10 | 0.001572s | 0.001518s | 0.001545s | byte equality observed |
| vector.test | 10 | 0.001535s | 0.001486s | 0.001448s | byte equality observed |
| weighted_covariance.test | 8 | 0.001513s | 0.001470s | 0.001484s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.017098s | 0.020852s | 0.016136s | byte equality observed |
| weighted_kurtosis.test | 6 | 0.002373s | 0.003506s | 0.002399s | byte equality observed |
| weighted_mean.test | 10 | 0.001481s | 0.001426s | 0.001451s | byte equality observed |
| weighted_median.test | 1 | 0.870278s | 0.922396s | 0.863468s | byte equality observed |
| weighted_moment.test | 10 | 0.001461s | 0.001430s | 0.001424s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.109020s | 0.143790s | 0.103671s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.021496s | 0.026241s | 0.021893s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.021067s | 0.023355s | 0.021064s | byte equality observed |
| weighted_skewness.test | 5 | 0.002234s | 0.003505s | 0.002353s | byte equality observed |
| weighted_sum.test | 8 | 0.001442s | 0.001435s | 0.001423s | byte equality observed |
| weighted_sum_kahan.test | 3 | 0.005741s | 0.009299s | 0.005686s | byte equality observed |
| weighted_tail_mean.test | 1 | 0.017948s | 0.019207s | 0.018515s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.018438s | 0.021191s | 0.018794s | byte equality observed |
| weighted_tail_variate_means.test | 8 | 0.001495s | 0.001463s | 0.001452s | byte equality observed |
| weighted_variance.test | 9 | 0.001632s | 0.001785s | 0.001591s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52015012447).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
