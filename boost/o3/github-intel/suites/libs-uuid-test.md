# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.473273 | 1.095950 | 1.488433 | 0.000727 | 0.000696 | 0.001575 |
| test_uuid.test | RUN | 0.303499 | 0.903668 | 1.070809 | 0.001566 | 0.001679 | 0.001679 |
| test_uuid_no_simd.test | RUN | 0.289602 | 0.894001 | 0.956408 | 0.001597 | 0.001564 | 0.001548 |
| test_uuid_2.test | RUN | 0.202620 | 0.649497 | 0.715562 | 0.001398 | 0.001694 | 0.001596 |
| test_uuid_3.test | RUN | 0.170748 | 0.454390 | 0.573263 | 0.001667 | 0.001717 | 0.001543 |
| test_alignment.test | RUN | 0.171947 | 0.416085 | 0.502731 | 0.001609 | 0.001706 | 0.001579 |
| test_alignment_2.test | RUN | 0.160488 | 0.399576 | 0.514751 | 0.001472 | 0.001468 | 0.001416 |
| test_attribute_packed.test | RUN | 0.167074 | 0.411272 | 0.494447 | 0.001630 | 0.001654 | 0.001560 |
| test_pragma_pack.test | RUN | 0.164491 | 0.411052 | 0.515829 | 0.001613 | 0.001745 | 0.001502 |
| test_data.test | RUN | 0.191019 | 0.763455 | 0.730720 | 0.001554 | 0.001552 | 0.001522 |
| test_comparison.test | RUN | 0.262292 | 0.879302 | 1.019285 | 0.001704 | 0.001716 | 0.001390 |
| test_comparison_no_simd.test | RUN | 0.261175 | 1.022449 | 0.878055 | 0.001664 | 0.001638 | 0.001409 |
| test_io.test | RUN | 0.366324 | 1.711119 | 1.541172 | 0.001527 | 0.001682 | 0.001680 |
| test_io_no_simd.test | RUN | 0.363255 | 1.675638 | 1.438096 | 0.001718 | 0.001661 | 0.001678 |
| test_io_2.test | RUN | 0.285707 | 1.737692 | 1.049200 | 0.001750 | 0.001782 | 0.001682 |
| test_io_2_no_simd.test | RUN | 0.263619 | 1.661923 | 0.962697 | 0.001785 | 0.001583 | 0.001782 |
| test_to_chars.test | RUN | 0.255092 | 1.094942 | 0.976187 | 0.001641 | 0.001704 | 0.001686 |
| test_to_chars_no_simd.test | RUN | 0.240968 | 1.112410 | 0.957830 | 0.001653 | 0.001609 | 0.001608 |
| test_to_chars_2.test | RUN | 0.310904 | 2.021830 | 1.171980 | 0.001574 | 0.001405 | 0.001463 |
| test_to_chars_2_no_simd.test | RUN | 0.322792 | 2.139445 | 1.069814 | 0.001480 | 0.001538 | 0.001385 |
| test_to_chars_3.test | RUN | 0.200946 | 0.701432 | 0.721537 | 0.001752 | 0.001480 | 0.001501 |
| test_from_chars.test | RUN | 0.221455 | 1.021130 | 0.794868 | 0.001520 | 0.001425 | 0.001607 |
| test_from_chars_no_simd.test | RUN | 0.187251 | 0.811985 | 0.673947 | 0.001456 | 0.001457 | 0.001495 |
| test_from_chars_2.test | RUN | 0.220207 | 0.955668 | 0.784034 | 0.001542 | 0.001506 | 0.001504 |
| test_from_chars_2_no_simd.test | RUN | 0.190188 | 0.734122 | 0.649140 | 0.001833 | 0.001425 | 0.001533 |
| test_uuid_from_string.test | RUN | 0.263939 | 1.049064 | 0.959051 | 0.001477 | 0.001534 | 0.001525 |
| test_uuid_from_string_2.test | RUN | 0.235488 | 0.963552 | 0.825110 | 0.001790 | 0.001730 | 0.002054 |
| test_uuid_from_string_3.test | RUN | 0.239747 | 0.958643 | 0.864100 | 0.001785 | 0.001685 | 0.001758 |
| test_uuid_clock.test | RUN | 0.149145 | 0.385476 | 0.495659 | 0.001514 | 0.001647 | 0.001731 |
| test_nil_generator.test | RUN | 0.171181 | 0.455153 | 0.578604 | 0.001676 | 0.001464 | 0.001648 |
| test_string_generator.test | RUN | 0.220023 | 0.752463 | 0.802544 | 0.001665 | 0.001769 | 0.001567 |
| test_string_generator_2.test | RUN | 0.238195 | 1.076173 | 0.889090 | 0.001592 | 0.001470 | 0.001592 |
| test_random_generator.test | RUN | 0.361860 | 2.083163 | 1.361503 | 0.003681 | 0.003921 | 0.003738 |
| test_random_generator_2.test | RUN | 0.269760 | 0.797090 | 0.898334 | 0.001644 | 0.001518 | 0.001580 |
| test_name_generator.test | RUN | 0.257795 | 2.717779 | 0.998652 | 0.001469 | 0.001456 | 0.001413 |
| test_namespaces.test | RUN | 0.200881 | 0.570656 | 0.648735 | 0.001413 | 0.001652 | 0.001494 |
| test_name_generator_md5.test | RUN | 0.250053 | 1.299826 | 0.958407 | 0.001615 | 0.001596 | 0.001673 |
| test_name_generator_sha1.test | RUN | 0.237639 | 4.063474 | 0.941313 | 0.001610 | 0.001728 | 0.001524 |
| test_time_generator.test | RUN | 0.259832 | 0.809216 | 0.892875 | 0.001656 | 0.001631 | 0.001655 |
| test_time_generator_v1.test | RUN | 0.288928 | 0.868416 | 0.976920 | 0.002047 | 0.001998 | 0.002113 |
| test_time_generator_v1_2.test | RUN | 0.275882 | 0.831514 | 0.932362 | 0.001970 | 0.001917 | 0.002030 |
| test_time_generator_v1_3.test | RUN | 0.310008 | 0.860862 | 1.036203 | 0.004664 | 0.004895 | 0.005686 |
| test_time_generator_v6.test | RUN | 0.283778 | 0.869576 | 0.998761 | 0.002414 | 0.002142 | 0.002050 |
| test_time_generator_v6_2.test | RUN | 0.278496 | 0.833339 | 0.945387 | 0.001796 | 0.001859 | 0.001742 |
| test_time_generator_v6_3.test | RUN | 0.314296 | 0.865496 | 1.045169 | 0.004918 | 0.005231 | 0.006132 |
| test_time_generator_v7.test | RUN | 0.274742 | 0.880433 | 0.951946 | 0.001922 | 0.001792 | 0.001922 |
| test_time_generator_v7_2.test | RUN | 0.257416 | 0.768448 | 0.876347 | 0.001711 | 0.001718 | 0.001560 |
| test_time_generator_v7_3.test | RUN | 0.255887 | 0.990337 | 0.896534 | 0.002793 | 0.002728 | 0.002617 |
| test_serialization.test | RUN | 0.445278 | 1.492309 | 1.642352 | 0.001857 | 0.001742 | 0.001702 |
| test_tagging.test | RUN | 0.267638 | 0.938215 | 0.904185 | 0.001778 | 0.001558 | 0.001587 |
| test_uuid_class.test | RUN | 0.276194 | 0.833465 | 0.965325 | 0.001458 | 0.001574 | 0.001544 |
| test_uuid_in_map.test | RUN | 0.304324 | 0.946516 | 1.054203 | 0.001537 | 0.001461 | 0.001575 |
| test_hash.test | RUN | 0.299178 | 0.859674 | 0.946038 | 0.001622 | 0.001581 | 0.001557 |
| test_hash_value.test | RUN | 0.214024 | 0.597352 | 0.694365 | 0.005526 | 0.005385 | 0.005412 |
| test_std_unordered.test | RUN | 0.281682 | 0.973240 | 0.968041 | 0.001710 | 0.001654 | 0.001672 |
| test_boost_unordered.test | RUN | 0.399126 | 1.243267 | 1.256384 | 0.001727 | 0.001558 | 0.001523 |
| test_detail_md5.test | RUN | 0.186535 | 0.602448 | 0.679754 | 0.001620 | 0.001650 | 0.001562 |
| test_detail_sha1.test | RUN | 0.178140 | 0.779816 | 0.623647 | 0.011377 | 0.010430 | 0.009655 |
| test_detail_endian.test | RUN | 0.138963 | 0.437629 | 0.471061 | 0.001549 | 0.001650 | 0.001809 |
| test_detail_chacha20.test | RUN | 0.148285 | 0.549612 | 0.479838 | 0.001532 | 0.001502 | 0.001564 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.129946 | 0.306827 | 0.396850 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.132915 | 0.306503 | 0.385541 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.231528 | 0.604150 | 0.689775 | 0.001609 | 0.001579 | 0.001502 |
| test_bench_random.test | RUN | 0.262530 | 0.800707 | 0.909359 | 0.012505 | 0.012670 | 0.012519 |
| test_entropy_error.test | RUN | 0.131357 | 0.357171 | 0.429564 | 0.001579 | 0.001672 | 0.001494 |
| test_detail_random_provider.test | RUN | 0.245729 | 0.626967 | 0.802274 | 0.001660 | 0.001606 | 0.001515 |
| test_constants.test | RUN | 0.197007 | 0.587120 | 0.634835 | 0.001584 | 0.001741 | 0.001550 |
| test_uuid_cx.test | COMPILE | 0.104631 | 0.257602 | 0.321886 | — | — | — |
| test_uuid_cx2.test | RUN | 0.203071 | 0.657618 | 0.705172 | 0.001556 | 0.001536 | 0.001696 |
| test_uuid_cx3.test | RUN | 0.181735 | 0.515926 | 0.644618 | 0.001482 | 0.001443 | 0.001554 |
| test_uuid_cx3_no_simd.test | RUN | 0.169977 | 0.490255 | 0.560099 | 0.001568 | 0.001556 | 0.001497 |
| test_hash_value_cx.test | RUN | 0.172221 | 0.448444 | 0.573486 | 0.001578 | 0.001618 | 0.001430 |
| test_string_generator_cx.test | RUN | 0.191489 | 0.575552 | 0.656094 | 0.001753 | 0.001575 | 0.001564 |
| test_string_generator_cx2.test | RUN | 0.262610 | 0.715921 | 0.756709 | 0.001614 | 0.001519 | 0.001147 |
| test_constants_cx.test | RUN | 0.162982 | 0.395369 | 0.524566 | 0.001421 | 0.001562 | 0.001614 |
| test_from_chars_cx.test | RUN | 0.225866 | 0.766906 | 0.706922 | 0.001670 | 0.001610 | 0.001414 |
| test_from_chars_cx2.test | RUN | 0.230339 | 0.953793 | 0.805298 | 0.001656 | 0.001773 | 0.001488 |
| test_to_chars_cx.test | RUN | 0.226218 | 0.871538 | 0.847177 | 0.001563 | 0.001651 | 0.001138 |
| test_uuid_from_string_cx.test | RUN | 0.243625 | 0.887574 | 0.820263 | 0.001109 | 0.001237 | 0.001081 |
| quick.test | RUN | 0.227481 | 0.669952 | 0.806253 | 0.001123 | 0.001133 | 0.000953 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.990× | 0.988×, 0.993× | 1.006× |
| clang | 0.997× | 1.003×, 0.990× | 1.011× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52452491253).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.001146s | 0.001149s | 0.001158s | byte equality observed |
| test_alignment.test | 10 | 0.001152s | 0.001132s | 0.001169s | byte equality observed |
| test_alignment_2.test | 10 | 0.001151s | 0.001144s | 0.001143s | byte equality observed |
| test_attribute_packed.test | 10 | 0.001146s | 0.001132s | 0.001135s | byte equality observed |
| test_bench_random.test | 2 | 0.012278s | 0.012251s | 0.012199s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.001196s | 0.001178s | 0.001201s | byte equality observed |
| test_comparison.test | 10 | 0.001185s | 0.001160s | 0.001169s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.001211s | 0.001186s | 0.001169s | byte equality observed |
| test_constants.test | 10 | 0.001191s | 0.001187s | 0.001174s | byte equality observed |
| test_constants_cx.test | 10 | 0.001143s | 0.001156s | 0.001126s | byte equality observed |
| test_data.test | 10 | 0.001184s | 0.001201s | 0.001185s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.001153s | 0.001162s | 0.001166s | byte equality observed |
| test_detail_endian.test | 10 | 0.001163s | 0.001194s | 0.001185s | byte equality observed |
| test_detail_md5.test | 10 | 0.001201s | 0.001180s | 0.001177s | byte equality observed |
| test_detail_random_provider.test | 10 | 0.001207s | 0.001192s | 0.001238s | byte equality observed |
| test_detail_sha1.test | 3 | 0.009531s | 0.009601s | 0.008677s | byte equality observed |
| test_entropy_error.test | 10 | 0.001170s | 0.001164s | 0.001172s | byte equality observed |
| test_from_chars.test | 10 | 0.001174s | 0.001148s | 0.001203s | byte equality observed |
| test_from_chars_2.test | 10 | 0.001199s | 0.001158s | 0.001172s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.001177s | 0.001168s | 0.001164s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.001154s | 0.001153s | 0.001174s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.001159s | 0.001171s | 0.001139s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.001196s | 0.001178s | 0.001163s | byte equality observed |
| test_hash.test | 10 | 0.001176s | 0.001171s | 0.001163s | byte equality observed |
| test_hash_value.test | 5 | 0.004952s | 0.004784s | 0.004812s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.001144s | 0.001174s | 0.001165s | byte equality observed |
| test_include1.test | 10 | 0.000514s | 0.000526s | 0.001166s | byte equality observed |
| test_io.test | 10 | 0.001257s | 0.001268s | 0.001244s | byte equality observed |
| test_io_2.test | 10 | 0.001329s | 0.001333s | 0.001310s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.001328s | 0.001332s | 0.001331s | byte equality observed |
| test_io_no_simd.test | 10 | 0.001241s | 0.001266s | 0.001232s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.001188s | 0.001182s | 0.001174s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.001206s | 0.001210s | 0.001213s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.001200s | 0.001206s | 0.001199s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.001230s | 0.001236s | 0.001203s | byte equality observed |
| test_namespaces.test | 10 | 0.001182s | 0.001149s | 0.001185s | byte equality observed |
| test_nil_generator.test | 10 | 0.001149s | 0.001127s | 0.001146s | byte equality observed |
| test_pragma_pack.test | 10 | 0.001174s | 0.001147s | 0.001147s | byte equality observed |
| test_random_generator.test | 6 | 0.003375s | 0.003340s | 0.003354s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.001183s | 0.001153s | 0.001135s | byte equality observed |
| test_serialization.test | 10 | 0.001303s | 0.001277s | 0.001269s | byte equality observed |
| test_std_unordered.test | 10 | 0.001253s | 0.001248s | 0.001258s | byte equality observed |
| test_string_generator.test | 10 | 0.001298s | 0.001271s | 0.001285s | byte equality observed |
| test_string_generator_2.test | 10 | 0.001183s | 0.001210s | 0.001194s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.001179s | 0.001181s | 0.001170s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.001174s | 0.001183s | 0.001192s | byte equality observed |
| test_tagging.test | 10 | 0.001201s | 0.001198s | 0.001181s | byte equality observed |
| test_time_generator.test | 10 | 0.001218s | 0.001216s | 0.001200s | byte equality observed |
| test_time_generator_v1.test | 10 | 0.001704s | 0.001740s | 0.001807s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.001486s | 0.001503s | 0.001544s | byte equality observed |
| test_time_generator_v1_3.test | 3 | 0.004688s | 0.004292s | 0.004403s | byte equality observed |
| test_time_generator_v6.test | 7 | 0.001687s | 0.001785s | 0.001810s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.001473s | 0.001515s | 0.001510s | byte equality observed |
| test_time_generator_v6_3.test | 4 | 0.004498s | 0.004288s | 0.004998s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.001481s | 0.001527s | 0.001511s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.001259s | 0.001244s | 0.001226s | byte equality observed |
| test_time_generator_v7_3.test | 9 | 0.002274s | 0.002297s | 0.002270s | byte equality observed |
| test_to_chars.test | 10 | 0.001251s | 0.001224s | 0.001213s | byte equality observed |
| test_to_chars_2.test | 10 | 0.001191s | 0.001196s | 0.001177s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.001205s | 0.001189s | 0.001179s | byte equality observed |
| test_to_chars_3.test | 10 | 0.001178s | 0.001187s | 0.001194s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.001192s | 0.001182s | 0.001182s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.001248s | 0.001256s | 0.001227s | byte equality observed |
| test_uuid.test | 10 | 0.001175s | 0.001180s | 0.001186s | byte equality observed |
| test_uuid_2.test | 10 | 0.001186s | 0.001164s | 0.001163s | byte equality observed |
| test_uuid_3.test | 10 | 0.001151s | 0.001169s | 0.001173s | byte equality observed |
| test_uuid_class.test | 10 | 0.001197s | 0.001175s | 0.001184s | byte equality observed |
| test_uuid_clock.test | 10 | 0.001164s | 0.001173s | 0.001172s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.001189s | 0.001161s | 0.001168s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.001169s | 0.001130s | 0.001171s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.001155s | 0.001157s | 0.001170s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.001188s | 0.001176s | 0.001189s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.001464s | 0.001484s | 0.001517s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.001275s | 0.001278s | 0.001255s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.001159s | 0.001180s | 0.001175s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.001186s | 0.001166s | 0.001169s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.001167s | 0.001172s | 0.001180s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52452491253).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
