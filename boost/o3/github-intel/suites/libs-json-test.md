# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 1.085146 | 5.891831 | 4.921634 | 0.003033 | 0.002595 | 0.002865 |
| basic_parser.test | RUN | 7.475661 | 133.714739 | 81.365087 | 0.534366 | 0.274134 | 0.861278 |
| conversion.test | RUN | 0.732382 | 2.188043 | 2.403471 | 0.001706 | 0.001623 | 0.001580 |
| doc_background.test | RUN | 0.732457 | 2.147113 | 2.370075 | 0.001778 | 0.001556 | 0.001676 |
| doc_forward_conversion.test | RUN | 0.760696 | 2.544760 | 2.706544 | 0.001920 | 0.001453 | 0.001556 |
| doc_parsing.test | RUN | 0.789814 | 2.346218 | 2.534725 | 0.001934 | 0.001717 | 0.001622 |
| doc_quick_look.test | RUN | 1.017810 | 2.838085 | 3.380025 | 0.001654 | 0.001786 | 0.001650 |
| doc_serializing.test | RUN | 0.672180 | 2.065368 | 2.285032 | 0.001894 | 0.001751 | 0.001613 |
| doc_storage_ptr.test | RUN | 0.694208 | 2.136056 | 2.320061 | 0.001834 | 0.001692 | 0.001644 |
| doc_uses_allocator.test | RUN | 0.702948 | 2.112959 | 2.326974 | 0.001810 | 0.001702 | 0.001530 |
| doc_using_numbers.test | RUN | 0.780672 | 2.150323 | 2.548326 | 0.001890 | 0.001660 | 0.001566 |
| double.test | RUN | 0.835697 | 3.718692 | 2.993832 | 1.872654 | 1.837738 | 1.884207 |
| error.test | RUN | 0.605791 | 2.137574 | 1.953618 | 0.001814 | 0.001647 | 0.001642 |
| fwd.test | RUN | 0.675410 | 2.065554 | 2.263835 | 0.001632 | 0.001674 | 0.001479 |
| json.test | RUN | 0.718188 | 2.403062 | 2.609182 | 0.001782 | 0.001629 | 0.001497 |
| kind.test | RUN | 0.555230 | 1.872664 | 1.824575 | 0.001684 | 0.001654 | 0.001655 |
| memory_resource.test | RUN | 0.758196 | 2.482053 | 2.479679 | 0.001558 | 0.001528 | 0.001624 |
| monotonic_resource.test | RUN | 0.690365 | 2.389844 | 2.403476 | 0.002568 | 0.002326 | 0.002528 |
| natvis.test | RUN | 0.690834 | 2.237619 | 2.321314 | 0.001730 | 0.001696 | 0.001648 |
| null_resource.test | RUN | 0.570726 | 1.956524 | 1.853440 | 0.001720 | 0.001656 | 0.001570 |
| object.test | RUN | 1.242982 | 6.865398 | 5.978783 | 0.008339 | 0.006374 | 0.006637 |
| parse.test | RUN | 0.773250 | 3.423164 | 2.620992 | 0.002394 | 0.002359 | 0.002284 |
| parser.test | RUN | 0.738171 | 2.875996 | 2.492337 | 0.002298 | 0.001826 | 0.001790 |
| pilfer.test | RUN | 0.395907 | 1.300327 | 1.287594 | 0.001678 | 0.001512 | 0.001659 |
| pointer.test | RUN | 0.872839 | 3.937514 | 3.287008 | 0.001944 | 0.001865 | 0.001863 |
| result_for.test | RUN | 0.706888 | 2.347756 | 2.423100 | 0.001552 | 0.001578 | 0.001657 |
| serialize.test | RUN | 0.706007 | 2.418888 | 2.396536 | 0.001916 | 0.001816 | 0.001730 |
| serializer.test | RUN | 1.205397 | 7.091443 | 5.689662 | 0.002976 | 0.002826 | 0.002679 |
| snippets.test | RUN | 1.997601 | 10.086968 | 8.242861 | 0.002094 | 0.001994 | 0.001940 |
| static_resource.test | RUN | 0.687155 | 2.154272 | 2.257845 | 0.001736 | 0.001781 | 0.001655 |
| storage_ptr.test | RUN | 0.722604 | 2.337704 | 2.483925 | 0.001617 | 0.001896 | 0.001708 |
| stream_parser.test | RUN | 0.926577 | 4.397513 | 3.397936 | 0.111701 | 0.133828 | 0.099254 |
| string.test | RUN | 1.675106 | 10.976139 | 9.067500 | 0.003063 | 0.002505 | 0.002777 |
| string_view.test | RUN | 0.435828 | 1.402940 | 1.303375 | 0.001667 | 0.001683 | 0.001780 |
| value.test | RUN | 1.553025 | 10.969029 | 7.385317 | 0.003631 | 0.003444 | 0.004363 |
| value_from.test | RUN | 1.465665 | 6.845761 | 6.257402 | 0.001971 | 0.001980 | 0.001784 |
| value_stack.test | RUN | 0.696537 | 2.084662 | 2.319061 | 0.001830 | 0.001600 | 0.001689 |
| value_to.test | RUN | 3.515149 | 21.811213 | 16.467471 | 0.003433 | 0.003261 | 0.003140 |
| value_ref.test | RUN | 0.827587 | 3.098770 | 2.849351 | 0.001834 | 0.001821 | 0.001922 |
| utf8.test | RUN | 0.595979 | 1.974949 | 1.939520 | 0.001733 | 0.001628 | 0.001591 |
| visit.test | RUN | 0.782434 | 3.140012 | 2.728698 | 0.001786 | 0.001649 | 0.001816 |
| d2s_intrinsics_test.test | RUN | 0.572538 | 1.864900 | 1.879125 | 0.001774 | 0.001597 | 0.001650 |
| d2s_table_test.test | RUN | 0.614940 | 2.061401 | 1.983154 | 0.001849 | 0.001726 | 0.001716 |
| d2s_test.test | RUN | 0.641341 | 2.506204 | 2.292998 | 0.001952 | 0.001749 | 0.001718 |
| parse_into.test | RUN | 24.170846 | 174.382839 | 105.619520 | 0.003631 | 0.002740 | 0.002851 |
| limits.test | RUN | 2.571291 | 15.953537 | 10.533973 | 0.002060 | 0.002008 | 0.001955 |
| header_only.test | RUN | 1.772827 | 11.777157 | 8.081962 | 0.001581 | 0.001635 | 0.001604 |
| no_exceptions.test | RUN | 2.376957 | 13.538585 | 10.372360 | 0.001855 | 0.001664 | 0.001659 |
| intrusive_macros.test | RUN | 2.056943 | 13.230270 | 8.887877 | 0.001287 | 0.001692 | 0.001509 |
| _gdb-printers.test | RUN | 0.324772 | 0.915958 | 1.063409 | 0.218123 | 0.334313 | 0.229596 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.934× | 0.928×, 0.940× | 0.988× |
| clang | 1.169× | 1.172×, 1.167× | 0.993× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52452491253).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 8 | 0.001808s | 0.001588s | 0.001740s | native test oracle; output varies |
| basic_parser.test | 1 | 0.346647s | 0.285404s | 0.642686s | native test oracle; output varies |
| conversion.test | 10 | 0.000950s | 0.000933s | 0.000959s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.000962s | 0.000954s | 0.000960s | byte equality observed |
| d2s_table_test.test | 10 | 0.000991s | 0.000958s | 0.001000s | byte equality observed |
| d2s_test.test | 10 | 0.001025s | 0.001021s | 0.001067s | byte equality observed |
| doc_background.test | 10 | 0.000991s | 0.000958s | 0.000992s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.001018s | 0.000990s | 0.001008s | byte equality observed |
| doc_parsing.test | 10 | 0.001026s | 0.001005s | 0.001029s | byte equality observed |
| doc_quick_look.test | 10 | 0.001003s | 0.000974s | 0.001015s | byte equality observed |
| doc_serializing.test | 10 | 0.001004s | 0.000974s | 0.000992s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.000992s | 0.000984s | 0.001017s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.001003s | 0.000956s | 0.000989s | byte equality observed |
| doc_using_numbers.test | 10 | 0.001013s | 0.000954s | 0.000993s | byte equality observed |
| double.test | 1 | 1.154802s | 1.098742s | 1.142613s | native test oracle; output varies |
| error.test | 10 | 0.001083s | 0.001094s | 0.001040s | byte equality observed |
| fwd.test | 10 | 0.001002s | 0.001021s | 0.000949s | byte equality observed |
| header_only.test | 10 | 0.000952s | 0.000996s | 0.000927s | byte equality observed |
| intrusive_macros.test | 10 | 0.001006s | 0.001020s | 0.000966s | byte equality observed |
| json.test | 10 | 0.000988s | 0.001011s | 0.000969s | byte equality observed |
| kind.test | 10 | 0.000997s | 0.001033s | 0.000989s | byte equality observed |
| limits.test | 10 | 0.001200s | 0.001200s | 0.001163s | byte equality observed |
| memory_resource.test | 10 | 0.001018s | 0.001015s | 0.000975s | byte equality observed |
| monotonic_resource.test | 10 | 0.001471s | 0.001495s | 0.001439s | byte equality observed |
| natvis.test | 10 | 0.001012s | 0.001027s | 0.000989s | byte equality observed |
| no_exceptions.test | 10 | 0.001013s | 0.001006s | 0.000974s | byte equality observed |
| null_resource.test | 10 | 0.001034s | 0.001051s | 0.001007s | byte equality observed |
| object.test | 5 | 0.004536s | 0.003701s | 0.004367s | native test oracle; output varies |
| parse.test | 10 | 0.001451s | 0.001458s | 0.001403s | byte equality observed |
| parse_into.test | 7 | 0.002372s | 0.002298s | 0.002224s | native test oracle; output varies |
| parser.test | 10 | 0.001124s | 0.001133s | 0.001124s | byte equality observed |
| pilfer.test | 10 | 0.000974s | 0.000977s | 0.000969s | byte equality observed |
| pointer.test | 10 | 0.001198s | 0.001190s | 0.001170s | byte equality observed |
| result_for.test | 10 | 0.000994s | 0.001005s | 0.000985s | byte equality observed |
| serialize.test | 10 | 0.001041s | 0.001060s | 0.001033s | byte equality observed |
| serializer.test | 10 | 0.001772s | 0.001804s | 0.001771s | native test oracle; output varies |
| snippets.test | 10 | 0.001183s | 0.001204s | 0.001167s | byte equality observed |
| static_resource.test | 10 | 0.001070s | 0.001072s | 0.001047s | byte equality observed |
| storage_ptr.test | 10 | 0.001023s | 0.001040s | 0.001036s | byte equality observed |
| stream_parser.test | 1 | 0.060747s | 0.078936s | 0.057194s | native test oracle; output varies |
| string.test | 7 | 0.001784s | 0.001625s | 0.001776s | native test oracle; output varies |
| string_view.test | 10 | 0.000999s | 0.001018s | 0.000966s | byte equality observed |
| utf8.test | 10 | 0.000998s | 0.001007s | 0.000992s | byte equality observed |
| value.test | 7 | 0.002241s | 0.002135s | 0.002717s | native test oracle; output varies |
| value_from.test | 10 | 0.001179s | 0.001148s | 0.001161s | byte equality observed |
| value_ref.test | 10 | 0.001054s | 0.001040s | 0.001040s | byte equality observed |
| value_stack.test | 10 | 0.001038s | 0.001015s | 0.001023s | byte equality observed |
| value_to.test | 10 | 0.001875s | 0.001879s | 0.001934s | native test oracle; output varies |
| visit.test | 10 | 0.001026s | 0.001028s | 0.001004s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52452491253).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
