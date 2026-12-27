# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.610185 | 1.816544 | 1.909157 | 0.002674 | 0.002670 | 0.002210 |
| covariance.test | RUN | 1.261156 | 4.874042 | 4.926326 | 0.002383 | 0.002462 | 0.002390 |
| droppable.test | RUN | 0.757797 | 2.493367 | 2.622133 | 0.002496 | 0.002589 | 0.002304 |
| error_of.test | RUN | 0.842121 | 2.390536 | 2.919523 | 0.002290 | 0.001939 | 0.002156 |
| extended_p_square.test | RUN | 0.937373 | 2.979676 | 2.926259 | 0.003750 | 0.003865 | 0.003462 |
| extended_p_square_quantile.test | RUN | 1.163439 | 4.924933 | 4.224961 | 0.007535 | 0.007576 | 0.006759 |
| external_accumulator.test | RUN | 0.756710 | 2.373916 | 2.554898 | 0.002586 | 0.002554 | 0.002452 |
| external_weights.test | RUN | 0.661455 | 1.715311 | 2.027627 | 0.002256 | 0.002372 | 0.002070 |
| kurtosis.test | RUN | 0.998466 | 2.997063 | 3.382140 | 0.003366 | 0.003908 | 0.003170 |
| max.test | RUN | 0.621192 | 1.818390 | 1.987560 | 0.002639 | 0.002409 | 0.002457 |
| mean.test | RUN | 0.821280 | 2.497652 | 2.836174 | 0.002505 | 0.002460 | 0.002288 |
| median.test | RUN | 1.199293 | 5.096655 | 4.292247 | 0.115188 | 0.126859 | 0.103269 |
| min.test | RUN | 0.617770 | 1.650471 | 1.907165 | 0.002169 | 0.002406 | 0.002338 |
| moment.test | RUN | 0.735652 | 2.081305 | 2.315092 | 0.002383 | 0.002735 | 0.002428 |
| p_square_cumul_dist.test | RUN | 0.973534 | 3.621537 | 3.205376 | 0.841674 | 0.943635 | 0.730302 |
| p_square_quantile.test | RUN | 0.839187 | 3.232070 | 2.676970 | 0.023344 | 0.025146 | 0.020268 |
| reference.test | RUN | 0.668982 | 1.995794 | 2.228454 | 0.002334 | 0.002374 | 0.002366 |
| rolling_count.test | RUN | 0.743724 | 2.321154 | 2.307463 | 0.002451 | 0.002490 | 0.002190 |
| rolling_sum.test | RUN | 0.728550 | 2.355886 | 2.215811 | 0.002736 | 0.002474 | 0.002467 |
| rolling_mean.test | RUN | 0.944331 | 4.133819 | 3.848849 | 0.002666 | 0.002536 | 0.002356 |
| rolling_variance.test | RUN | 1.136306 | 4.932149 | 4.434042 | 0.002642 | 0.002566 | 0.002544 |
| rolling_moment.test | RUN | 0.907143 | 2.816387 | 2.865213 | 0.002870 | 0.002579 | 0.002421 |
| skewness.test | RUN | 0.979663 | 2.875023 | 3.201231 | 0.003496 | 0.004112 | 0.003275 |
| sum.test | RUN | 0.693426 | 1.990595 | 2.078299 | 0.002422 | 0.002459 | 0.002112 |
| sum_kahan.test | RUN | 0.755745 | 2.115857 | 2.218947 | 0.011301 | 0.020042 | 0.011216 |
| tail.test | RUN | 0.773278 | 2.896394 | 2.504993 | 0.002445 | 0.002477 | 0.002180 |
| tail_mean.test | RUN | 1.050097 | 3.402302 | 3.692477 | 0.020807 | 0.022073 | 0.018877 |
| tail_quantile.test | RUN | 0.914245 | 2.787985 | 2.818569 | 0.023414 | 0.023702 | 0.020641 |
| variance.test | RUN | 0.888445 | 2.504619 | 2.765151 | 0.002486 | 0.002698 | 0.002332 |
| vector.test | RUN | 0.921358 | 3.077627 | 3.400568 | 0.002520 | 0.002478 | 0.002340 |
| weighted_covariance.test | RUN | 1.242199 | 4.764430 | 5.074416 | 0.002502 | 0.002519 | 0.001960 |
| weighted_extended_p_square.test | RUN | 0.826878 | 2.822470 | 2.595783 | 0.020792 | 0.024346 | 0.016961 |
| weighted_kurtosis.test | RUN | 0.976440 | 2.751887 | 3.161131 | 0.003381 | 0.004686 | 0.003022 |
| weighted_mean.test | RUN | 0.811692 | 2.446846 | 2.723018 | 0.002546 | 0.002408 | 0.002130 |
| weighted_median.test | RUN | 1.104183 | 3.380793 | 3.579049 | 1.025751 | 1.091711 | 0.956112 |
| weighted_moment.test | RUN | 0.689633 | 1.835209 | 2.089425 | 0.002346 | 0.002282 | 0.002117 |
| weighted_p_square_cumul_dist.test | RUN | 0.832594 | 2.834058 | 2.274465 | 0.109450 | 0.121403 | 0.097487 |
| weighted_p_square_quantile.test | RUN | 0.776738 | 2.585784 | 2.382131 | 0.022977 | 0.027448 | 0.024839 |
| weighted_skewness.test | RUN | 0.795610 | 2.695697 | 3.067717 | 0.003175 | 0.004588 | 0.002805 |
| weighted_sum.test | RUN | 0.543691 | 1.578551 | 1.659370 | 0.001948 | 0.002189 | 0.002029 |
| weighted_sum_kahan.test | RUN | 0.589970 | 1.668047 | 1.775057 | 0.006576 | 0.010893 | 0.006846 |
| weighted_variance.test | RUN | 0.978187 | 3.059317 | 3.532508 | 0.002344 | 0.002321 | 0.002163 |
| valarray.test | RUN | 0.931512 | 2.907086 | 3.305520 | 0.002440 | 0.002110 | 0.002110 |
| tail_variate_means.test | RUN | 1.214828 | 4.715653 | 4.507125 | 0.002297 | 0.002435 | 0.002363 |
| pot_quantile.test | RUN | 1.444941 | 5.253289 | 5.380334 | 0.009590 | 0.011244 | 0.008814 |
| weighted_pot_quantile.test | RUN | 1.517837 | 4.802067 | 5.411473 | 0.017498 | 0.019185 | 0.022835 |
| weighted_tail_mean.test | RUN | 1.286814 | 3.923008 | 4.434268 | 0.021059 | 0.022886 | 0.016075 |
| weighted_tail_quantile.test | RUN | 1.322643 | 3.477502 | 4.102523 | 0.016037 | 0.018909 | 0.015390 |
| weighted_tail_variate_means.test | RUN | 1.455893 | 4.332984 | 4.789268 | 0.001566 | 0.001648 | 0.001589 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.128× | 1.130×, 1.126× | 0.985× |
| clang | 0.970× | 0.984×, 0.956× | 0.987× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52069929121).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.002073s | 0.001939s | 0.002045s | byte equality observed |
| covariance.test | 1 | 0.001944s | 0.001957s | 0.002004s | byte equality observed |
| droppable.test | 1 | 0.002001s | 0.002101s | 0.002033s | byte equality observed |
| error_of.test | 1 | 0.001853s | 0.002001s | 0.001789s | byte equality observed |
| extended_p_square.test | 6 | 0.002858s | 0.002856s | 0.002690s | byte equality observed |
| extended_p_square_quantile.test | 3 | 0.006088s | 0.006157s | 0.005594s | byte equality observed |
| external_accumulator.test | 6 | 0.001630s | 0.001592s | 0.001542s | byte equality observed |
| external_weights.test | 7 | 0.001559s | 0.001463s | 0.001477s | byte equality observed |
| kurtosis.test | 5 | 0.002298s | 0.003058s | 0.002230s | byte equality observed |
| max.test | 6 | 0.001581s | 0.001550s | 0.001545s | byte equality observed |
| mean.test | 10 | 0.001589s | 0.001578s | 0.001537s | byte equality observed |
| median.test | 1 | 0.101899s | 0.126328s | 0.099530s | byte equality observed |
| min.test | 7 | 0.001560s | 0.001577s | 0.001520s | byte equality observed |
| moment.test | 9 | 0.001559s | 0.001541s | 0.001540s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.688911s | 0.806980s | 0.643036s | byte equality observed |
| p_square_quantile.test | 1 | 0.021635s | 0.022305s | 0.021021s | byte equality observed |
| pot_quantile.test | 2 | 0.008145s | 0.009673s | 0.008353s | byte equality observed |
| reference.test | 8 | 0.001537s | 0.001545s | 0.001549s | byte equality observed |
| rolling_count.test | 10 | 0.001565s | 0.001550s | 0.001573s | byte equality observed |
| rolling_mean.test | 10 | 0.001626s | 0.001593s | 0.001611s | byte equality observed |
| rolling_moment.test | 10 | 0.001612s | 0.001611s | 0.001579s | byte equality observed |
| rolling_sum.test | 10 | 0.001561s | 0.001508s | 0.001567s | byte equality observed |
| rolling_variance.test | 10 | 0.001668s | 0.001605s | 0.001668s | byte equality observed |
| skewness.test | 6 | 0.002287s | 0.003019s | 0.002248s | byte equality observed |
| sum.test | 10 | 0.001559s | 0.001500s | 0.001574s | byte equality observed |
| sum_kahan.test | 2 | 0.010348s | 0.017278s | 0.010644s | byte equality observed |
| tail.test | 10 | 0.001572s | 0.001473s | 0.001556s | byte equality observed |
| tail_mean.test | 2 | 0.018667s | 0.017482s | 0.018392s | byte equality observed |
| tail_quantile.test | 1 | 0.021771s | 0.022877s | 0.019659s | byte equality observed |
| tail_variate_means.test | 4 | 0.001537s | 0.001534s | 0.001553s | byte equality observed |
| valarray.test | 6 | 0.001554s | 0.001516s | 0.001505s | byte equality observed |
| variance.test | 10 | 0.001628s | 0.001558s | 0.001586s | byte equality observed |
| vector.test | 10 | 0.001542s | 0.001484s | 0.001501s | byte equality observed |
| weighted_covariance.test | 9 | 0.001529s | 0.001488s | 0.001487s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.017694s | 0.019355s | 0.017008s | byte equality observed |
| weighted_kurtosis.test | 5 | 0.002264s | 0.003572s | 0.002316s | byte equality observed |
| weighted_mean.test | 10 | 0.001475s | 0.001496s | 0.001466s | byte equality observed |
| weighted_median.test | 1 | 0.875005s | 0.928632s | 0.870372s | byte equality observed |
| weighted_moment.test | 8 | 0.001458s | 0.001488s | 0.001469s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.105145s | 0.133105s | 0.101388s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.021448s | 0.027095s | 0.021876s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.021117s | 0.023746s | 0.021607s | byte equality observed |
| weighted_skewness.test | 5 | 0.002243s | 0.003626s | 0.002406s | byte equality observed |
| weighted_sum.test | 10 | 0.001441s | 0.001488s | 0.001456s | byte equality observed |
| weighted_sum_kahan.test | 2 | 0.005760s | 0.009602s | 0.005986s | byte equality observed |
| weighted_tail_mean.test | 1 | 0.017657s | 0.019970s | 0.019418s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.018769s | 0.022668s | 0.019791s | byte equality observed |
| weighted_tail_variate_means.test | 9 | 0.001513s | 0.001534s | 0.001505s | byte equality observed |
| weighted_variance.test | 6 | 0.001654s | 0.001848s | 0.001561s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52069929121).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
