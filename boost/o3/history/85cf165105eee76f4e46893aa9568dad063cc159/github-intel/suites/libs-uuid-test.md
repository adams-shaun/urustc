# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.322331 | 0.814295 | 1.087295 | 0.000498 | 0.000565 | 0.001296 |
| test_uuid.test | RUN | 0.210028 | 0.677998 | 0.786239 | 0.001164 | 0.001262 | 0.001178 |
| test_uuid_no_simd.test | RUN | 0.203805 | 0.645403 | 0.710764 | 0.001159 | 0.001068 | 0.000880 |
| test_uuid_2.test | RUN | 0.146683 | 0.484332 | 0.530403 | 0.001230 | 0.001163 | 0.001182 |
| test_uuid_3.test | RUN | 0.115387 | 0.338738 | 0.407738 | 0.001143 | 0.001290 | 0.001098 |
| test_alignment.test | RUN | 0.108217 | 0.298685 | 0.371544 | 0.001243 | 0.001049 | 0.001234 |
| test_alignment_2.test | RUN | 0.109987 | 0.286569 | 0.373388 | 0.001192 | 0.001153 | 0.001271 |
| test_attribute_packed.test | RUN | 0.108859 | 0.300462 | 0.384503 | 0.001185 | 0.001215 | 0.001144 |
| test_pragma_pack.test | RUN | 0.110014 | 0.301083 | 0.387886 | 0.001353 | 0.001334 | 0.001170 |
| test_data.test | RUN | 0.132549 | 0.552306 | 0.531228 | 0.001172 | 0.001289 | 0.001229 |
| test_comparison.test | RUN | 0.185620 | 0.651742 | 0.746762 | 0.001181 | 0.001480 | 0.001247 |
| test_comparison_no_simd.test | RUN | 0.179776 | 0.740780 | 0.642877 | 0.001174 | 0.001267 | 0.001220 |
| test_io.test | RUN | 0.254609 | 1.261442 | 1.123622 | 0.001284 | 0.001497 | 0.001416 |
| test_io_no_simd.test | RUN | 0.253329 | 1.246613 | 1.057095 | 0.001161 | 0.001312 | 0.001275 |
| test_io_2.test | RUN | 0.192904 | 1.293085 | 0.776867 | 0.001252 | 0.001457 | 0.001157 |
| test_io_2_no_simd.test | RUN | 0.178498 | 1.231331 | 0.716448 | 0.001304 | 0.001583 | 0.001465 |
| test_to_chars.test | RUN | 0.173714 | 0.817348 | 0.727050 | 0.001252 | 0.001399 | 0.001321 |
| test_to_chars_no_simd.test | RUN | 0.168406 | 0.822974 | 0.708675 | 0.001292 | 0.001207 | 0.001332 |
| test_to_chars_2.test | RUN | 0.219102 | 1.513910 | 0.874534 | 0.001291 | 0.001528 | 0.001102 |
| test_to_chars_2_no_simd.test | RUN | 0.226446 | 1.598583 | 0.779168 | 0.001223 | 0.001222 | 0.001207 |
| test_to_chars_3.test | RUN | 0.142434 | 0.518442 | 0.527003 | 0.001255 | 0.001227 | 0.001236 |
| test_from_chars.test | RUN | 0.153934 | 0.753613 | 0.595533 | 0.001164 | 0.001098 | 0.001165 |
| test_from_chars_no_simd.test | RUN | 0.133623 | 0.604374 | 0.496681 | 0.001146 | 0.001240 | 0.001217 |
| test_from_chars_2.test | RUN | 0.150272 | 0.707818 | 0.575880 | 0.001139 | 0.001070 | 0.001089 |
| test_from_chars_2_no_simd.test | RUN | 0.126209 | 0.537228 | 0.471713 | 0.001038 | 0.001352 | 0.001265 |
| test_uuid_from_string.test | RUN | 0.184574 | 0.780903 | 0.724900 | 0.001030 | 0.001202 | 0.001119 |
| test_uuid_from_string_2.test | RUN | 0.164881 | 0.711764 | 0.588536 | 0.001376 | 0.001542 | 0.001565 |
| test_uuid_from_string_3.test | RUN | 0.166077 | 0.711569 | 0.630541 | 0.001152 | 0.001300 | 0.001327 |
| test_uuid_clock.test | RUN | 0.101366 | 0.283670 | 0.362415 | 0.001102 | 0.001381 | 0.001298 |
| test_nil_generator.test | RUN | 0.118901 | 0.340517 | 0.420419 | 0.001259 | 0.001277 | 0.001280 |
| test_string_generator.test | RUN | 0.154051 | 0.557307 | 0.602958 | 0.001174 | 0.001390 | 0.001364 |
| test_string_generator_2.test | RUN | 0.164805 | 0.795678 | 0.665301 | 0.001089 | 0.001200 | 0.001197 |
| test_random_generator.test | RUN | 0.271812 | 1.541798 | 0.988073 | 0.004355 | 0.004406 | 0.004285 |
| test_random_generator_2.test | RUN | 0.184592 | 0.593407 | 0.677806 | 0.001253 | 0.001322 | 0.001200 |
| test_name_generator.test | RUN | 0.174784 | 2.001326 | 0.732344 | 0.001207 | 0.001406 | 0.001219 |
| test_namespaces.test | RUN | 0.135394 | 0.417845 | 0.471759 | 0.001180 | 0.001307 | 0.001113 |
| test_name_generator_md5.test | RUN | 0.186410 | 0.954887 | 0.710744 | 0.001105 | 0.001378 | 0.001368 |
| test_name_generator_sha1.test | RUN | 0.173349 | 2.928009 | 0.711278 | 0.001225 | 0.001537 | 0.001275 |
| test_time_generator.test | RUN | 0.181549 | 0.580803 | 0.651454 | 0.001148 | 0.001363 | 0.001365 |
| test_time_generator_v1.test | RUN | 0.202110 | 0.656267 | 0.745469 | 0.001603 | 0.001735 | 0.001764 |
| test_time_generator_v1_2.test | RUN | 0.197013 | 0.617325 | 0.696355 | 0.001570 | 0.001681 | 0.001542 |
| test_time_generator_v1_3.test | RUN | 0.212518 | 0.637583 | 0.772510 | 0.003951 | 0.003824 | 0.003862 |
| test_time_generator_v6.test | RUN | 0.198755 | 0.645620 | 0.741160 | 0.001512 | 0.001830 | 0.001692 |
| test_time_generator_v6_2.test | RUN | 0.196723 | 0.607834 | 0.707740 | 0.001442 | 0.001652 | 0.001588 |
| test_time_generator_v6_3.test | RUN | 0.214409 | 0.648009 | 0.780967 | 0.003811 | 0.003712 | 0.004854 |
| test_time_generator_v7.test | RUN | 0.193830 | 0.640052 | 0.723307 | 0.001442 | 0.001476 | 0.001530 |
| test_time_generator_v7_2.test | RUN | 0.178906 | 0.574702 | 0.647710 | 0.001348 | 0.001484 | 0.001370 |
| test_time_generator_v7_3.test | RUN | 0.182364 | 0.720879 | 0.676331 | 0.002630 | 0.002852 | 0.002930 |
| test_serialization.test | RUN | 0.319837 | 1.106176 | 1.228396 | 0.001408 | 0.001284 | 0.001390 |
| test_tagging.test | RUN | 0.186580 | 0.680606 | 0.665600 | 0.001229 | 0.001318 | 0.001327 |
| test_uuid_class.test | RUN | 0.189577 | 0.601763 | 0.701082 | 0.001123 | 0.001104 | 0.001356 |
| test_uuid_in_map.test | RUN | 0.209461 | 0.695784 | 0.774987 | 0.001061 | 0.001198 | 0.001234 |
| test_hash.test | RUN | 0.203936 | 0.621552 | 0.713722 | 0.001284 | 0.001248 | 0.001415 |
| test_hash_value.test | RUN | 0.147012 | 0.432841 | 0.527635 | 0.004232 | 0.004204 | 0.004115 |
| test_std_unordered.test | RUN | 0.194908 | 0.708450 | 0.726263 | 0.001287 | 0.001490 | 0.001301 |
| test_boost_unordered.test | RUN | 0.276640 | 0.902381 | 0.927656 | 0.001266 | 0.001200 | 0.001210 |
| test_detail_md5.test | RUN | 0.131417 | 0.445692 | 0.507191 | 0.001063 | 0.001224 | 0.001196 |
| test_detail_sha1.test | RUN | 0.121899 | 0.572194 | 0.482066 | 0.008020 | 0.008177 | 0.007182 |
| test_detail_endian.test | RUN | 0.097683 | 0.327096 | 0.336936 | 0.001010 | 0.001240 | 0.001126 |
| test_detail_chacha20.test | RUN | 0.106619 | 0.402308 | 0.360431 | 0.001203 | 0.001320 | 0.001243 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.092264 | 0.224859 | 0.287802 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.090750 | 0.224224 | 0.292260 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.157172 | 0.445605 | 0.522139 | 0.001165 | 0.001294 | 0.001234 |
| test_bench_random.test | RUN | 0.180115 | 0.579400 | 0.677707 | 0.016889 | 0.017011 | 0.016971 |
| test_entropy_error.test | RUN | 0.086783 | 0.257957 | 0.314083 | 0.001061 | 0.001243 | 0.001397 |
| test_detail_random_provider.test | RUN | 0.163726 | 0.454288 | 0.585126 | 0.001290 | 0.001312 | 0.001153 |
| test_constants.test | RUN | 0.136044 | 0.426652 | 0.483581 | 0.001064 | 0.001272 | 0.001047 |
| test_uuid_cx.test | COMPILE | 0.076357 | 0.186146 | 0.239799 | — | — | — |
| test_uuid_cx2.test | RUN | 0.143647 | 0.485527 | 0.529095 | 0.001252 | 0.001160 | 0.001260 |
| test_uuid_cx3.test | RUN | 0.126766 | 0.372054 | 0.463890 | 0.001119 | 0.001332 | 0.001070 |
| test_uuid_cx3_no_simd.test | RUN | 0.116948 | 0.351979 | 0.412158 | 0.001230 | 0.001334 | 0.001185 |
| test_hash_value_cx.test | RUN | 0.114052 | 0.333943 | 0.413642 | 0.000983 | 0.001205 | 0.001074 |
| test_string_generator_cx.test | RUN | 0.134930 | 0.420575 | 0.490444 | 0.001158 | 0.001252 | 0.001148 |
| test_string_generator_cx2.test | RUN | 0.183519 | 0.527654 | 0.558807 | 0.001128 | 0.001267 | 0.001165 |
| test_constants_cx.test | RUN | 0.111706 | 0.289211 | 0.386329 | 0.001093 | 0.001280 | 0.001139 |
| test_from_chars_cx.test | RUN | 0.147025 | 0.571115 | 0.513561 | 0.001074 | 0.001380 | 0.001316 |
| test_from_chars_cx2.test | RUN | 0.153700 | 0.691686 | 0.567871 | 0.001137 | 0.001234 | 0.001235 |
| test_to_chars_cx.test | RUN | 0.153573 | 0.649203 | 0.618630 | 0.000916 | 0.001212 | 0.001293 |
| test_uuid_from_string_cx.test | RUN | 0.165782 | 0.646518 | 0.608616 | 0.000856 | 0.000888 | 0.000907 |
| quick.test | RUN | 0.173186 | 0.488950 | 0.576304 | 0.000772 | 0.000888 | 0.000875 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.002× | 0.989×, 1.015× | 1.001× |
| clang | 1.006× | 1.005×, 1.008× | 0.994× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52360571449).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.000774s | 0.000775s | 0.000762s | byte equality observed |
| test_alignment.test | 10 | 0.000780s | 0.000804s | 0.000791s | byte equality observed |
| test_alignment_2.test | 10 | 0.000788s | 0.000780s | 0.000806s | byte equality observed |
| test_attribute_packed.test | 10 | 0.000746s | 0.000732s | 0.000760s | byte equality observed |
| test_bench_random.test | 2 | 0.016444s | 0.016442s | 0.016449s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.000782s | 0.000780s | 0.000763s | byte equality observed |
| test_comparison.test | 10 | 0.000749s | 0.000737s | 0.000739s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.000791s | 0.000792s | 0.000732s | byte equality observed |
| test_constants.test | 10 | 0.000804s | 0.000834s | 0.000784s | byte equality observed |
| test_constants_cx.test | 10 | 0.000766s | 0.000778s | 0.000815s | byte equality observed |
| test_data.test | 10 | 0.000780s | 0.000784s | 0.000834s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.000819s | 0.000788s | 0.000820s | byte equality observed |
| test_detail_endian.test | 10 | 0.000806s | 0.000809s | 0.000785s | byte equality observed |
| test_detail_md5.test | 10 | 0.000814s | 0.000810s | 0.000806s | byte equality observed |
| test_detail_random_provider.test | 10 | 0.000813s | 0.000806s | 0.000799s | byte equality observed |
| test_detail_sha1.test | 4 | 0.005577s | 0.006425s | 0.005678s | byte equality observed |
| test_entropy_error.test | 10 | 0.000751s | 0.000753s | 0.000740s | byte equality observed |
| test_from_chars.test | 10 | 0.000762s | 0.000740s | 0.000744s | byte equality observed |
| test_from_chars_2.test | 10 | 0.000787s | 0.000801s | 0.000816s | byte equality observed |
| test_from_chars_2_no_simd.test | 6 | 0.000819s | 0.000822s | 0.000811s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.000788s | 0.000816s | 0.000821s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.000806s | 0.000812s | 0.000799s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.000811s | 0.000833s | 0.000833s | byte equality observed |
| test_hash.test | 10 | 0.000833s | 0.000827s | 0.000816s | byte equality observed |
| test_hash_value.test | 6 | 0.003231s | 0.003176s | 0.003142s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.000750s | 0.000750s | 0.000735s | byte equality observed |
| test_include1.test | 10 | 0.000350s | 0.000356s | 0.000745s | byte equality observed |
| test_io.test | 10 | 0.000856s | 0.000839s | 0.000827s | byte equality observed |
| test_io_2.test | 10 | 0.000877s | 0.000904s | 0.000874s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.000884s | 0.000906s | 0.000862s | byte equality observed |
| test_io_no_simd.test | 10 | 0.000833s | 0.000892s | 0.000836s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.000809s | 0.000807s | 0.000799s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.000837s | 0.000825s | 0.000795s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.000835s | 0.000814s | 0.000824s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.000845s | 0.000828s | 0.000851s | byte equality observed |
| test_namespaces.test | 10 | 0.000831s | 0.000814s | 0.000804s | byte equality observed |
| test_nil_generator.test | 10 | 0.000798s | 0.000805s | 0.000808s | byte equality observed |
| test_pragma_pack.test | 10 | 0.000760s | 0.000765s | 0.000732s | byte equality observed |
| test_random_generator.test | 5 | 0.003837s | 0.003822s | 0.003853s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.000754s | 0.000757s | 0.000744s | byte equality observed |
| test_serialization.test | 10 | 0.000872s | 0.000870s | 0.000863s | byte equality observed |
| test_std_unordered.test | 10 | 0.000866s | 0.000857s | 0.000847s | byte equality observed |
| test_string_generator.test | 10 | 0.000860s | 0.000842s | 0.000854s | byte equality observed |
| test_string_generator_2.test | 10 | 0.000816s | 0.000795s | 0.000795s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.000784s | 0.000801s | 0.000775s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.000799s | 0.000808s | 0.000813s | byte equality observed |
| test_tagging.test | 10 | 0.000817s | 0.000831s | 0.000834s | byte equality observed |
| test_time_generator.test | 10 | 0.000824s | 0.000834s | 0.000842s | byte equality observed |
| test_time_generator_v1.test | 10 | 0.001139s | 0.001224s | 0.001200s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.000982s | 0.001025s | 0.001024s | byte equality observed |
| test_time_generator_v1_3.test | 4 | 0.004610s | 0.004024s | 0.004476s | byte equality observed |
| test_time_generator_v6.test | 10 | 0.001168s | 0.001237s | 0.001250s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.000999s | 0.001030s | 0.001054s | byte equality observed |
| test_time_generator_v6_3.test | 4 | 0.004579s | 0.004424s | 0.004668s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.000990s | 0.001000s | 0.001017s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.000862s | 0.000873s | 0.000838s | byte equality observed |
| test_time_generator_v7_3.test | 8 | 0.002359s | 0.002380s | 0.002372s | byte equality observed |
| test_to_chars.test | 10 | 0.000801s | 0.000800s | 0.000790s | byte equality observed |
| test_to_chars_2.test | 10 | 0.000779s | 0.000779s | 0.000771s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.000812s | 0.000835s | 0.000837s | byte equality observed |
| test_to_chars_3.test | 10 | 0.000815s | 0.000788s | 0.000800s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.000796s | 0.000783s | 0.000802s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.000830s | 0.000818s | 0.000845s | byte equality observed |
| test_uuid.test | 10 | 0.000820s | 0.000797s | 0.000795s | byte equality observed |
| test_uuid_2.test | 10 | 0.000829s | 0.000809s | 0.000824s | byte equality observed |
| test_uuid_3.test | 10 | 0.000816s | 0.000769s | 0.000829s | byte equality observed |
| test_uuid_class.test | 10 | 0.000833s | 0.000822s | 0.000817s | byte equality observed |
| test_uuid_clock.test | 10 | 0.000768s | 0.000763s | 0.000819s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.000800s | 0.000784s | 0.000839s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.000777s | 0.000813s | 0.000803s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.000781s | 0.000814s | 0.000817s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.000801s | 0.000828s | 0.000794s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.000959s | 0.000976s | 0.000972s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.000853s | 0.000841s | 0.000870s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.000805s | 0.000802s | 0.000775s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.000793s | 0.000815s | 0.000797s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.000781s | 0.000810s | 0.000818s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52360571449).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
