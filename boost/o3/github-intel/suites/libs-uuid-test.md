# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.514513 | 1.177884 | 1.685618 | 0.000717 | 0.000616 | 0.001369 |
| test_uuid.test | RUN | 0.320546 | 0.980248 | 1.184493 | 0.001567 | 0.001467 | 0.001353 |
| test_uuid_no_simd.test | RUN | 0.306879 | 0.940351 | 1.068135 | 0.001586 | 0.001380 | 0.001320 |
| test_uuid_2.test | RUN | 0.225385 | 0.697743 | 0.772829 | 0.001562 | 0.001583 | 0.001368 |
| test_uuid_3.test | RUN | 0.182111 | 0.503422 | 0.634382 | 0.001628 | 0.001569 | 0.001389 |
| test_alignment.test | RUN | 0.172900 | 0.443333 | 0.568084 | 0.001743 | 0.001386 | 0.001435 |
| test_alignment_2.test | RUN | 0.176425 | 0.430785 | 0.560506 | 0.001552 | 0.001435 | 0.001370 |
| test_attribute_packed.test | RUN | 0.176744 | 0.446195 | 0.568588 | 0.001683 | 0.001514 | 0.001271 |
| test_pragma_pack.test | RUN | 0.169773 | 0.446617 | 0.568375 | 0.001592 | 0.001624 | 0.001392 |
| test_data.test | RUN | 0.210368 | 0.811624 | 0.809311 | 0.001566 | 0.001448 | 0.001315 |
| test_comparison.test | RUN | 0.284301 | 0.930477 | 1.100196 | 0.001699 | 0.001514 | 0.001434 |
| test_comparison_no_simd.test | RUN | 0.283161 | 1.078904 | 0.990516 | 0.001692 | 0.001437 | 0.001303 |
| test_io.test | RUN | 0.385442 | 1.758744 | 1.644308 | 0.001736 | 0.001607 | 0.001572 |
| test_io_no_simd.test | RUN | 0.383662 | 1.742927 | 1.558347 | 0.001647 | 0.001558 | 0.001508 |
| test_io_2.test | RUN | 0.295798 | 1.821317 | 1.140843 | 0.001704 | 0.001678 | 0.001628 |
| test_io_2_no_simd.test | RUN | 0.263297 | 1.731007 | 1.036387 | 0.001683 | 0.001758 | 0.001787 |
| test_to_chars.test | RUN | 0.259465 | 1.147869 | 1.081213 | 0.001727 | 0.001565 | 0.001547 |
| test_to_chars_no_simd.test | RUN | 0.257165 | 1.161110 | 1.039174 | 0.001524 | 0.001504 | 0.001568 |
| test_to_chars_2.test | RUN | 0.324620 | 2.095477 | 1.270320 | 0.001723 | 0.001502 | 0.001556 |
| test_to_chars_2_no_simd.test | RUN | 0.323010 | 2.256450 | 1.150188 | 0.001478 | 0.001366 | 0.001382 |
| test_to_chars_3.test | RUN | 0.214481 | 0.746752 | 0.794803 | 0.001588 | 0.001567 | 0.001480 |
| test_from_chars.test | RUN | 0.238743 | 1.096284 | 0.886581 | 0.001600 | 0.001440 | 0.001300 |
| test_from_chars_no_simd.test | RUN | 0.200818 | 0.873200 | 0.731750 | 0.001544 | 0.001501 | 0.001394 |
| test_from_chars_2.test | RUN | 0.230760 | 1.021817 | 0.869860 | 0.001522 | 0.001475 | 0.001503 |
| test_from_chars_2_no_simd.test | RUN | 0.193159 | 0.770702 | 0.703600 | 0.001594 | 0.001456 | 0.001408 |
| test_uuid_from_string.test | RUN | 0.276410 | 1.124258 | 1.044848 | 0.001375 | 0.001473 | 0.001484 |
| test_uuid_from_string_2.test | RUN | 0.250933 | 1.006495 | 0.890823 | 0.001920 | 0.001853 | 0.001827 |
| test_uuid_from_string_3.test | RUN | 0.252390 | 0.997223 | 0.908869 | 0.001620 | 0.001610 | 0.001702 |
| test_uuid_clock.test | RUN | 0.158244 | 0.419426 | 0.543225 | 0.001467 | 0.001496 | 0.001562 |
| test_nil_generator.test | RUN | 0.186885 | 0.484398 | 0.631390 | 0.001662 | 0.001406 | 0.001410 |
| test_string_generator.test | RUN | 0.236054 | 0.798609 | 0.879898 | 0.001764 | 0.001648 | 0.001464 |
| test_string_generator_2.test | RUN | 0.259850 | 1.142400 | 0.969765 | 0.001517 | 0.001507 | 0.001291 |
| test_random_generator.test | RUN | 0.393969 | 2.239007 | 1.462623 | 0.004145 | 0.004252 | 0.004056 |
| test_random_generator_2.test | RUN | 0.287480 | 0.845225 | 1.014818 | 0.001596 | 0.001479 | 0.001539 |
| test_name_generator.test | RUN | 0.264065 | 3.031243 | 1.082068 | 0.001394 | 0.001804 | 0.001392 |
| test_namespaces.test | RUN | 0.205252 | 0.613405 | 0.705360 | 0.001602 | 0.001534 | 0.001362 |
| test_name_generator_md5.test | RUN | 0.259765 | 1.356928 | 1.049820 | 0.001644 | 0.001792 | 0.001498 |
| test_name_generator_sha1.test | RUN | 0.250982 | 4.462054 | 1.017555 | 0.001546 | 0.001515 | 0.001409 |
| test_time_generator.test | RUN | 0.277895 | 0.885979 | 1.005055 | 0.001534 | 0.001878 | 0.001440 |
| test_time_generator_v1.test | RUN | 0.310547 | 0.957446 | 1.112546 | 0.002234 | 0.002190 | 0.002068 |
| test_time_generator_v1_2.test | RUN | 0.297067 | 0.919145 | 1.043604 | 0.001947 | 0.001914 | 0.001795 |
| test_time_generator_v1_3.test | RUN | 0.329826 | 0.915017 | 1.164000 | 0.004534 | 0.005248 | 0.005828 |
| test_time_generator_v6.test | RUN | 0.312586 | 0.932915 | 1.111386 | 0.002086 | 0.001994 | 0.002129 |
| test_time_generator_v6_2.test | RUN | 0.303531 | 0.916408 | 1.064809 | 0.001922 | 0.001852 | 0.001722 |
| test_time_generator_v6_3.test | RUN | 0.334715 | 0.951490 | 1.161180 | 0.004521 | 0.005331 | 0.004856 |
| test_time_generator_v7.test | RUN | 0.300217 | 0.957014 | 1.068924 | 0.001801 | 0.001268 | 0.001695 |
| test_time_generator_v7_2.test | RUN | 0.280639 | 0.819686 | 0.986385 | 0.001686 | 0.001600 | 0.001568 |
| test_time_generator_v7_3.test | RUN | 0.279803 | 1.075000 | 1.016659 | 0.002776 | 0.002909 | 0.002761 |
| test_serialization.test | RUN | 0.483137 | 1.552737 | 1.775220 | 0.001756 | 0.001461 | 0.001539 |
| test_tagging.test | RUN | 0.285901 | 1.012594 | 1.019184 | 0.001590 | 0.001406 | 0.001455 |
| test_uuid_class.test | RUN | 0.293139 | 0.883367 | 1.072885 | 0.001340 | 0.001467 | 0.001420 |
| test_uuid_in_map.test | RUN | 0.325877 | 1.022186 | 1.155762 | 0.001316 | 0.001544 | 0.001410 |
| test_hash.test | RUN | 0.325990 | 0.926607 | 1.083903 | 0.001605 | 0.001540 | 0.001384 |
| test_hash_value.test | RUN | 0.233448 | 0.637523 | 0.796657 | 0.005572 | 0.005528 | 0.005221 |
| test_std_unordered.test | RUN | 0.301871 | 1.048884 | 1.088682 | 0.001730 | 0.001562 | 0.001534 |
| test_boost_unordered.test | RUN | 0.424930 | 1.331109 | 1.374703 | 0.001483 | 0.001466 | 0.001489 |
| test_detail_md5.test | RUN | 0.205123 | 0.651659 | 0.776505 | 0.001458 | 0.001569 | 0.001448 |
| test_detail_sha1.test | RUN | 0.190325 | 0.842994 | 0.714405 | 0.011969 | 0.010473 | 0.010014 |
| test_detail_endian.test | RUN | 0.151572 | 0.471404 | 0.525170 | 0.001515 | 0.001568 | 0.001407 |
| test_detail_chacha20.test | RUN | 0.161472 | 0.598973 | 0.537528 | 0.001553 | 0.001329 | 0.001487 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.143206 | 0.324525 | 0.441623 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.145104 | 0.329624 | 0.424097 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.245754 | 0.641998 | 0.772178 | 0.001653 | 0.001464 | 0.001427 |
| test_bench_random.test | RUN | 0.276435 | 0.857125 | 1.022783 | 0.014832 | 0.014854 | 0.015054 |
| test_entropy_error.test | RUN | 0.136962 | 0.382186 | 0.468264 | 0.001388 | 0.001419 | 0.001420 |
| test_detail_random_provider.test | RUN | 0.267010 | 0.656936 | 0.906222 | 0.001588 | 0.001378 | 0.001475 |
| test_constants.test | RUN | 0.205913 | 0.605193 | 0.726304 | 0.001606 | 0.001445 | 0.001423 |
| test_uuid_cx.test | COMPILE | 0.120349 | 0.283039 | 0.365009 | — | — | — |
| test_uuid_cx2.test | RUN | 0.217366 | 0.699484 | 0.789233 | 0.001423 | 0.001460 | 0.001449 |
| test_uuid_cx3.test | RUN | 0.200024 | 0.549117 | 0.692348 | 0.001466 | 0.001450 | 0.001310 |
| test_uuid_cx3_no_simd.test | RUN | 0.185028 | 0.505761 | 0.628316 | 0.001708 | 0.001513 | 0.001385 |
| test_hash_value_cx.test | RUN | 0.185380 | 0.494193 | 0.635674 | 0.001616 | 0.001492 | 0.001433 |
| test_string_generator_cx.test | RUN | 0.207530 | 0.609118 | 0.712633 | 0.001666 | 0.001539 | 0.001380 |
| test_string_generator_cx2.test | RUN | 0.275831 | 0.753049 | 0.830310 | 0.001474 | 0.001476 | 0.001418 |
| test_constants_cx.test | RUN | 0.176974 | 0.415337 | 0.587374 | 0.001433 | 0.001330 | 0.001353 |
| test_from_chars_cx.test | RUN | 0.230825 | 0.819557 | 0.778933 | 0.001600 | 0.001531 | 0.001364 |
| test_from_chars_cx2.test | RUN | 0.233470 | 1.019506 | 0.861771 | 0.001674 | 0.001040 | 0.001382 |
| test_to_chars_cx.test | RUN | 0.238488 | 0.924409 | 0.917932 | 0.001580 | 0.001628 | 0.001483 |
| test_uuid_from_string_cx.test | RUN | 0.252402 | 0.944432 | 0.813851 | 0.001082 | 0.001035 | 0.001030 |
| quick.test | RUN | 0.246697 | 0.688686 | 0.819358 | 0.001053 | 0.000997 | 0.000919 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.966× | 0.961×, 0.970× | 0.997× |
| clang | 0.998× | 0.996×, 0.999× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1359 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52742335248).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.000975s | 0.000949s | 0.001125s | byte equality observed |
| test_alignment.test | 10 | 0.001005s | 0.000935s | 0.001128s | byte equality observed |
| test_alignment_2.test | 10 | 0.001019s | 0.000897s | 0.001107s | byte equality observed |
| test_attribute_packed.test | 10 | 0.000979s | 0.000865s | 0.001078s | byte equality observed |
| test_bench_random.test | 2 | 0.014525s | 0.014352s | 0.014660s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.001107s | 0.000919s | 0.001154s | byte equality observed |
| test_comparison.test | 10 | 0.001086s | 0.000934s | 0.001146s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.001132s | 0.000997s | 0.001141s | byte equality observed |
| test_constants.test | 10 | 0.001123s | 0.000944s | 0.001129s | byte equality observed |
| test_constants_cx.test | 10 | 0.001102s | 0.000894s | 0.001111s | byte equality observed |
| test_data.test | 10 | 0.001114s | 0.000981s | 0.001140s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.001126s | 0.000956s | 0.001143s | byte equality observed |
| test_detail_endian.test | 10 | 0.001115s | 0.000959s | 0.001154s | byte equality observed |
| test_detail_md5.test | 10 | 0.001158s | 0.000961s | 0.001168s | byte equality observed |
| test_detail_random_provider.test | 10 | 0.001147s | 0.001016s | 0.001192s | byte equality observed |
| test_detail_sha1.test | 3 | 0.010414s | 0.009097s | 0.009089s | byte equality observed |
| test_entropy_error.test | 10 | 0.001142s | 0.001076s | 0.001169s | byte equality observed |
| test_from_chars.test | 10 | 0.001104s | 0.001056s | 0.001147s | byte equality observed |
| test_from_chars_2.test | 10 | 0.001141s | 0.001127s | 0.001136s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.001136s | 0.001128s | 0.001141s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.001133s | 0.001124s | 0.001137s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.001135s | 0.001145s | 0.001144s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.001140s | 0.001120s | 0.001131s | byte equality observed |
| test_hash.test | 10 | 0.001153s | 0.001132s | 0.001146s | byte equality observed |
| test_hash_value.test | 5 | 0.004910s | 0.004740s | 0.004736s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.001119s | 0.001124s | 0.001111s | byte equality observed |
| test_include1.test | 10 | 0.000485s | 0.000491s | 0.001118s | byte equality observed |
| test_io.test | 10 | 0.001200s | 0.001209s | 0.001230s | byte equality observed |
| test_io_2.test | 10 | 0.001281s | 0.001255s | 0.001295s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.001285s | 0.001290s | 0.001304s | byte equality observed |
| test_io_no_simd.test | 10 | 0.001205s | 0.001221s | 0.001238s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.001128s | 0.001106s | 0.001132s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.001159s | 0.001154s | 0.001148s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.001180s | 0.001174s | 0.001172s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.001191s | 0.001194s | 0.001202s | byte equality observed |
| test_namespaces.test | 10 | 0.001137s | 0.001125s | 0.001135s | byte equality observed |
| test_nil_generator.test | 10 | 0.001121s | 0.001112s | 0.001125s | byte equality observed |
| test_pragma_pack.test | 10 | 0.001089s | 0.001102s | 0.001115s | byte equality observed |
| test_random_generator.test | 6 | 0.003785s | 0.003773s | 0.003779s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.001127s | 0.001120s | 0.001121s | byte equality observed |
| test_serialization.test | 10 | 0.001224s | 0.001208s | 0.001236s | byte equality observed |
| test_std_unordered.test | 10 | 0.001204s | 0.001208s | 0.001187s | byte equality observed |
| test_string_generator.test | 10 | 0.001268s | 0.001257s | 0.001284s | byte equality observed |
| test_string_generator_2.test | 10 | 0.001154s | 0.001142s | 0.001172s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.001135s | 0.001129s | 0.001139s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.001152s | 0.001154s | 0.001139s | byte equality observed |
| test_tagging.test | 10 | 0.001181s | 0.001162s | 0.001152s | byte equality observed |
| test_time_generator.test | 10 | 0.001169s | 0.001154s | 0.001165s | byte equality observed |
| test_time_generator_v1.test | 10 | 0.001675s | 0.001714s | 0.001753s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.001437s | 0.001467s | 0.001494s | byte equality observed |
| test_time_generator_v1_3.test | 5 | 0.004209s | 0.004112s | 0.004133s | byte equality observed |
| test_time_generator_v6.test | 10 | 0.001679s | 0.001735s | 0.001768s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.001473s | 0.001504s | 0.001507s | byte equality observed |
| test_time_generator_v6_3.test | 4 | 0.004622s | 0.004264s | 0.004074s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.001408s | 0.001420s | 0.001473s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.001190s | 0.001189s | 0.001204s | byte equality observed |
| test_time_generator_v7_3.test | 8 | 0.002474s | 0.002496s | 0.002494s | byte equality observed |
| test_to_chars.test | 10 | 0.001204s | 0.001230s | 0.001215s | byte equality observed |
| test_to_chars_2.test | 10 | 0.001162s | 0.001133s | 0.001131s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.001155s | 0.001172s | 0.001156s | byte equality observed |
| test_to_chars_3.test | 10 | 0.001144s | 0.001158s | 0.001166s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.001151s | 0.001145s | 0.001169s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.001213s | 0.001217s | 0.001225s | byte equality observed |
| test_uuid.test | 10 | 0.001140s | 0.001116s | 0.001142s | byte equality observed |
| test_uuid_2.test | 10 | 0.001143s | 0.001138s | 0.001128s | byte equality observed |
| test_uuid_3.test | 10 | 0.001133s | 0.001155s | 0.001132s | byte equality observed |
| test_uuid_class.test | 10 | 0.001156s | 0.001149s | 0.001125s | byte equality observed |
| test_uuid_clock.test | 10 | 0.001134s | 0.001147s | 0.001153s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.001157s | 0.001150s | 0.001130s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.001142s | 0.001123s | 0.001100s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.001131s | 0.001132s | 0.001169s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.001163s | 0.001142s | 0.001174s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.001485s | 0.001472s | 0.001503s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.001246s | 0.001249s | 0.001250s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.001163s | 0.001127s | 0.001152s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.001142s | 0.001120s | 0.001141s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.001141s | 0.001131s | 0.001142s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52742335248).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
