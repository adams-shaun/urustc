# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 0.945257 | 4.748671 | 4.465304 | 0.002916 | 0.002594 | 0.003049 |
| basic_parser.test | RUN | 5.882969 | 114.375999 | 70.868592 | 0.446059 | 0.194142 | 0.700738 |
| conversion.test | RUN | 0.653271 | 1.783059 | 2.321659 | 0.001539 | 0.001650 | 0.001686 |
| doc_background.test | RUN | 0.661661 | 1.834435 | 2.284097 | 0.001871 | 0.001878 | 0.001641 |
| doc_forward_conversion.test | RUN | 0.682594 | 2.124062 | 2.554455 | 0.001710 | 0.001806 | 0.001739 |
| doc_parsing.test | RUN | 0.678628 | 1.961652 | 2.230617 | 0.001984 | 0.002008 | 0.001841 |
| doc_quick_look.test | RUN | 0.886227 | 2.392118 | 3.226576 | 0.001748 | 0.001758 | 0.001687 |
| doc_serializing.test | RUN | 0.607002 | 1.700717 | 2.165084 | 0.001690 | 0.001926 | 0.001905 |
| doc_storage_ptr.test | RUN | 0.614566 | 1.770860 | 2.210665 | 0.001684 | 0.001926 | 0.001600 |
| doc_uses_allocator.test | RUN | 0.629328 | 1.675888 | 2.194588 | 0.001866 | 0.001882 | 0.001691 |
| doc_using_numbers.test | RUN | 0.696454 | 1.746380 | 2.445091 | 0.001804 | 0.001775 | 0.001712 |
| double.test | RUN | 0.746512 | 3.055232 | 2.837426 | 1.418717 | 1.197129 | 1.440418 |
| error.test | RUN | 0.519271 | 1.681059 | 1.629959 | 0.001720 | 0.001825 | 0.001688 |
| fwd.test | RUN | 0.591050 | 1.736393 | 2.058060 | 0.001748 | 0.001810 | 0.001644 |
| json.test | RUN | 0.639382 | 2.016928 | 2.579660 | 0.001807 | 0.001841 | 0.001782 |
| kind.test | RUN | 0.483518 | 1.624468 | 1.730480 | 0.001764 | 0.001897 | 0.001880 |
| memory_resource.test | RUN | 0.678698 | 2.009874 | 2.256830 | 0.001845 | 0.001870 | 0.001784 |
| monotonic_resource.test | RUN | 0.584287 | 1.974458 | 2.134544 | 0.002734 | 0.002358 | 0.002407 |
| natvis.test | RUN | 0.641850 | 1.865777 | 2.146000 | 0.001848 | 0.001930 | 0.001694 |
| null_resource.test | RUN | 0.520928 | 1.634989 | 1.855257 | 0.001851 | 0.001934 | 0.001889 |
| object.test | RUN | 1.062877 | 5.561497 | 4.780297 | 0.006913 | 0.005847 | 0.005696 |
| parse.test | RUN | 0.699264 | 2.823415 | 2.654156 | 0.002401 | 0.002565 | 0.002354 |
| parser.test | RUN | 0.661974 | 2.393394 | 2.474687 | 0.001926 | 0.002070 | 0.001924 |
| pilfer.test | RUN | 0.344422 | 1.088446 | 1.204940 | 0.001774 | 0.001703 | 0.001422 |
| pointer.test | RUN | 0.758340 | 3.266093 | 2.897208 | 0.001936 | 0.002116 | 0.001928 |
| result_for.test | RUN | 0.637719 | 1.949197 | 2.435428 | 0.001486 | 0.001832 | 0.001776 |
| serialize.test | RUN | 0.626482 | 2.024417 | 2.206727 | 0.001872 | 0.002028 | 0.001746 |
| serializer.test | RUN | 0.987788 | 5.739519 | 5.273110 | 0.002739 | 0.002926 | 0.002374 |
| snippets.test | RUN | 1.648407 | 7.656674 | 7.622609 | 0.002082 | 0.002074 | 0.001935 |
| static_resource.test | RUN | 0.624965 | 1.896650 | 2.213484 | 0.001950 | 0.002014 | 0.001848 |
| storage_ptr.test | RUN | 0.651875 | 1.965129 | 2.097178 | 0.001934 | 0.001989 | 0.001809 |
| stream_parser.test | RUN | 0.790772 | 3.638906 | 2.923677 | 0.093766 | 0.123144 | 0.091841 |
| string.test | RUN | 1.366835 | 8.552730 | 7.521892 | 0.002856 | 0.002557 | 0.003006 |
| string_view.test | RUN | 0.387355 | 1.149734 | 1.226347 | 0.001807 | 0.001652 | 0.001710 |
| value.test | RUN | 1.367454 | 9.289727 | 6.907323 | 0.003456 | 0.003208 | 0.004084 |
| value_from.test | RUN | 1.261706 | 5.142301 | 5.554637 | 0.002056 | 0.001896 | 0.001960 |
| value_stack.test | RUN | 0.635260 | 1.729419 | 2.178030 | 0.001799 | 0.001861 | 0.001880 |
| value_to.test | RUN | 2.856601 | 17.333526 | 13.518662 | 0.003145 | 0.003200 | 0.002754 |
| value_ref.test | RUN | 0.705284 | 2.488793 | 2.853562 | 0.001996 | 0.002182 | 0.001882 |
| utf8.test | RUN | 0.522896 | 1.602400 | 1.845243 | 0.001768 | 0.001701 | 0.001733 |
| visit.test | RUN | 0.703884 | 2.561070 | 2.585787 | 0.001708 | 0.001752 | 0.001784 |
| d2s_intrinsics_test.test | RUN | 0.523156 | 1.542898 | 1.824346 | 0.001754 | 0.001793 | 0.001868 |
| d2s_table_test.test | RUN | 0.530922 | 1.681558 | 1.892197 | 0.001845 | 0.001872 | 0.001864 |
| d2s_test.test | RUN | 0.576441 | 2.007576 | 2.113133 | 0.001872 | 0.001905 | 0.001882 |
| parse_into.test | RUN | 18.836710 | 145.450189 | 88.934586 | 0.002914 | 0.002816 | 0.002669 |
| limits.test | RUN | 2.127951 | 12.696922 | 9.535759 | 0.002164 | 0.002094 | 0.002104 |
| header_only.test | RUN | 1.425806 | 9.882240 | 6.888725 | 0.001797 | 0.001876 | 0.001682 |
| no_exceptions.test | RUN | 1.981957 | 10.979089 | 8.998834 | 0.001881 | 0.001812 | 0.001815 |
| intrusive_macros.test | RUN | 1.657486 | 10.635649 | 7.539539 | 0.001668 | 0.001778 | 0.001517 |
| _gdb-printers.test | RUN | 0.295421 | 0.776318 | 0.855771 | 0.179961 | 0.284022 | 0.200584 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.901× | 0.907×, 0.895× | 1.012× |
| clang | 1.097× | 1.093×, 1.100× | 1.015× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52804612523).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 10 | 0.001651s | 0.001507s | 0.001596s | native test oracle; output varies |
| basic_parser.test | 1 | 0.297215s | 0.211557s | 0.450964s | native test oracle; output varies |
| conversion.test | 10 | 0.000941s | 0.000956s | 0.000947s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.000941s | 0.000946s | 0.000947s | byte equality observed |
| d2s_table_test.test | 10 | 0.000966s | 0.000969s | 0.000969s | byte equality observed |
| d2s_test.test | 10 | 0.001011s | 0.001023s | 0.001005s | byte equality observed |
| doc_background.test | 10 | 0.000974s | 0.000954s | 0.000938s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.000985s | 0.000996s | 0.000978s | byte equality observed |
| doc_parsing.test | 10 | 0.001017s | 0.001014s | 0.000983s | byte equality observed |
| doc_quick_look.test | 10 | 0.000983s | 0.000998s | 0.000969s | byte equality observed |
| doc_serializing.test | 10 | 0.000984s | 0.000968s | 0.000948s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.000975s | 0.000981s | 0.000981s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.000973s | 0.000960s | 0.000950s | byte equality observed |
| doc_using_numbers.test | 10 | 0.000968s | 0.000962s | 0.000954s | byte equality observed |
| double.test | 1 | 0.897898s | 0.832709s | 0.884278s | native test oracle; output varies |
| error.test | 10 | 0.001033s | 0.000992s | 0.001040s | byte equality observed |
| fwd.test | 10 | 0.000949s | 0.000948s | 0.000966s | byte equality observed |
| header_only.test | 10 | 0.000939s | 0.000941s | 0.000946s | byte equality observed |
| intrusive_macros.test | 10 | 0.000980s | 0.000979s | 0.000980s | byte equality observed |
| json.test | 10 | 0.000952s | 0.000989s | 0.000975s | byte equality observed |
| kind.test | 10 | 0.000973s | 0.000980s | 0.000991s | byte equality observed |
| limits.test | 10 | 0.001145s | 0.001153s | 0.001151s | byte equality observed |
| memory_resource.test | 10 | 0.000987s | 0.001013s | 0.000985s | byte equality observed |
| monotonic_resource.test | 10 | 0.001383s | 0.001300s | 0.001376s | byte equality observed |
| natvis.test | 10 | 0.001007s | 0.000997s | 0.001003s | byte equality observed |
| no_exceptions.test | 10 | 0.000980s | 0.000982s | 0.000978s | byte equality observed |
| null_resource.test | 10 | 0.001017s | 0.001020s | 0.001014s | byte equality observed |
| object.test | 5 | 0.003974s | 0.003172s | 0.003783s | native test oracle; output varies |
| parse.test | 10 | 0.001387s | 0.001368s | 0.001369s | byte equality observed |
| parse_into.test | 8 | 0.002205s | 0.002129s | 0.002056s | native test oracle; output varies |
| parser.test | 10 | 0.001074s | 0.001076s | 0.001103s | byte equality observed |
| pilfer.test | 10 | 0.000937s | 0.000964s | 0.000944s | byte equality observed |
| pointer.test | 10 | 0.001131s | 0.001145s | 0.001132s | byte equality observed |
| result_for.test | 10 | 0.000945s | 0.000972s | 0.000939s | byte equality observed |
| serialize.test | 10 | 0.001017s | 0.001020s | 0.000989s | byte equality observed |
| serializer.test | 10 | 0.001613s | 0.001616s | 0.001600s | byte equality observed |
| snippets.test | 10 | 0.001157s | 0.001152s | 0.001134s | byte equality observed |
| static_resource.test | 10 | 0.001034s | 0.001038s | 0.001018s | byte equality observed |
| storage_ptr.test | 10 | 0.001014s | 0.001029s | 0.000986s | byte equality observed |
| stream_parser.test | 1 | 0.051535s | 0.064972s | 0.045948s | native test oracle; output varies |
| string.test | 8 | 0.001640s | 0.001436s | 0.001607s | byte equality observed |
| string_view.test | 10 | 0.000966s | 0.000972s | 0.000943s | byte equality observed |
| utf8.test | 10 | 0.000962s | 0.000971s | 0.000948s | byte equality observed |
| value.test | 8 | 0.002042s | 0.001865s | 0.002279s | native test oracle; output varies |
| value_from.test | 10 | 0.001132s | 0.001125s | 0.001106s | byte equality observed |
| value_ref.test | 10 | 0.001020s | 0.001015s | 0.000999s | byte equality observed |
| value_stack.test | 10 | 0.000996s | 0.000992s | 0.000982s | byte equality observed |
| value_to.test | 10 | 0.001696s | 0.001707s | 0.001701s | native test oracle; output varies |
| visit.test | 10 | 0.000975s | 0.000992s | 0.000984s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52804612523).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
