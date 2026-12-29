# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.570937 | 1.720354 | 1.834100 | 0.002462 | 0.002284 | 0.002158 |
| covariance.test | RUN | 1.155385 | 4.522491 | 4.876564 | 0.002330 | 0.002265 | 0.002234 |
| droppable.test | RUN | 0.701509 | 2.335533 | 2.492077 | 0.002437 | 0.002368 | 0.002014 |
| error_of.test | RUN | 0.826929 | 2.325294 | 2.735212 | 0.002295 | 0.002042 | 0.001913 |
| extended_p_square.test | RUN | 0.829978 | 2.940988 | 2.837271 | 0.003914 | 0.003763 | 0.003360 |
| extended_p_square_quantile.test | RUN | 1.104169 | 4.711159 | 4.146872 | 0.006837 | 0.007466 | 0.006721 |
| external_accumulator.test | RUN | 0.681373 | 2.276729 | 2.468942 | 0.002312 | 0.002521 | 0.002056 |
| external_weights.test | RUN | 0.620255 | 1.704969 | 1.924240 | 0.002353 | 0.002082 | 0.001771 |
| kurtosis.test | RUN | 0.997495 | 2.857310 | 3.342264 | 0.003117 | 0.003837 | 0.003040 |
| max.test | RUN | 0.604687 | 1.710054 | 1.815259 | 0.002377 | 0.002517 | 0.002166 |
| mean.test | RUN | 0.808795 | 2.439790 | 2.740277 | 0.002287 | 0.002352 | 0.002229 |
| median.test | RUN | 1.100707 | 4.908951 | 4.110735 | 0.109228 | 0.116137 | 0.106423 |
| min.test | RUN | 0.589324 | 1.712475 | 1.801147 | 0.002347 | 0.002309 | 0.002188 |
| moment.test | RUN | 0.647550 | 1.937456 | 2.298607 | 0.002410 | 0.002622 | 0.002150 |
| p_square_cumul_dist.test | RUN | 0.899339 | 3.443750 | 3.259445 | 0.805834 | 0.871752 | 0.744862 |
| p_square_quantile.test | RUN | 0.771808 | 2.988702 | 2.787657 | 0.022693 | 0.023523 | 0.021918 |
| reference.test | RUN | 0.657528 | 1.913127 | 2.250525 | 0.002588 | 0.002446 | 0.002189 |
| rolling_count.test | RUN | 0.676368 | 2.176558 | 2.351001 | 0.002106 | 0.002532 | 0.002230 |
| rolling_sum.test | RUN | 0.679638 | 2.052606 | 2.254315 | 0.002472 | 0.002271 | 0.002364 |
| rolling_mean.test | RUN | 0.938270 | 3.922884 | 3.992535 | 0.002384 | 0.002665 | 0.002414 |
| rolling_variance.test | RUN | 0.993043 | 4.585648 | 4.422427 | 0.002054 | 0.002367 | 0.002257 |
| rolling_moment.test | RUN | 0.838771 | 2.678876 | 2.981068 | 0.002375 | 0.002628 | 0.002410 |
| skewness.test | RUN | 0.875464 | 2.714025 | 3.278746 | 0.003460 | 0.003745 | 0.003030 |
| sum.test | RUN | 0.599719 | 1.880177 | 2.036642 | 0.002330 | 0.002255 | 0.002100 |
| sum_kahan.test | RUN | 0.662281 | 1.988024 | 2.159480 | 0.012039 | 0.018530 | 0.010858 |
| tail.test | RUN | 0.752907 | 2.747107 | 2.389186 | 0.002144 | 0.002270 | 0.002059 |
| tail_mean.test | RUN | 1.006205 | 3.189685 | 3.536951 | 0.019183 | 0.020597 | 0.018782 |
| tail_quantile.test | RUN | 0.818656 | 2.626732 | 2.739796 | 0.022432 | 0.023973 | 0.020418 |
| variance.test | RUN | 0.763717 | 2.377160 | 2.749005 | 0.002295 | 0.002398 | 0.002313 |
| vector.test | RUN | 0.854824 | 2.863980 | 3.272710 | 0.002033 | 0.002190 | 0.001996 |
| weighted_covariance.test | RUN | 1.120240 | 4.653211 | 5.177302 | 0.002237 | 0.002208 | 0.002237 |
| weighted_extended_p_square.test | RUN | 0.764734 | 2.689937 | 2.588961 | 0.017559 | 0.021929 | 0.017843 |
| weighted_kurtosis.test | RUN | 0.894298 | 2.725534 | 3.309519 | 0.002875 | 0.004565 | 0.003461 |
| weighted_mean.test | RUN | 0.775999 | 2.441014 | 2.849669 | 0.002100 | 0.002184 | 0.002123 |
| weighted_median.test | RUN | 0.994532 | 3.280828 | 3.730462 | 0.958141 | 1.048117 | 0.953014 |
| weighted_moment.test | RUN | 0.592369 | 1.818439 | 2.140942 | 0.002365 | 0.002194 | 0.002156 |
| weighted_p_square_cumul_dist.test | RUN | 0.749316 | 2.775543 | 2.608371 | 0.100095 | 0.120480 | 0.092143 |
| weighted_p_square_quantile.test | RUN | 0.725252 | 2.730714 | 2.142431 | 0.020434 | 0.025872 | 0.020305 |
| weighted_skewness.test | RUN | 0.843193 | 2.341723 | 3.005862 | 0.002916 | 0.004435 | 0.003200 |
| weighted_sum.test | RUN | 0.520640 | 1.508524 | 1.576263 | 0.001937 | 0.002474 | 0.002306 |
| weighted_sum_kahan.test | RUN | 0.463184 | 1.609980 | 1.694438 | 0.005977 | 0.010636 | 0.006588 |
| weighted_variance.test | RUN | 0.896709 | 2.872958 | 3.373073 | 0.002228 | 0.002435 | 0.002110 |
| valarray.test | RUN | 0.860074 | 2.755662 | 3.175842 | 0.002276 | 0.002312 | 0.002100 |
| tail_variate_means.test | RUN | 1.102992 | 4.426650 | 4.422136 | 0.002151 | 0.002112 | 0.002043 |
| pot_quantile.test | RUN | 1.282989 | 4.917836 | 5.316829 | 0.009626 | 0.010731 | 0.008610 |
| weighted_pot_quantile.test | RUN | 1.422588 | 4.898379 | 5.241706 | 0.022902 | 0.025891 | 0.022446 |
| weighted_tail_mean.test | RUN | 1.171277 | 3.793948 | 4.334672 | 0.019314 | 0.021682 | 0.014815 |
| weighted_tail_quantile.test | RUN | 1.170413 | 3.093933 | 4.016380 | 0.015067 | 0.017917 | 0.014978 |
| weighted_tail_variate_means.test | RUN | 1.348716 | 4.127778 | 4.627506 | 0.001663 | 0.001624 | 0.001489 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.106× | 1.100×, 1.112× | 0.989× |
| clang | 0.938× | 0.936×, 0.940× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52422796166).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 3 | 0.001872s | 0.001776s | 0.001759s | byte equality observed |
| covariance.test | 3 | 0.001852s | 0.001857s | 0.001772s | byte equality observed |
| droppable.test | 3 | 0.001844s | 0.001809s | 0.001734s | byte equality observed |
| error_of.test | 3 | 0.001751s | 0.001767s | 0.001614s | byte equality observed |
| extended_p_square.test | 3 | 0.002891s | 0.003014s | 0.002764s | byte equality observed |
| extended_p_square_quantile.test | 3 | 0.006142s | 0.006160s | 0.005693s | byte equality observed |
| external_accumulator.test | 6 | 0.001656s | 0.001596s | 0.001586s | byte equality observed |
| external_weights.test | 8 | 0.001560s | 0.001507s | 0.001510s | byte equality observed |
| kurtosis.test | 5 | 0.002372s | 0.002995s | 0.002257s | byte equality observed |
| max.test | 10 | 0.001613s | 0.001571s | 0.001533s | byte equality observed |
| mean.test | 6 | 0.001644s | 0.001621s | 0.001580s | byte equality observed |
| median.test | 1 | 0.103583s | 0.110924s | 0.098445s | byte equality observed |
| min.test | 5 | 0.001613s | 0.001545s | 0.001540s | byte equality observed |
| moment.test | 6 | 0.001599s | 0.001575s | 0.001531s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.692294s | 0.786122s | 0.626988s | byte equality observed |
| p_square_quantile.test | 1 | 0.021229s | 0.024290s | 0.020599s | byte equality observed |
| pot_quantile.test | 2 | 0.008181s | 0.009586s | 0.008340s | byte equality observed |
| reference.test | 10 | 0.001572s | 0.001589s | 0.001498s | byte equality observed |
| rolling_count.test | 9 | 0.001619s | 0.001607s | 0.001522s | byte equality observed |
| rolling_mean.test | 10 | 0.001687s | 0.001666s | 0.001591s | byte equality observed |
| rolling_moment.test | 10 | 0.001655s | 0.001650s | 0.001572s | byte equality observed |
| rolling_sum.test | 10 | 0.001615s | 0.001602s | 0.001541s | byte equality observed |
| rolling_variance.test | 6 | 0.001644s | 0.001665s | 0.001595s | byte equality observed |
| skewness.test | 6 | 0.002264s | 0.003083s | 0.002355s | byte equality observed |
| sum.test | 9 | 0.001569s | 0.001593s | 0.001519s | byte equality observed |
| sum_kahan.test | 2 | 0.010411s | 0.017725s | 0.010308s | byte equality observed |
| tail.test | 10 | 0.001598s | 0.001556s | 0.001563s | byte equality observed |
| tail_mean.test | 1 | 0.018134s | 0.017812s | 0.018264s | byte equality observed |
| tail_quantile.test | 1 | 0.020380s | 0.022772s | 0.020293s | byte equality observed |
| tail_variate_means.test | 10 | 0.001574s | 0.001499s | 0.001541s | byte equality observed |
| valarray.test | 10 | 0.001562s | 0.001546s | 0.001505s | byte equality observed |
| variance.test | 10 | 0.001625s | 0.001579s | 0.001569s | byte equality observed |
| vector.test | 10 | 0.001563s | 0.001540s | 0.001478s | byte equality observed |
| weighted_covariance.test | 9 | 0.001553s | 0.001523s | 0.001475s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.017789s | 0.020984s | 0.015743s | byte equality observed |
| weighted_kurtosis.test | 5 | 0.002383s | 0.003570s | 0.002262s | byte equality observed |
| weighted_mean.test | 10 | 0.001542s | 0.001476s | 0.001447s | byte equality observed |
| weighted_median.test | 1 | 0.880049s | 0.921378s | 0.865246s | byte equality observed |
| weighted_moment.test | 9 | 0.001521s | 0.001462s | 0.001421s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.109120s | 0.134559s | 0.101201s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.021606s | 0.027137s | 0.021418s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.021887s | 0.023815s | 0.020976s | byte equality observed |
| weighted_skewness.test | 5 | 0.002349s | 0.003675s | 0.002344s | byte equality observed |
| weighted_sum.test | 10 | 0.001501s | 0.001458s | 0.001450s | byte equality observed |
| weighted_sum_kahan.test | 2 | 0.005937s | 0.009470s | 0.005926s | byte equality observed |
| weighted_tail_mean.test | 1 | 0.018554s | 0.019552s | 0.018855s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.019193s | 0.022751s | 0.018929s | byte equality observed |
| weighted_tail_variate_means.test | 9 | 0.001548s | 0.001560s | 0.001500s | byte equality observed |
| weighted_variance.test | 9 | 0.001642s | 0.001781s | 0.001585s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52422796166).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
