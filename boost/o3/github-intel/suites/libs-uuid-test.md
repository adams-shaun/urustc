# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.368230 | 0.831231 | 1.089818 | 0.000542 | 0.000577 | 0.001247 |
| test_uuid.test | RUN | 0.237251 | 0.701883 | 0.798570 | 0.001401 | 0.001250 | 0.001447 |
| test_uuid_no_simd.test | RUN | 0.233686 | 0.667554 | 0.709816 | 0.001396 | 0.001216 | 0.001137 |
| test_uuid_2.test | RUN | 0.164811 | 0.506683 | 0.526366 | 0.001319 | 0.001506 | 0.001083 |
| test_uuid_3.test | RUN | 0.134373 | 0.356233 | 0.418992 | 0.001340 | 0.001403 | 0.001288 |
| test_alignment.test | RUN | 0.123267 | 0.318339 | 0.381678 | 0.001369 | 0.001297 | 0.001324 |
| test_alignment_2.test | RUN | 0.120775 | 0.310772 | 0.378590 | 0.001158 | 0.001177 | 0.001352 |
| test_attribute_packed.test | RUN | 0.119470 | 0.314359 | 0.380997 | 0.001174 | 0.001568 | 0.001471 |
| test_pragma_pack.test | RUN | 0.122159 | 0.309457 | 0.375599 | 0.001415 | 0.001576 | 0.001188 |
| test_data.test | RUN | 0.144493 | 0.578546 | 0.545885 | 0.001215 | 0.001494 | 0.001250 |
| test_comparison.test | RUN | 0.203652 | 0.682119 | 0.741073 | 0.001534 | 0.001591 | 0.001311 |
| test_comparison_no_simd.test | RUN | 0.200677 | 0.776627 | 0.674223 | 0.001373 | 0.001284 | 0.001488 |
| test_io.test | RUN | 0.282652 | 1.301292 | 1.144944 | 0.001508 | 0.001449 | 0.001395 |
| test_io_no_simd.test | RUN | 0.275971 | 1.247430 | 1.085270 | 0.001212 | 0.001362 | 0.001395 |
| test_io_2.test | RUN | 0.211268 | 1.312347 | 0.802696 | 0.001377 | 0.001366 | 0.001477 |
| test_io_2_no_simd.test | RUN | 0.195600 | 1.225900 | 0.719485 | 0.001443 | 0.001532 | 0.001414 |
| test_to_chars.test | RUN | 0.201557 | 0.829308 | 0.746293 | 0.001443 | 0.001549 | 0.001370 |
| test_to_chars_no_simd.test | RUN | 0.188642 | 0.839410 | 0.718658 | 0.001482 | 0.001485 | 0.001378 |
| test_to_chars_2.test | RUN | 0.240066 | 1.509422 | 0.863803 | 0.001272 | 0.001333 | 0.001331 |
| test_to_chars_2_no_simd.test | RUN | 0.239511 | 1.615586 | 0.801790 | 0.001382 | 0.001213 | 0.001272 |
| test_to_chars_3.test | RUN | 0.157974 | 0.528422 | 0.531427 | 0.001217 | 0.001339 | 0.001137 |
| test_from_chars.test | RUN | 0.177501 | 0.777913 | 0.609649 | 0.001394 | 0.001402 | 0.001278 |
| test_from_chars_no_simd.test | RUN | 0.149067 | 0.619685 | 0.513248 | 0.001159 | 0.001303 | 0.001187 |
| test_from_chars_2.test | RUN | 0.168674 | 0.737741 | 0.604332 | 0.001304 | 0.001311 | 0.001227 |
| test_from_chars_2_no_simd.test | RUN | 0.142635 | 0.562369 | 0.486985 | 0.001199 | 0.001488 | 0.001220 |
| test_uuid_from_string.test | RUN | 0.205458 | 0.815609 | 0.736840 | 0.001319 | 0.001316 | 0.001250 |
| test_uuid_from_string_2.test | RUN | 0.182089 | 0.742921 | 0.608789 | 0.001333 | 0.001661 | 0.001395 |
| test_uuid_from_string_3.test | RUN | 0.180835 | 0.746444 | 0.642683 | 0.001198 | 0.001458 | 0.001372 |
| test_uuid_clock.test | RUN | 0.112023 | 0.298713 | 0.374338 | 0.001126 | 0.001469 | 0.001256 |
| test_nil_generator.test | RUN | 0.134310 | 0.349891 | 0.431801 | 0.001351 | 0.001408 | 0.001408 |
| test_string_generator.test | RUN | 0.168385 | 0.589966 | 0.597538 | 0.001436 | 0.001364 | 0.001622 |
| test_string_generator_2.test | RUN | 0.185422 | 0.827246 | 0.693115 | 0.001171 | 0.001333 | 0.001568 |
| test_random_generator.test | RUN | 0.303004 | 1.574352 | 1.026355 | 0.004309 | 0.004332 | 0.004323 |
| test_random_generator_2.test | RUN | 0.205365 | 0.617547 | 0.684903 | 0.001248 | 0.001566 | 0.001188 |
| test_name_generator.test | RUN | 0.193523 | 1.887431 | 0.746115 | 0.001134 | 0.001653 | 0.001510 |
| test_namespaces.test | RUN | 0.154433 | 0.437685 | 0.475097 | 0.001180 | 0.001301 | 0.001205 |
| test_name_generator_md5.test | RUN | 0.203685 | 0.979509 | 0.720617 | 0.001538 | 0.001525 | 0.001317 |
| test_name_generator_sha1.test | RUN | 0.194059 | 3.013730 | 0.715761 | 0.001406 | 0.001346 | 0.001440 |
| test_time_generator.test | RUN | 0.198092 | 0.617086 | 0.665581 | 0.001321 | 0.001332 | 0.001253 |
| test_time_generator_v1.test | RUN | 0.225789 | 0.680099 | 0.758976 | 0.001690 | 0.001801 | 0.001809 |
| test_time_generator_v1_2.test | RUN | 0.221017 | 0.638050 | 0.709116 | 0.001614 | 0.001547 | 0.001788 |
| test_time_generator_v1_3.test | RUN | 0.240251 | 0.670459 | 0.786483 | 0.004069 | 0.003976 | 0.004279 |
| test_time_generator_v6.test | RUN | 0.226858 | 0.667570 | 0.746806 | 0.001738 | 0.001729 | 0.001838 |
| test_time_generator_v6_2.test | RUN | 0.223789 | 0.625029 | 0.718833 | 0.001528 | 0.001576 | 0.001636 |
| test_time_generator_v6_3.test | RUN | 0.242351 | 0.674967 | 0.793756 | 0.004354 | 0.004652 | 0.004356 |
| test_time_generator_v7.test | RUN | 0.213443 | 0.672759 | 0.717646 | 0.001342 | 0.001580 | 0.001451 |
| test_time_generator_v7_2.test | RUN | 0.198105 | 0.578550 | 0.661951 | 0.001086 | 0.001355 | 0.001370 |
| test_time_generator_v7_3.test | RUN | 0.199493 | 0.756077 | 0.680515 | 0.002655 | 0.002887 | 0.002758 |
| test_serialization.test | RUN | 0.355705 | 1.135144 | 1.249364 | 0.001634 | 0.001352 | 0.001554 |
| test_tagging.test | RUN | 0.206924 | 0.684112 | 0.677179 | 0.001522 | 0.001471 | 0.001251 |
| test_uuid_class.test | RUN | 0.208624 | 0.621972 | 0.714280 | 0.001298 | 0.001233 | 0.001271 |
| test_uuid_in_map.test | RUN | 0.235826 | 0.654604 | 0.778406 | 0.001268 | 0.001240 | 0.001326 |
| test_hash.test | RUN | 0.238449 | 0.654804 | 0.726683 | 0.001385 | 0.001282 | 0.001435 |
| test_hash_value.test | RUN | 0.169012 | 0.467202 | 0.531367 | 0.004423 | 0.004402 | 0.004292 |
| test_std_unordered.test | RUN | 0.223765 | 0.741064 | 0.741422 | 0.001415 | 0.001406 | 0.001352 |
| test_boost_unordered.test | RUN | 0.311834 | 0.975348 | 0.945934 | 0.001493 | 0.001265 | 0.001172 |
| test_detail_md5.test | RUN | 0.146303 | 0.461190 | 0.517429 | 0.001252 | 0.001367 | 0.001304 |
| test_detail_sha1.test | RUN | 0.137321 | 0.591295 | 0.473158 | 0.007592 | 0.008646 | 0.006788 |
| test_detail_endian.test | RUN | 0.107653 | 0.334136 | 0.347390 | 0.001239 | 0.001389 | 0.001282 |
| test_detail_chacha20.test | RUN | 0.117575 | 0.416832 | 0.368430 | 0.001396 | 0.001249 | 0.001301 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.103209 | 0.236859 | 0.286343 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.101423 | 0.234494 | 0.290431 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.173070 | 0.441419 | 0.527545 | 0.001416 | 0.001392 | 0.001284 |
| test_bench_random.test | RUN | 0.202157 | 0.609536 | 0.700976 | 0.016097 | 0.015958 | 0.016025 |
| test_entropy_error.test | RUN | 0.102052 | 0.272305 | 0.324158 | 0.001407 | 0.001398 | 0.001179 |
| test_detail_random_provider.test | RUN | 0.189424 | 0.468643 | 0.597287 | 0.001353 | 0.001323 | 0.001243 |
| test_constants.test | RUN | 0.147938 | 0.445491 | 0.488981 | 0.001188 | 0.001415 | 0.001169 |
| test_uuid_cx.test | COMPILE | 0.088903 | 0.201678 | 0.239461 | — | — | — |
| test_uuid_cx2.test | RUN | 0.161974 | 0.498916 | 0.533332 | 0.001333 | 0.001275 | 0.001491 |
| test_uuid_cx3.test | RUN | 0.140764 | 0.384113 | 0.490225 | 0.001428 | 0.001273 | 0.001267 |
| test_uuid_cx3_no_simd.test | RUN | 0.127432 | 0.354124 | 0.424800 | 0.001278 | 0.001181 | 0.001384 |
| test_hash_value_cx.test | RUN | 0.134710 | 0.342129 | 0.429233 | 0.001239 | 0.001444 | 0.001296 |
| test_string_generator_cx.test | RUN | 0.151708 | 0.437831 | 0.500745 | 0.001454 | 0.001252 | 0.001355 |
| test_string_generator_cx2.test | RUN | 0.197061 | 0.537150 | 0.578094 | 0.001106 | 0.001401 | 0.001448 |
| test_constants_cx.test | RUN | 0.124443 | 0.300331 | 0.394608 | 0.001176 | 0.001455 | 0.001281 |
| test_from_chars_cx.test | RUN | 0.170120 | 0.579205 | 0.535135 | 0.001317 | 0.001369 | 0.001223 |
| test_from_chars_cx2.test | RUN | 0.170305 | 0.724507 | 0.602009 | 0.001399 | 0.001297 | 0.001331 |
| test_to_chars_cx.test | RUN | 0.169443 | 0.670909 | 0.642880 | 0.000939 | 0.001166 | 0.000960 |
| test_uuid_from_string_cx.test | RUN | 0.176191 | 0.665581 | 0.606317 | 0.000951 | 0.001036 | 0.000950 |
| quick.test | RUN | 0.192616 | 0.506098 | 0.571044 | 0.000946 | 0.000934 | 0.000929 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.988×† | 1.018×, 0.959× | 1.017× |
| clang | 1.037× | 1.037×, 1.038× | 1.025× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52069929121).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.000825s | 0.000818s | 0.000888s | byte equality observed |
| test_alignment.test | 10 | 0.000826s | 0.000836s | 0.000870s | byte equality observed |
| test_alignment_2.test | 10 | 0.000828s | 0.000839s | 0.000857s | byte equality observed |
| test_attribute_packed.test | 10 | 0.000762s | 0.000793s | 0.000835s | byte equality observed |
| test_bench_random.test | 2 | 0.015460s | 0.015511s | 0.015553s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.000835s | 0.000839s | 0.000892s | byte equality observed |
| test_comparison.test | 10 | 0.000828s | 0.000835s | 0.000863s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.000852s | 0.000834s | 0.000886s | byte equality observed |
| test_constants.test | 10 | 0.000858s | 0.000821s | 0.000869s | byte equality observed |
| test_constants_cx.test | 10 | 0.000797s | 0.000806s | 0.000853s | byte equality observed |
| test_data.test | 10 | 0.000856s | 0.000828s | 0.000873s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.000862s | 0.000844s | 0.000888s | byte equality observed |
| test_detail_endian.test | 10 | 0.000821s | 0.000831s | 0.000889s | byte equality observed |
| test_detail_md5.test | 10 | 0.000879s | 0.000853s | 0.000910s | byte equality observed |
| test_detail_random_provider.test | 10 | 0.000865s | 0.000901s | 0.000936s | byte equality observed |
| test_detail_sha1.test | 3 | 0.006382s | 0.007251s | 0.006433s | byte equality observed |
| test_entropy_error.test | 10 | 0.000869s | 0.000899s | 0.000892s | byte equality observed |
| test_from_chars.test | 10 | 0.000856s | 0.000870s | 0.000928s | byte equality observed |
| test_from_chars_2.test | 10 | 0.000861s | 0.000890s | 0.000923s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.000838s | 0.000874s | 0.000920s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.000859s | 0.000859s | 0.000897s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.000876s | 0.000877s | 0.000891s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.000863s | 0.000877s | 0.000906s | byte equality observed |
| test_hash.test | 10 | 0.000884s | 0.000883s | 0.000916s | byte equality observed |
| test_hash_value.test | 6 | 0.003504s | 0.003660s | 0.003671s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.000855s | 0.000895s | 0.000902s | byte equality observed |
| test_include1.test | 10 | 0.000384s | 0.000392s | 0.000880s | byte equality observed |
| test_io.test | 10 | 0.000947s | 0.000967s | 0.000983s | byte equality observed |
| test_io_2.test | 10 | 0.000994s | 0.001023s | 0.001037s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.001012s | 0.001022s | 0.001027s | byte equality observed |
| test_io_no_simd.test | 10 | 0.000955s | 0.000979s | 0.000986s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.000889s | 0.000902s | 0.000917s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.000922s | 0.000931s | 0.000928s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.000941s | 0.000904s | 0.000921s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.000923s | 0.000935s | 0.000936s | byte equality observed |
| test_namespaces.test | 10 | 0.000894s | 0.000878s | 0.000920s | byte equality observed |
| test_nil_generator.test | 10 | 0.000883s | 0.000853s | 0.000896s | byte equality observed |
| test_pragma_pack.test | 10 | 0.000874s | 0.000852s | 0.000896s | byte equality observed |
| test_random_generator.test | 5 | 0.003771s | 0.003744s | 0.003752s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.000884s | 0.000865s | 0.000863s | byte equality observed |
| test_serialization.test | 10 | 0.000968s | 0.000978s | 0.000963s | byte equality observed |
| test_std_unordered.test | 10 | 0.000971s | 0.000935s | 0.000969s | byte equality observed |
| test_string_generator.test | 10 | 0.000983s | 0.000965s | 0.000996s | byte equality observed |
| test_string_generator_2.test | 10 | 0.000925s | 0.000922s | 0.000931s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.000915s | 0.000895s | 0.000897s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.000922s | 0.000899s | 0.000917s | byte equality observed |
| test_tagging.test | 10 | 0.000921s | 0.000927s | 0.000932s | byte equality observed |
| test_time_generator.test | 10 | 0.000918s | 0.000917s | 0.000954s | byte equality observed |
| test_time_generator_v1.test | 10 | 0.001289s | 0.001347s | 0.001392s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.001130s | 0.001148s | 0.001199s | byte equality observed |
| test_time_generator_v1_3.test | 4 | 0.003840s | 0.003529s | 0.003953s | byte equality observed |
| test_time_generator_v6.test | 10 | 0.001272s | 0.001323s | 0.001411s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.001093s | 0.001150s | 0.001185s | byte equality observed |
| test_time_generator_v6_3.test | 4 | 0.003888s | 0.003337s | 0.003769s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.001128s | 0.001145s | 0.001191s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.000953s | 0.000954s | 0.000940s | byte equality observed |
| test_time_generator_v7_3.test | 8 | 0.002375s | 0.002392s | 0.002379s | byte equality observed |
| test_to_chars.test | 10 | 0.000953s | 0.000955s | 0.000935s | byte equality observed |
| test_to_chars_2.test | 10 | 0.000903s | 0.000917s | 0.000926s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.000911s | 0.000934s | 0.000922s | byte equality observed |
| test_to_chars_3.test | 10 | 0.000901s | 0.000920s | 0.000915s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.000914s | 0.000934s | 0.000919s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.000956s | 0.000945s | 0.000958s | byte equality observed |
| test_uuid.test | 10 | 0.000880s | 0.000902s | 0.000901s | byte equality observed |
| test_uuid_2.test | 10 | 0.000903s | 0.000914s | 0.000918s | byte equality observed |
| test_uuid_3.test | 10 | 0.000884s | 0.000908s | 0.000883s | byte equality observed |
| test_uuid_class.test | 10 | 0.000931s | 0.000920s | 0.000929s | byte equality observed |
| test_uuid_clock.test | 10 | 0.000910s | 0.000895s | 0.000897s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.000921s | 0.000898s | 0.000915s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.000900s | 0.000884s | 0.000888s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.000899s | 0.000898s | 0.000899s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.000905s | 0.000935s | 0.000911s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.001112s | 0.001105s | 0.001169s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.000957s | 0.000961s | 0.000993s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.000908s | 0.000927s | 0.000921s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.000906s | 0.000895s | 0.000922s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.000892s | 0.000919s | 0.000940s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52069929121).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
