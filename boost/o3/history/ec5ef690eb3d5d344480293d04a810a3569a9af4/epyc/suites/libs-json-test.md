# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 0.767935 | 3.836309 | 3.388442 | 0.002613 | 0.002461 | 0.002440 |
| basic_parser.test | RUN | 4.818502 | 98.291592 | 64.073190 | 0.312246 | 0.145363 | 0.333517 |
| conversion.test | RUN | 0.529261 | 1.449506 | 1.689702 | 0.001758 | 0.001875 | 0.001715 |
| doc_background.test | RUN | 0.533216 | 1.458530 | 1.685858 | 0.001779 | 0.001489 | 0.001637 |
| doc_forward_conversion.test | RUN | 0.566394 | 1.715246 | 1.887107 | 0.001524 | 0.001760 | 0.001926 |
| doc_parsing.test | RUN | 0.573724 | 1.601408 | 1.717966 | 0.001937 | 0.001587 | 0.001865 |
| doc_quick_look.test | RUN | 0.750705 | 1.951038 | 2.342289 | 0.001934 | 0.001550 | 0.001851 |
| doc_serializing.test | RUN | 0.491256 | 1.398533 | 1.603873 | 0.001880 | 0.001506 | 0.001807 |
| doc_storage_ptr.test | RUN | 0.507558 | 1.443811 | 1.610529 | 0.001458 | 0.001488 | 0.001572 |
| doc_uses_allocator.test | RUN | 0.525771 | 1.371410 | 1.592342 | 0.001920 | 0.001739 | 0.001778 |
| doc_using_numbers.test | RUN | 0.562079 | 1.490152 | 1.690249 | 0.001858 | 0.001801 | 0.001859 |
| double.test | RUN | 0.613297 | 2.442552 | 2.039314 | 1.027453 | 1.001280 | 1.095566 |
| error.test | RUN | 0.427883 | 1.371599 | 1.304869 | 0.001820 | 0.001568 | 0.001640 |
| fwd.test | RUN | 0.496784 | 1.382802 | 1.571588 | 0.001598 | 0.001726 | 0.001713 |
| json.test | RUN | 0.536183 | 1.658195 | 1.767086 | 0.001762 | 0.001786 | 0.001680 |
| kind.test | RUN | 0.412915 | 1.336674 | 1.276885 | 0.001475 | 0.001771 | 0.001816 |
| memory_resource.test | RUN | 0.541719 | 1.663805 | 1.730186 | 0.001857 | 0.001672 | 0.001770 |
| monotonic_resource.test | RUN | 0.515296 | 1.596261 | 1.582975 | 0.002323 | 0.002179 | 0.002285 |
| natvis.test | RUN | 0.565062 | 1.522772 | 1.539810 | 0.001823 | 0.001731 | 0.001667 |
| null_resource.test | RUN | 0.431631 | 1.295727 | 1.313913 | 0.001721 | 0.001858 | 0.001903 |
| object.test | RUN | 0.875253 | 4.544727 | 3.744836 | 0.005509 | 0.004620 | 0.005437 |
| parse.test | RUN | 0.557124 | 2.262107 | 1.916891 | 0.002236 | 0.002326 | 0.002385 |
| parser.test | RUN | 0.540125 | 1.958183 | 1.804642 | 0.001749 | 0.001940 | 0.001928 |
| pilfer.test | RUN | 0.284323 | 0.920013 | 0.891160 | 0.001731 | 0.001708 | 0.001480 |
| pointer.test | RUN | 0.623817 | 2.638157 | 2.162053 | 0.002063 | 0.001949 | 0.001874 |
| result_for.test | RUN | 0.517071 | 1.600122 | 1.726511 | 0.001549 | 0.001797 | 0.001696 |
| serialize.test | RUN | 0.531674 | 1.616800 | 1.580170 | 0.001912 | 0.001837 | 0.001741 |
| serializer.test | RUN | 0.815192 | 4.631757 | 4.066170 | 0.002733 | 0.002730 | 0.002485 |
| snippets.test | RUN | 1.378991 | 6.591251 | 5.561004 | 0.002182 | 0.002160 | 0.002098 |
| static_resource.test | RUN | 0.508554 | 1.476365 | 1.496633 | 0.001785 | 0.001839 | 0.001946 |
| storage_ptr.test | RUN | 0.530041 | 1.582542 | 1.725238 | 0.001826 | 0.001808 | 0.001879 |
| stream_parser.test | RUN | 0.651069 | 2.863736 | 2.605398 | 0.074443 | 0.067087 | 0.068003 |
| string.test | RUN | 1.130253 | 7.174192 | 5.926986 | 0.002561 | 0.002220 | 0.002694 |
| string_view.test | RUN | 0.314325 | 0.845786 | 0.975977 | 0.001760 | 0.001694 | 0.001770 |
| value.test | RUN | 1.117584 | 7.398815 | 5.625946 | 0.003177 | 0.003088 | 0.003365 |
| value_from.test | RUN | 1.027075 | 4.493930 | 4.556724 | 0.002080 | 0.002078 | 0.001902 |
| value_stack.test | RUN | 0.510953 | 1.442806 | 1.542346 | 0.001850 | 0.001668 | 0.002022 |
| value_to.test | RUN | 2.476695 | 14.186462 | 11.620290 | 0.002965 | 0.002670 | 0.003018 |
| value_ref.test | RUN | 0.594235 | 2.083958 | 2.039435 | 0.001698 | 0.001706 | 0.001857 |
| utf8.test | RUN | 0.419238 | 1.316068 | 1.348629 | 0.001728 | 0.001652 | 0.001743 |
| visit.test | RUN | 0.582091 | 2.041432 | 1.827980 | 0.001740 | 0.001864 | 0.001821 |
| d2s_intrinsics_test.test | RUN | 0.434284 | 1.297585 | 1.327363 | 0.001924 | 0.001906 | 0.001695 |
| d2s_table_test.test | RUN | 0.456401 | 1.543313 | 1.364409 | 0.001782 | 0.001760 | 0.001660 |
| d2s_test.test | RUN | 0.471213 | 1.727912 | 1.504706 | 0.002040 | 0.001787 | 0.002054 |
| parse_into.test | RUN | 16.437209 | 123.060359 | 74.563221 | 0.003226 | 0.003126 | 0.002806 |
| limits.test | RUN | 1.843565 | 10.606415 | 8.196394 | 0.002005 | 0.002074 | 0.002796 |
| header_only.test | RUN | 1.175024 | 8.070549 | 5.946566 | 0.001879 | 0.001718 | 0.001615 |
| no_exceptions.test | RUN | 1.699230 | 9.225880 | 7.269810 | 0.001882 | 0.001763 | 0.001680 |
| intrusive_macros.test | RUN | 1.408689 | 8.394725 | 6.182922 | 0.001277 | 0.001807 | 0.001808 |
| _gdb-printers.test | RUN | 0.239222 | 0.598882 | 0.795728 | 0.162405 | 0.250897 | 0.211694 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.891× | 0.894×, 0.888× | 1.021× |
| clang | 1.114× | 1.109×, 1.119× | 0.998× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52744780904).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 10 | 0.001478s | 0.001295s | 0.001448s | byte equality observed |
| basic_parser.test | 1 | 0.198536s | 0.160388s | 0.345683s | native test oracle; output varies |
| conversion.test | 10 | 0.000891s | 0.000903s | 0.000898s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.000889s | 0.000866s | 0.000907s | byte equality observed |
| d2s_table_test.test | 10 | 0.000913s | 0.000896s | 0.000941s | byte equality observed |
| d2s_test.test | 10 | 0.000970s | 0.000963s | 0.000979s | byte equality observed |
| doc_background.test | 10 | 0.000925s | 0.000893s | 0.000929s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.000940s | 0.000934s | 0.000955s | byte equality observed |
| doc_parsing.test | 10 | 0.000957s | 0.000952s | 0.000971s | byte equality observed |
| doc_quick_look.test | 10 | 0.000913s | 0.000936s | 0.000935s | byte equality observed |
| doc_serializing.test | 10 | 0.000923s | 0.000888s | 0.000918s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.000923s | 0.000909s | 0.000944s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.000920s | 0.000897s | 0.000912s | byte equality observed |
| doc_using_numbers.test | 10 | 0.000941s | 0.000902s | 0.000941s | byte equality observed |
| double.test | 1 | 0.725519s | 0.668538s | 0.712879s | native test oracle; output varies |
| error.test | 10 | 0.001041s | 0.000908s | 0.001109s | byte equality observed |
| fwd.test | 10 | 0.000872s | 0.000880s | 0.000968s | byte equality observed |
| header_only.test | 10 | 0.000895s | 0.000863s | 0.000921s | byte equality observed |
| intrusive_macros.test | 10 | 0.000930s | 0.000933s | 0.000958s | byte equality observed |
| json.test | 10 | 0.000906s | 0.000919s | 0.000946s | byte equality observed |
| kind.test | 10 | 0.000929s | 0.000932s | 0.000968s | byte equality observed |
| limits.test | 10 | 0.001083s | 0.001080s | 0.001100s | byte equality observed |
| memory_resource.test | 10 | 0.000934s | 0.000933s | 0.000960s | byte equality observed |
| monotonic_resource.test | 10 | 0.001268s | 0.001201s | 0.001258s | byte equality observed |
| natvis.test | 10 | 0.000941s | 0.000951s | 0.000956s | byte equality observed |
| no_exceptions.test | 10 | 0.000952s | 0.000938s | 0.000953s | byte equality observed |
| null_resource.test | 10 | 0.000950s | 0.000936s | 0.000972s | byte equality observed |
| object.test | 7 | 0.003147s | 0.002567s | 0.003019s | native test oracle; output varies |
| parse.test | 10 | 0.001295s | 0.001273s | 0.001315s | byte equality observed |
| parse_into.test | 7 | 0.002374s | 0.002225s | 0.002182s | native test oracle; output varies |
| parser.test | 10 | 0.001048s | 0.001030s | 0.001052s | byte equality observed |
| pilfer.test | 10 | 0.000898s | 0.000920s | 0.000904s | byte equality observed |
| pointer.test | 10 | 0.001090s | 0.001094s | 0.001129s | byte equality observed |
| result_for.test | 10 | 0.000911s | 0.000916s | 0.000925s | byte equality observed |
| serialize.test | 10 | 0.000958s | 0.000948s | 0.000991s | byte equality observed |
| serializer.test | 10 | 0.001479s | 0.001492s | 0.001520s | byte equality observed |
| snippets.test | 10 | 0.001106s | 0.001085s | 0.001124s | byte equality observed |
| static_resource.test | 10 | 0.000990s | 0.000976s | 0.000973s | byte equality observed |
| storage_ptr.test | 10 | 0.000969s | 0.000979s | 0.000968s | byte equality observed |
| stream_parser.test | 1 | 0.056690s | 0.046035s | 0.039500s | native test oracle; output varies |
| string.test | 10 | 0.001563s | 0.001344s | 0.001605s | byte equality observed |
| string_view.test | 10 | 0.000917s | 0.000913s | 0.000919s | byte equality observed |
| utf8.test | 10 | 0.000932s | 0.000906s | 0.000928s | byte equality observed |
| value.test | 10 | 0.001765s | 0.001646s | 0.002028s | native test oracle; output varies |
| value_from.test | 10 | 0.001079s | 0.001068s | 0.001089s | byte equality observed |
| value_ref.test | 10 | 0.000994s | 0.000966s | 0.000984s | byte equality observed |
| value_stack.test | 10 | 0.000975s | 0.000964s | 0.000969s | byte equality observed |
| value_to.test | 10 | 0.001574s | 0.001565s | 0.001612s | byte equality observed |
| visit.test | 10 | 0.000941s | 0.000959s | 0.000996s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52744780904).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
