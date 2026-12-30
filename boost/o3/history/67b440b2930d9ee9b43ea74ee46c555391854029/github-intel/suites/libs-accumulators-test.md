# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.560933 | 1.745618 | 1.891360 | 0.002526 | 0.002453 | 0.002490 |
| covariance.test | RUN | 1.113085 | 4.568656 | 4.960195 | 0.002240 | 0.002619 | 0.002405 |
| droppable.test | RUN | 0.692043 | 2.366575 | 2.617900 | 0.002298 | 0.002440 | 0.002091 |
| error_of.test | RUN | 0.763632 | 2.307166 | 2.885896 | 0.001847 | 0.002017 | 0.002172 |
| extended_p_square.test | RUN | 0.824481 | 3.001463 | 2.985939 | 0.003560 | 0.003801 | 0.003540 |
| extended_p_square_quantile.test | RUN | 1.045603 | 4.734813 | 4.219222 | 0.007374 | 0.008002 | 0.006706 |
| external_accumulator.test | RUN | 0.695903 | 2.233798 | 2.518684 | 0.002189 | 0.002384 | 0.002227 |
| external_weights.test | RUN | 0.597849 | 1.736506 | 2.041025 | 0.002096 | 0.002174 | 0.002084 |
| kurtosis.test | RUN | 0.887428 | 2.888635 | 3.389915 | 0.002559 | 0.004070 | 0.003037 |
| max.test | RUN | 0.566223 | 1.679494 | 1.960899 | 0.002300 | 0.002382 | 0.002278 |
| mean.test | RUN | 0.750522 | 2.450357 | 2.777658 | 0.002256 | 0.002518 | 0.002138 |
| median.test | RUN | 1.055800 | 4.879398 | 4.269563 | 0.114919 | 0.122283 | 0.102827 |
| min.test | RUN | 0.561886 | 1.741221 | 1.876745 | 0.002457 | 0.002440 | 0.002398 |
| moment.test | RUN | 0.643007 | 1.942433 | 2.303449 | 0.002227 | 0.002511 | 0.001974 |
| p_square_cumul_dist.test | RUN | 0.845466 | 3.432980 | 3.185742 | 0.792799 | 0.901639 | 0.723864 |
| p_square_quantile.test | RUN | 0.754423 | 3.029250 | 2.658959 | 0.022349 | 0.024245 | 0.021515 |
| reference.test | RUN | 0.640265 | 1.942693 | 2.218116 | 0.002400 | 0.002291 | 0.002021 |
| rolling_count.test | RUN | 0.672793 | 2.043956 | 2.308430 | 0.001928 | 0.002382 | 0.002617 |
| rolling_sum.test | RUN | 0.621332 | 2.198668 | 2.194953 | 0.002190 | 0.002298 | 0.002267 |
| rolling_mean.test | RUN | 0.920997 | 3.991149 | 3.887209 | 0.002030 | 0.002720 | 0.002372 |
| rolling_variance.test | RUN | 1.017225 | 4.649093 | 4.406954 | 0.002311 | 0.002666 | 0.002443 |
| rolling_moment.test | RUN | 0.800623 | 2.694441 | 2.894985 | 0.002450 | 0.002312 | 0.002392 |
| skewness.test | RUN | 0.856731 | 2.758797 | 3.213358 | 0.003217 | 0.004236 | 0.003112 |
| sum.test | RUN | 0.538665 | 1.896628 | 2.146084 | 0.002426 | 0.002373 | 0.002311 |
| sum_kahan.test | RUN | 0.656969 | 1.992375 | 2.182596 | 0.011239 | 0.019504 | 0.011308 |
| tail.test | RUN | 0.695873 | 2.812103 | 2.502708 | 0.002330 | 0.002329 | 0.002225 |
| tail_mean.test | RUN | 0.958768 | 3.207604 | 3.672335 | 0.019252 | 0.021507 | 0.019601 |
| tail_quantile.test | RUN | 0.784623 | 2.723936 | 2.838666 | 0.021885 | 0.022788 | 0.021051 |
| variance.test | RUN | 0.751012 | 2.453689 | 2.767141 | 0.002127 | 0.002391 | 0.002352 |
| vector.test | RUN | 0.827096 | 2.989701 | 3.406038 | 0.002145 | 0.002368 | 0.002236 |
| weighted_covariance.test | RUN | 1.102485 | 4.598611 | 5.079580 | 0.002183 | 0.002669 | 0.002073 |
| weighted_extended_p_square.test | RUN | 0.758922 | 2.686587 | 2.535857 | 0.017966 | 0.021217 | 0.016408 |
| weighted_kurtosis.test | RUN | 0.873716 | 2.708347 | 3.209597 | 0.002634 | 0.004426 | 0.003099 |
| weighted_mean.test | RUN | 0.725551 | 2.342990 | 2.735175 | 0.002165 | 0.002192 | 0.001981 |
| weighted_median.test | RUN | 0.949914 | 3.270910 | 3.656776 | 1.010350 | 1.049434 | 0.978555 |
| weighted_moment.test | RUN | 0.595699 | 1.779768 | 2.061502 | 0.002056 | 0.002314 | 0.002105 |
| weighted_p_square_cumul_dist.test | RUN | 0.741619 | 2.806141 | 2.628289 | 0.105507 | 0.118991 | 0.095525 |
| weighted_p_square_quantile.test | RUN | 0.695501 | 2.534870 | 2.134175 | 0.022983 | 0.026400 | 0.022230 |
| weighted_skewness.test | RUN | 0.821710 | 2.622022 | 3.047955 | 0.002488 | 0.004576 | 0.003030 |
| weighted_sum.test | RUN | 0.505656 | 1.492245 | 1.634231 | 0.002068 | 0.002378 | 0.002035 |
| weighted_sum_kahan.test | RUN | 0.464895 | 1.631131 | 1.764829 | 0.006477 | 0.010938 | 0.006870 |
| weighted_variance.test | RUN | 0.914430 | 2.955750 | 3.499183 | 0.002149 | 0.002707 | 0.002157 |
| valarray.test | RUN | 0.837984 | 2.856073 | 3.308177 | 0.002225 | 0.002477 | 0.002087 |
| tail_variate_means.test | RUN | 1.085871 | 4.584315 | 4.587821 | 0.002247 | 0.002552 | 0.002109 |
| pot_quantile.test | RUN | 1.357823 | 4.994948 | 5.477116 | 0.008736 | 0.011257 | 0.008960 |
| weighted_pot_quantile.test | RUN | 1.340338 | 4.982778 | 5.365608 | 0.016493 | 0.026793 | 0.022282 |
| weighted_tail_mean.test | RUN | 1.165331 | 3.902268 | 4.479788 | 0.019208 | 0.022650 | 0.019746 |
| weighted_tail_quantile.test | RUN | 1.155085 | 3.315806 | 4.018362 | 0.015473 | 0.018263 | 0.015664 |
| weighted_tail_variate_means.test | RUN | 1.298835 | 4.322565 | 4.704800 | 0.001577 | 0.001638 | 0.001594 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.122× | 1.116×, 1.128× | 0.998× |
| clang | 0.943× | 0.941×, 0.945× | 0.998× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52654266994).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.001824s | 0.002021s | 0.001831s | byte equality observed |
| covariance.test | 1 | 0.001985s | 0.001874s | 0.001851s | byte equality observed |
| droppable.test | 1 | 0.001895s | 0.001929s | 0.002058s | byte equality observed |
| error_of.test | 1 | 0.001887s | 0.001886s | 0.001854s | byte equality observed |
| extended_p_square.test | 5 | 0.002850s | 0.002972s | 0.002712s | byte equality observed |
| extended_p_square_quantile.test | 3 | 0.006275s | 0.006550s | 0.005702s | byte equality observed |
| external_accumulator.test | 9 | 0.001554s | 0.001550s | 0.001556s | byte equality observed |
| external_weights.test | 7 | 0.001515s | 0.001488s | 0.001476s | byte equality observed |
| kurtosis.test | 6 | 0.002358s | 0.003083s | 0.002308s | byte equality observed |
| max.test | 9 | 0.001574s | 0.001535s | 0.001521s | byte equality observed |
| mean.test | 8 | 0.001582s | 0.001550s | 0.001569s | byte equality observed |
| median.test | 1 | 0.107151s | 0.114660s | 0.097021s | byte equality observed |
| min.test | 8 | 0.001547s | 0.001535s | 0.001529s | byte equality observed |
| moment.test | 6 | 0.001548s | 0.001544s | 0.001527s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.692576s | 0.800355s | 0.625766s | byte equality observed |
| p_square_quantile.test | 1 | 0.021993s | 0.023928s | 0.020646s | byte equality observed |
| pot_quantile.test | 3 | 0.008087s | 0.009494s | 0.008137s | byte equality observed |
| reference.test | 10 | 0.001534s | 0.001516s | 0.001495s | byte equality observed |
| rolling_count.test | 10 | 0.001550s | 0.001526s | 0.001522s | byte equality observed |
| rolling_mean.test | 9 | 0.001627s | 0.001621s | 0.001592s | byte equality observed |
| rolling_moment.test | 8 | 0.001605s | 0.001583s | 0.001563s | byte equality observed |
| rolling_sum.test | 8 | 0.001584s | 0.001545s | 0.001542s | byte equality observed |
| rolling_variance.test | 8 | 0.001645s | 0.001633s | 0.001600s | byte equality observed |
| skewness.test | 6 | 0.002290s | 0.003066s | 0.002337s | byte equality observed |
| sum.test | 10 | 0.001534s | 0.001492s | 0.001503s | byte equality observed |
| sum_kahan.test | 2 | 0.010430s | 0.017684s | 0.010535s | byte equality observed |
| tail.test | 9 | 0.001527s | 0.001477s | 0.001487s | byte equality observed |
| tail_mean.test | 2 | 0.017831s | 0.018008s | 0.018347s | byte equality observed |
| tail_quantile.test | 1 | 0.020227s | 0.023848s | 0.020297s | byte equality observed |
| tail_variate_means.test | 10 | 0.001549s | 0.001497s | 0.001494s | byte equality observed |
| valarray.test | 10 | 0.001495s | 0.001492s | 0.001471s | byte equality observed |
| variance.test | 10 | 0.001550s | 0.001508s | 0.001542s | byte equality observed |
| vector.test | 10 | 0.001486s | 0.001481s | 0.001453s | byte equality observed |
| weighted_covariance.test | 10 | 0.001476s | 0.001468s | 0.001448s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.017767s | 0.020186s | 0.016251s | byte equality observed |
| weighted_kurtosis.test | 5 | 0.002260s | 0.003571s | 0.002375s | byte equality observed |
| weighted_mean.test | 10 | 0.001446s | 0.001449s | 0.001409s | byte equality observed |
| weighted_median.test | 1 | 0.876364s | 0.920096s | 0.862698s | byte equality observed |
| weighted_moment.test | 10 | 0.001440s | 0.001427s | 0.001386s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.103776s | 0.144131s | 0.098985s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.023013s | 0.026145s | 0.021799s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.021085s | 0.023245s | 0.020892s | byte equality observed |
| weighted_skewness.test | 6 | 0.002296s | 0.003483s | 0.002342s | byte equality observed |
| weighted_sum.test | 10 | 0.001431s | 0.001404s | 0.001398s | byte equality observed |
| weighted_sum_kahan.test | 3 | 0.005742s | 0.009320s | 0.005734s | byte equality observed |
| weighted_tail_mean.test | 2 | 0.018622s | 0.019633s | 0.019023s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.020113s | 0.021602s | 0.020345s | byte equality observed |
| weighted_tail_variate_means.test | 8 | 0.001536s | 0.001458s | 0.001512s | byte equality observed |
| weighted_variance.test | 5 | 0.001604s | 0.001802s | 0.001573s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52654266994).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
