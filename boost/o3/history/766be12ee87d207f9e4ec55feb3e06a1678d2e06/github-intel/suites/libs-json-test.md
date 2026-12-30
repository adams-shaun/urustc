# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 1.124905 | 6.016709 | 5.108785 | 0.003009 | 0.002754 | 0.002611 |
| basic_parser.test | RUN | 8.254471 | 150.308400 | 85.650108 | 0.523935 | 0.272505 | 0.882910 |
| conversion.test | RUN | 0.752688 | 2.216871 | 2.511308 | 0.001718 | 0.001771 | 0.001676 |
| doc_background.test | RUN | 0.749625 | 2.232991 | 2.486530 | 0.001604 | 0.001673 | 0.001450 |
| doc_forward_conversion.test | RUN | 0.794875 | 2.616967 | 2.796031 | 0.001879 | 0.001843 | 0.001714 |
| doc_parsing.test | RUN | 0.824959 | 2.433442 | 2.552321 | 0.001992 | 0.001922 | 0.001726 |
| doc_quick_look.test | RUN | 1.076050 | 2.938635 | 3.436452 | 0.001833 | 0.001749 | 0.001505 |
| doc_serializing.test | RUN | 0.744635 | 2.138645 | 2.325521 | 0.001752 | 0.001746 | 0.001755 |
| doc_storage_ptr.test | RUN | 0.750880 | 2.172602 | 2.389559 | 0.001546 | 0.001714 | 0.001710 |
| doc_uses_allocator.test | RUN | 0.753458 | 2.116609 | 2.366153 | 0.002002 | 0.001777 | 0.001753 |
| doc_using_numbers.test | RUN | 0.798285 | 2.047549 | 2.600783 | 0.001814 | 0.001808 | 0.001665 |
| double.test | RUN | 0.893839 | 3.769455 | 3.018943 | 1.888855 | 1.656661 | 1.868350 |
| error.test | RUN | 0.663934 | 2.173917 | 2.061056 | 0.001854 | 0.001864 | 0.001811 |
| fwd.test | RUN | 0.705803 | 2.216394 | 2.546412 | 0.001857 | 0.001792 | 0.001746 |
| json.test | RUN | 0.758990 | 2.562182 | 2.700338 | 0.002120 | 0.001701 | 0.001774 |
| kind.test | RUN | 0.565130 | 1.959291 | 1.888294 | 0.001706 | 0.001802 | 0.001768 |
| memory_resource.test | RUN | 0.794043 | 2.617594 | 2.630273 | 0.001718 | 0.001874 | 0.001786 |
| monotonic_resource.test | RUN | 0.722087 | 2.402019 | 2.374534 | 0.002544 | 0.002507 | 0.002580 |
| natvis.test | RUN | 0.736921 | 2.340669 | 2.385439 | 0.001549 | 0.001814 | 0.001845 |
| null_resource.test | RUN | 0.580121 | 2.017655 | 1.995068 | 0.001700 | 0.001886 | 0.001839 |
| object.test | RUN | 1.328182 | 6.954327 | 5.717099 | 0.008009 | 0.006472 | 0.006552 |
| parse.test | RUN | 0.812881 | 3.581978 | 2.900332 | 0.002301 | 0.002624 | 0.002606 |
| parser.test | RUN | 0.764608 | 3.020126 | 2.700291 | 0.001962 | 0.002134 | 0.001841 |
| pilfer.test | RUN | 0.405427 | 1.372990 | 1.326210 | 0.001741 | 0.001824 | 0.001711 |
| pointer.test | RUN | 0.894045 | 4.128699 | 3.428725 | 0.002201 | 0.002092 | 0.001692 |
| result_for.test | RUN | 0.753515 | 2.458825 | 2.492684 | 0.001694 | 0.001762 | 0.001650 |
| serialize.test | RUN | 0.739251 | 2.529226 | 2.431688 | 0.001866 | 0.001825 | 0.001817 |
| serializer.test | RUN | 1.228927 | 7.262810 | 5.810636 | 0.003175 | 0.002949 | 0.003063 |
| snippets.test | RUN | 2.081457 | 10.237987 | 8.527541 | 0.001974 | 0.002146 | 0.001964 |
| static_resource.test | RUN | 0.719553 | 2.315685 | 2.305778 | 0.001966 | 0.001800 | 0.001827 |
| storage_ptr.test | RUN | 0.755854 | 2.448575 | 2.555658 | 0.001601 | 0.002026 | 0.001850 |
| stream_parser.test | RUN | 0.951547 | 4.534010 | 3.601038 | 0.115430 | 0.131787 | 0.104231 |
| string.test | RUN | 1.759382 | 11.557707 | 9.165104 | 0.003192 | 0.002743 | 0.003302 |
| string_view.test | RUN | 0.443877 | 1.457825 | 1.476610 | 0.001753 | 0.001849 | 0.001702 |
| value.test | RUN | 1.714726 | 11.579171 | 7.395920 | 0.003832 | 0.003623 | 0.004562 |
| value_from.test | RUN | 1.524515 | 7.163169 | 6.537292 | 0.002096 | 0.002160 | 0.002020 |
| value_stack.test | RUN | 0.717829 | 2.173457 | 2.345015 | 0.001785 | 0.001978 | 0.001784 |
| value_to.test | RUN | 3.688591 | 22.366075 | 17.072488 | 0.003408 | 0.003389 | 0.003452 |
| value_ref.test | RUN | 0.833428 | 3.201569 | 2.900156 | 0.001833 | 0.001963 | 0.001722 |
| utf8.test | RUN | 0.610383 | 2.060367 | 1.979014 | 0.001772 | 0.001824 | 0.001786 |
| visit.test | RUN | 0.823595 | 3.285203 | 2.788739 | 0.001659 | 0.001846 | 0.001678 |
| d2s_intrinsics_test.test | RUN | 0.611614 | 1.941170 | 1.933750 | 0.001801 | 0.001832 | 0.001639 |
| d2s_table_test.test | RUN | 0.625822 | 2.155806 | 2.029402 | 0.002089 | 0.001766 | 0.001837 |
| d2s_test.test | RUN | 0.663600 | 2.614746 | 2.373845 | 0.001868 | 0.001936 | 0.001805 |
| parse_into.test | RUN | 25.089648 | 181.535765 | 109.711857 | 0.003274 | 0.003189 | 0.002964 |
| limits.test | RUN | 2.705006 | 16.604289 | 11.458856 | 0.002148 | 0.002349 | 0.002196 |
| header_only.test | RUN | 1.772303 | 12.784776 | 8.221651 | 0.001661 | 0.001830 | 0.001633 |
| no_exceptions.test | RUN | 2.465134 | 14.151199 | 10.266786 | 0.001777 | 0.001852 | 0.001736 |
| intrusive_macros.test | RUN | 2.104649 | 13.558051 | 9.593265 | 0.001657 | 0.002014 | 0.001913 |
| _gdb-printers.test | RUN | 0.335212 | 0.915429 | 1.108080 | 0.212709 | 0.342063 | 0.234318 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.928× | 0.930×, 0.926× | 1.008× |
| clang | 1.162× | 1.172×, 1.153× | 1.002× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52760970501).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 10 | 0.001854s | 0.001631s | 0.001768s | native test oracle; output varies |
| basic_parser.test | 1 | 0.357677s | 0.285388s | 0.656057s | native test oracle; output varies |
| conversion.test | 10 | 0.000952s | 0.000995s | 0.000953s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.000954s | 0.001004s | 0.000971s | byte equality observed |
| d2s_table_test.test | 10 | 0.000991s | 0.001037s | 0.001002s | byte equality observed |
| d2s_test.test | 10 | 0.001031s | 0.001054s | 0.001018s | byte equality observed |
| doc_background.test | 10 | 0.000984s | 0.001001s | 0.000976s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.001006s | 0.001053s | 0.001023s | byte equality observed |
| doc_parsing.test | 10 | 0.001029s | 0.001052s | 0.001020s | byte equality observed |
| doc_quick_look.test | 10 | 0.001009s | 0.001042s | 0.000999s | byte equality observed |
| doc_serializing.test | 10 | 0.001013s | 0.000994s | 0.000968s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.001000s | 0.001027s | 0.000995s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.001000s | 0.000997s | 0.000973s | byte equality observed |
| doc_using_numbers.test | 10 | 0.001027s | 0.000997s | 0.000986s | byte equality observed |
| double.test | 1 | 1.182425s | 1.111503s | 1.155956s | native test oracle; output varies |
| error.test | 10 | 0.001133s | 0.001145s | 0.001108s | byte equality observed |
| fwd.test | 10 | 0.001015s | 0.001009s | 0.000999s | byte equality observed |
| header_only.test | 10 | 0.001013s | 0.000970s | 0.000977s | byte equality observed |
| intrusive_macros.test | 10 | 0.001050s | 0.001038s | 0.001041s | byte equality observed |
| json.test | 10 | 0.001014s | 0.001026s | 0.001027s | byte equality observed |
| kind.test | 10 | 0.001050s | 0.001049s | 0.001046s | byte equality observed |
| limits.test | 10 | 0.001238s | 0.001192s | 0.001231s | byte equality observed |
| memory_resource.test | 10 | 0.001043s | 0.001041s | 0.001073s | byte equality observed |
| monotonic_resource.test | 10 | 0.001507s | 0.001536s | 0.001563s | byte equality observed |
| natvis.test | 10 | 0.001057s | 0.001055s | 0.001061s | byte equality observed |
| no_exceptions.test | 10 | 0.001030s | 0.001029s | 0.001047s | byte equality observed |
| null_resource.test | 10 | 0.001080s | 0.001061s | 0.001059s | byte equality observed |
| object.test | 5 | 0.004679s | 0.003754s | 0.004476s | native test oracle; output varies |
| parse.test | 10 | 0.001483s | 0.001462s | 0.001497s | byte equality observed |
| parse_into.test | 7 | 0.002467s | 0.002382s | 0.002296s | native test oracle; output varies |
| parser.test | 10 | 0.001138s | 0.001129s | 0.001167s | byte equality observed |
| pilfer.test | 10 | 0.001000s | 0.001004s | 0.001011s | byte equality observed |
| pointer.test | 10 | 0.001215s | 0.001198s | 0.001218s | byte equality observed |
| result_for.test | 10 | 0.001002s | 0.001016s | 0.001012s | byte equality observed |
| serialize.test | 10 | 0.001050s | 0.001063s | 0.001087s | byte equality observed |
| serializer.test | 10 | 0.001814s | 0.001820s | 0.001817s | native test oracle; output varies |
| snippets.test | 10 | 0.001223s | 0.001209s | 0.001221s | byte equality observed |
| static_resource.test | 10 | 0.001093s | 0.001086s | 0.001073s | byte equality observed |
| storage_ptr.test | 10 | 0.001063s | 0.001069s | 0.001051s | byte equality observed |
| stream_parser.test | 1 | 0.062045s | 0.080466s | 0.058424s | native test oracle; output varies |
| string.test | 9 | 0.001855s | 0.001607s | 0.001836s | native test oracle; output varies |
| string_view.test | 10 | 0.001021s | 0.001000s | 0.001036s | byte equality observed |
| utf8.test | 10 | 0.001010s | 0.001019s | 0.001014s | byte equality observed |
| value.test | 7 | 0.002314s | 0.002168s | 0.002821s | native test oracle; output varies |
| value_from.test | 10 | 0.001204s | 0.001169s | 0.001178s | byte equality observed |
| value_ref.test | 10 | 0.001070s | 0.001047s | 0.001049s | byte equality observed |
| value_stack.test | 10 | 0.001066s | 0.001035s | 0.001025s | byte equality observed |
| value_to.test | 9 | 0.001924s | 0.001921s | 0.001917s | native test oracle; output varies |
| visit.test | 10 | 0.001043s | 0.001011s | 0.001036s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52760970501).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
