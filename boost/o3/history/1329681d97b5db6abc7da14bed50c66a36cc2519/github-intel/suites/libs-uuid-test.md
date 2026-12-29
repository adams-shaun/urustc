# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.344805 | 0.782171 | 1.089634 | 0.000501 | 0.000511 | 0.001191 |
| test_uuid.test | RUN | 0.219048 | 0.655714 | 0.781275 | 0.001185 | 0.001180 | 0.001194 |
| test_uuid_no_simd.test | RUN | 0.215758 | 0.633282 | 0.701274 | 0.001289 | 0.001150 | 0.001166 |
| test_uuid_2.test | RUN | 0.151737 | 0.474948 | 0.528313 | 0.001167 | 0.001157 | 0.001280 |
| test_uuid_3.test | RUN | 0.124791 | 0.327533 | 0.421766 | 0.001245 | 0.001127 | 0.001156 |
| test_alignment.test | RUN | 0.118770 | 0.293288 | 0.367219 | 0.001293 | 0.001154 | 0.001136 |
| test_alignment_2.test | RUN | 0.115413 | 0.285778 | 0.379460 | 0.001129 | 0.001115 | 0.001163 |
| test_attribute_packed.test | RUN | 0.118176 | 0.299672 | 0.375768 | 0.001192 | 0.001222 | 0.001169 |
| test_pragma_pack.test | RUN | 0.118325 | 0.298839 | 0.376083 | 0.001451 | 0.001280 | 0.001184 |
| test_data.test | RUN | 0.131711 | 0.548013 | 0.545855 | 0.001152 | 0.001122 | 0.001174 |
| test_comparison.test | RUN | 0.195217 | 0.639355 | 0.742458 | 0.001230 | 0.001254 | 0.001133 |
| test_comparison_no_simd.test | RUN | 0.187896 | 0.725709 | 0.668673 | 0.001238 | 0.001156 | 0.001402 |
| test_io.test | RUN | 0.262115 | 1.241646 | 1.115234 | 0.001317 | 0.001319 | 0.001390 |
| test_io_no_simd.test | RUN | 0.264278 | 1.222389 | 1.067308 | 0.001297 | 0.001379 | 0.001288 |
| test_io_2.test | RUN | 0.202634 | 1.277869 | 0.782572 | 0.001390 | 0.001279 | 0.001327 |
| test_io_2_no_simd.test | RUN | 0.186011 | 1.210063 | 0.721629 | 0.001407 | 0.001359 | 0.001348 |
| test_to_chars.test | RUN | 0.184155 | 0.799662 | 0.734928 | 0.001272 | 0.001215 | 0.001414 |
| test_to_chars_no_simd.test | RUN | 0.182254 | 0.808352 | 0.702736 | 0.001354 | 0.001381 | 0.001442 |
| test_to_chars_2.test | RUN | 0.229741 | 1.479936 | 0.867278 | 0.001282 | 0.001162 | 0.001240 |
| test_to_chars_2_no_simd.test | RUN | 0.234791 | 1.570842 | 0.798117 | 0.001263 | 0.001176 | 0.001241 |
| test_to_chars_3.test | RUN | 0.148289 | 0.503730 | 0.519415 | 0.001197 | 0.001174 | 0.001094 |
| test_from_chars.test | RUN | 0.165519 | 0.729643 | 0.594548 | 0.001172 | 0.001157 | 0.001306 |
| test_from_chars_no_simd.test | RUN | 0.138551 | 0.586756 | 0.493475 | 0.001306 | 0.001183 | 0.001268 |
| test_from_chars_2.test | RUN | 0.159353 | 0.694817 | 0.582989 | 0.001302 | 0.001206 | 0.001162 |
| test_from_chars_2_no_simd.test | RUN | 0.135986 | 0.530034 | 0.479331 | 0.001205 | 0.001225 | 0.001071 |
| test_uuid_from_string.test | RUN | 0.189663 | 0.765193 | 0.705438 | 0.001259 | 0.001281 | 0.001164 |
| test_uuid_from_string_2.test | RUN | 0.170889 | 0.702247 | 0.591161 | 0.001518 | 0.001465 | 0.001448 |
| test_uuid_from_string_3.test | RUN | 0.172068 | 0.708657 | 0.618070 | 0.001166 | 0.001254 | 0.001348 |
| test_uuid_clock.test | RUN | 0.103496 | 0.282579 | 0.364112 | 0.001030 | 0.001243 | 0.001223 |
| test_nil_generator.test | RUN | 0.120496 | 0.331043 | 0.432163 | 0.001328 | 0.001173 | 0.001375 |
| test_string_generator.test | RUN | 0.161821 | 0.567351 | 0.597330 | 0.001200 | 0.001438 | 0.001494 |
| test_string_generator_2.test | RUN | 0.175408 | 0.785064 | 0.656956 | 0.001181 | 0.001182 | 0.001177 |
| test_random_generator.test | RUN | 0.260046 | 1.511758 | 0.996310 | 0.004265 | 0.004216 | 0.004283 |
| test_random_generator_2.test | RUN | 0.188404 | 0.576488 | 0.671108 | 0.001205 | 0.001187 | 0.001157 |
| test_name_generator.test | RUN | 0.182238 | 1.972343 | 0.735610 | 0.001163 | 0.001416 | 0.001136 |
| test_namespaces.test | RUN | 0.139834 | 0.417776 | 0.473295 | 0.001275 | 0.001183 | 0.001112 |
| test_name_generator_md5.test | RUN | 0.183905 | 0.940395 | 0.712788 | 0.001270 | 0.001153 | 0.001256 |
| test_name_generator_sha1.test | RUN | 0.172795 | 2.927811 | 0.706047 | 0.000954 | 0.001325 | 0.001262 |
| test_time_generator.test | RUN | 0.184311 | 0.576622 | 0.679087 | 0.001206 | 0.001234 | 0.001314 |
| test_time_generator_v1.test | RUN | 0.212166 | 0.640774 | 0.749132 | 0.001646 | 0.001700 | 0.001765 |
| test_time_generator_v1_2.test | RUN | 0.204188 | 0.584154 | 0.697042 | 0.001441 | 0.001584 | 0.001556 |
| test_time_generator_v1_3.test | RUN | 0.222557 | 0.621805 | 0.771578 | 0.003774 | 0.005048 | 0.004659 |
| test_time_generator_v6.test | RUN | 0.207044 | 0.635736 | 0.745243 | 0.001634 | 0.001870 | 0.001842 |
| test_time_generator_v6_2.test | RUN | 0.205111 | 0.597801 | 0.700582 | 0.001428 | 0.001524 | 0.001488 |
| test_time_generator_v6_3.test | RUN | 0.227130 | 0.628657 | 0.790983 | 0.003939 | 0.005071 | 0.003805 |
| test_time_generator_v7.test | RUN | 0.199959 | 0.632039 | 0.720096 | 0.001309 | 0.001429 | 0.001520 |
| test_time_generator_v7_2.test | RUN | 0.186234 | 0.548487 | 0.653660 | 0.001145 | 0.001230 | 0.001290 |
| test_time_generator_v7_3.test | RUN | 0.191544 | 0.704096 | 0.662874 | 0.002788 | 0.002838 | 0.002778 |
| test_serialization.test | RUN | 0.332648 | 1.076050 | 1.246208 | 0.001381 | 0.001286 | 0.001362 |
| test_tagging.test | RUN | 0.189549 | 0.668652 | 0.669182 | 0.001127 | 0.001268 | 0.001470 |
| test_uuid_class.test | RUN | 0.195002 | 0.594787 | 0.698811 | 0.001318 | 0.001141 | 0.001206 |
| test_uuid_in_map.test | RUN | 0.218623 | 0.679798 | 0.769218 | 0.001253 | 0.001134 | 0.001265 |
| test_hash.test | RUN | 0.212558 | 0.614272 | 0.712811 | 0.001202 | 0.001172 | 0.001325 |
| test_hash_value.test | RUN | 0.155695 | 0.432467 | 0.521304 | 0.004194 | 0.004005 | 0.004161 |
| test_std_unordered.test | RUN | 0.201758 | 0.702493 | 0.734521 | 0.001387 | 0.001206 | 0.001236 |
| test_boost_unordered.test | RUN | 0.288142 | 0.895738 | 0.934178 | 0.001206 | 0.001198 | 0.001206 |
| test_detail_md5.test | RUN | 0.139933 | 0.435658 | 0.520618 | 0.001138 | 0.001308 | 0.001156 |
| test_detail_sha1.test | RUN | 0.127672 | 0.556495 | 0.473104 | 0.007607 | 0.008098 | 0.006934 |
| test_detail_endian.test | RUN | 0.100212 | 0.308352 | 0.339472 | 0.001139 | 0.001143 | 0.001266 |
| test_detail_chacha20.test | RUN | 0.108940 | 0.398797 | 0.364348 | 0.001286 | 0.001099 | 0.001231 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.095339 | 0.213123 | 0.285633 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.098626 | 0.213341 | 0.279878 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.163251 | 0.426233 | 0.505032 | 0.001306 | 0.001168 | 0.001297 |
| test_bench_random.test | RUN | 0.185186 | 0.571112 | 0.674835 | 0.016718 | 0.016614 | 0.016555 |
| test_entropy_error.test | RUN | 0.089570 | 0.252759 | 0.317902 | 0.001209 | 0.001209 | 0.001139 |
| test_detail_random_provider.test | RUN | 0.182549 | 0.438456 | 0.599560 | 0.001210 | 0.001165 | 0.001133 |
| test_constants.test | RUN | 0.136983 | 0.416525 | 0.485380 | 0.001180 | 0.001249 | 0.001177 |
| test_uuid_cx.test | COMPILE | 0.080382 | 0.185947 | 0.243580 | — | — | — |
| test_uuid_cx2.test | RUN | 0.151663 | 0.474203 | 0.523362 | 0.001238 | 0.001198 | 0.001120 |
| test_uuid_cx3.test | RUN | 0.133937 | 0.363098 | 0.472770 | 0.001176 | 0.001249 | 0.001111 |
| test_uuid_cx3_no_simd.test | RUN | 0.125966 | 0.346304 | 0.407090 | 0.001122 | 0.001158 | 0.001182 |
| test_hash_value_cx.test | RUN | 0.121606 | 0.326238 | 0.415214 | 0.001119 | 0.001133 | 0.001083 |
| test_string_generator_cx.test | RUN | 0.134697 | 0.414996 | 0.478305 | 0.001237 | 0.001204 | 0.001165 |
| test_string_generator_cx2.test | RUN | 0.188628 | 0.508407 | 0.556899 | 0.001212 | 0.001197 | 0.001213 |
| test_constants_cx.test | RUN | 0.116577 | 0.282219 | 0.385062 | 0.001277 | 0.001109 | 0.001116 |
| test_from_chars_cx.test | RUN | 0.159844 | 0.549807 | 0.509802 | 0.001196 | 0.001204 | 0.001203 |
| test_from_chars_cx2.test | RUN | 0.158064 | 0.679508 | 0.567673 | 0.001186 | 0.001344 | 0.001308 |
| test_to_chars_cx.test | RUN | 0.157426 | 0.639559 | 0.625089 | 0.001468 | 0.001253 | 0.001190 |
| test_uuid_from_string_cx.test | RUN | 0.173144 | 0.644763 | 0.570449 | 0.000846 | 0.000846 | 0.000792 |
| quick.test | RUN | 0.167099 | 0.465375 | 0.538404 | 0.000850 | 0.000785 | 0.000809 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.005× | 1.002×, 1.007× | 1.003× |
| clang | 1.013× | 1.008×, 1.018× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52540867917).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.000785s | 0.000787s | 0.000764s | byte equality observed |
| test_alignment.test | 10 | 0.000814s | 0.000801s | 0.000784s | byte equality observed |
| test_alignment_2.test | 10 | 0.000838s | 0.000788s | 0.000797s | byte equality observed |
| test_attribute_packed.test | 8 | 0.000729s | 0.000723s | 0.000810s | byte equality observed |
| test_bench_random.test | 2 | 0.016200s | 0.016137s | 0.016206s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.000774s | 0.000780s | 0.000792s | byte equality observed |
| test_comparison.test | 10 | 0.000746s | 0.000751s | 0.000753s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.000759s | 0.000772s | 0.000754s | byte equality observed |
| test_constants.test | 10 | 0.000814s | 0.000806s | 0.000787s | byte equality observed |
| test_constants_cx.test | 10 | 0.000778s | 0.000766s | 0.000767s | byte equality observed |
| test_data.test | 10 | 0.000788s | 0.000805s | 0.000822s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.000819s | 0.000816s | 0.000813s | byte equality observed |
| test_detail_endian.test | 10 | 0.000791s | 0.000788s | 0.000810s | byte equality observed |
| test_detail_md5.test | 10 | 0.000826s | 0.000827s | 0.000821s | byte equality observed |
| test_detail_random_provider.test | 10 | 0.000796s | 0.000790s | 0.000779s | byte equality observed |
| test_detail_sha1.test | 4 | 0.005354s | 0.006336s | 0.005636s | byte equality observed |
| test_entropy_error.test | 10 | 0.000757s | 0.000761s | 0.000758s | byte equality observed |
| test_from_chars.test | 10 | 0.000763s | 0.000743s | 0.000793s | byte equality observed |
| test_from_chars_2.test | 10 | 0.000804s | 0.000817s | 0.000804s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.000817s | 0.000825s | 0.000814s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.000801s | 0.000791s | 0.000811s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.000818s | 0.000793s | 0.000825s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.000810s | 0.000808s | 0.000818s | byte equality observed |
| test_hash.test | 10 | 0.000807s | 0.000825s | 0.000799s | byte equality observed |
| test_hash_value.test | 6 | 0.003219s | 0.003154s | 0.003130s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.000757s | 0.000740s | 0.000757s | byte equality observed |
| test_include1.test | 10 | 0.000356s | 0.000360s | 0.000749s | byte equality observed |
| test_io.test | 10 | 0.000847s | 0.000857s | 0.000854s | byte equality observed |
| test_io_2.test | 10 | 0.000888s | 0.000922s | 0.000882s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.000880s | 0.000933s | 0.000878s | byte equality observed |
| test_io_no_simd.test | 10 | 0.000839s | 0.000840s | 0.000857s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.000823s | 0.000784s | 0.000821s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.000805s | 0.000825s | 0.000842s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.000827s | 0.000844s | 0.000815s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.000823s | 0.000845s | 0.000845s | byte equality observed |
| test_namespaces.test | 10 | 0.000815s | 0.000821s | 0.000818s | byte equality observed |
| test_nil_generator.test | 10 | 0.000810s | 0.000819s | 0.000818s | byte equality observed |
| test_pragma_pack.test | 10 | 0.000765s | 0.000771s | 0.000755s | byte equality observed |
| test_random_generator.test | 5 | 0.003807s | 0.003768s | 0.003789s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.000760s | 0.000752s | 0.000748s | byte equality observed |
| test_serialization.test | 10 | 0.000876s | 0.000859s | 0.000845s | byte equality observed |
| test_std_unordered.test | 10 | 0.000883s | 0.000850s | 0.000880s | byte equality observed |
| test_string_generator.test | 10 | 0.000863s | 0.000872s | 0.000849s | byte equality observed |
| test_string_generator_2.test | 10 | 0.000811s | 0.000823s | 0.000826s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.000807s | 0.000802s | 0.000779s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.000803s | 0.000821s | 0.000801s | byte equality observed |
| test_tagging.test | 10 | 0.000823s | 0.000821s | 0.000810s | byte equality observed |
| test_time_generator.test | 10 | 0.000848s | 0.000831s | 0.000823s | byte equality observed |
| test_time_generator_v1.test | 10 | 0.001117s | 0.001195s | 0.001232s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.000994s | 0.001051s | 0.001035s | byte equality observed |
| test_time_generator_v1_3.test | 5 | 0.004589s | 0.004247s | 0.004201s | byte equality observed |
| test_time_generator_v6.test | 10 | 0.001150s | 0.001223s | 0.001254s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.000994s | 0.001047s | 0.001046s | byte equality observed |
| test_time_generator_v6_3.test | 4 | 0.004557s | 0.004365s | 0.005088s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.000992s | 0.001049s | 0.001033s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.000855s | 0.000863s | 0.000852s | byte equality observed |
| test_time_generator_v7_3.test | 8 | 0.002351s | 0.002351s | 0.002336s | byte equality observed |
| test_to_chars.test | 10 | 0.000821s | 0.000790s | 0.000820s | byte equality observed |
| test_to_chars_2.test | 10 | 0.000772s | 0.000798s | 0.000786s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.000815s | 0.000814s | 0.000805s | byte equality observed |
| test_to_chars_3.test | 10 | 0.000799s | 0.000828s | 0.000782s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.000801s | 0.000802s | 0.000802s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.000842s | 0.000824s | 0.000842s | byte equality observed |
| test_uuid.test | 10 | 0.000804s | 0.000829s | 0.000820s | byte equality observed |
| test_uuid_2.test | 10 | 0.000811s | 0.000846s | 0.000812s | byte equality observed |
| test_uuid_3.test | 10 | 0.000793s | 0.000822s | 0.000829s | byte equality observed |
| test_uuid_class.test | 10 | 0.000826s | 0.000827s | 0.000830s | byte equality observed |
| test_uuid_clock.test | 10 | 0.000782s | 0.000814s | 0.000834s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.000804s | 0.000812s | 0.000786s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.000801s | 0.000842s | 0.000812s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.000809s | 0.000808s | 0.000828s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.000808s | 0.000805s | 0.000804s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.000957s | 0.000949s | 0.000991s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.000848s | 0.000880s | 0.000856s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.000790s | 0.000795s | 0.000800s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.000807s | 0.000833s | 0.000788s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.000793s | 0.000829s | 0.000793s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52540867917).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
