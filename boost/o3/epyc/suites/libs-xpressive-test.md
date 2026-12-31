# libs/xpressive/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| regress.test | RUN | 3.685751 | 23.166852 | 19.343572 | 0.015904 | 0.019582 | 0.013640 |
| regress_u.test | RUN | 3.803851 | 23.795159 | 19.870855 | 0.014926 | 0.018112 | 0.013696 |
| c_traits.test | RUN | 3.689468 | 22.736658 | 18.842154 | 0.010298 | 0.015337 | 0.011015 |
| c_traits_u.test | RUN | 3.769967 | 23.542492 | 19.142200 | 0.011716 | 0.016932 | 0.011836 |
| test1.test | RUN | 1.397683 | 5.986126 | 6.152831 | 0.003499 | 0.003718 | 0.003830 |
| test2.test | RUN | 1.906668 | 8.473929 | 8.546203 | 0.003751 | 0.003685 | 0.003958 |
| test3.test | RUN | 1.849832 | 8.450234 | 8.762395 | 0.003351 | 0.003774 | 0.003923 |
| test4.test | RUN | 1.607553 | 6.987430 | 7.338358 | 0.003570 | 0.003715 | 0.003832 |
| test5.test | RUN | 1.741185 | 7.601333 | 7.862551 | 0.003347 | 0.003654 | 0.003890 |
| test6.test | RUN | 1.558741 | 6.416001 | 6.768399 | 0.003679 | 0.003890 | 0.003465 |
| test7.test | RUN | 1.489249 | 6.550367 | 6.696334 | 0.003453 | 0.003948 | 0.003255 |
| test8.test | RUN | 1.470222 | 6.303706 | 6.493073 | 0.003528 | 0.003709 | 0.003203 |
| test9.test | RUN | 1.638065 | 6.899116 | 7.247526 | 0.003667 | 0.003662 | 0.003143 |
| test10.test | RUN | 1.566223 | 6.550087 | 6.722986 | 0.003814 | 0.003407 | 0.003454 |
| test11.test | RUN | 1.511345 | 6.220539 | 6.709955 | 0.003455 | 0.003619 | 0.003546 |
| test1u.test | RUN | 1.408536 | 5.936627 | 5.933140 | 0.003685 | 0.003567 | 0.003768 |
| test2u.test | RUN | 1.927216 | 8.626704 | 8.762695 | 0.003677 | 0.003730 | 0.003474 |
| test3u.test | RUN | 1.947876 | 8.818726 | 8.927650 | 0.003579 | 0.003703 | 0.004033 |
| test4u.test | RUN | 1.631787 | 6.884098 | 7.288889 | 0.003578 | 0.004000 | 0.004046 |
| test5u.test | RUN | 1.780878 | 7.624288 | 8.037921 | 0.003999 | 0.004071 | 0.004052 |
| test6u.test | RUN | 1.621357 | 6.363747 | 6.878895 | 0.003769 | 0.003901 | 0.003226 |
| test7u.test | RUN | 1.565009 | 6.647046 | 6.961697 | 0.003484 | 0.003604 | 0.003798 |
| test8u.test | RUN | 1.488363 | 6.309704 | 6.533638 | 0.003532 | 0.003643 | 0.003820 |
| test9u.test | RUN | 1.638487 | 6.915280 | 7.412164 | 0.003586 | 0.003792 | 0.003697 |
| test10u.test | RUN | 1.614957 | 6.521198 | 6.805732 | 0.003722 | 0.003504 | 0.003687 |
| test11u.test | RUN | 1.622835 | 6.355139 | 7.054375 | 0.003696 | 0.003617 | 0.003461 |
| misc1.test | RUN | 2.834899 | 16.045273 | 14.661336 | 0.004606 | 0.004957 | 0.004906 |
| misc2.test | RUN | 2.827309 | 15.153120 | 14.210458 | 0.004365 | 0.005866 | 0.004302 |
| test_format.test | RUN | 2.956016 | 18.450113 | 16.324262 | 0.003917 | 0.003866 | 0.003563 |
| test_cycles.test | RUN | 1.365178 | 5.802857 | 5.582032 | 0.003570 | 0.003512 | 0.003652 |
| test_non_char.test | RUN | 2.379417 | 13.035757 | 12.536722 | 0.004127 | 0.003739 | 0.004202 |
| test_static.test | RUN | 1.275822 | 5.326371 | 5.165171 | 0.003775 | 0.003330 | 0.003832 |
| test_actions.test | RUN | 2.869309 | 15.672813 | 15.108101 | 0.006170 | 0.005353 | 0.004913 |
| test_assert.test | RUN | 1.757482 | 6.977002 | 7.375688 | 0.004020 | 0.004027 | 0.004046 |
| test_assert_with_placeholder.test | RUN | 1.599167 | 6.185909 | 6.695151 | 0.003870 | 0.003313 | 0.003763 |
| test_symbols.test | RUN | 2.998885 | 15.339790 | 17.140518 | 0.005434 | 0.005166 | 0.005432 |
| test_dynamic.test | RUN | 2.001470 | 10.603135 | 9.902828 | 0.003897 | 0.003745 | 0.003882 |
| test_dynamic_grammar.test | RUN | 2.135118 | 11.126944 | 10.164733 | 0.004008 | 0.004025 | 0.004260 |
| test_skip.test | RUN | 2.381449 | 11.139842 | 11.822622 | 0.003874 | 0.003881 | 0.004187 |
| multiple_defs.test | LINK | 3.958972 | 20.548959 | 19.728111 | — | — | — |
| test_basic_regex.test | COMPILE | 0.842415 | 1.775078 | 2.884051 | — | — | — |
| test_match_results.test | COMPILE | 0.563683 | 1.189802 | 1.867529 | — | — | — |
| test_regex_algorithms.test | COMPILE | 0.564996 | 1.248007 | 1.999809 | — | — | — |
| test_regex_compiler.test | COMPILE | 0.856268 | 1.986669 | 2.902411 | — | — | — |
| test_regex_constants.test | COMPILE | 0.049011 | 0.084372 | 0.090638 | — | — | — |
| test_regex_error.test | COMPILE | 0.332231 | 0.666066 | 1.060540 | — | — | — |
| test_regex_iterator.test | COMPILE | 0.571904 | 1.234814 | 1.843669 | — | — | — |
| test_regex_primitives.test | COMPILE | 0.872027 | 1.909634 | 2.381686 | — | — | — |
| test_regex_token_iterator.test | COMPILE | 0.579155 | 1.215764 | 1.965792 | — | — | — |
| test_regex_traits.test | COMPILE | 0.333117 | 0.647489 | 1.049988 | — | — | — |
| test_sub_match.test | COMPILE | 0.267305 | 0.534634 | 0.612444 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.125× | 1.120×, 1.130× | 1.000× |
| clang | 0.947× | 0.958×, 0.937× | 0.993× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52806522475).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| c_traits.test | 2 | 0.009496s | 0.014582s | 0.009168s | byte equality observed |
| c_traits_u.test | 2 | 0.011244s | 0.015317s | 0.009618s | byte equality observed |
| misc1.test | 7 | 0.003320s | 0.003348s | 0.003368s | byte equality observed |
| misc2.test | 8 | 0.003019s | 0.002935s | 0.002986s | byte equality observed |
| regress.test | 2 | 0.013495s | 0.017130s | 0.011040s | byte equality observed |
| regress_u.test | 2 | 0.013579s | 0.017813s | 0.012136s | byte equality observed |
| test1.test | 8 | 0.002647s | 0.002662s | 0.002582s | byte equality observed |
| test10.test | 8 | 0.002572s | 0.002541s | 0.002521s | byte equality observed |
| test10u.test | 9 | 0.002594s | 0.002637s | 0.002619s | byte equality observed |
| test11.test | 8 | 0.002577s | 0.002701s | 0.002536s | byte equality observed |
| test11u.test | 8 | 0.002594s | 0.002652s | 0.002569s | byte equality observed |
| test1u.test | 8 | 0.002622s | 0.002704s | 0.002550s | byte equality observed |
| test2.test | 8 | 0.002674s | 0.002717s | 0.002614s | byte equality observed |
| test2u.test | 8 | 0.002627s | 0.002765s | 0.002636s | byte equality observed |
| test3.test | 8 | 0.002681s | 0.002719s | 0.002613s | byte equality observed |
| test3u.test | 8 | 0.002725s | 0.002756s | 0.002631s | byte equality observed |
| test4.test | 7 | 0.002660s | 0.002663s | 0.002544s | byte equality observed |
| test4u.test | 8 | 0.002646s | 0.002703s | 0.002522s | byte equality observed |
| test5.test | 8 | 0.002632s | 0.002670s | 0.002544s | byte equality observed |
| test5u.test | 8 | 0.002654s | 0.002693s | 0.002602s | byte equality observed |
| test6.test | 9 | 0.002644s | 0.002635s | 0.002598s | byte equality observed |
| test6u.test | 9 | 0.002609s | 0.002679s | 0.002633s | byte equality observed |
| test7.test | 7 | 0.002663s | 0.002648s | 0.002533s | byte equality observed |
| test7u.test | 8 | 0.002642s | 0.002646s | 0.002569s | byte equality observed |
| test8.test | 9 | 0.002637s | 0.002667s | 0.002553s | byte equality observed |
| test8u.test | 8 | 0.002622s | 0.002684s | 0.002558s | byte equality observed |
| test9.test | 8 | 0.002634s | 0.002614s | 0.002517s | byte equality observed |
| test9u.test | 8 | 0.002602s | 0.002686s | 0.002576s | byte equality observed |
| test_actions.test | 7 | 0.003472s | 0.003491s | 0.003431s | byte equality observed |
| test_assert.test | 7 | 0.002801s | 0.002892s | 0.002716s | byte equality observed |
| test_assert_with_placeholder.test | 9 | 0.002565s | 0.002543s | 0.002525s | byte equality observed |
| test_cycles.test | 8 | 0.002625s | 0.002625s | 0.002540s | byte equality observed |
| test_dynamic.test | 9 | 0.002641s | 0.002635s | 0.002519s | byte equality observed |
| test_dynamic_grammar.test | 8 | 0.002813s | 0.002780s | 0.002744s | byte equality observed |
| test_format.test | 8 | 0.002691s | 0.002712s | 0.002667s | byte equality observed |
| test_non_char.test | 8 | 0.002745s | 0.002716s | 0.002631s | byte equality observed |
| test_skip.test | 9 | 0.002514s | 0.002484s | 0.002419s | byte equality observed |
| test_static.test | 9 | 0.002472s | 0.002464s | 0.002386s | byte equality observed |
| test_symbols.test | 7 | 0.003104s | 0.003203s | 0.003193s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52806522475).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
