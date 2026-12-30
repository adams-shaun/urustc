# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.440195 | 0.927852 | 1.441127 | 0.000717 | 0.000717 | 0.001651 |
| test_uuid.test | RUN | 0.275390 | 0.733182 | 0.992274 | 0.001644 | 0.001738 | 0.001642 |
| test_uuid_no_simd.test | RUN | 0.251792 | 0.745914 | 0.901320 | 0.001692 | 0.001320 | 0.001409 |
| test_uuid_2.test | RUN | 0.192018 | 0.540871 | 0.628584 | 0.001735 | 0.001697 | 0.001500 |
| test_uuid_3.test | RUN | 0.151713 | 0.403493 | 0.553697 | 0.001776 | 0.001842 | 0.001449 |
| test_alignment.test | RUN | 0.141267 | 0.353992 | 0.469224 | 0.001704 | 0.001418 | 0.001693 |
| test_alignment_2.test | RUN | 0.149948 | 0.344582 | 0.507050 | 0.001674 | 0.001798 | 0.001299 |
| test_attribute_packed.test | RUN | 0.145016 | 0.354196 | 0.470620 | 0.001750 | 0.001720 | 0.001690 |
| test_pragma_pack.test | RUN | 0.156715 | 0.349781 | 0.501900 | 0.001717 | 0.001783 | 0.001518 |
| test_data.test | RUN | 0.172106 | 0.630341 | 0.668775 | 0.001824 | 0.001620 | 0.001679 |
| test_comparison.test | RUN | 0.242183 | 0.749674 | 0.950015 | 0.001803 | 0.001810 | 0.001432 |
| test_comparison_no_simd.test | RUN | 0.242452 | 0.828845 | 0.824388 | 0.001549 | 0.001654 | 0.001760 |
| test_io.test | RUN | 0.312085 | 1.390040 | 1.346655 | 0.001856 | 0.001844 | 0.001715 |
| test_io_no_simd.test | RUN | 0.305054 | 1.359684 | 1.234986 | 0.001707 | 0.001724 | 0.001789 |
| test_io_2.test | RUN | 0.237467 | 1.415660 | 0.966161 | 0.001612 | 0.001744 | 0.001630 |
| test_io_2_no_simd.test | RUN | 0.218891 | 1.345130 | 0.896149 | 0.001876 | 0.001617 | 0.001790 |
| test_to_chars.test | RUN | 0.217215 | 0.889851 | 0.893414 | 0.001938 | 0.001899 | 0.001693 |
| test_to_chars_no_simd.test | RUN | 0.209971 | 0.888676 | 0.848743 | 0.001713 | 0.001416 | 0.001823 |
| test_to_chars_2.test | RUN | 0.260497 | 1.613013 | 1.039108 | 0.001779 | 0.001632 | 0.001611 |
| test_to_chars_2_no_simd.test | RUN | 0.259914 | 1.708503 | 0.930870 | 0.001760 | 0.001534 | 0.001404 |
| test_to_chars_3.test | RUN | 0.179180 | 0.581392 | 0.663496 | 0.001629 | 0.001659 | 0.001487 |
| test_from_chars.test | RUN | 0.194998 | 0.830643 | 0.752540 | 0.001610 | 0.001545 | 0.001461 |
| test_from_chars_no_simd.test | RUN | 0.168256 | 0.663536 | 0.621511 | 0.001540 | 0.001544 | 0.001536 |
| test_from_chars_2.test | RUN | 0.187212 | 0.788725 | 0.749291 | 0.001502 | 0.001576 | 0.001672 |
| test_from_chars_2_no_simd.test | RUN | 0.159323 | 0.598090 | 0.610392 | 0.001539 | 0.001760 | 0.001608 |
| test_uuid_from_string.test | RUN | 0.225914 | 0.859285 | 0.858112 | 0.001703 | 0.001734 | 0.001354 |
| test_uuid_from_string_2.test | RUN | 0.204898 | 0.780118 | 0.750917 | 0.001785 | 0.001871 | 0.001643 |
| test_uuid_from_string_3.test | RUN | 0.209346 | 0.787895 | 0.779422 | 0.001714 | 0.001856 | 0.001670 |
| test_uuid_clock.test | RUN | 0.136061 | 0.327304 | 0.472466 | 0.001582 | 0.001804 | 0.001474 |
| test_nil_generator.test | RUN | 0.152217 | 0.392537 | 0.540980 | 0.001780 | 0.001657 | 0.001667 |
| test_string_generator.test | RUN | 0.193152 | 0.624961 | 0.758727 | 0.001819 | 0.001954 | 0.001759 |
| test_string_generator_2.test | RUN | 0.212651 | 0.892431 | 0.860162 | 0.001597 | 0.001651 | 0.001640 |
| test_random_generator.test | RUN | 0.325591 | 1.706542 | 1.235895 | 0.002442 | 0.002607 | 0.002489 |
| test_random_generator_2.test | RUN | 0.238045 | 0.676743 | 0.870767 | 0.001540 | 0.001748 | 0.001514 |
| test_name_generator.test | RUN | 0.217865 | 2.192813 | 0.870030 | 0.001515 | 0.001784 | 0.001644 |
| test_namespaces.test | RUN | 0.166076 | 0.489804 | 0.618472 | 0.001611 | 0.001763 | 0.001617 |
| test_name_generator_md5.test | RUN | 0.214173 | 1.042132 | 0.851641 | 0.001600 | 0.001872 | 0.001717 |
| test_name_generator_sha1.test | RUN | 0.207099 | 3.215389 | 0.875664 | 0.001740 | 0.001808 | 0.001641 |
| test_time_generator.test | RUN | 0.226642 | 0.653682 | 0.858108 | 0.001576 | 0.001854 | 0.001385 |
| test_time_generator_v1.test | RUN | 0.257947 | 0.730337 | 0.912151 | 0.001989 | 0.002232 | 0.002278 |
| test_time_generator_v1_2.test | RUN | 0.247396 | 0.704010 | 0.919011 | 0.002048 | 0.002145 | 0.002036 |
| test_time_generator_v1_3.test | RUN | 0.278795 | 0.718158 | 0.969957 | 0.004926 | 0.004469 | 0.003886 |
| test_time_generator_v6.test | RUN | 0.262366 | 0.723063 | 0.921118 | 0.001804 | 0.002263 | 0.002031 |
| test_time_generator_v6_2.test | RUN | 0.255235 | 0.697471 | 0.895875 | 0.001866 | 0.002128 | 0.001949 |
| test_time_generator_v6_3.test | RUN | 0.280761 | 0.719384 | 0.985909 | 0.005130 | 0.004236 | 0.004213 |
| test_time_generator_v7.test | RUN | 0.247744 | 0.721967 | 0.889757 | 0.001753 | 0.002110 | 0.001938 |
| test_time_generator_v7_2.test | RUN | 0.225135 | 0.638408 | 0.838471 | 0.001750 | 0.001881 | 0.001672 |
| test_time_generator_v7_3.test | RUN | 0.236240 | 0.813668 | 0.849746 | 0.002337 | 0.002537 | 0.002361 |
| test_serialization.test | RUN | 0.426661 | 1.223381 | 1.496561 | 0.001954 | 0.001681 | 0.001735 |
| test_tagging.test | RUN | 0.236156 | 0.772654 | 0.873676 | 0.001742 | 0.001726 | 0.001602 |
| test_uuid_class.test | RUN | 0.244775 | 0.681098 | 0.873263 | 0.001519 | 0.001572 | 0.001332 |
| test_uuid_in_map.test | RUN | 0.272761 | 0.793555 | 0.993837 | 0.001618 | 0.001734 | 0.001732 |
| test_hash.test | RUN | 0.276209 | 0.723814 | 0.913740 | 0.001667 | 0.001872 | 0.001740 |
| test_hash_value.test | RUN | 0.192538 | 0.485540 | 0.639546 | 0.004986 | 0.004841 | 0.004768 |
| test_std_unordered.test | RUN | 0.247706 | 0.813360 | 0.946076 | 0.001908 | 0.001872 | 0.001760 |
| test_boost_unordered.test | RUN | 0.363748 | 1.033651 | 1.176604 | 0.001771 | 0.001651 | 0.001735 |
| test_detail_md5.test | RUN | 0.168940 | 0.496395 | 0.632116 | 0.001543 | 0.001796 | 0.001651 |
| test_detail_sha1.test | RUN | 0.159382 | 0.637999 | 0.617785 | 0.010710 | 0.009131 | 0.007816 |
| test_detail_endian.test | RUN | 0.125039 | 0.366251 | 0.441955 | 0.001542 | 0.001623 | 0.001697 |
| test_detail_chacha20.test | RUN | 0.138115 | 0.456583 | 0.453213 | 0.001536 | 0.001514 | 0.001314 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.116895 | 0.249540 | 0.369917 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.121849 | 0.263438 | 0.370555 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.206645 | 0.510477 | 0.688193 | 0.001702 | 0.001846 | 0.001655 |
| test_bench_random.test | RUN | 0.228698 | 0.668948 | 0.860461 | 0.005790 | 0.005604 | 0.005613 |
| test_entropy_error.test | RUN | 0.116940 | 0.314354 | 0.402951 | 0.001621 | 0.001491 | 0.001378 |
| test_detail_random_provider.test | RUN | 0.218321 | 0.521663 | 0.775916 | 0.001503 | 0.001658 | 0.001443 |
| test_constants.test | RUN | 0.172570 | 0.479831 | 0.626782 | 0.001484 | 0.001888 | 0.001294 |
| test_uuid_cx.test | COMPILE | 0.097528 | 0.222173 | 0.327866 | — | — | — |
| test_uuid_cx2.test | RUN | 0.180479 | 0.551130 | 0.682754 | 0.001674 | 0.001792 | 0.001668 |
| test_uuid_cx3.test | RUN | 0.164926 | 0.424721 | 0.588859 | 0.001479 | 0.001398 | 0.001584 |
| test_uuid_cx3_no_simd.test | RUN | 0.149540 | 0.402181 | 0.533683 | 0.001264 | 0.001738 | 0.001460 |
| test_hash_value_cx.test | RUN | 0.153784 | 0.383484 | 0.553258 | 0.001474 | 0.001790 | 0.001533 |
| test_string_generator_cx.test | RUN | 0.170869 | 0.478650 | 0.599559 | 0.001459 | 0.001574 | 0.001656 |
| test_string_generator_cx2.test | RUN | 0.223669 | 0.578098 | 0.686518 | 0.001568 | 0.001816 | 0.001633 |
| test_constants_cx.test | RUN | 0.146757 | 0.343797 | 0.512641 | 0.001702 | 0.001449 | 0.001598 |
| test_from_chars_cx.test | RUN | 0.190496 | 0.630062 | 0.658809 | 0.001510 | 0.001814 | 0.001520 |
| test_from_chars_cx2.test | RUN | 0.195605 | 0.786034 | 0.705555 | 0.001786 | 0.001396 | 0.001678 |
| test_to_chars_cx.test | RUN | 0.198012 | 0.725356 | 0.777358 | 0.001392 | 0.001783 | 0.001356 |
| test_uuid_from_string_cx.test | RUN | 0.205496 | 0.725931 | 0.727882 | 0.001415 | 0.001283 | 0.001213 |
| quick.test | RUN | 0.229021 | 0.587489 | 0.643984 | 0.001348 | 0.001269 | 0.001283 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.001× | 1.004×, 0.998× | 1.019× |
| clang | 0.984× | 0.981×, 0.988× | 1.004× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52804612523).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.001119s | 0.001089s | 0.001087s | byte equality observed |
| test_alignment.test | 10 | 0.001109s | 0.001090s | 0.001099s | byte equality observed |
| test_alignment_2.test | 10 | 0.001111s | 0.001087s | 0.001097s | byte equality observed |
| test_attribute_packed.test | 10 | 0.001075s | 0.001114s | 0.001104s | byte equality observed |
| test_bench_random.test | 4 | 0.005069s | 0.005068s | 0.005071s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.001197s | 0.001147s | 0.001162s | byte equality observed |
| test_comparison.test | 10 | 0.001128s | 0.001162s | 0.001142s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.001133s | 0.001148s | 0.001132s | byte equality observed |
| test_constants.test | 10 | 0.001099s | 0.001109s | 0.001094s | byte equality observed |
| test_constants_cx.test | 10 | 0.001082s | 0.001090s | 0.001084s | byte equality observed |
| test_data.test | 10 | 0.001107s | 0.001107s | 0.001123s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.001114s | 0.001105s | 0.001104s | byte equality observed |
| test_detail_endian.test | 10 | 0.001113s | 0.001114s | 0.001102s | byte equality observed |
| test_detail_md5.test | 10 | 0.001121s | 0.001126s | 0.001138s | byte equality observed |
| test_detail_random_provider.test | 10 | 0.001105s | 0.001096s | 0.001129s | byte equality observed |
| test_detail_sha1.test | 3 | 0.009278s | 0.008318s | 0.007437s | byte equality observed |
| test_entropy_error.test | 10 | 0.001103s | 0.001103s | 0.001111s | byte equality observed |
| test_from_chars.test | 10 | 0.001087s | 0.001087s | 0.001099s | byte equality observed |
| test_from_chars_2.test | 10 | 0.001094s | 0.001113s | 0.001141s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.001116s | 0.001123s | 0.001108s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.001109s | 0.001091s | 0.001114s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.001112s | 0.001097s | 0.001127s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.001114s | 0.001109s | 0.001108s | byte equality observed |
| test_hash.test | 10 | 0.001102s | 0.001127s | 0.001134s | byte equality observed |
| test_hash_value.test | 6 | 0.004124s | 0.004057s | 0.004035s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.001083s | 0.001089s | 0.001109s | byte equality observed |
| test_include1.test | 10 | 0.000498s | 0.000491s | 0.001098s | byte equality observed |
| test_io.test | 10 | 0.001154s | 0.001175s | 0.001169s | byte equality observed |
| test_io_2.test | 10 | 0.001212s | 0.001221s | 0.001247s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.001234s | 0.001270s | 0.001249s | byte equality observed |
| test_io_no_simd.test | 10 | 0.001183s | 0.001178s | 0.001181s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.001088s | 0.001119s | 0.001120s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.001152s | 0.001148s | 0.001149s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.001145s | 0.001140s | 0.001120s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.001134s | 0.001149s | 0.001143s | byte equality observed |
| test_namespaces.test | 10 | 0.001114s | 0.001108s | 0.001107s | byte equality observed |
| test_nil_generator.test | 10 | 0.001130s | 0.001130s | 0.001086s | byte equality observed |
| test_pragma_pack.test | 10 | 0.001108s | 0.001089s | 0.001119s | byte equality observed |
| test_random_generator.test | 10 | 0.001958s | 0.001937s | 0.001928s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.001140s | 0.001096s | 0.001113s | byte equality observed |
| test_serialization.test | 10 | 0.001231s | 0.001222s | 0.001221s | byte equality observed |
| test_std_unordered.test | 10 | 0.001199s | 0.001193s | 0.001189s | byte equality observed |
| test_string_generator.test | 10 | 0.001229s | 0.001211s | 0.001207s | byte equality observed |
| test_string_generator_2.test | 10 | 0.001130s | 0.001144s | 0.001105s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.001143s | 0.001120s | 0.001109s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.001122s | 0.001112s | 0.001114s | byte equality observed |
| test_tagging.test | 10 | 0.001122s | 0.001124s | 0.001125s | byte equality observed |
| test_time_generator.test | 10 | 0.001145s | 0.001122s | 0.001123s | byte equality observed |
| test_time_generator_v1.test | 10 | 0.001570s | 0.001635s | 0.001659s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.001368s | 0.001409s | 0.001412s | byte equality observed |
| test_time_generator_v1_3.test | 6 | 0.003584s | 0.003556s | 0.003636s | byte equality observed |
| test_time_generator_v6.test | 10 | 0.001567s | 0.001654s | 0.001682s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.001372s | 0.001423s | 0.001450s | byte equality observed |
| test_time_generator_v6_3.test | 5 | 0.003566s | 0.003482s | 0.003692s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.001372s | 0.001402s | 0.001413s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.001191s | 0.001186s | 0.001139s | byte equality observed |
| test_time_generator_v7_3.test | 10 | 0.001777s | 0.001768s | 0.001763s | byte equality observed |
| test_to_chars.test | 10 | 0.001190s | 0.001197s | 0.001164s | byte equality observed |
| test_to_chars_2.test | 10 | 0.001146s | 0.001127s | 0.001143s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.001149s | 0.001139s | 0.001128s | byte equality observed |
| test_to_chars_3.test | 10 | 0.001131s | 0.001126s | 0.001107s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.001129s | 0.001131s | 0.001097s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.001186s | 0.001165s | 0.001194s | byte equality observed |
| test_uuid.test | 10 | 0.001096s | 0.001116s | 0.001108s | byte equality observed |
| test_uuid_2.test | 10 | 0.001109s | 0.001125s | 0.001129s | byte equality observed |
| test_uuid_3.test | 10 | 0.001118s | 0.001122s | 0.001100s | byte equality observed |
| test_uuid_class.test | 10 | 0.001114s | 0.001141s | 0.001129s | byte equality observed |
| test_uuid_clock.test | 10 | 0.001118s | 0.001123s | 0.001104s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.001101s | 0.001124s | 0.001128s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.001069s | 0.001125s | 0.001103s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.001091s | 0.001107s | 0.001103s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.001127s | 0.001106s | 0.001112s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.001416s | 0.001370s | 0.001416s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.001206s | 0.001195s | 0.001216s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.001117s | 0.001129s | 0.001092s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.001126s | 0.001131s | 0.001131s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.001108s | 0.001109s | 0.001109s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52804612523).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
