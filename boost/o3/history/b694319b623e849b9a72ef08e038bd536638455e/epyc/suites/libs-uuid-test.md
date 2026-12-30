# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.600773 | 1.223739 | 1.773548 | 0.000851 | 0.000978 | 0.002324 |
| test_uuid.test | RUN | 0.373597 | 1.043652 | 1.221341 | 0.002326 | 0.002606 | 0.002355 |
| test_uuid_no_simd.test | RUN | 0.344251 | 0.974088 | 1.092099 | 0.002135 | 0.002424 | 0.001964 |
| test_uuid_2.test | RUN | 0.252006 | 0.746988 | 0.823235 | 0.002252 | 0.001872 | 0.001583 |
| test_uuid_3.test | RUN | 0.199141 | 0.537477 | 0.598414 | 0.002238 | 0.002623 | 0.002111 |
| test_alignment.test | RUN | 0.187643 | 0.442886 | 0.578276 | 0.002324 | 0.002312 | 0.002284 |
| test_alignment_2.test | RUN | 0.196371 | 0.429324 | 0.543717 | 0.002348 | 0.002232 | 0.001854 |
| test_attribute_packed.test | RUN | 0.190043 | 0.470315 | 0.611347 | 0.002472 | 0.002490 | 0.002028 |
| test_pragma_pack.test | RUN | 0.188460 | 0.476498 | 0.610932 | 0.002046 | 0.002278 | 0.001838 |
| test_data.test | RUN | 0.222261 | 0.851928 | 0.810419 | 0.002331 | 0.002271 | 0.002299 |
| test_comparison.test | RUN | 0.335544 | 0.982320 | 1.078984 | 0.002436 | 0.002036 | 0.001767 |
| test_comparison_no_simd.test | RUN | 0.307634 | 1.097888 | 1.041614 | 0.002412 | 0.002190 | 0.002080 |
| test_io.test | RUN | 0.417185 | 1.815692 | 1.695190 | 0.002674 | 0.002672 | 0.002452 |
| test_io_no_simd.test | RUN | 0.399439 | 1.830264 | 1.591816 | 0.002123 | 0.002556 | 0.002570 |
| test_io_2.test | RUN | 0.317073 | 1.872600 | 1.207864 | 0.002580 | 0.002477 | 0.002396 |
| test_io_2_no_simd.test | RUN | 0.286856 | 1.751698 | 1.024779 | 0.002226 | 0.002510 | 0.002458 |
| test_to_chars.test | RUN | 0.292634 | 1.175206 | 1.093725 | 0.002749 | 0.002532 | 0.002670 |
| test_to_chars_no_simd.test | RUN | 0.282660 | 1.166769 | 1.092223 | 0.002546 | 0.002632 | 0.002488 |
| test_to_chars_2.test | RUN | 0.346415 | 2.093082 | 1.286581 | 0.002263 | 0.002156 | 0.002126 |
| test_to_chars_2_no_simd.test | RUN | 0.343897 | 2.264057 | 1.182215 | 0.002022 | 0.002296 | 0.001730 |
| test_to_chars_3.test | RUN | 0.246963 | 0.773888 | 0.839803 | 0.002182 | 0.002190 | 0.002036 |
| test_from_chars.test | RUN | 0.271195 | 1.112368 | 0.907169 | 0.002232 | 0.002304 | 0.002123 |
| test_from_chars_no_simd.test | RUN | 0.230108 | 0.860164 | 0.742039 | 0.002566 | 0.002314 | 0.001853 |
| test_from_chars_2.test | RUN | 0.262983 | 1.026673 | 0.892294 | 0.002190 | 0.002044 | 0.002452 |
| test_from_chars_2_no_simd.test | RUN | 0.215521 | 0.798579 | 0.733529 | 0.002088 | 0.002413 | 0.002024 |
| test_uuid_from_string.test | RUN | 0.307979 | 1.137164 | 1.052680 | 0.002234 | 0.002004 | 0.001428 |
| test_uuid_from_string_2.test | RUN | 0.268081 | 1.039020 | 0.858328 | 0.002356 | 0.002709 | 0.002083 |
| test_uuid_from_string_3.test | RUN | 0.273260 | 1.015973 | 0.941871 | 0.002443 | 0.002559 | 0.002408 |
| test_uuid_clock.test | RUN | 0.179490 | 0.453418 | 0.569055 | 0.001966 | 0.002455 | 0.002229 |
| test_nil_generator.test | RUN | 0.208209 | 0.503126 | 0.652969 | 0.002200 | 0.002580 | 0.002320 |
| test_string_generator.test | RUN | 0.258011 | 0.829601 | 0.917330 | 0.002383 | 0.002595 | 0.002412 |
| test_string_generator_2.test | RUN | 0.285269 | 1.171098 | 1.000631 | 0.001866 | 0.002380 | 0.002194 |
| test_random_generator.test | RUN | 0.448680 | 2.246587 | 1.463518 | 0.003070 | 0.003448 | 0.003286 |
| test_random_generator_2.test | RUN | 0.316529 | 0.899324 | 1.027605 | 0.002004 | 0.002465 | 0.001918 |
| test_name_generator.test | RUN | 0.291020 | 3.114317 | 1.122873 | 0.001583 | 0.002396 | 0.001622 |
| test_namespaces.test | RUN | 0.229568 | 0.643495 | 0.722882 | 0.001910 | 0.002284 | 0.002424 |
| test_name_generator_md5.test | RUN | 0.277481 | 1.363475 | 1.025570 | 0.002263 | 0.002548 | 0.002314 |
| test_name_generator_sha1.test | RUN | 0.260619 | 4.329242 | 1.008448 | 0.002859 | 0.002510 | 0.002163 |
| test_time_generator.test | RUN | 0.313161 | 0.867261 | 1.055642 | 0.002033 | 0.002746 | 0.001982 |
| test_time_generator_v1.test | RUN | 0.351739 | 0.970769 | 1.129488 | 0.002464 | 0.003186 | 0.002489 |
| test_time_generator_v1_2.test | RUN | 0.347187 | 0.915562 | 1.074719 | 0.002776 | 0.002776 | 0.002569 |
| test_time_generator_v1_3.test | RUN | 0.369020 | 0.966560 | 1.193127 | 0.004822 | 0.006746 | 0.005506 |
| test_time_generator_v6.test | RUN | 0.334862 | 0.948725 | 1.176352 | 0.002787 | 0.003388 | 0.001972 |
| test_time_generator_v6_2.test | RUN | 0.328590 | 0.904407 | 1.138948 | 0.002404 | 0.002818 | 0.002263 |
| test_time_generator_v6_3.test | RUN | 0.378067 | 0.946665 | 1.155772 | 0.006109 | 0.006602 | 0.005914 |
| test_time_generator_v7.test | RUN | 0.345728 | 0.951791 | 1.141278 | 0.002456 | 0.002761 | 0.002457 |
| test_time_generator_v7_2.test | RUN | 0.312866 | 0.849833 | 0.983679 | 0.002176 | 0.002680 | 0.001980 |
| test_time_generator_v7_3.test | RUN | 0.315953 | 1.064842 | 1.072165 | 0.002851 | 0.003252 | 0.002634 |
| test_serialization.test | RUN | 0.558656 | 1.606652 | 1.812840 | 0.002564 | 0.002180 | 0.002705 |
| test_tagging.test | RUN | 0.312462 | 1.040823 | 0.989098 | 0.002078 | 0.002202 | 0.002368 |
| test_uuid_class.test | RUN | 0.329239 | 0.909989 | 1.133264 | 0.002031 | 0.002057 | 0.002211 |
| test_uuid_in_map.test | RUN | 0.367969 | 1.054412 | 1.229534 | 0.002424 | 0.002328 | 0.002476 |
| test_hash.test | RUN | 0.384110 | 0.947931 | 1.093835 | 0.002398 | 0.002543 | 0.002359 |
| test_hash_value.test | RUN | 0.264416 | 0.658670 | 0.795538 | 0.006436 | 0.006039 | 0.005537 |
| test_std_unordered.test | RUN | 0.358521 | 1.054686 | 1.146185 | 0.002640 | 0.002922 | 0.002476 |
| test_boost_unordered.test | RUN | 0.478344 | 1.388235 | 1.456966 | 0.002300 | 0.002121 | 0.002152 |
| test_detail_md5.test | RUN | 0.230525 | 0.637417 | 0.773690 | 0.002442 | 0.002329 | 0.002462 |
| test_detail_sha1.test | RUN | 0.223646 | 0.831476 | 0.727267 | 0.014990 | 0.012275 | 0.009837 |
| test_detail_endian.test | RUN | 0.177514 | 0.468006 | 0.503596 | 0.002110 | 0.002376 | 0.002082 |
| test_detail_chacha20.test | RUN | 0.192306 | 0.599103 | 0.522433 | 0.002030 | 0.001547 | 0.002570 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.169668 | 0.334152 | 0.436299 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.159161 | 0.351374 | 0.432957 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.271234 | 0.664265 | 0.860202 | 0.002384 | 0.002532 | 0.001739 |
| test_bench_random.test | RUN | 0.304350 | 0.855810 | 1.071746 | 0.006574 | 0.006233 | 0.006421 |
| test_entropy_error.test | RUN | 0.154380 | 0.402557 | 0.507161 | 0.001763 | 0.002026 | 0.001736 |
| test_detail_random_provider.test | RUN | 0.297639 | 0.664410 | 0.931624 | 0.002604 | 0.002195 | 0.002358 |
| test_constants.test | RUN | 0.222237 | 0.629296 | 0.728290 | 0.002068 | 0.002532 | 0.002262 |
| test_uuid_cx.test | COMPILE | 0.134207 | 0.326624 | 0.366516 | — | — | — |
| test_uuid_cx2.test | RUN | 0.240646 | 0.723609 | 0.780768 | 0.001676 | 0.002321 | 0.002256 |
| test_uuid_cx3.test | RUN | 0.217239 | 0.537819 | 0.722705 | 0.001475 | 0.001986 | 0.001786 |
| test_uuid_cx3_no_simd.test | RUN | 0.199599 | 0.506988 | 0.643507 | 0.002408 | 0.002148 | 0.001528 |
| test_hash_value_cx.test | RUN | 0.205374 | 0.511210 | 0.617592 | 0.001918 | 0.002249 | 0.002006 |
| test_string_generator_cx.test | RUN | 0.229260 | 0.621904 | 0.721745 | 0.002390 | 0.002481 | 0.002044 |
| test_string_generator_cx2.test | RUN | 0.298011 | 0.766915 | 0.845102 | 0.002106 | 0.002368 | 0.002340 |
| test_constants_cx.test | RUN | 0.213621 | 0.420770 | 0.625116 | 0.002138 | 0.002488 | 0.001597 |
| test_from_chars_cx.test | RUN | 0.264568 | 0.824020 | 0.778029 | 0.002150 | 0.002535 | 0.001839 |
| test_from_chars_cx2.test | RUN | 0.257911 | 1.021691 | 0.852058 | 0.002142 | 0.002212 | 0.002401 |
| test_to_chars_cx.test | RUN | 0.263977 | 0.931327 | 0.942314 | 0.002479 | 0.002958 | 0.002226 |
| test_uuid_from_string_cx.test | RUN | 0.270166 | 0.934409 | 0.886941 | 0.001812 | 0.001736 | 0.001650 |
| quick.test | RUN | 0.287925 | 0.742266 | 0.750683 | 0.001654 | 0.001678 | 0.001347 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.993× | 0.977×, 1.009× | 1.042× |
| clang | 0.975×† | 0.945×, 1.005× | 1.009× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52801906385).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.001313s | 0.001332s | 0.001287s | byte equality observed |
| test_alignment.test | 10 | 0.001300s | 0.001347s | 0.001312s | byte equality observed |
| test_alignment_2.test | 10 | 0.001324s | 0.001375s | 0.001280s | byte equality observed |
| test_attribute_packed.test | 10 | 0.001333s | 0.001362s | 0.001329s | byte equality observed |
| test_bench_random.test | 4 | 0.005475s | 0.005541s | 0.005471s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.001384s | 0.001446s | 0.001397s | byte equality observed |
| test_comparison.test | 10 | 0.001332s | 0.001416s | 0.001376s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.001374s | 0.001407s | 0.001352s | byte equality observed |
| test_constants.test | 10 | 0.001320s | 0.001383s | 0.001316s | byte equality observed |
| test_constants_cx.test | 10 | 0.001289s | 0.001320s | 0.001296s | byte equality observed |
| test_data.test | 10 | 0.001309s | 0.001365s | 0.001333s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.001307s | 0.001377s | 0.001311s | byte equality observed |
| test_detail_endian.test | 10 | 0.001315s | 0.001365s | 0.001298s | byte equality observed |
| test_detail_md5.test | 10 | 0.001347s | 0.001380s | 0.001327s | byte equality observed |
| test_detail_random_provider.test | 10 | 0.001332s | 0.001352s | 0.001312s | byte equality observed |
| test_detail_sha1.test | 3 | 0.010883s | 0.009933s | 0.008794s | byte equality observed |
| test_entropy_error.test | 10 | 0.001292s | 0.001315s | 0.001319s | byte equality observed |
| test_from_chars.test | 10 | 0.001298s | 0.001274s | 0.001296s | byte equality observed |
| test_from_chars_2.test | 10 | 0.001328s | 0.001302s | 0.001304s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.001300s | 0.001324s | 0.001328s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.001325s | 0.001278s | 0.001328s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.001328s | 0.001290s | 0.001307s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.001353s | 0.001289s | 0.001306s | byte equality observed |
| test_hash.test | 10 | 0.001370s | 0.001348s | 0.001334s | byte equality observed |
| test_hash_value.test | 5 | 0.005041s | 0.004744s | 0.004691s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.001372s | 0.001284s | 0.001293s | byte equality observed |
| test_include1.test | 10 | 0.000614s | 0.000573s | 0.001284s | byte equality observed |
| test_io.test | 10 | 0.001470s | 0.001395s | 0.001440s | byte equality observed |
| test_io_2.test | 10 | 0.001522s | 0.001480s | 0.001509s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.001539s | 0.001526s | 0.001475s | byte equality observed |
| test_io_no_simd.test | 10 | 0.001439s | 0.001429s | 0.001387s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.001387s | 0.001325s | 0.001351s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.001423s | 0.001378s | 0.001343s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.001387s | 0.001346s | 0.001348s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.001372s | 0.001343s | 0.001345s | byte equality observed |
| test_namespaces.test | 10 | 0.001363s | 0.001327s | 0.001295s | byte equality observed |
| test_nil_generator.test | 10 | 0.001360s | 0.001318s | 0.001271s | byte equality observed |
| test_pragma_pack.test | 10 | 0.001379s | 0.001305s | 0.001289s | byte equality observed |
| test_random_generator.test | 9 | 0.002258s | 0.002217s | 0.002177s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.001375s | 0.001375s | 0.001287s | byte equality observed |
| test_serialization.test | 10 | 0.001485s | 0.001519s | 0.001447s | byte equality observed |
| test_std_unordered.test | 10 | 0.001453s | 0.001409s | 0.001411s | byte equality observed |
| test_string_generator.test | 10 | 0.001464s | 0.001422s | 0.001418s | byte equality observed |
| test_string_generator_2.test | 10 | 0.001367s | 0.001356s | 0.001360s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.001325s | 0.001349s | 0.001327s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.001321s | 0.001336s | 0.001305s | byte equality observed |
| test_tagging.test | 10 | 0.001330s | 0.001318s | 0.001304s | byte equality observed |
| test_time_generator.test | 10 | 0.001333s | 0.001302s | 0.001324s | byte equality observed |
| test_time_generator_v1.test | 9 | 0.001861s | 0.001910s | 0.001922s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.001637s | 0.001614s | 0.001603s | byte equality observed |
| test_time_generator_v1_3.test | 5 | 0.004115s | 0.004027s | 0.004137s | byte equality observed |
| test_time_generator_v6.test | 10 | 0.001884s | 0.001862s | 0.001906s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.001646s | 0.001618s | 0.001641s | byte equality observed |
| test_time_generator_v6_3.test | 5 | 0.004493s | 0.004057s | 0.004054s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.001613s | 0.001622s | 0.001661s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.001422s | 0.001337s | 0.001349s | byte equality observed |
| test_time_generator_v7_3.test | 9 | 0.002016s | 0.002010s | 0.001993s | byte equality observed |
| test_to_chars.test | 10 | 0.001368s | 0.001349s | 0.001374s | byte equality observed |
| test_to_chars_2.test | 10 | 0.001347s | 0.001326s | 0.001338s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.001328s | 0.001288s | 0.001306s | byte equality observed |
| test_to_chars_3.test | 10 | 0.001312s | 0.001307s | 0.001275s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.001318s | 0.001301s | 0.001293s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.001401s | 0.001382s | 0.001372s | byte equality observed |
| test_uuid.test | 10 | 0.001303s | 0.001287s | 0.001275s | byte equality observed |
| test_uuid_2.test | 10 | 0.001312s | 0.001282s | 0.001260s | byte equality observed |
| test_uuid_3.test | 10 | 0.001303s | 0.001279s | 0.001329s | byte equality observed |
| test_uuid_class.test | 10 | 0.001331s | 0.001304s | 0.001324s | byte equality observed |
| test_uuid_clock.test | 10 | 0.001303s | 0.001304s | 0.001287s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.001311s | 0.001320s | 0.001311s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.001323s | 0.001284s | 0.001319s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.001302s | 0.001282s | 0.001310s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.001314s | 0.001306s | 0.001310s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.001630s | 0.001607s | 0.001685s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.001384s | 0.001415s | 0.001431s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.001316s | 0.001318s | 0.001337s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.001295s | 0.001306s | 0.001304s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.001305s | 0.001292s | 0.001323s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52801906385).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
