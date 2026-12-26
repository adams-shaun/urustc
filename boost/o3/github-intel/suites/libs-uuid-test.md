# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.352474 | 0.800862 | 1.053788 | 0.000576 | 0.000522 | 0.001063 |
| test_uuid.test | RUN | 0.227642 | 0.666846 | 0.768488 | 0.001318 | 0.001366 | 0.001098 |
| test_uuid_no_simd.test | RUN | 0.223536 | 0.654633 | 0.694258 | 0.001529 | 0.001246 | 0.001030 |
| test_uuid_2.test | RUN | 0.159012 | 0.479815 | 0.516233 | 0.001247 | 0.001477 | 0.001056 |
| test_uuid_3.test | RUN | 0.132020 | 0.336856 | 0.402681 | 0.001455 | 0.001437 | 0.000953 |
| test_alignment.test | RUN | 0.121920 | 0.302571 | 0.364219 | 0.001368 | 0.001240 | 0.001078 |
| test_alignment_2.test | RUN | 0.119145 | 0.297072 | 0.370653 | 0.001201 | 0.001168 | 0.001185 |
| test_attribute_packed.test | RUN | 0.122840 | 0.297484 | 0.368152 | 0.001444 | 0.001353 | 0.001156 |
| test_pragma_pack.test | RUN | 0.120551 | 0.303435 | 0.365471 | 0.001362 | 0.001280 | 0.001087 |
| test_data.test | RUN | 0.144497 | 0.563411 | 0.532020 | 0.001360 | 0.001311 | 0.001131 |
| test_comparison.test | RUN | 0.201133 | 0.642893 | 0.702736 | 0.001242 | 0.001363 | 0.001106 |
| test_comparison_no_simd.test | RUN | 0.200618 | 0.745393 | 0.651051 | 0.001577 | 0.001423 | 0.001252 |
| test_io.test | RUN | 0.280042 | 1.267788 | 1.100350 | 0.001582 | 0.001529 | 0.001294 |
| test_io_no_simd.test | RUN | 0.280704 | 1.242652 | 1.024789 | 0.001314 | 0.001500 | 0.001136 |
| test_io_2.test | RUN | 0.211969 | 1.304374 | 0.765573 | 0.001431 | 0.001277 | 0.001235 |
| test_io_2_no_simd.test | RUN | 0.192640 | 1.236841 | 0.696539 | 0.001516 | 0.001598 | 0.001282 |
| test_to_chars.test | RUN | 0.195153 | 0.825428 | 0.709523 | 0.001459 | 0.001350 | 0.001094 |
| test_to_chars_no_simd.test | RUN | 0.191696 | 0.824677 | 0.682158 | 0.001410 | 0.001398 | 0.001186 |
| test_to_chars_2.test | RUN | 0.244794 | 1.511860 | 0.851244 | 0.001426 | 0.001463 | 0.001101 |
| test_to_chars_2_no_simd.test | RUN | 0.261717 | 1.601480 | 0.762731 | 0.001527 | 0.001362 | 0.001045 |
| test_to_chars_3.test | RUN | 0.158739 | 0.523121 | 0.509844 | 0.001255 | 0.001300 | 0.001068 |
| test_from_chars.test | RUN | 0.177181 | 0.759065 | 0.589960 | 0.001085 | 0.001240 | 0.001136 |
| test_from_chars_no_simd.test | RUN | 0.140108 | 0.606376 | 0.484158 | 0.001282 | 0.001209 | 0.001079 |
| test_from_chars_2.test | RUN | 0.167724 | 0.711668 | 0.558257 | 0.001296 | 0.001242 | 0.001079 |
| test_from_chars_2_no_simd.test | RUN | 0.135953 | 0.540328 | 0.462647 | 0.001251 | 0.001315 | 0.001012 |
| test_uuid_from_string.test | RUN | 0.194919 | 0.785564 | 0.699211 | 0.001367 | 0.001417 | 0.001157 |
| test_uuid_from_string_2.test | RUN | 0.181254 | 0.704126 | 0.574776 | 0.001453 | 0.001516 | 0.001385 |
| test_uuid_from_string_3.test | RUN | 0.181041 | 0.722136 | 0.604590 | 0.001329 | 0.001402 | 0.001187 |
| test_uuid_clock.test | RUN | 0.107997 | 0.291776 | 0.352269 | 0.001160 | 0.001425 | 0.001165 |
| test_nil_generator.test | RUN | 0.130726 | 0.340736 | 0.417532 | 0.001462 | 0.001359 | 0.001093 |
| test_string_generator.test | RUN | 0.165482 | 0.572748 | 0.576091 | 0.001387 | 0.001521 | 0.001198 |
| test_string_generator_2.test | RUN | 0.184426 | 0.810484 | 0.657520 | 0.001258 | 0.001168 | 0.001161 |
| test_random_generator.test | RUN | 0.289710 | 1.553626 | 0.995102 | 0.004269 | 0.004357 | 0.004225 |
| test_random_generator_2.test | RUN | 0.200005 | 0.595966 | 0.659682 | 0.001298 | 0.001292 | 0.001052 |
| test_name_generator.test | RUN | 0.189634 | 2.016924 | 0.727568 | 0.001317 | 0.001503 | 0.001016 |
| test_namespaces.test | RUN | 0.145290 | 0.420282 | 0.479728 | 0.001303 | 0.001373 | 0.001018 |
| test_name_generator_md5.test | RUN | 0.199581 | 0.949316 | 0.692207 | 0.001557 | 0.001246 | 0.001116 |
| test_name_generator_sha1.test | RUN | 0.189313 | 2.970787 | 0.683399 | 0.001479 | 0.001422 | 0.001108 |
| test_time_generator.test | RUN | 0.192030 | 0.584629 | 0.636636 | 0.001248 | 0.001335 | 0.001031 |
| test_time_generator_v1.test | RUN | 0.214724 | 0.651518 | 0.713934 | 0.001920 | 0.001804 | 0.001622 |
| test_time_generator_v1_2.test | RUN | 0.211155 | 0.609483 | 0.679593 | 0.001605 | 0.001805 | 0.001353 |
| test_time_generator_v1_3.test | RUN | 0.228295 | 0.646730 | 0.743348 | 0.004689 | 0.003759 | 0.004532 |
| test_time_generator_v6.test | RUN | 0.216485 | 0.649649 | 0.719254 | 0.001737 | 0.001851 | 0.001654 |
| test_time_generator_v6_2.test | RUN | 0.212001 | 0.612387 | 0.682694 | 0.001516 | 0.001811 | 0.001416 |
| test_time_generator_v6_3.test | RUN | 0.232557 | 0.656326 | 0.757708 | 0.005181 | 0.003817 | 0.004129 |
| test_time_generator_v7.test | RUN | 0.204607 | 0.653293 | 0.689764 | 0.001430 | 0.001400 | 0.001358 |
| test_time_generator_v7_2.test | RUN | 0.189237 | 0.573289 | 0.633802 | 0.001453 | 0.001356 | 0.001283 |
| test_time_generator_v7_3.test | RUN | 0.194601 | 0.735397 | 0.656138 | 0.002884 | 0.002804 | 0.002615 |
| test_serialization.test | RUN | 0.348300 | 1.105520 | 1.205097 | 0.001633 | 0.001361 | 0.001208 |
| test_tagging.test | RUN | 0.197119 | 0.680430 | 0.650709 | 0.001279 | 0.001114 | 0.001213 |
| test_uuid_class.test | RUN | 0.204376 | 0.597784 | 0.688718 | 0.001376 | 0.000868 | 0.001039 |
| test_uuid_in_map.test | RUN | 0.225324 | 0.693157 | 0.743389 | 0.001272 | 0.001133 | 0.001025 |
| test_hash.test | RUN | 0.224232 | 0.624022 | 0.691072 | 0.001320 | 0.001251 | 0.001133 |
| test_hash_value.test | RUN | 0.163522 | 0.432642 | 0.512712 | 0.004645 | 0.004289 | 0.003950 |
| test_std_unordered.test | RUN | 0.210685 | 0.706238 | 0.694701 | 0.001407 | 0.001430 | 0.001210 |
| test_boost_unordered.test | RUN | 0.302366 | 0.911073 | 0.895739 | 0.001314 | 0.001352 | 0.001051 |
| test_detail_md5.test | RUN | 0.145464 | 0.435597 | 0.504389 | 0.001223 | 0.001219 | 0.001077 |
| test_detail_sha1.test | RUN | 0.133546 | 0.564402 | 0.456831 | 0.008426 | 0.007916 | 0.006744 |
| test_detail_endian.test | RUN | 0.103406 | 0.323181 | 0.341284 | 0.001235 | 0.001342 | 0.001040 |
| test_detail_chacha20.test | RUN | 0.116903 | 0.395492 | 0.349857 | 0.001285 | 0.001184 | 0.001097 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.096051 | 0.221434 | 0.272005 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.100861 | 0.217768 | 0.277991 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.170161 | 0.420244 | 0.487468 | 0.001378 | 0.001189 | 0.001072 |
| test_bench_random.test | RUN | 0.192942 | 0.574143 | 0.659179 | 0.017176 | 0.016958 | 0.016633 |
| test_entropy_error.test | RUN | 0.095726 | 0.256687 | 0.304056 | 0.001023 | 0.001175 | 0.001087 |
| test_detail_random_provider.test | RUN | 0.183556 | 0.452917 | 0.576968 | 0.001395 | 0.001119 | 0.001072 |
| test_constants.test | RUN | 0.144442 | 0.428473 | 0.476845 | 0.001217 | 0.001214 | 0.001034 |
| test_uuid_cx.test | COMPILE | 0.081868 | 0.186176 | 0.228697 | — | — | — |
| test_uuid_cx2.test | RUN | 0.156224 | 0.473020 | 0.510164 | 0.001300 | 0.001244 | 0.001075 |
| test_uuid_cx3.test | RUN | 0.138302 | 0.372918 | 0.448020 | 0.001047 | 0.001341 | 0.001106 |
| test_uuid_cx3_no_simd.test | RUN | 0.127228 | 0.348238 | 0.404988 | 0.001349 | 0.001124 | 0.000969 |
| test_hash_value_cx.test | RUN | 0.128973 | 0.334222 | 0.404900 | 0.001093 | 0.001234 | 0.001072 |
| test_string_generator_cx.test | RUN | 0.144676 | 0.423161 | 0.475064 | 0.001233 | 0.001293 | 0.001139 |
| test_string_generator_cx2.test | RUN | 0.191160 | 0.513417 | 0.535616 | 0.001182 | 0.001209 | 0.001258 |
| test_constants_cx.test | RUN | 0.120638 | 0.286215 | 0.380045 | 0.001444 | 0.001308 | 0.001089 |
| test_from_chars_cx.test | RUN | 0.161149 | 0.551814 | 0.506905 | 0.001245 | 0.001223 | 0.001097 |
| test_from_chars_cx2.test | RUN | 0.166865 | 0.686474 | 0.563627 | 0.001315 | 0.001087 | 0.001085 |
| test_to_chars_cx.test | RUN | 0.167618 | 0.637373 | 0.612720 | 0.001466 | 0.001191 | 0.000802 |
| test_uuid_from_string_cx.test | RUN | 0.174525 | 0.639253 | 0.573206 | 0.000966 | 0.000886 | 0.000762 |
| quick.test | RUN | 0.181507 | 0.490900 | 0.557268 | 0.000831 | 0.000823 | 0.000748 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.005× | 1.004×, 1.006× | 0.993× |
| clang | 1.011× | 1.016×, 1.006× | 1.013× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52015012447).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.000787s | 0.000790s | 0.000787s | byte equality observed |
| test_alignment.test | 10 | 0.000800s | 0.000767s | 0.000785s | byte equality observed |
| test_alignment_2.test | 10 | 0.000787s | 0.000767s | 0.000815s | byte equality observed |
| test_attribute_packed.test | 10 | 0.000735s | 0.000713s | 0.000732s | byte equality observed |
| test_bench_random.test | 2 | 0.016347s | 0.016313s | 0.016314s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.000785s | 0.000764s | 0.000778s | byte equality observed |
| test_comparison.test | 10 | 0.000742s | 0.000724s | 0.000759s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.000785s | 0.000773s | 0.000771s | byte equality observed |
| test_constants.test | 10 | 0.000793s | 0.000819s | 0.000818s | byte equality observed |
| test_constants_cx.test | 10 | 0.000757s | 0.000783s | 0.000778s | byte equality observed |
| test_data.test | 10 | 0.000786s | 0.000782s | 0.000782s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.000809s | 0.000760s | 0.000769s | byte equality observed |
| test_detail_endian.test | 10 | 0.000802s | 0.000774s | 0.000776s | byte equality observed |
| test_detail_md5.test | 10 | 0.000796s | 0.000808s | 0.000790s | byte equality observed |
| test_detail_random_provider.test | 10 | 0.000805s | 0.000798s | 0.000793s | byte equality observed |
| test_detail_sha1.test | 3 | 0.005554s | 0.006344s | 0.005643s | byte equality observed |
| test_entropy_error.test | 10 | 0.000732s | 0.000747s | 0.000752s | byte equality observed |
| test_from_chars.test | 10 | 0.000776s | 0.000781s | 0.000788s | byte equality observed |
| test_from_chars_2.test | 10 | 0.000802s | 0.000805s | 0.000812s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.000800s | 0.000816s | 0.000823s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.000787s | 0.000795s | 0.000809s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.000791s | 0.000796s | 0.000807s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.000794s | 0.000789s | 0.000833s | byte equality observed |
| test_hash.test | 10 | 0.000801s | 0.000770s | 0.000796s | byte equality observed |
| test_hash_value.test | 5 | 0.003208s | 0.003174s | 0.003124s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.000749s | 0.000750s | 0.000741s | byte equality observed |
| test_include1.test | 10 | 0.000352s | 0.000358s | 0.000790s | byte equality observed |
| test_io.test | 10 | 0.000835s | 0.000837s | 0.000850s | byte equality observed |
| test_io_2.test | 10 | 0.000880s | 0.000888s | 0.000870s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.000895s | 0.000882s | 0.000901s | byte equality observed |
| test_io_no_simd.test | 10 | 0.000859s | 0.000864s | 0.000832s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.000772s | 0.000784s | 0.000795s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.000788s | 0.000812s | 0.000784s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.000790s | 0.000800s | 0.000802s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.000820s | 0.000818s | 0.000824s | byte equality observed |
| test_namespaces.test | 10 | 0.000786s | 0.000784s | 0.000796s | byte equality observed |
| test_nil_generator.test | 10 | 0.000792s | 0.000781s | 0.000799s | byte equality observed |
| test_pragma_pack.test | 10 | 0.000753s | 0.000740s | 0.000788s | byte equality observed |
| test_random_generator.test | 5 | 0.003801s | 0.003823s | 0.003823s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.000757s | 0.000744s | 0.000756s | byte equality observed |
| test_serialization.test | 10 | 0.000861s | 0.000852s | 0.000814s | byte equality observed |
| test_std_unordered.test | 10 | 0.000849s | 0.000827s | 0.000871s | byte equality observed |
| test_string_generator.test | 10 | 0.000847s | 0.000823s | 0.000884s | byte equality observed |
| test_string_generator_2.test | 10 | 0.000796s | 0.000809s | 0.000834s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.000772s | 0.000787s | 0.000811s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.000794s | 0.000814s | 0.000797s | byte equality observed |
| test_tagging.test | 10 | 0.000823s | 0.000795s | 0.000833s | byte equality observed |
| test_time_generator.test | 10 | 0.000821s | 0.000806s | 0.000803s | byte equality observed |
| test_time_generator_v1.test | 10 | 0.001121s | 0.001206s | 0.001229s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.000998s | 0.001013s | 0.001048s | byte equality observed |
| test_time_generator_v1_3.test | 4 | 0.004305s | 0.004381s | 0.004447s | byte equality observed |
| test_time_generator_v6.test | 10 | 0.001163s | 0.001220s | 0.001246s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.001008s | 0.001017s | 0.001042s | byte equality observed |
| test_time_generator_v6_3.test | 5 | 0.004606s | 0.004572s | 0.004691s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.000997s | 0.001031s | 0.001025s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.000845s | 0.000823s | 0.000839s | byte equality observed |
| test_time_generator_v7_3.test | 8 | 0.002367s | 0.002346s | 0.002360s | byte equality observed |
| test_to_chars.test | 10 | 0.000812s | 0.000802s | 0.000808s | byte equality observed |
| test_to_chars_2.test | 10 | 0.000797s | 0.000803s | 0.000809s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.000832s | 0.000779s | 0.000805s | byte equality observed |
| test_to_chars_3.test | 10 | 0.000805s | 0.000801s | 0.000797s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.000803s | 0.000797s | 0.000791s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.000837s | 0.000841s | 0.000822s | byte equality observed |
| test_uuid.test | 10 | 0.000799s | 0.000793s | 0.000767s | byte equality observed |
| test_uuid_2.test | 10 | 0.000805s | 0.000810s | 0.000786s | byte equality observed |
| test_uuid_3.test | 10 | 0.000771s | 0.000792s | 0.000760s | byte equality observed |
| test_uuid_class.test | 10 | 0.000806s | 0.000805s | 0.000813s | byte equality observed |
| test_uuid_clock.test | 10 | 0.000782s | 0.000803s | 0.000807s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.000782s | 0.000770s | 0.000794s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.000769s | 0.000783s | 0.000799s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.000805s | 0.000779s | 0.000775s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.000801s | 0.000804s | 0.000810s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.000950s | 0.000943s | 0.000963s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.000849s | 0.000858s | 0.000858s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.000803s | 0.000819s | 0.000779s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.000784s | 0.000814s | 0.000792s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.000786s | 0.000793s | 0.000778s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52015012447).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
