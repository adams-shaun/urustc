# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 0.780714 | 4.250976 | 3.392393 | 0.002423 | 0.002688 | 0.002388 |
| basic_parser.test | RUN | 4.604907 | 127.635580 | 61.658359 | 0.310927 | 0.145023 | 0.353967 |
| conversion.test | RUN | 0.544418 | 1.565246 | 1.669462 | 0.001808 | 0.001782 | 0.001660 |
| doc_background.test | RUN | 0.537434 | 1.589869 | 1.588078 | 0.001631 | 0.001783 | 0.001671 |
| doc_forward_conversion.test | RUN | 0.592625 | 1.891426 | 1.809637 | 0.001994 | 0.001966 | 0.001647 |
| doc_parsing.test | RUN | 0.571135 | 1.706609 | 1.655093 | 0.001968 | 0.001646 | 0.001606 |
| doc_quick_look.test | RUN | 0.734096 | 2.205337 | 2.270777 | 0.001682 | 0.001811 | 0.001675 |
| doc_serializing.test | RUN | 0.514484 | 1.659342 | 1.524349 | 0.001624 | 0.001572 | 0.001685 |
| doc_storage_ptr.test | RUN | 0.582075 | 1.566002 | 1.563616 | 0.001692 | 0.001946 | 0.001399 |
| doc_uses_allocator.test | RUN | 0.550303 | 1.617593 | 1.608811 | 0.001825 | 0.001709 | 0.001592 |
| doc_using_numbers.test | RUN | 0.561841 | 1.559322 | 1.731011 | 0.001885 | 0.001798 | 0.001694 |
| double.test | RUN | 0.613042 | 2.632968 | 1.858488 | 1.036200 | 1.014561 | 1.087272 |
| error.test | RUN | 0.429329 | 1.489714 | 1.311510 | 0.001800 | 0.001905 | 0.001799 |
| fwd.test | RUN | 0.490108 | 1.554339 | 1.560443 | 0.001687 | 0.001850 | 0.001589 |
| json.test | RUN | 0.523132 | 1.817701 | 1.795202 | 0.001714 | 0.001656 | 0.001803 |
| kind.test | RUN | 0.391470 | 1.524836 | 1.221820 | 0.001754 | 0.002117 | 0.001700 |
| memory_resource.test | RUN | 0.549497 | 1.952736 | 1.611796 | 0.001711 | 0.002021 | 0.001824 |
| monotonic_resource.test | RUN | 0.508683 | 1.770444 | 1.523734 | 0.002212 | 0.002439 | 0.002106 |
| natvis.test | RUN | 0.510994 | 1.701687 | 1.584676 | 0.001792 | 0.001978 | 0.001703 |
| null_resource.test | RUN | 0.424460 | 1.494871 | 1.264288 | 0.001803 | 0.001936 | 0.001783 |
| object.test | RUN | 0.849488 | 5.030347 | 4.101528 | 0.005027 | 0.004464 | 0.005265 |
| parse.test | RUN | 0.552309 | 2.506043 | 1.748683 | 0.002110 | 0.002368 | 0.002220 |
| parser.test | RUN | 0.530330 | 2.069645 | 1.709193 | 0.001957 | 0.002042 | 0.001758 |
| pilfer.test | RUN | 0.281306 | 1.009372 | 0.820916 | 0.001653 | 0.001522 | 0.001537 |
| pointer.test | RUN | 0.656046 | 2.872282 | 2.256884 | 0.001894 | 0.002208 | 0.001493 |
| result_for.test | RUN | 0.611235 | 1.739419 | 1.561742 | 0.001571 | 0.001791 | 0.001684 |
| serialize.test | RUN | 0.563992 | 1.789613 | 1.556418 | 0.001846 | 0.001896 | 0.001772 |
| serializer.test | RUN | 0.815961 | 5.025915 | 4.103207 | 0.002707 | 0.002965 | 0.002613 |
| snippets.test | RUN | 1.326922 | 7.269951 | 5.653799 | 0.002054 | 0.001846 | 0.002066 |
| static_resource.test | RUN | 0.509039 | 1.672617 | 1.661287 | 0.001871 | 0.002078 | 0.001888 |
| storage_ptr.test | RUN | 0.539034 | 1.793041 | 1.713589 | 0.001568 | 0.002058 | 0.001770 |
| stream_parser.test | RUN | 0.651703 | 3.266290 | 2.577859 | 0.070726 | 0.080095 | 0.067083 |
| string.test | RUN | 1.139624 | 7.863002 | 6.424759 | 0.002775 | 0.002368 | 0.002695 |
| string_view.test | RUN | 0.312421 | 1.034410 | 0.938687 | 0.002179 | 0.001764 | 0.001672 |
| value.test | RUN | 1.037632 | 9.460999 | 4.890109 | 0.003181 | 0.003070 | 0.003322 |
| value_from.test | RUN | 1.053380 | 4.837326 | 4.511550 | 0.002000 | 0.002078 | 0.002118 |
| value_stack.test | RUN | 0.501578 | 1.556501 | 1.591488 | 0.001751 | 0.001950 | 0.001880 |
| value_to.test | RUN | 2.407369 | 16.131985 | 11.242034 | 0.002992 | 0.002791 | 0.002777 |
| value_ref.test | RUN | 0.578590 | 2.450199 | 1.875183 | 0.001804 | 0.002000 | 0.001674 |
| utf8.test | RUN | 0.429646 | 1.520788 | 1.307646 | 0.001599 | 0.002068 | 0.001813 |
| visit.test | RUN | 0.590896 | 2.358039 | 1.941890 | 0.001916 | 0.001908 | 0.001738 |
| d2s_intrinsics_test.test | RUN | 0.433857 | 1.410165 | 1.381866 | 0.001619 | 0.001976 | 0.001798 |
| d2s_table_test.test | RUN | 0.444702 | 1.621273 | 1.399803 | 0.001856 | 0.001965 | 0.001708 |
| d2s_test.test | RUN | 0.458319 | 1.808195 | 1.580928 | 0.001902 | 0.001962 | 0.001782 |
| parse_into.test | RUN | 15.675598 | 133.197266 | 76.608462 | 0.003257 | 0.003264 | 0.003111 |
| limits.test | RUN | 1.753753 | 11.212219 | 7.465195 | 0.002052 | 0.002372 | 0.001940 |
| header_only.test | RUN | 1.146807 | 8.322465 | 5.808244 | 0.001394 | 0.001716 | 0.001660 |
| no_exceptions.test | RUN | 1.696775 | 9.870056 | 7.147328 | 0.001786 | 0.001955 | 0.001931 |
| intrusive_macros.test | RUN | 1.399103 | 9.331553 | 6.344496 | 0.001555 | 0.001926 | 0.001759 |
| _gdb-printers.test | RUN | 0.238838 | 0.698807 | 0.699576 | 0.160422 | 0.246661 | 0.202818 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.912×† | 0.906×, 0.918× | 1.099× |
| clang | 1.107×† | 1.146×, 1.067× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52429661755).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 10 | 0.001405s | 0.001295s | 0.001398s | byte equality observed |
| basic_parser.test | 1 | 0.196518s | 0.155953s | 0.344559s | native test oracle; output varies |
| conversion.test | 10 | 0.000861s | 0.000861s | 0.000872s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.000846s | 0.000870s | 0.000864s | byte equality observed |
| d2s_table_test.test | 10 | 0.000889s | 0.000867s | 0.000893s | byte equality observed |
| d2s_test.test | 10 | 0.000946s | 0.000907s | 0.000963s | byte equality observed |
| doc_background.test | 10 | 0.000887s | 0.000855s | 0.000896s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.000901s | 0.000865s | 0.000913s | byte equality observed |
| doc_parsing.test | 10 | 0.000936s | 0.000882s | 0.000939s | byte equality observed |
| doc_quick_look.test | 10 | 0.000900s | 0.000871s | 0.000895s | byte equality observed |
| doc_serializing.test | 10 | 0.000899s | 0.000844s | 0.000886s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.000881s | 0.000872s | 0.000886s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.000894s | 0.000847s | 0.000883s | byte equality observed |
| doc_using_numbers.test | 10 | 0.000889s | 0.000870s | 0.000864s | byte equality observed |
| double.test | 1 | 0.699901s | 0.647293s | 0.712141s | native test oracle; output varies |
| error.test | 10 | 0.000989s | 0.000894s | 0.001027s | byte equality observed |
| fwd.test | 10 | 0.000869s | 0.000847s | 0.000885s | byte equality observed |
| header_only.test | 10 | 0.000859s | 0.000857s | 0.000860s | byte equality observed |
| intrusive_macros.test | 10 | 0.000901s | 0.000908s | 0.000904s | byte equality observed |
| json.test | 10 | 0.000885s | 0.000879s | 0.000877s | byte equality observed |
| kind.test | 10 | 0.000911s | 0.000889s | 0.000880s | byte equality observed |
| limits.test | 10 | 0.001061s | 0.001055s | 0.001015s | byte equality observed |
| memory_resource.test | 10 | 0.000900s | 0.000883s | 0.000880s | byte equality observed |
| monotonic_resource.test | 10 | 0.001249s | 0.001173s | 0.001198s | byte equality observed |
| natvis.test | 10 | 0.000924s | 0.000899s | 0.000904s | byte equality observed |
| no_exceptions.test | 10 | 0.000910s | 0.000877s | 0.000905s | byte equality observed |
| null_resource.test | 10 | 0.000928s | 0.000902s | 0.000920s | byte equality observed |
| object.test | 5 | 0.002909s | 0.002503s | 0.002932s | native test oracle; output varies |
| parse.test | 10 | 0.001253s | 0.001213s | 0.001238s | byte equality observed |
| parse_into.test | 7 | 0.002344s | 0.002096s | 0.002087s | native test oracle; output varies |
| parser.test | 10 | 0.001012s | 0.000969s | 0.001016s | byte equality observed |
| pilfer.test | 10 | 0.000876s | 0.000857s | 0.000869s | byte equality observed |
| pointer.test | 10 | 0.001064s | 0.001035s | 0.001047s | byte equality observed |
| result_for.test | 10 | 0.000899s | 0.000866s | 0.000867s | byte equality observed |
| serialize.test | 10 | 0.000931s | 0.000923s | 0.000905s | byte equality observed |
| serializer.test | 10 | 0.001453s | 0.001428s | 0.001467s | byte equality observed |
| snippets.test | 10 | 0.001058s | 0.001050s | 0.001041s | byte equality observed |
| static_resource.test | 10 | 0.000952s | 0.000937s | 0.000925s | byte equality observed |
| storage_ptr.test | 10 | 0.000942s | 0.000937s | 0.000942s | byte equality observed |
| stream_parser.test | 1 | 0.053058s | 0.045803s | 0.039088s | native test oracle; output varies |
| string.test | 10 | 0.001547s | 0.001320s | 0.001503s | native test oracle; output varies |
| string_view.test | 10 | 0.000885s | 0.000900s | 0.000862s | byte equality observed |
| utf8.test | 10 | 0.000884s | 0.000852s | 0.000870s | byte equality observed |
| value.test | 10 | 0.001743s | 0.001597s | 0.001880s | native test oracle; output varies |
| value_from.test | 10 | 0.001044s | 0.001010s | 0.001017s | byte equality observed |
| value_ref.test | 8 | 0.000959s | 0.000895s | 0.000920s | byte equality observed |
| value_stack.test | 10 | 0.000918s | 0.000872s | 0.000892s | byte equality observed |
| value_to.test | 5 | 0.001548s | 0.001483s | 0.001525s | native test oracle; output varies |
| visit.test | 9 | 0.000909s | 0.000884s | 0.000900s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52429661755).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
