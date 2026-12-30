# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 0.744571 | 4.179278 | 3.517153 | 0.002614 | 0.002434 | 0.002680 |
| basic_parser.test | RUN | 4.856429 | 117.375979 | 67.891389 | 0.306568 | 0.148344 | 0.335746 |
| conversion.test | RUN | 0.538949 | 1.601756 | 1.751256 | 0.001814 | 0.001845 | 0.001687 |
| doc_background.test | RUN | 0.560432 | 1.578893 | 1.808049 | 0.002036 | 0.001781 | 0.001656 |
| doc_forward_conversion.test | RUN | 0.592352 | 1.929359 | 2.002731 | 0.001475 | 0.001882 | 0.001478 |
| doc_parsing.test | RUN | 0.594314 | 1.858490 | 1.795210 | 0.001916 | 0.001948 | 0.001657 |
| doc_quick_look.test | RUN | 0.757037 | 2.203220 | 2.318311 | 0.001602 | 0.001823 | 0.001736 |
| doc_serializing.test | RUN | 0.545491 | 1.605644 | 1.609453 | 0.001779 | 0.001469 | 0.001771 |
| doc_storage_ptr.test | RUN | 0.513002 | 1.634932 | 1.626342 | 0.001694 | 0.001894 | 0.001412 |
| doc_uses_allocator.test | RUN | 0.511722 | 1.662945 | 1.651021 | 0.001886 | 0.002028 | 0.001781 |
| doc_using_numbers.test | RUN | 0.574516 | 1.632155 | 1.829986 | 0.001659 | 0.002016 | 0.001928 |
| double.test | RUN | 0.737522 | 2.754020 | 2.017596 | 1.046649 | 1.027090 | 1.052970 |
| error.test | RUN | 0.426557 | 1.546983 | 1.436888 | 0.001730 | 0.001874 | 0.001712 |
| fwd.test | RUN | 0.504622 | 1.569635 | 1.744981 | 0.001722 | 0.002046 | 0.001836 |
| json.test | RUN | 0.542644 | 1.799771 | 1.860635 | 0.001627 | 0.001946 | 0.001724 |
| kind.test | RUN | 0.419909 | 1.481769 | 1.385892 | 0.001719 | 0.001850 | 0.001904 |
| memory_resource.test | RUN | 0.548146 | 1.868910 | 1.716018 | 0.001860 | 0.002044 | 0.001822 |
| monotonic_resource.test | RUN | 0.508641 | 1.686536 | 1.772987 | 0.002221 | 0.002452 | 0.002473 |
| natvis.test | RUN | 0.514626 | 1.680094 | 1.627078 | 0.001813 | 0.001858 | 0.002072 |
| null_resource.test | RUN | 0.415308 | 1.389992 | 1.344053 | 0.001757 | 0.002030 | 0.001831 |
| object.test | RUN | 0.948896 | 4.814151 | 4.291411 | 0.005701 | 0.005019 | 0.005305 |
| parse.test | RUN | 0.644762 | 2.391109 | 1.843755 | 0.002368 | 0.002380 | 0.002504 |
| parser.test | RUN | 0.655360 | 2.072294 | 1.752335 | 0.002102 | 0.002035 | 0.001771 |
| pilfer.test | RUN | 0.296606 | 0.989318 | 0.802433 | 0.001684 | 0.001916 | 0.001480 |
| pointer.test | RUN | 0.652654 | 2.914320 | 2.335251 | 0.001882 | 0.002186 | 0.002249 |
| result_for.test | RUN | 0.542308 | 1.756314 | 1.682735 | 0.001542 | 0.001816 | 0.001693 |
| serialize.test | RUN | 0.528313 | 1.816365 | 1.750849 | 0.001895 | 0.001968 | 0.001842 |
| serializer.test | RUN | 0.837747 | 5.101542 | 3.817752 | 0.002547 | 0.002854 | 0.002673 |
| snippets.test | RUN | 1.433592 | 7.423194 | 6.067027 | 0.002154 | 0.002206 | 0.001864 |
| static_resource.test | RUN | 0.543897 | 1.730885 | 1.603528 | 0.001802 | 0.002128 | 0.001886 |
| storage_ptr.test | RUN | 0.534735 | 1.769030 | 1.703836 | 0.001856 | 0.002226 | 0.001809 |
| stream_parser.test | RUN | 0.647662 | 3.209949 | 2.408887 | 0.073490 | 0.084480 | 0.070158 |
| string.test | RUN | 1.123888 | 7.946118 | 6.721936 | 0.002783 | 0.002627 | 0.003093 |
| string_view.test | RUN | 0.315018 | 0.982359 | 0.867816 | 0.001775 | 0.001874 | 0.001810 |
| value.test | RUN | 1.115069 | 8.940602 | 5.692761 | 0.003106 | 0.003045 | 0.003860 |
| value_from.test | RUN | 1.074203 | 4.696875 | 4.286303 | 0.002101 | 0.002128 | 0.001980 |
| value_stack.test | RUN | 0.555956 | 1.518377 | 1.709227 | 0.001806 | 0.001816 | 0.001831 |
| value_to.test | RUN | 2.564391 | 15.519236 | 12.395855 | 0.002568 | 0.002834 | 0.002808 |
| value_ref.test | RUN | 0.613775 | 2.186626 | 1.998508 | 0.001608 | 0.001912 | 0.001806 |
| utf8.test | RUN | 0.425623 | 1.435802 | 1.333467 | 0.001689 | 0.001926 | 0.001766 |
| visit.test | RUN | 0.569967 | 2.389733 | 1.860063 | 0.001556 | 0.002148 | 0.001690 |
| d2s_intrinsics_test.test | RUN | 0.438662 | 1.419349 | 1.315129 | 0.001772 | 0.001943 | 0.001754 |
| d2s_table_test.test | RUN | 0.432729 | 1.582052 | 1.399373 | 0.001756 | 0.001928 | 0.001819 |
| d2s_test.test | RUN | 0.465347 | 1.951807 | 1.375284 | 0.001970 | 0.002012 | 0.001759 |
| parse_into.test | RUN | 16.475950 | 131.437604 | 80.619512 | 0.003032 | 0.003199 | 0.003117 |
| limits.test | RUN | 1.926685 | 11.324335 | 8.257869 | 0.002216 | 0.002194 | 0.002151 |
| header_only.test | RUN | 1.210519 | 8.364958 | 6.367943 | 0.001858 | 0.001396 | 0.001858 |
| no_exceptions.test | RUN | 1.791675 | 9.738480 | 7.592660 | 0.001818 | 0.001940 | 0.001886 |
| intrusive_macros.test | RUN | 1.386574 | 9.746212 | 6.875704 | 0.001768 | 0.002016 | 0.002056 |
| _gdb-printers.test | RUN | 0.241741 | 0.671584 | 0.809688 | 0.155795 | 0.245952 | 0.234485 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.924× | 0.934×, 0.913× | 1.036× |
| clang | 1.115× | 1.120×, 1.110× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52746381823).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 10 | 0.001460s | 0.001327s | 0.001410s | byte equality observed |
| basic_parser.test | 1 | 0.200029s | 0.167203s | 0.348693s | native test oracle; output varies |
| conversion.test | 10 | 0.000888s | 0.000873s | 0.000883s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.000884s | 0.000862s | 0.000880s | byte equality observed |
| d2s_table_test.test | 10 | 0.000911s | 0.000903s | 0.000900s | byte equality observed |
| d2s_test.test | 10 | 0.000955s | 0.000940s | 0.000950s | byte equality observed |
| doc_background.test | 10 | 0.000916s | 0.000860s | 0.000876s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.000937s | 0.000923s | 0.000924s | byte equality observed |
| doc_parsing.test | 10 | 0.000938s | 0.000922s | 0.000947s | byte equality observed |
| doc_quick_look.test | 10 | 0.000912s | 0.000930s | 0.000911s | byte equality observed |
| doc_serializing.test | 10 | 0.000911s | 0.000892s | 0.000903s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.000924s | 0.000941s | 0.000919s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.000936s | 0.000890s | 0.000903s | byte equality observed |
| doc_using_numbers.test | 10 | 0.000930s | 0.000896s | 0.000891s | byte equality observed |
| double.test | 1 | 0.728369s | 0.684295s | 0.718589s | native test oracle; output varies |
| error.test | 10 | 0.000977s | 0.000934s | 0.001012s | byte equality observed |
| fwd.test | 10 | 0.000881s | 0.000872s | 0.000882s | byte equality observed |
| header_only.test | 10 | 0.000865s | 0.000862s | 0.000879s | byte equality observed |
| intrusive_macros.test | 10 | 0.000926s | 0.000905s | 0.000920s | byte equality observed |
| json.test | 10 | 0.000909s | 0.000902s | 0.000957s | byte equality observed |
| kind.test | 10 | 0.000920s | 0.000931s | 0.000996s | byte equality observed |
| limits.test | 10 | 0.001091s | 0.001068s | 0.001066s | byte equality observed |
| memory_resource.test | 10 | 0.000926s | 0.000922s | 0.000924s | byte equality observed |
| monotonic_resource.test | 10 | 0.001258s | 0.001223s | 0.001265s | byte equality observed |
| natvis.test | 10 | 0.000944s | 0.000946s | 0.000932s | byte equality observed |
| no_exceptions.test | 10 | 0.000939s | 0.000935s | 0.000945s | byte equality observed |
| null_resource.test | 10 | 0.000962s | 0.000961s | 0.000963s | byte equality observed |
| object.test | 6 | 0.003170s | 0.002655s | 0.003009s | native test oracle; output varies |
| parse.test | 10 | 0.001275s | 0.001279s | 0.001301s | byte equality observed |
| parse_into.test | 7 | 0.002319s | 0.002244s | 0.002135s | native test oracle; output varies |
| parser.test | 10 | 0.001009s | 0.001026s | 0.001033s | byte equality observed |
| pilfer.test | 10 | 0.000872s | 0.000904s | 0.000906s | byte equality observed |
| pointer.test | 10 | 0.001069s | 0.001090s | 0.001081s | byte equality observed |
| result_for.test | 10 | 0.000893s | 0.000905s | 0.000886s | byte equality observed |
| serialize.test | 10 | 0.000942s | 0.000969s | 0.000923s | byte equality observed |
| serializer.test | 10 | 0.001469s | 0.001542s | 0.001513s | byte equality observed |
| snippets.test | 10 | 0.001102s | 0.001097s | 0.001099s | byte equality observed |
| static_resource.test | 10 | 0.000981s | 0.000976s | 0.000966s | byte equality observed |
| storage_ptr.test | 10 | 0.000964s | 0.000965s | 0.000950s | byte equality observed |
| stream_parser.test | 1 | 0.055773s | 0.047034s | 0.039602s | native test oracle; output varies |
| string.test | 10 | 0.001510s | 0.001404s | 0.001599s | byte equality observed |
| string_view.test | 10 | 0.000896s | 0.000909s | 0.000900s | byte equality observed |
| utf8.test | 10 | 0.000913s | 0.000899s | 0.000906s | byte equality observed |
| value.test | 10 | 0.001762s | 0.001645s | 0.001973s | native test oracle; output varies |
| value_from.test | 10 | 0.001071s | 0.001091s | 0.001067s | byte equality observed |
| value_ref.test | 10 | 0.000965s | 0.000968s | 0.000981s | byte equality observed |
| value_stack.test | 10 | 0.000944s | 0.000949s | 0.000956s | byte equality observed |
| value_to.test | 10 | 0.001525s | 0.001573s | 0.001619s | byte equality observed |
| visit.test | 10 | 0.000927s | 0.000968s | 0.000957s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52746381823).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
