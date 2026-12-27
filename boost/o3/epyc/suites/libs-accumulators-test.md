# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.987674 | 2.723537 | 3.445574 | 0.004907 | 0.004228 | 0.004083 |
| covariance.test | RUN | 1.885618 | 6.577606 | 8.758910 | 0.003872 | 0.004244 | 0.004126 |
| droppable.test | RUN | 1.186708 | 3.669002 | 4.605572 | 0.003973 | 0.004270 | 0.004147 |
| error_of.test | RUN | 1.342301 | 3.541675 | 5.074498 | 0.003922 | 0.004248 | 0.003765 |
| extended_p_square.test | RUN | 1.380915 | 4.384590 | 5.148306 | 0.005822 | 0.006023 | 0.005540 |
| extended_p_square_quantile.test | RUN | 1.762751 | 6.821550 | 7.286409 | 0.011863 | 0.011936 | 0.010708 |
| external_accumulator.test | RUN | 1.131745 | 3.530237 | 4.432754 | 0.003854 | 0.004025 | 0.003364 |
| external_weights.test | RUN | 1.005830 | 2.656579 | 3.611049 | 0.003589 | 0.003591 | 0.003745 |
| kurtosis.test | RUN | 1.570739 | 4.296162 | 5.908198 | 0.005692 | 0.005743 | 0.005535 |
| max.test | RUN | 0.948484 | 2.608128 | 3.366723 | 0.005302 | 0.003823 | 0.004015 |
| mean.test | RUN | 1.300066 | 3.711631 | 4.841432 | 0.003778 | 0.004475 | 0.003619 |
| median.test | RUN | 1.721179 | 6.969885 | 7.296830 | 0.163304 | 0.165522 | 0.148486 |
| min.test | RUN | 0.980536 | 2.578605 | 3.361408 | 0.003768 | 0.004017 | 0.003635 |
| moment.test | RUN | 1.130592 | 3.017577 | 4.139358 | 0.004169 | 0.003938 | 0.003567 |
| p_square_cumul_dist.test | RUN | 1.446463 | 5.069731 | 5.574313 | 1.194334 | 1.281381 | 1.053773 |
| p_square_quantile.test | RUN | 1.291143 | 4.512095 | 4.841561 | 0.034846 | 0.038781 | 0.033227 |
| reference.test | RUN | 1.101453 | 3.007945 | 3.659381 | 0.003543 | 0.004019 | 0.003423 |
| rolling_count.test | RUN | 1.147144 | 3.071292 | 4.148721 | 0.003857 | 0.004128 | 0.003718 |
| rolling_sum.test | RUN | 0.974953 | 3.280207 | 4.134482 | 0.004188 | 0.004188 | 0.003798 |
| rolling_mean.test | RUN | 1.493769 | 6.026503 | 6.643885 | 0.004418 | 0.004383 | 0.003821 |
| rolling_variance.test | RUN | 1.679363 | 6.767534 | 7.586806 | 0.003926 | 0.004035 | 0.004168 |
| rolling_moment.test | RUN | 1.360876 | 4.108758 | 5.133843 | 0.004157 | 0.004192 | 0.004028 |
| skewness.test | RUN | 1.493506 | 4.142430 | 5.625567 | 0.005373 | 0.005613 | 0.005265 |
| sum.test | RUN | 1.023257 | 2.913582 | 3.606110 | 0.004139 | 0.004184 | 0.004068 |
| sum_kahan.test | RUN | 1.103211 | 3.133923 | 3.860190 | 0.019481 | 0.031804 | 0.019703 |
| tail.test | RUN | 1.172414 | 4.224142 | 4.403436 | 0.004019 | 0.004244 | 0.003750 |
| tail_mean.test | RUN | 1.644886 | 4.891293 | 6.364177 | 0.026181 | 0.036438 | 0.027111 |
| tail_quantile.test | RUN | 1.333658 | 4.222776 | 5.135047 | 0.030910 | 0.045048 | 0.029367 |
| variance.test | RUN | 1.299444 | 3.683919 | 4.784761 | 0.004110 | 0.004100 | 0.004215 |
| vector.test | RUN | 1.392817 | 4.385350 | 5.845892 | 0.003804 | 0.003982 | 0.003896 |
| weighted_covariance.test | RUN | 1.861705 | 6.680788 | 9.022604 | 0.003593 | 0.003614 | 0.003810 |
| weighted_extended_p_square.test | RUN | 1.281606 | 4.106330 | 4.670412 | 0.030173 | 0.030641 | 0.026709 |
| weighted_kurtosis.test | RUN | 1.494679 | 4.108046 | 5.687432 | 0.004780 | 0.006295 | 0.005193 |
| weighted_mean.test | RUN | 1.255500 | 3.669863 | 4.884332 | 0.003479 | 0.003766 | 0.003747 |
| weighted_median.test | RUN | 1.604808 | 4.937551 | 6.285809 | 1.295183 | 1.392808 | 1.289788 |
| weighted_moment.test | RUN | 1.030750 | 2.658786 | 3.700337 | 0.003823 | 0.003861 | 0.004018 |
| weighted_p_square_cumul_dist.test | RUN | 1.262405 | 4.162532 | 4.270021 | 0.156454 | 0.165655 | 0.138305 |
| weighted_p_square_quantile.test | RUN | 1.220573 | 4.067322 | 4.219673 | 0.037202 | 0.041139 | 0.036829 |
| weighted_skewness.test | RUN | 1.401351 | 3.713093 | 5.529115 | 0.005427 | 0.006280 | 0.005237 |
| weighted_sum.test | RUN | 0.871997 | 2.234128 | 2.907859 | 0.003517 | 0.003604 | 0.003745 |
| weighted_sum_kahan.test | RUN | 0.793424 | 2.507430 | 3.194985 | 0.011402 | 0.017674 | 0.011586 |
| weighted_variance.test | RUN | 1.566524 | 4.528635 | 6.190011 | 0.003565 | 0.003887 | 0.003956 |
| valarray.test | RUN | 1.447269 | 4.109238 | 5.681264 | 0.003856 | 0.003549 | 0.003985 |
| tail_variate_means.test | RUN | 1.859558 | 6.659410 | 7.971762 | 0.003754 | 0.003931 | 0.003856 |
| pot_quantile.test | RUN | 2.310840 | 7.343929 | 9.656498 | 0.014310 | 0.014046 | 0.013840 |
| weighted_pot_quantile.test | RUN | 2.416355 | 7.201622 | 9.580822 | 0.029637 | 0.037234 | 0.033891 |
| weighted_tail_mean.test | RUN | 2.084176 | 5.684796 | 8.151446 | 0.026266 | 0.034317 | 0.029790 |
| weighted_tail_quantile.test | RUN | 2.010289 | 5.406464 | 7.222708 | 0.027055 | 0.028775 | 0.022797 |
| weighted_tail_variate_means.test | RUN | 2.190085 | 5.725493 | 7.966799 | 0.002774 | 0.002744 | 0.002338 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.129× | 1.144×, 1.114× | 1.005× |
| clang | 0.966× | 0.967×, 0.966× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52090319098).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.003093s | 0.002892s | 0.002920s | byte equality observed |
| covariance.test | 1 | 0.003027s | 0.002877s | 0.002899s | byte equality observed |
| droppable.test | 1 | 0.002980s | 0.002962s | 0.002903s | byte equality observed |
| error_of.test | 1 | 0.002853s | 0.002856s | 0.002751s | byte equality observed |
| extended_p_square.test | 4 | 0.004519s | 0.004593s | 0.004340s | byte equality observed |
| extended_p_square_quantile.test | 2 | 0.010535s | 0.010147s | 0.008703s | byte equality observed |
| external_accumulator.test | 5 | 0.002730s | 0.002637s | 0.002657s | byte equality observed |
| external_weights.test | 4 | 0.002537s | 0.002477s | 0.002479s | byte equality observed |
| kurtosis.test | 4 | 0.004211s | 0.004774s | 0.004010s | byte equality observed |
| max.test | 6 | 0.002651s | 0.002557s | 0.002623s | byte equality observed |
| mean.test | 5 | 0.002690s | 0.002641s | 0.002677s | byte equality observed |
| median.test | 1 | 0.156618s | 0.165092s | 0.142042s | byte equality observed |
| min.test | 6 | 0.002607s | 0.002521s | 0.002537s | byte equality observed |
| moment.test | 5 | 0.002604s | 0.002525s | 0.002515s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.971459s | 1.130455s | 0.905849s | byte equality observed |
| p_square_quantile.test | 1 | 0.033897s | 0.035088s | 0.030875s | byte equality observed |
| pot_quantile.test | 2 | 0.012011s | 0.013356s | 0.011895s | byte equality observed |
| reference.test | 6 | 0.002604s | 0.002549s | 0.002523s | byte equality observed |
| rolling_count.test | 6 | 0.002610s | 0.002505s | 0.002509s | byte equality observed |
| rolling_mean.test | 6 | 0.002697s | 0.002632s | 0.002596s | byte equality observed |
| rolling_moment.test | 7 | 0.002708s | 0.002630s | 0.002629s | byte equality observed |
| rolling_sum.test | 5 | 0.002642s | 0.002524s | 0.002527s | byte equality observed |
| rolling_variance.test | 6 | 0.002707s | 0.002624s | 0.002642s | byte equality observed |
| skewness.test | 4 | 0.003920s | 0.004619s | 0.003930s | byte equality observed |
| sum.test | 7 | 0.002572s | 0.002502s | 0.002440s | byte equality observed |
| sum_kahan.test | 1 | 0.018274s | 0.029780s | 0.018169s | byte equality observed |
| tail.test | 6 | 0.002616s | 0.002487s | 0.002498s | byte equality observed |
| tail_mean.test | 1 | 0.024503s | 0.030734s | 0.024907s | byte equality observed |
| tail_quantile.test | 1 | 0.028726s | 0.037041s | 0.028675s | byte equality observed |
| tail_variate_means.test | 7 | 0.002599s | 0.002388s | 0.002536s | byte equality observed |
| valarray.test | 4 | 0.002521s | 0.002417s | 0.002491s | byte equality observed |
| variance.test | 7 | 0.002672s | 0.002577s | 0.002631s | byte equality observed |
| vector.test | 4 | 0.002512s | 0.002451s | 0.002468s | byte equality observed |
| weighted_covariance.test | 6 | 0.002488s | 0.002475s | 0.002447s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.028216s | 0.032144s | 0.025201s | byte equality observed |
| weighted_kurtosis.test | 2 | 0.003872s | 0.005293s | 0.003863s | byte equality observed |
| weighted_mean.test | 8 | 0.002441s | 0.002384s | 0.002374s | byte equality observed |
| weighted_median.test | 1 | 1.142683s | 1.256674s | 1.140890s | byte equality observed |
| weighted_moment.test | 8 | 0.002390s | 0.002323s | 0.002363s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.150739s | 0.200750s | 0.141138s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.034644s | 0.038851s | 0.033014s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.029693s | 0.031935s | 0.029340s | byte equality observed |
| weighted_skewness.test | 4 | 0.003848s | 0.005016s | 0.003833s | byte equality observed |
| weighted_sum.test | 7 | 0.002378s | 0.002321s | 0.002329s | byte equality observed |
| weighted_sum_kahan.test | 2 | 0.010060s | 0.015758s | 0.009969s | byte equality observed |
| weighted_tail_mean.test | 1 | 0.023093s | 0.026660s | 0.025751s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.025837s | 0.032181s | 0.027884s | byte equality observed |
| weighted_tail_variate_means.test | 5 | 0.002446s | 0.002385s | 0.002459s | byte equality observed |
| weighted_variance.test | 4 | 0.002689s | 0.002787s | 0.002695s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52090319098).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
