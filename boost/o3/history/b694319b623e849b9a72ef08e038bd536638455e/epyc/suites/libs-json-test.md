# libs/json/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| array.test | RUN | 1.276073 | 6.350764 | 6.651769 | 0.003354 | 0.002840 | 0.003538 |
| basic_parser.test | RUN | 7.936545 | 141.151244 | 97.548767 | 0.701005 | 0.289986 | 1.123697 |
| conversion.test | RUN | 0.894488 | 2.412382 | 3.395813 | 0.001760 | 0.001998 | 0.002006 |
| doc_background.test | RUN | 0.884656 | 2.446468 | 3.483993 | 0.002124 | 0.002073 | 0.002060 |
| doc_forward_conversion.test | RUN | 0.917658 | 2.870676 | 3.882713 | 0.001957 | 0.002188 | 0.002075 |
| doc_parsing.test | RUN | 0.934851 | 2.561695 | 3.538588 | 0.002126 | 0.002149 | 0.002133 |
| doc_quick_look.test | RUN | 1.218016 | 3.208765 | 4.805505 | 0.002250 | 0.002021 | 0.001647 |
| doc_serializing.test | RUN | 0.858558 | 2.332230 | 3.292331 | 0.002242 | 0.002098 | 0.001840 |
| doc_storage_ptr.test | RUN | 0.852158 | 2.423040 | 3.346128 | 0.002196 | 0.001940 | 0.002112 |
| doc_uses_allocator.test | RUN | 0.854626 | 2.422048 | 3.310092 | 0.002117 | 0.002181 | 0.002168 |
| doc_using_numbers.test | RUN | 0.923880 | 2.377098 | 3.685629 | 0.001870 | 0.002086 | 0.002118 |
| double.test | RUN | 1.027407 | 3.920918 | 4.422358 | 2.059845 | 1.768830 | 2.117299 |
| error.test | RUN | 0.676222 | 2.343836 | 2.700557 | 0.001990 | 0.002179 | 0.001978 |
| fwd.test | RUN | 0.784311 | 2.435418 | 3.108101 | 0.001924 | 0.002198 | 0.001562 |
| json.test | RUN | 0.839737 | 2.819208 | 3.698285 | 0.001894 | 0.002201 | 0.001962 |
| kind.test | RUN | 0.637119 | 2.091027 | 2.652243 | 0.002127 | 0.002074 | 0.002081 |
| memory_resource.test | RUN | 0.912088 | 2.775087 | 3.456676 | 0.001822 | 0.002035 | 0.001860 |
| monotonic_resource.test | RUN | 0.767874 | 2.682601 | 3.511738 | 0.002670 | 0.002776 | 0.002978 |
| natvis.test | RUN | 0.840588 | 2.450921 | 3.131268 | 0.002024 | 0.002114 | 0.001772 |
| null_resource.test | RUN | 0.697663 | 2.202380 | 2.570162 | 0.002265 | 0.002231 | 0.001948 |
| object.test | RUN | 1.433327 | 7.458098 | 8.161239 | 0.009814 | 0.007657 | 0.008060 |
| parse.test | RUN | 0.932276 | 3.840440 | 3.704571 | 0.002836 | 0.002842 | 0.002886 |
| parser.test | RUN | 0.874988 | 3.259961 | 3.369110 | 0.002107 | 0.002006 | 0.002092 |
| pilfer.test | RUN | 0.458474 | 1.482367 | 1.498014 | 0.001970 | 0.001848 | 0.001934 |
| pointer.test | RUN | 1.022579 | 4.426804 | 4.663232 | 0.002460 | 0.002552 | 0.002548 |
| result_for.test | RUN | 0.862812 | 2.645274 | 3.249496 | 0.001874 | 0.002113 | 0.002052 |
| serialize.test | RUN | 0.839471 | 2.746668 | 3.317183 | 0.002166 | 0.002232 | 0.002170 |
| serializer.test | RUN | 1.339256 | 8.054162 | 7.593346 | 0.003439 | 0.003423 | 0.003073 |
| snippets.test | RUN | 2.171101 | 10.039846 | 11.008823 | 0.002362 | 0.002218 | 0.002474 |
| static_resource.test | RUN | 0.838353 | 2.393358 | 3.057708 | 0.002066 | 0.002140 | 0.002210 |
| storage_ptr.test | RUN | 0.871088 | 2.662804 | 3.204587 | 0.002012 | 0.002174 | 0.002228 |
| stream_parser.test | RUN | 1.081969 | 4.915535 | 4.301028 | 0.132657 | 0.167995 | 0.109426 |
| string.test | RUN | 1.820279 | 11.617086 | 11.447875 | 0.003607 | 0.003009 | 0.003084 |
| string_view.test | RUN | 0.512372 | 1.591359 | 1.734440 | 0.001879 | 0.002268 | 0.001721 |
| value.test | RUN | 1.859959 | 11.391886 | 9.677246 | 0.004821 | 0.003830 | 0.004973 |
| value_from.test | RUN | 1.684763 | 7.598712 | 8.015781 | 0.002304 | 0.002593 | 0.002441 |
| value_stack.test | RUN | 0.848023 | 2.525774 | 3.219710 | 0.001865 | 0.002061 | 0.002321 |
| value_to.test | RUN | 3.826905 | 23.352834 | 21.124386 | 0.003900 | 0.004030 | 0.003838 |
| value_ref.test | RUN | 0.936264 | 3.351774 | 4.219204 | 0.002106 | 0.002172 | 0.002081 |
| utf8.test | RUN | 0.712370 | 2.019327 | 2.738476 | 0.002092 | 0.001879 | 0.002064 |
| visit.test | RUN | 0.947386 | 3.465069 | 3.722670 | 0.001952 | 0.001965 | 0.002076 |
| d2s_intrinsics_test.test | RUN | 0.690123 | 1.922214 | 2.557017 | 0.002055 | 0.001955 | 0.002134 |
| d2s_table_test.test | RUN | 0.700656 | 2.104746 | 2.597967 | 0.002010 | 0.001914 | 0.002079 |
| d2s_test.test | RUN | 0.772809 | 2.677497 | 3.217260 | 0.002290 | 0.001932 | 0.001805 |
| parse_into.test | RUN | 23.310229 | 181.055732 | 120.107628 | 0.003432 | 0.003234 | 0.002987 |
| limits.test | RUN | 2.815993 | 15.353097 | 12.584413 | 0.002650 | 0.002344 | 0.002155 |
| header_only.test | RUN | 1.924010 | 12.083573 | 10.284713 | 0.002000 | 0.001966 | 0.001750 |
| no_exceptions.test | RUN | 2.644581 | 13.927412 | 13.302391 | 0.002282 | 0.002119 | 0.002054 |
| intrusive_macros.test | RUN | 2.222944 | 14.060949 | 11.219742 | 0.002248 | 0.002008 | 0.002043 |
| _gdb-printers.test | RUN | 0.404690 | 0.990775 | 1.545196 | 0.235412 | 0.381973 | 0.258142 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.907× | 0.907×, 0.906× | 0.997× |
| clang | 1.096× | 1.099×, 1.094× | 1.003× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52806522475).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| array.test | 5 | 0.002150s | 0.001876s | 0.001913s | native test oracle; output varies |
| basic_parser.test | 1 | 0.401612s | 0.302863s | 0.646146s | native test oracle; output varies |
| conversion.test | 10 | 0.001121s | 0.001099s | 0.001105s | byte equality observed |
| d2s_intrinsics_test.test | 10 | 0.001123s | 0.001099s | 0.001107s | byte equality observed |
| d2s_table_test.test | 10 | 0.001163s | 0.001120s | 0.001127s | byte equality observed |
| d2s_test.test | 10 | 0.001217s | 0.001186s | 0.001181s | byte equality observed |
| doc_background.test | 10 | 0.001174s | 0.001123s | 0.001122s | byte equality observed |
| doc_forward_conversion.test | 10 | 0.001187s | 0.001150s | 0.001174s | byte equality observed |
| doc_parsing.test | 10 | 0.001190s | 0.001173s | 0.001178s | byte equality observed |
| doc_quick_look.test | 10 | 0.001165s | 0.001155s | 0.001157s | byte equality observed |
| doc_serializing.test | 10 | 0.001171s | 0.001126s | 0.001119s | byte equality observed |
| doc_storage_ptr.test | 10 | 0.001143s | 0.001152s | 0.001153s | byte equality observed |
| doc_uses_allocator.test | 10 | 0.001175s | 0.001106s | 0.001116s | byte equality observed |
| doc_using_numbers.test | 10 | 0.001160s | 0.001140s | 0.001138s | byte equality observed |
| double.test | 1 | 1.220107s | 1.160907s | 1.162843s | native test oracle; output varies |
| error.test | 10 | 0.001200s | 0.001183s | 0.001221s | byte equality observed |
| fwd.test | 10 | 0.001124s | 0.001115s | 0.001144s | byte equality observed |
| header_only.test | 10 | 0.001121s | 0.001101s | 0.001129s | byte equality observed |
| intrusive_macros.test | 10 | 0.001177s | 0.001156s | 0.001166s | byte equality observed |
| json.test | 10 | 0.001139s | 0.001149s | 0.001164s | byte equality observed |
| kind.test | 10 | 0.001165s | 0.001171s | 0.001185s | byte equality observed |
| limits.test | 10 | 0.001373s | 0.001332s | 0.001388s | byte equality observed |
| memory_resource.test | 10 | 0.001164s | 0.001164s | 0.001174s | byte equality observed |
| monotonic_resource.test | 10 | 0.001621s | 0.001530s | 0.001657s | byte equality observed |
| natvis.test | 10 | 0.001185s | 0.001174s | 0.001175s | byte equality observed |
| no_exceptions.test | 10 | 0.001175s | 0.001157s | 0.001171s | byte equality observed |
| null_resource.test | 10 | 0.001205s | 0.001217s | 0.001204s | byte equality observed |
| object.test | 3 | 0.005159s | 0.004021s | 0.004776s | native test oracle; output varies |
| parse.test | 10 | 0.001648s | 0.001620s | 0.001631s | byte equality observed |
| parse_into.test | 7 | 0.002597s | 0.002469s | 0.002407s | native test oracle; output varies |
| parser.test | 10 | 0.001296s | 0.001287s | 0.001293s | byte equality observed |
| pilfer.test | 10 | 0.001135s | 0.001148s | 0.001136s | byte equality observed |
| pointer.test | 10 | 0.001369s | 0.001350s | 0.001349s | byte equality observed |
| result_for.test | 10 | 0.001152s | 0.001150s | 0.001143s | byte equality observed |
| serialize.test | 10 | 0.001177s | 0.001209s | 0.001185s | byte equality observed |
| serializer.test | 9 | 0.001947s | 0.001935s | 0.001918s | native test oracle; output varies |
| snippets.test | 10 | 0.001352s | 0.001348s | 0.001352s | byte equality observed |
| static_resource.test | 10 | 0.001236s | 0.001220s | 0.001209s | byte equality observed |
| storage_ptr.test | 10 | 0.001208s | 0.001243s | 0.001200s | byte equality observed |
| stream_parser.test | 1 | 0.081924s | 0.077495s | 0.056651s | native test oracle; output varies |
| string.test | 9 | 0.001941s | 0.001708s | 0.001913s | native test oracle; output varies |
| string_view.test | 10 | 0.001123s | 0.001153s | 0.001150s | byte equality observed |
| utf8.test | 10 | 0.001124s | 0.001151s | 0.001148s | byte equality observed |
| value.test | 7 | 0.002543s | 0.002356s | 0.002886s | native test oracle; output varies |
| value_from.test | 10 | 0.001320s | 0.001349s | 0.001338s | byte equality observed |
| value_ref.test | 10 | 0.001185s | 0.001194s | 0.001202s | byte equality observed |
| value_stack.test | 10 | 0.001167s | 0.001190s | 0.001184s | byte equality observed |
| value_to.test | 9 | 0.002043s | 0.002086s | 0.002093s | native test oracle; output varies |
| visit.test | 10 | 0.001153s | 0.001184s | 0.001172s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52806522475).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
