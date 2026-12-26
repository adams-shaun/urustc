# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.956573 | 2.720639 | 3.559112 | 0.004097 | 0.003833 | 0.004399 |
| covariance.test | RUN | 1.823725 | 6.790234 | 9.059468 | 0.004299 | 0.003815 | 0.004361 |
| droppable.test | RUN | 1.199916 | 3.649590 | 4.725808 | 0.004316 | 0.003902 | 0.004459 |
| error_of.test | RUN | 1.289554 | 3.587789 | 5.148744 | 0.003674 | 0.003988 | 0.003915 |
| extended_p_square.test | RUN | 1.374852 | 4.552167 | 5.411749 | 0.005911 | 0.006289 | 0.005728 |
| extended_p_square_quantile.test | RUN | 1.781683 | 6.854910 | 7.474084 | 0.012122 | 0.012010 | 0.010963 |
| external_accumulator.test | RUN | 1.212434 | 3.377064 | 4.688331 | 0.004044 | 0.004313 | 0.004409 |
| external_weights.test | RUN | 1.031411 | 2.793264 | 3.726578 | 0.003824 | 0.003617 | 0.003956 |
| kurtosis.test | RUN | 1.570710 | 4.398616 | 6.216720 | 0.005818 | 0.005974 | 0.005654 |
| max.test | RUN | 0.957355 | 2.668181 | 3.481573 | 0.003927 | 0.003880 | 0.004200 |
| mean.test | RUN | 1.265262 | 3.656852 | 5.152905 | 0.004047 | 0.004100 | 0.004066 |
| median.test | RUN | 1.782847 | 7.091968 | 7.632284 | 0.171043 | 0.169913 | 0.149208 |
| min.test | RUN | 1.019431 | 2.615071 | 3.494811 | 0.004034 | 0.004212 | 0.004010 |
| moment.test | RUN | 1.103548 | 3.019299 | 4.142635 | 0.003993 | 0.003858 | 0.003780 |
| p_square_cumul_dist.test | RUN | 1.483937 | 5.152262 | 5.729053 | 1.175319 | 1.289028 | 1.067924 |
| p_square_quantile.test | RUN | 1.235317 | 4.587518 | 4.948104 | 0.036036 | 0.038451 | 0.033139 |
| reference.test | RUN | 1.077231 | 3.021350 | 3.882260 | 0.003943 | 0.003537 | 0.004042 |
| rolling_count.test | RUN | 1.134582 | 3.281872 | 4.234607 | 0.003530 | 0.004354 | 0.004355 |
| rolling_sum.test | RUN | 1.112540 | 3.199882 | 4.264043 | 0.004337 | 0.004126 | 0.004086 |
| rolling_mean.test | RUN | 1.524609 | 6.089387 | 6.841113 | 0.004200 | 0.004342 | 0.004190 |
| rolling_variance.test | RUN | 1.639548 | 6.865180 | 7.772095 | 0.004106 | 0.003259 | 0.004616 |
| rolling_moment.test | RUN | 1.414141 | 4.104612 | 5.237734 | 0.004408 | 0.004120 | 0.004638 |
| skewness.test | RUN | 1.475065 | 4.244539 | 5.898633 | 0.004913 | 0.006256 | 0.005894 |
| sum.test | RUN | 1.023446 | 2.885521 | 3.883108 | 0.003958 | 0.004373 | 0.004402 |
| sum_kahan.test | RUN | 1.106365 | 3.127295 | 3.982511 | 0.019702 | 0.030865 | 0.019711 |
| tail.test | RUN | 1.233381 | 4.259300 | 4.598303 | 0.003858 | 0.003977 | 0.004034 |
| tail_mean.test | RUN | 1.671793 | 4.904377 | 6.754163 | 0.027317 | 0.034910 | 0.029381 |
| tail_quantile.test | RUN | 1.343464 | 4.067496 | 5.231442 | 0.029968 | 0.043975 | 0.029581 |
| variance.test | RUN | 1.271635 | 3.754111 | 4.960233 | 0.004189 | 0.004011 | 0.004408 |
| vector.test | RUN | 1.429379 | 4.241942 | 6.086251 | 0.003700 | 0.004041 | 0.004063 |
| weighted_covariance.test | RUN | 1.880033 | 6.797387 | 9.260626 | 0.003685 | 0.003619 | 0.004067 |
| weighted_extended_p_square.test | RUN | 1.283407 | 4.103781 | 4.779285 | 0.030439 | 0.031369 | 0.027594 |
| weighted_kurtosis.test | RUN | 1.504078 | 4.125668 | 5.930746 | 0.005144 | 0.006370 | 0.005637 |
| weighted_mean.test | RUN | 1.245579 | 3.708855 | 5.150573 | 0.003706 | 0.003563 | 0.004000 |
| weighted_median.test | RUN | 1.661178 | 4.887755 | 6.701633 | 1.296854 | 1.394546 | 1.291370 |
| weighted_moment.test | RUN | 1.036869 | 2.739647 | 3.912724 | 0.003936 | 0.003973 | 0.003682 |
| weighted_p_square_cumul_dist.test | RUN | 1.269211 | 4.093215 | 4.823784 | 0.161883 | 0.165578 | 0.139224 |
| weighted_p_square_quantile.test | RUN | 1.241074 | 3.950804 | 4.447092 | 0.035361 | 0.041283 | 0.036486 |
| weighted_skewness.test | RUN | 1.255125 | 3.719634 | 5.238215 | 0.004706 | 0.006429 | 0.005551 |
| weighted_sum.test | RUN | 0.869090 | 2.284262 | 3.006827 | 0.003045 | 0.003808 | 0.003523 |
| weighted_sum_kahan.test | RUN | 0.937015 | 2.474275 | 3.287706 | 0.011707 | 0.017231 | 0.011554 |
| weighted_variance.test | RUN | 1.537295 | 4.449337 | 6.357968 | 0.004106 | 0.004029 | 0.004248 |
| valarray.test | RUN | 1.424244 | 4.236859 | 5.980190 | 0.003929 | 0.003669 | 0.003956 |
| tail_variate_means.test | RUN | 1.841138 | 6.554621 | 8.187889 | 0.004109 | 0.004164 | 0.003912 |
| pot_quantile.test | RUN | 2.265613 | 7.417007 | 10.008809 | 0.014520 | 0.016298 | 0.014361 |
| weighted_pot_quantile.test | RUN | 2.210343 | 6.911719 | 10.001491 | 0.034148 | 0.027485 | 0.033374 |
| weighted_tail_mean.test | RUN | 1.961661 | 5.747752 | 8.491176 | 0.024585 | 0.039612 | 0.027895 |
| weighted_tail_quantile.test | RUN | 1.975493 | 5.239669 | 7.595391 | 0.022059 | 0.028427 | 0.022874 |
| weighted_tail_variate_means.test | RUN | 2.104114 | 6.105265 | 8.105960 | 0.002850 | 0.002575 | 0.002504 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.127× | 1.131×, 1.123× | 0.998× |
| clang | 0.958× | 0.952×, 0.965× | 1.004× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52006526969).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.003035s | 0.002977s | 0.003053s | byte equality observed |
| covariance.test | 1 | 0.003103s | 0.003066s | 0.002935s | byte equality observed |
| droppable.test | 1 | 0.003210s | 0.003006s | 0.003192s | byte equality observed |
| error_of.test | 1 | 0.002895s | 0.002939s | 0.002907s | byte equality observed |
| extended_p_square.test | 3 | 0.004732s | 0.004710s | 0.004489s | byte equality observed |
| extended_p_square_quantile.test | 2 | 0.010294s | 0.010260s | 0.009508s | byte equality observed |
| external_accumulator.test | 3 | 0.002791s | 0.002725s | 0.002830s | byte equality observed |
| external_weights.test | 7 | 0.002590s | 0.002522s | 0.002575s | byte equality observed |
| kurtosis.test | 4 | 0.004124s | 0.004792s | 0.004164s | byte equality observed |
| max.test | 5 | 0.002738s | 0.002678s | 0.002701s | byte equality observed |
| mean.test | 5 | 0.002764s | 0.002679s | 0.002746s | byte equality observed |
| median.test | 1 | 0.166148s | 0.162440s | 0.141547s | byte equality observed |
| min.test | 5 | 0.002651s | 0.002604s | 0.002684s | byte equality observed |
| moment.test | 4 | 0.002674s | 0.002624s | 0.002718s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.975149s | 1.135906s | 0.908200s | byte equality observed |
| p_square_quantile.test | 1 | 0.035117s | 0.035188s | 0.030952s | byte equality observed |
| pot_quantile.test | 2 | 0.012619s | 0.013510s | 0.012099s | byte equality observed |
| reference.test | 7 | 0.002672s | 0.002617s | 0.002694s | byte equality observed |
| rolling_count.test | 7 | 0.002640s | 0.002543s | 0.002686s | byte equality observed |
| rolling_mean.test | 7 | 0.002769s | 0.002662s | 0.002800s | byte equality observed |
| rolling_moment.test | 7 | 0.002789s | 0.002655s | 0.002784s | byte equality observed |
| rolling_sum.test | 7 | 0.002681s | 0.002518s | 0.002668s | byte equality observed |
| rolling_variance.test | 6 | 0.002817s | 0.002671s | 0.002773s | byte equality observed |
| skewness.test | 4 | 0.003990s | 0.004673s | 0.003934s | byte equality observed |
| sum.test | 6 | 0.002675s | 0.002537s | 0.002550s | byte equality observed |
| sum_kahan.test | 1 | 0.018139s | 0.029539s | 0.018393s | byte equality observed |
| tail.test | 7 | 0.002707s | 0.002569s | 0.002715s | byte equality observed |
| tail_mean.test | 1 | 0.025682s | 0.031541s | 0.026469s | byte equality observed |
| tail_quantile.test | 1 | 0.027516s | 0.035687s | 0.028331s | byte equality observed |
| tail_variate_means.test | 7 | 0.002593s | 0.002469s | 0.002586s | byte equality observed |
| valarray.test | 7 | 0.002625s | 0.002480s | 0.002515s | byte equality observed |
| variance.test | 7 | 0.002754s | 0.002613s | 0.002670s | byte equality observed |
| vector.test | 7 | 0.002615s | 0.002518s | 0.002547s | byte equality observed |
| weighted_covariance.test | 7 | 0.002624s | 0.002488s | 0.002476s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.027990s | 0.032215s | 0.025405s | byte equality observed |
| weighted_kurtosis.test | 4 | 0.004084s | 0.005404s | 0.003922s | byte equality observed |
| weighted_mean.test | 7 | 0.002534s | 0.002443s | 0.002468s | byte equality observed |
| weighted_median.test | 1 | 1.143988s | 1.260023s | 1.143220s | byte equality observed |
| weighted_moment.test | 6 | 0.002474s | 0.002385s | 0.002424s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.159369s | 0.202088s | 0.139906s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.034767s | 0.039111s | 0.033100s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.030418s | 0.032541s | 0.029679s | byte equality observed |
| weighted_skewness.test | 4 | 0.004023s | 0.005138s | 0.004038s | byte equality observed |
| weighted_sum.test | 7 | 0.002479s | 0.002352s | 0.002446s | byte equality observed |
| weighted_sum_kahan.test | 2 | 0.010167s | 0.015917s | 0.010114s | byte equality observed |
| weighted_tail_mean.test | 1 | 0.023666s | 0.027388s | 0.024169s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.026194s | 0.032255s | 0.026752s | byte equality observed |
| weighted_tail_variate_means.test | 7 | 0.002611s | 0.002435s | 0.002424s | byte equality observed |
| weighted_variance.test | 7 | 0.002780s | 0.002845s | 0.002671s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52006526969).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
