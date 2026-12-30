# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 0.817913 | 4.024542 | 3.842462 | 0.002830 | 0.002515 | 0.002325 |
| basic_parser.test | RUN | 5.099797 | 117.007727 | 74.926992 | 0.334937 | 0.153020 | 0.342831 |
| conversion.test | RUN | 0.584346 | 1.537009 | 1.830909 | 0.001624 | 0.001591 | 0.001678 |
| doc_background.test | RUN | 0.587297 | 1.495561 | 1.816183 | 0.002007 | 0.001860 | 0.001729 |
| doc_forward_conversion.test | RUN | 0.626615 | 1.746423 | 2.128778 | 0.001524 | 0.001754 | 0.001561 |
| doc_parsing.test | RUN | 0.625126 | 1.678071 | 1.843733 | 0.002116 | 0.001955 | 0.001910 |
| doc_quick_look.test | RUN | 0.779512 | 2.028849 | 2.468899 | 0.001879 | 0.001738 | 0.001945 |
| doc_serializing.test | RUN | 0.551020 | 1.451591 | 1.697691 | 0.001854 | 0.001505 | 0.001932 |
| doc_storage_ptr.test | RUN | 0.536909 | 1.514336 | 1.776617 | 0.001740 | 0.001690 | 0.001842 |
| doc_uses_allocator.test | RUN | 0.553051 | 1.482395 | 1.723625 | 0.002052 | 0.001926 | 0.001966 |
| doc_using_numbers.test | RUN | 0.596926 | 1.489514 | 1.940284 | 0.001656 | 0.001752 | 0.001960 |
| double.test | RUN | 0.657718 | 2.464651 | 2.095683 | 1.051292 | 1.016552 | 1.130601 |
| error.test | RUN | 0.462730 | 1.418867 | 1.413075 | 0.001867 | 0.001764 | 0.001908 |
| fwd.test | RUN | 0.537150 | 1.391389 | 1.748727 | 0.001940 | 0.001738 | 0.001834 |
| json.test | RUN | 0.565300 | 1.625054 | 2.114879 | 0.001826 | 0.001832 | 0.001863 |
| kind.test | RUN | 0.440113 | 1.361253 | 1.335738 | 0.001938 | 0.001892 | 0.001906 |
| memory_resource.test | RUN | 0.656680 | 1.760167 | 1.969787 | 0.001868 | 0.001926 | 0.001992 |
| monotonic_resource.test | RUN | 0.541285 | 1.631254 | 1.695399 | 0.002173 | 0.002370 | 0.002428 |
| natvis.test | RUN | 0.548090 | 1.604658 | 1.792296 | 0.001872 | 0.001724 | 0.001984 |
| null_resource.test | RUN | 0.441835 | 1.380971 | 1.418440 | 0.001893 | 0.002098 | 0.002062 |
| object.test | RUN | 0.939609 | 4.755860 | 4.184483 | 0.005466 | 0.004930 | 0.005745 |
| parse.test | RUN | 0.609012 | 2.422984 | 2.133974 | 0.002170 | 0.002424 | 0.002638 |
| parser.test | RUN | 0.640349 | 2.040661 | 1.956203 | 0.001844 | 0.002046 | 0.002072 |
| pilfer.test | RUN | 0.296083 | 0.920043 | 1.000167 | 0.001812 | 0.001578 | 0.001716 |
| pointer.test | RUN | 0.662950 | 2.708106 | 2.313573 | 0.002054 | 0.002102 | 0.002159 |
| result_for.test | RUN | 0.547121 | 1.644246 | 1.976561 | 0.001423 | 0.001894 | 0.001888 |
| serialize.test | RUN | 0.545723 | 1.816162 | 1.665232 | 0.001957 | 0.001966 | 0.001922 |
| serializer.test | RUN | 0.846791 | 4.962668 | 4.215095 | 0.002848 | 0.002878 | 0.002800 |
| snippets.test | RUN | 1.465181 | 7.083101 | 6.755611 | 0.002280 | 0.002096 | 0.002071 |
| static_resource.test | RUN | 0.552720 | 1.630863 | 1.777694 | 0.002068 | 0.001972 | 0.002117 |
| storage_ptr.test | RUN | 0.565639 | 1.679659 | 1.796291 | 0.003090 | 0.002010 | 0.002065 |
| stream_parser.test | RUN | 0.707345 | 2.931913 | 2.586862 | 0.075288 | 0.075540 | 0.071100 |
| string.test | RUN | 1.204411 | 7.801465 | 7.065247 | 0.002940 | 0.002467 | 0.002838 |
| string_view.test | RUN | 0.336061 | 0.908803 | 1.080780 | 0.001502 | 0.001776 | 0.002233 |
| value.test | RUN | 1.195145 | 7.735666 | 5.538632 | 0.003274 | 0.002679 | 0.003324 |
| value_from.test | RUN | 1.132273 | 4.953902 | 4.926372 | 0.002148 | 0.002057 | 0.002210 |
| value_stack.test | RUN | 0.543573 | 1.491871 | 1.584827 | 0.001729 | 0.001954 | 0.001908 |
| value_to.test | RUN | 2.562458 | 15.164033 | 13.412515 | 0.003009 | 0.002792 | 0.003283 |
| value_ref.test | RUN | 0.603428 | 2.055606 | 2.011381 | 0.001920 | 0.001883 | 0.001858 |
| utf8.test | RUN | 0.456265 | 1.406386 | 1.393849 | 0.001948 | 0.001931 | 0.001923 |
| visit.test | RUN | 0.628468 | 2.222138 | 2.006529 | 0.002020 | 0.001930 | 0.001957 |
| d2s_intrinsics_test.test | RUN | 0.468243 | 1.301750 | 1.359755 | 0.001931 | 0.001460 | 0.001825 |
| d2s_table_test.test | RUN | 0.480336 | 1.439541 | 1.294114 | 0.001966 | 0.001807 | 0.001800 |
| d2s_test.test | RUN | 0.481843 | 1.761368 | 1.582961 | 0.001889 | 0.002020 | 0.001993 |
| parse_into.test | RUN | 16.990274 | 133.980009 | 80.943884 | 0.003300 | 0.003150 | 0.003054 |
| limits.test | RUN | 1.838822 | 10.921710 | 8.412203 | 0.002239 | 0.002126 | 0.002187 |
| header_only.test | RUN | 1.223046 | 8.230343 | 6.017855 | 0.001869 | 0.001814 | 0.001839 |
| no_exceptions.test | RUN | 1.756928 | 9.733573 | 8.072543 | 0.001924 | 0.001903 | 0.001922 |
| intrusive_macros.test | RUN | 1.473720 | 8.636371 | 7.105540 | 0.001854 | 0.001663 | 0.001858 |
| _gdb-printers.test | RUN | 0.250699 | 0.677461 | 0.832125 | 0.162567 | 0.276818 | 0.235844 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.886× | 0.896×, 0.876× | 1.041× |
| clang | 1.091× | 1.105×, 1.077× | 0.977× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52757045225).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 10 | 0.001533s | 0.001388s | 0.001435s | byte equality observed |
| basic_parser.test | 1 | 0.207840s | 0.167516s | 0.350495s | native test oracle; output varies |
| conversion.test | 10 | 0.000932s | 0.000938s | 0.000933s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.000921s | 0.000942s | 0.000926s | byte equality observed |
| d2s_table_test.test | 10 | 0.000964s | 0.000963s | 0.000931s | byte equality observed |
| d2s_test.test | 10 | 0.001055s | 0.001022s | 0.001000s | byte equality observed |
| doc_background.test | 10 | 0.000975s | 0.000928s | 0.000921s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.000986s | 0.000975s | 0.000931s | byte equality observed |
| doc_parsing.test | 10 | 0.001010s | 0.000982s | 0.000945s | byte equality observed |
| doc_quick_look.test | 10 | 0.000971s | 0.000958s | 0.000933s | byte equality observed |
| doc_serializing.test | 10 | 0.000956s | 0.000947s | 0.000915s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.000971s | 0.000956s | 0.000935s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.000967s | 0.000957s | 0.000916s | byte equality observed |
| doc_using_numbers.test | 10 | 0.000973s | 0.000958s | 0.000911s | byte equality observed |
| double.test | 1 | 0.744223s | 0.676260s | 0.711025s | native test oracle; output varies |
| error.test | 10 | 0.001133s | 0.000959s | 0.001064s | byte equality observed |
| fwd.test | 10 | 0.000966s | 0.000913s | 0.000885s | byte equality observed |
| header_only.test | 10 | 0.000929s | 0.000903s | 0.000858s | byte equality observed |
| intrusive_macros.test | 10 | 0.000982s | 0.000966s | 0.000914s | byte equality observed |
| json.test | 10 | 0.000943s | 0.000969s | 0.000894s | byte equality observed |
| kind.test | 10 | 0.000967s | 0.000981s | 0.000949s | byte equality observed |
| limits.test | 10 | 0.001154s | 0.001121s | 0.001052s | byte equality observed |
| memory_resource.test | 10 | 0.000983s | 0.000965s | 0.000951s | byte equality observed |
| monotonic_resource.test | 10 | 0.001345s | 0.001290s | 0.001257s | byte equality observed |
| natvis.test | 10 | 0.000985s | 0.000993s | 0.000933s | byte equality observed |
| no_exceptions.test | 10 | 0.000974s | 0.000964s | 0.000938s | byte equality observed |
| null_resource.test | 10 | 0.000994s | 0.001019s | 0.000968s | byte equality observed |
| object.test | 6 | 0.003273s | 0.002713s | 0.003002s | native test oracle; output varies |
| parse.test | 10 | 0.001423s | 0.001380s | 0.001262s | byte equality observed |
| parse_into.test | 7 | 0.002573s | 0.002687s | 0.002164s | native test oracle; output varies |
| parser.test | 10 | 0.001096s | 0.001119s | 0.001099s | byte equality observed |
| pilfer.test | 10 | 0.000934s | 0.000972s | 0.000914s | byte equality observed |
| pointer.test | 10 | 0.001093s | 0.001125s | 0.001090s | byte equality observed |
| result_for.test | 10 | 0.000922s | 0.000955s | 0.000920s | byte equality observed |
| serialize.test | 10 | 0.000984s | 0.000997s | 0.000963s | byte equality observed |
| serializer.test | 10 | 0.001541s | 0.001567s | 0.001511s | byte equality observed |
| snippets.test | 10 | 0.001138s | 0.001145s | 0.001115s | byte equality observed |
| static_resource.test | 10 | 0.001010s | 0.000996s | 0.000997s | byte equality observed |
| storage_ptr.test | 10 | 0.001004s | 0.000983s | 0.000953s | byte equality observed |
| stream_parser.test | 1 | 0.057482s | 0.047344s | 0.039786s | native test oracle; output varies |
| string.test | 9 | 0.001724s | 0.001551s | 0.001593s | native test oracle; output varies |
| string_view.test | 10 | 0.001014s | 0.000973s | 0.000949s | byte equality observed |
| utf8.test | 10 | 0.000959s | 0.000947s | 0.000915s | byte equality observed |
| value.test | 9 | 0.001858s | 0.001784s | 0.001976s | native test oracle; output varies |
| value_from.test | 10 | 0.001139s | 0.001148s | 0.001087s | byte equality observed |
| value_ref.test | 10 | 0.001018s | 0.000988s | 0.000966s | byte equality observed |
| value_stack.test | 10 | 0.001001s | 0.000964s | 0.000964s | byte equality observed |
| value_to.test | 10 | 0.001660s | 0.001608s | 0.001626s | native test oracle; output varies |
| visit.test | 10 | 0.000982s | 0.000992s | 0.000961s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52757045225).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
