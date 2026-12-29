# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.355068 | 0.807958 | 1.140401 | 0.000460 | 0.000503 | 0.001457 |
| test_uuid.test | RUN | 0.227675 | 0.663954 | 0.827152 | 0.001262 | 0.001324 | 0.001383 |
| test_uuid_no_simd.test | RUN | 0.217212 | 0.629385 | 0.737628 | 0.001428 | 0.001247 | 0.001320 |
| test_uuid_2.test | RUN | 0.155536 | 0.471160 | 0.538857 | 0.001304 | 0.001387 | 0.001287 |
| test_uuid_3.test | RUN | 0.131451 | 0.338093 | 0.431642 | 0.001439 | 0.001222 | 0.001266 |
| test_alignment.test | RUN | 0.123616 | 0.300556 | 0.389375 | 0.001385 | 0.001248 | 0.001449 |
| test_alignment_2.test | RUN | 0.119261 | 0.291838 | 0.398577 | 0.001046 | 0.001207 | 0.001284 |
| test_attribute_packed.test | RUN | 0.122974 | 0.303525 | 0.401540 | 0.001300 | 0.001254 | 0.001334 |
| test_pragma_pack.test | RUN | 0.118942 | 0.301136 | 0.398700 | 0.001312 | 0.001347 | 0.001233 |
| test_data.test | RUN | 0.141706 | 0.545559 | 0.565995 | 0.001367 | 0.001401 | 0.001413 |
| test_comparison.test | RUN | 0.202942 | 0.642235 | 0.767195 | 0.001515 | 0.001413 | 0.001237 |
| test_comparison_no_simd.test | RUN | 0.196320 | 0.733429 | 0.693834 | 0.001395 | 0.001235 | 0.001547 |
| test_io.test | RUN | 0.266747 | 1.230201 | 1.174388 | 0.001524 | 0.001592 | 0.001448 |
| test_io_no_simd.test | RUN | 0.264015 | 1.235721 | 1.134173 | 0.001226 | 0.001449 | 0.001637 |
| test_io_2.test | RUN | 0.205312 | 1.270435 | 0.817618 | 0.001405 | 0.001454 | 0.001620 |
| test_io_2_no_simd.test | RUN | 0.187345 | 1.203253 | 0.742421 | 0.001361 | 0.001362 | 0.001610 |
| test_to_chars.test | RUN | 0.190430 | 0.806852 | 0.772539 | 0.001492 | 0.001358 | 0.001338 |
| test_to_chars_no_simd.test | RUN | 0.186238 | 0.810863 | 0.739153 | 0.001653 | 0.001411 | 0.001508 |
| test_to_chars_2.test | RUN | 0.237600 | 1.471880 | 0.911565 | 0.001312 | 0.001244 | 0.001515 |
| test_to_chars_2_no_simd.test | RUN | 0.241488 | 1.535934 | 0.818451 | 0.001202 | 0.001230 | 0.001283 |
| test_to_chars_3.test | RUN | 0.158682 | 0.511995 | 0.551852 | 0.001464 | 0.001303 | 0.001353 |
| test_from_chars.test | RUN | 0.168107 | 0.747527 | 0.623810 | 0.001029 | 0.001426 | 0.001383 |
| test_from_chars_no_simd.test | RUN | 0.139558 | 0.586820 | 0.516358 | 0.001304 | 0.001079 | 0.000966 |
| test_from_chars_2.test | RUN | 0.159457 | 0.694767 | 0.613372 | 0.001207 | 0.001306 | 0.001280 |
| test_from_chars_2_no_simd.test | RUN | 0.133607 | 0.525587 | 0.504965 | 0.001291 | 0.001262 | 0.001284 |
| test_uuid_from_string.test | RUN | 0.194574 | 0.763838 | 0.754885 | 0.001326 | 0.001213 | 0.001255 |
| test_uuid_from_string_2.test | RUN | 0.169015 | 0.703172 | 0.621607 | 0.001604 | 0.001506 | 0.001782 |
| test_uuid_from_string_3.test | RUN | 0.171351 | 0.694336 | 0.659329 | 0.001325 | 0.001360 | 0.001472 |
| test_uuid_clock.test | RUN | 0.107081 | 0.286454 | 0.376953 | 0.001097 | 0.001362 | 0.001233 |
| test_nil_generator.test | RUN | 0.127120 | 0.335255 | 0.444719 | 0.001053 | 0.001258 | 0.001389 |
| test_string_generator.test | RUN | 0.162237 | 0.562734 | 0.624862 | 0.001554 | 0.001585 | 0.001362 |
| test_string_generator_2.test | RUN | 0.175870 | 0.799433 | 0.700682 | 0.001260 | 0.001139 | 0.001404 |
| test_random_generator.test | RUN | 0.284964 | 1.515234 | 1.026615 | 0.004126 | 0.004128 | 0.004316 |
| test_random_generator_2.test | RUN | 0.193288 | 0.578743 | 0.702732 | 0.001189 | 0.001461 | 0.001461 |
| test_name_generator.test | RUN | 0.183378 | 1.972803 | 0.763667 | 0.001140 | 0.001197 | 0.001271 |
| test_namespaces.test | RUN | 0.140509 | 0.417765 | 0.490904 | 0.001177 | 0.001227 | 0.001385 |
| test_name_generator_md5.test | RUN | 0.192570 | 0.927187 | 0.747844 | 0.001350 | 0.001312 | 0.001252 |
| test_name_generator_sha1.test | RUN | 0.182778 | 2.902565 | 0.738189 | 0.001313 | 0.001443 | 0.001390 |
| test_time_generator.test | RUN | 0.186718 | 0.581727 | 0.687585 | 0.001198 | 0.001322 | 0.001322 |
| test_time_generator_v1.test | RUN | 0.209045 | 0.638617 | 0.778807 | 0.001630 | 0.001790 | 0.001971 |
| test_time_generator_v1_2.test | RUN | 0.205710 | 0.612148 | 0.725824 | 0.001548 | 0.001513 | 0.001672 |
| test_time_generator_v1_3.test | RUN | 0.222645 | 0.625598 | 0.796808 | 0.003820 | 0.004732 | 0.004809 |
| test_time_generator_v6.test | RUN | 0.215085 | 0.639508 | 0.767626 | 0.001658 | 0.001738 | 0.001863 |
| test_time_generator_v6_2.test | RUN | 0.202480 | 0.607015 | 0.741577 | 0.001271 | 0.001692 | 0.001606 |
| test_time_generator_v6_3.test | RUN | 0.231795 | 0.632225 | 0.809523 | 0.004608 | 0.003754 | 0.005439 |
| test_time_generator_v7.test | RUN | 0.201391 | 0.637541 | 0.744723 | 0.001302 | 0.001432 | 0.001758 |
| test_time_generator_v7_2.test | RUN | 0.183661 | 0.561070 | 0.694375 | 0.001166 | 0.001401 | 0.001436 |
| test_time_generator_v7_3.test | RUN | 0.186449 | 0.717348 | 0.715349 | 0.002728 | 0.002877 | 0.002943 |
| test_serialization.test | RUN | 0.326602 | 1.092858 | 1.280925 | 0.001518 | 0.001505 | 0.001480 |
| test_tagging.test | RUN | 0.187295 | 0.666778 | 0.683099 | 0.001445 | 0.001214 | 0.001410 |
| test_uuid_class.test | RUN | 0.197406 | 0.599127 | 0.721620 | 0.001283 | 0.001292 | 0.001394 |
| test_uuid_in_map.test | RUN | 0.216847 | 0.694431 | 0.795791 | 0.001378 | 0.001191 | 0.001494 |
| test_hash.test | RUN | 0.224184 | 0.616083 | 0.749823 | 0.001343 | 0.001303 | 0.001420 |
| test_hash_value.test | RUN | 0.152937 | 0.430868 | 0.566385 | 0.004092 | 0.004150 | 0.004432 |
| test_std_unordered.test | RUN | 0.213642 | 0.695067 | 0.763601 | 0.001442 | 0.001394 | 0.001436 |
| test_boost_unordered.test | RUN | 0.296723 | 0.922630 | 0.979271 | 0.001321 | 0.001511 | 0.001502 |
| test_detail_md5.test | RUN | 0.134085 | 0.436389 | 0.547505 | 0.001205 | 0.001369 | 0.001464 |
| test_detail_sha1.test | RUN | 0.131442 | 0.570186 | 0.485224 | 0.007994 | 0.007850 | 0.007306 |
| test_detail_endian.test | RUN | 0.102931 | 0.326175 | 0.364949 | 0.001454 | 0.001198 | 0.001366 |
| test_detail_chacha20.test | RUN | 0.109991 | 0.382716 | 0.374664 | 0.001284 | 0.001239 | 0.001367 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.097700 | 0.212068 | 0.301358 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.094496 | 0.223287 | 0.295620 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.164944 | 0.421258 | 0.538503 | 0.001457 | 0.001286 | 0.001434 |
| test_bench_random.test | RUN | 0.186290 | 0.570799 | 0.708608 | 0.016068 | 0.015972 | 0.016261 |
| test_entropy_error.test | RUN | 0.090428 | 0.262123 | 0.332622 | 0.001346 | 0.001306 | 0.001266 |
| test_detail_random_provider.test | RUN | 0.178725 | 0.448217 | 0.627962 | 0.001371 | 0.001345 | 0.001571 |
| test_constants.test | RUN | 0.142430 | 0.423460 | 0.509247 | 0.001259 | 0.001402 | 0.001157 |
| test_uuid_cx.test | COMPILE | 0.083768 | 0.188628 | 0.258735 | — | — | — |
| test_uuid_cx2.test | RUN | 0.153606 | 0.484327 | 0.556507 | 0.001189 | 0.001161 | 0.001378 |
| test_uuid_cx3.test | RUN | 0.135189 | 0.370358 | 0.489333 | 0.001266 | 0.001388 | 0.001372 |
| test_uuid_cx3_no_simd.test | RUN | 0.129072 | 0.346605 | 0.443096 | 0.001280 | 0.001019 | 0.001218 |
| test_hash_value_cx.test | RUN | 0.124188 | 0.335414 | 0.446197 | 0.001303 | 0.001308 | 0.001286 |
| test_string_generator_cx.test | RUN | 0.144627 | 0.419658 | 0.500930 | 0.001279 | 0.001376 | 0.001348 |
| test_string_generator_cx2.test | RUN | 0.189297 | 0.511388 | 0.581305 | 0.001187 | 0.001211 | 0.001418 |
| test_constants_cx.test | RUN | 0.118978 | 0.279618 | 0.402475 | 0.001387 | 0.001199 | 0.001454 |
| test_from_chars_cx.test | RUN | 0.157930 | 0.549354 | 0.537196 | 0.001183 | 0.001194 | 0.001353 |
| test_from_chars_cx2.test | RUN | 0.164521 | 0.685701 | 0.604351 | 0.001454 | 0.001419 | 0.001457 |
| test_to_chars_cx.test | RUN | 0.161044 | 0.631156 | 0.657771 | 0.001530 | 0.000892 | 0.000957 |
| test_uuid_from_string_cx.test | RUN | 0.170341 | 0.642454 | 0.605940 | 0.000923 | 0.000940 | 0.000909 |
| quick.test | RUN | 0.183053 | 0.492076 | 0.597320 | 0.000862 | 0.000938 | 0.001022 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.016×† | 1.046×, 0.986× | 0.999× |
| clang | 1.050× | 1.073×, 1.027× | 1.019× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52422796166).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.000819s | 0.000807s | 0.000823s | byte equality observed |
| test_alignment.test | 10 | 0.000805s | 0.000804s | 0.000820s | byte equality observed |
| test_alignment_2.test | 10 | 0.000817s | 0.000803s | 0.000821s | byte equality observed |
| test_attribute_packed.test | 10 | 0.000750s | 0.000755s | 0.000759s | byte equality observed |
| test_bench_random.test | 2 | 0.015351s | 0.015465s | 0.015395s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.000812s | 0.000786s | 0.000816s | byte equality observed |
| test_comparison.test | 10 | 0.000816s | 0.000786s | 0.000849s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.000841s | 0.000829s | 0.000888s | byte equality observed |
| test_constants.test | 10 | 0.000818s | 0.000802s | 0.000874s | byte equality observed |
| test_constants_cx.test | 10 | 0.000786s | 0.000765s | 0.000862s | byte equality observed |
| test_data.test | 10 | 0.000804s | 0.000825s | 0.000901s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.000808s | 0.000816s | 0.000912s | byte equality observed |
| test_detail_endian.test | 10 | 0.000787s | 0.000804s | 0.000874s | byte equality observed |
| test_detail_md5.test | 10 | 0.000832s | 0.000842s | 0.000943s | byte equality observed |
| test_detail_random_provider.test | 10 | 0.000802s | 0.000808s | 0.000935s | byte equality observed |
| test_detail_sha1.test | 3 | 0.005652s | 0.006560s | 0.006597s | byte equality observed |
| test_entropy_error.test | 10 | 0.000781s | 0.000771s | 0.000904s | byte equality observed |
| test_from_chars.test | 10 | 0.000814s | 0.000817s | 0.000920s | byte equality observed |
| test_from_chars_2.test | 10 | 0.000800s | 0.000856s | 0.000931s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.000819s | 0.000847s | 0.000913s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.000815s | 0.000830s | 0.000929s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.000822s | 0.000860s | 0.000926s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.000820s | 0.000866s | 0.000906s | byte equality observed |
| test_hash.test | 10 | 0.000810s | 0.000854s | 0.000925s | byte equality observed |
| test_hash_value.test | 6 | 0.003268s | 0.003368s | 0.003567s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.000783s | 0.000843s | 0.000907s | byte equality observed |
| test_include1.test | 10 | 0.000373s | 0.000386s | 0.000879s | byte equality observed |
| test_io.test | 10 | 0.000867s | 0.000925s | 0.000973s | byte equality observed |
| test_io_2.test | 10 | 0.000906s | 0.000956s | 0.001032s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.000923s | 0.000995s | 0.001039s | byte equality observed |
| test_io_no_simd.test | 10 | 0.000867s | 0.000936s | 0.000980s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.000828s | 0.000849s | 0.000928s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.000854s | 0.000910s | 0.000948s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.000843s | 0.000892s | 0.000955s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.000841s | 0.000953s | 0.000942s | byte equality observed |
| test_namespaces.test | 10 | 0.000831s | 0.000886s | 0.000918s | byte equality observed |
| test_nil_generator.test | 10 | 0.000813s | 0.000878s | 0.000907s | byte equality observed |
| test_pragma_pack.test | 10 | 0.000832s | 0.000870s | 0.000899s | byte equality observed |
| test_random_generator.test | 5 | 0.003684s | 0.003778s | 0.003766s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.000815s | 0.000882s | 0.000900s | byte equality observed |
| test_serialization.test | 10 | 0.000905s | 0.000956s | 0.000975s | byte equality observed |
| test_std_unordered.test | 10 | 0.000891s | 0.000935s | 0.000981s | byte equality observed |
| test_string_generator.test | 10 | 0.000897s | 0.000957s | 0.000989s | byte equality observed |
| test_string_generator_2.test | 10 | 0.000876s | 0.000899s | 0.000935s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.000868s | 0.000903s | 0.000925s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.000853s | 0.000880s | 0.000934s | byte equality observed |
| test_tagging.test | 10 | 0.000882s | 0.000896s | 0.000936s | byte equality observed |
| test_time_generator.test | 10 | 0.000908s | 0.000907s | 0.000943s | byte equality observed |
| test_time_generator_v1.test | 10 | 0.001236s | 0.001322s | 0.001385s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.001124s | 0.001130s | 0.001188s | byte equality observed |
| test_time_generator_v1_3.test | 4 | 0.004220s | 0.004006s | 0.003569s | byte equality observed |
| test_time_generator_v6.test | 9 | 0.001307s | 0.001325s | 0.001386s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.001137s | 0.001126s | 0.001195s | byte equality observed |
| test_time_generator_v6_3.test | 4 | 0.003893s | 0.004013s | 0.003750s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.001143s | 0.001099s | 0.001172s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.000942s | 0.000924s | 0.000976s | byte equality observed |
| test_time_generator_v7_3.test | 8 | 0.002393s | 0.002345s | 0.002385s | byte equality observed |
| test_to_chars.test | 10 | 0.000926s | 0.000929s | 0.000954s | byte equality observed |
| test_to_chars_2.test | 10 | 0.000927s | 0.000914s | 0.000890s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.000928s | 0.000907s | 0.000912s | byte equality observed |
| test_to_chars_3.test | 10 | 0.000916s | 0.000915s | 0.000922s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.000918s | 0.000908s | 0.000949s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.000946s | 0.000952s | 0.000984s | byte equality observed |
| test_uuid.test | 10 | 0.000920s | 0.000898s | 0.000929s | byte equality observed |
| test_uuid_2.test | 10 | 0.000948s | 0.000916s | 0.000926s | byte equality observed |
| test_uuid_3.test | 10 | 0.000909s | 0.000893s | 0.000927s | byte equality observed |
| test_uuid_class.test | 10 | 0.000939s | 0.000931s | 0.000933s | byte equality observed |
| test_uuid_clock.test | 10 | 0.000915s | 0.000908s | 0.000911s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.000935s | 0.000923s | 0.000941s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.000921s | 0.000943s | 0.000900s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.000921s | 0.000901s | 0.000909s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.000939s | 0.000932s | 0.000913s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.001162s | 0.001093s | 0.001167s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.001001s | 0.000957s | 0.001007s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.000929s | 0.000907s | 0.000919s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.000927s | 0.000893s | 0.000934s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.000924s | 0.000890s | 0.000922s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52422796166).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
