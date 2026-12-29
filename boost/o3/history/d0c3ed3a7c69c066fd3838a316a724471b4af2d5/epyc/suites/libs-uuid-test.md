# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.343154 | 0.721883 | 1.071218 | 0.001802 | 0.000734 | 0.001657 |
| test_uuid.test | RUN | 0.240135 | 0.587756 | 0.766559 | 0.001794 | 0.001600 | 0.001808 |
| test_uuid_no_simd.test | RUN | 0.264003 | 0.568294 | 0.708212 | 0.001734 | 0.001655 | 0.001717 |
| test_uuid_2.test | RUN | 0.152811 | 0.441495 | 0.474003 | 0.001656 | 0.001458 | 0.001532 |
| test_uuid_3.test | RUN | 0.129576 | 0.296372 | 0.404855 | 0.001834 | 0.001604 | 0.001325 |
| test_alignment.test | RUN | 0.127598 | 0.271940 | 0.355163 | 0.001716 | 0.001396 | 0.001713 |
| test_alignment_2.test | RUN | 0.121020 | 0.261255 | 0.346062 | 0.001529 | 0.001450 | 0.001786 |
| test_attribute_packed.test | RUN | 0.126352 | 0.273126 | 0.360866 | 0.001832 | 0.001640 | 0.001509 |
| test_pragma_pack.test | RUN | 0.123501 | 0.264314 | 0.362594 | 0.001678 | 0.001637 | 0.001772 |
| test_data.test | RUN | 0.144202 | 0.477810 | 0.510706 | 0.001624 | 0.001524 | 0.001832 |
| test_comparison.test | RUN | 0.211172 | 0.567596 | 0.716088 | 0.001957 | 0.001728 | 0.001768 |
| test_comparison_no_simd.test | RUN | 0.209190 | 0.637166 | 0.646515 | 0.001615 | 0.001570 | 0.001782 |
| test_io.test | RUN | 0.262597 | 1.103672 | 1.063133 | 0.001872 | 0.001689 | 0.001890 |
| test_io_no_simd.test | RUN | 0.260960 | 1.077357 | 1.048830 | 0.001582 | 0.001764 | 0.001782 |
| test_io_2.test | RUN | 0.204586 | 1.107039 | 0.771128 | 0.001921 | 0.001222 | 0.001462 |
| test_io_2_no_simd.test | RUN | 0.179765 | 1.050601 | 0.686713 | 0.001340 | 0.001607 | 0.001799 |
| test_to_chars.test | RUN | 0.187852 | 0.697480 | 0.720880 | 0.001964 | 0.001729 | 0.001884 |
| test_to_chars_no_simd.test | RUN | 0.187786 | 0.709688 | 0.700336 | 0.002018 | 0.001338 | 0.001858 |
| test_to_chars_2.test | RUN | 0.231484 | 1.300444 | 0.853993 | 0.001734 | 0.001650 | 0.001756 |
| test_to_chars_2_no_simd.test | RUN | 0.225313 | 1.354786 | 0.777798 | 0.001714 | 0.001543 | 0.001466 |
| test_to_chars_3.test | RUN | 0.164492 | 0.468248 | 0.527775 | 0.001891 | 0.001540 | 0.001728 |
| test_from_chars.test | RUN | 0.183187 | 0.658782 | 0.575207 | 0.001738 | 0.001661 | 0.001800 |
| test_from_chars_no_simd.test | RUN | 0.158654 | 0.522595 | 0.488798 | 0.001589 | 0.001416 | 0.001613 |
| test_from_chars_2.test | RUN | 0.175133 | 0.616330 | 0.557608 | 0.001464 | 0.001596 | 0.001556 |
| test_from_chars_2_no_simd.test | RUN | 0.145158 | 0.470839 | 0.468734 | 0.001948 | 0.001569 | 0.001427 |
| test_uuid_from_string.test | RUN | 0.193826 | 0.688039 | 0.700750 | 0.001541 | 0.001581 | 0.001408 |
| test_uuid_from_string_2.test | RUN | 0.176496 | 0.625181 | 0.582984 | 0.001844 | 0.001882 | 0.001800 |
| test_uuid_from_string_3.test | RUN | 0.180603 | 0.634622 | 0.608600 | 0.001532 | 0.001666 | 0.001490 |
| test_uuid_clock.test | RUN | 0.122693 | 0.252272 | 0.368251 | 0.001440 | 0.001729 | 0.001630 |
| test_nil_generator.test | RUN | 0.135965 | 0.322541 | 0.410017 | 0.001740 | 0.001638 | 0.001704 |
| test_string_generator.test | RUN | 0.167051 | 0.505958 | 0.557281 | 0.001863 | 0.001788 | 0.001740 |
| test_string_generator_2.test | RUN | 0.181803 | 0.715229 | 0.643383 | 0.001508 | 0.001664 | 0.001733 |
| test_random_generator.test | RUN | 0.294619 | 1.337432 | 0.951418 | 0.054608 | 0.059022 | 0.059455 |
| test_random_generator_2.test | RUN | 0.199901 | 0.521730 | 0.649072 | 0.001538 | 0.001670 | 0.001794 |
| test_name_generator.test | RUN | 0.183539 | 1.703262 | 0.673351 | 0.001462 | 0.001681 | 0.001832 |
| test_namespaces.test | RUN | 0.146955 | 0.385013 | 0.464676 | 0.001474 | 0.001700 | 0.001717 |
| test_name_generator_md5.test | RUN | 0.187362 | 0.826904 | 0.676951 | 0.001594 | 0.001671 | 0.001831 |
| test_name_generator_sha1.test | RUN | 0.178627 | 2.447999 | 0.682041 | 0.001808 | 0.001712 | 0.001541 |
| test_time_generator.test | RUN | 0.192689 | 0.520658 | 0.603727 | 0.001462 | 0.001765 | 0.001828 |
| test_time_generator_v1.test | RUN | 0.218089 | 0.561524 | 0.707691 | 0.002020 | 0.002098 | 0.002348 |
| test_time_generator_v1_2.test | RUN | 0.207387 | 0.541022 | 0.661339 | 0.002048 | 0.001916 | 0.001980 |
| test_time_generator_v1_3.test | RUN | 0.227155 | 0.569630 | 0.722951 | 0.003628 | 0.004326 | 0.003447 |
| test_time_generator_v6.test | RUN | 0.211293 | 0.583553 | 0.693521 | 0.001863 | 0.002145 | 0.002070 |
| test_time_generator_v6_2.test | RUN | 0.210394 | 0.539348 | 0.668248 | 0.001905 | 0.001881 | 0.002124 |
| test_time_generator_v6_3.test | RUN | 0.244625 | 0.569590 | 0.737403 | 0.004038 | 0.003806 | 0.003934 |
| test_time_generator_v7.test | RUN | 0.211068 | 0.579308 | 0.673529 | 0.002168 | 0.001835 | 0.001950 |
| test_time_generator_v7_2.test | RUN | 0.197008 | 0.508336 | 0.599117 | 0.001530 | 0.001778 | 0.001753 |
| test_time_generator_v7_3.test | RUN | 0.202342 | 0.655915 | 0.636322 | 0.029106 | 0.030390 | 0.028274 |
| test_serialization.test | RUN | 0.367798 | 1.016678 | 1.164759 | 0.002141 | 0.001501 | 0.001878 |
| test_tagging.test | RUN | 0.212660 | 0.612714 | 0.639794 | 0.001905 | 0.001618 | 0.001638 |
| test_uuid_class.test | RUN | 0.217878 | 0.552786 | 0.695926 | 0.001811 | 0.001551 | 0.001781 |
| test_uuid_in_map.test | RUN | 0.241826 | 0.670771 | 0.756419 | 0.001962 | 0.002068 | 0.001657 |
| test_hash.test | RUN | 0.241906 | 0.616356 | 0.654775 | 0.001900 | 0.001784 | 0.001727 |
| test_hash_value.test | RUN | 0.168011 | 0.439585 | 0.510843 | 0.004081 | 0.004194 | 0.004189 |
| test_std_unordered.test | RUN | 0.220075 | 0.667931 | 0.668083 | 0.001491 | 0.001784 | 0.001927 |
| test_boost_unordered.test | RUN | 0.298070 | 0.842940 | 0.866064 | 0.001839 | 0.001606 | 0.001816 |
| test_detail_md5.test | RUN | 0.140864 | 0.396691 | 0.488646 | 0.001884 | 0.001858 | 0.002696 |
| test_detail_sha1.test | RUN | 0.136389 | 0.517169 | 0.484896 | 0.007589 | 0.007495 | 0.007042 |
| test_detail_endian.test | RUN | 0.106988 | 0.294070 | 0.386980 | 0.001597 | 0.001593 | 0.001644 |
| test_detail_chacha20.test | RUN | 0.120403 | 0.371943 | 0.320673 | 0.001724 | 0.001365 | 0.001848 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.104474 | 0.210192 | 0.270670 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.099326 | 0.206617 | 0.278985 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.179989 | 0.420446 | 0.497194 | 0.001495 | 0.001799 | 0.001756 |
| test_bench_random.test | RUN | 0.190844 | 0.542396 | 0.687033 | 0.311320 | 0.306385 | 0.310953 |
| test_entropy_error.test | RUN | 0.095655 | 0.253551 | 0.338262 | 0.001620 | 0.001574 | 0.001676 |
| test_detail_random_provider.test | RUN | 0.181221 | 0.415609 | 0.587552 | 0.002971 | 0.002973 | 0.001506 |
| test_constants.test | RUN | 0.151210 | 0.391601 | 0.388458 | 0.001497 | 0.001404 | 0.001374 |
| test_uuid_cx.test | COMPILE | 0.079918 | 0.181746 | 0.220020 | — | — | — |
| test_uuid_cx2.test | RUN | 0.137283 | 0.440937 | 0.491374 | 0.001616 | 0.001416 | 0.001497 |
| test_uuid_cx3.test | RUN | 0.136133 | 0.341348 | 0.450585 | 0.001645 | 0.001587 | 0.001362 |
| test_uuid_cx3_no_simd.test | RUN | 0.125826 | 0.323722 | 0.404477 | 0.001349 | 0.001308 | 0.001694 |
| test_hash_value_cx.test | RUN | 0.133804 | 0.321668 | 0.396775 | 0.001790 | 0.001314 | 0.001505 |
| test_string_generator_cx.test | RUN | 0.142509 | 0.380922 | 0.471121 | 0.001688 | 0.001577 | 0.001500 |
| test_string_generator_cx2.test | RUN | 0.180591 | 0.458700 | 0.520703 | 0.001549 | 0.001568 | 0.001484 |
| test_constants_cx.test | RUN | 0.125802 | 0.258296 | 0.372163 | 0.001576 | 0.001560 | 0.001560 |
| test_from_chars_cx.test | RUN | 0.151776 | 0.501275 | 0.505198 | 0.001795 | 0.001549 | 0.001487 |
| test_from_chars_cx2.test | RUN | 0.161828 | 0.646267 | 0.558180 | 0.001551 | 0.001601 | 0.001544 |
| test_to_chars_cx.test | RUN | 0.163580 | 0.610583 | 0.595820 | 0.001414 | 0.001247 | 0.001554 |
| test_uuid_from_string_cx.test | RUN | 0.163593 | 0.616231 | 0.578407 | 0.001420 | 0.001081 | 0.001239 |
| quick.test | RUN | 0.194321 | 0.511706 | 0.569113 | 0.001345 | 0.001147 | 0.001216 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.049×† | 0.999×, 1.099× | 1.013× |
| clang | 0.995× | 1.003×, 0.987× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52429661755).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.000852s | 0.000855s | 0.000868s | byte equality observed |
| test_alignment.test | 10 | 0.000863s | 0.000863s | 0.000865s | byte equality observed |
| test_alignment_2.test | 10 | 0.000845s | 0.000863s | 0.000899s | byte equality observed |
| test_attribute_packed.test | 10 | 0.000830s | 0.000854s | 0.000834s | byte equality observed |
| test_bench_random.test | 1 | 0.323436s | 0.323585s | 0.323422s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.001425s | 0.001405s | 0.001392s | byte equality observed |
| test_comparison.test | 10 | 0.000863s | 0.000859s | 0.000842s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.000866s | 0.000873s | 0.000837s | byte equality observed |
| test_constants.test | 7 | 0.000851s | 0.000855s | 0.000817s | byte equality observed |
| test_constants_cx.test | 10 | 0.000810s | 0.000821s | 0.000808s | byte equality observed |
| test_data.test | 10 | 0.000855s | 0.000845s | 0.000847s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.000849s | 0.000823s | 0.000852s | byte equality observed |
| test_detail_endian.test | 10 | 0.000852s | 0.000826s | 0.000844s | byte equality observed |
| test_detail_md5.test | 10 | 0.000875s | 0.000833s | 0.000847s | byte equality observed |
| test_detail_random_provider.test | 8 | 0.002449s | 0.002415s | 0.002436s | byte equality observed |
| test_detail_sha1.test | 4 | 0.005060s | 0.005547s | 0.004119s | byte equality observed |
| test_entropy_error.test | 10 | 0.000861s | 0.000857s | 0.000865s | byte equality observed |
| test_from_chars.test | 10 | 0.000837s | 0.000847s | 0.000839s | byte equality observed |
| test_from_chars_2.test | 10 | 0.000848s | 0.000833s | 0.000841s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.000845s | 0.000827s | 0.000855s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.000845s | 0.000825s | 0.000854s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.000838s | 0.000824s | 0.000859s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.000850s | 0.000820s | 0.000855s | byte equality observed |
| test_hash.test | 10 | 0.001376s | 0.001377s | 0.001369s | byte equality observed |
| test_hash_value.test | 7 | 0.002798s | 0.002761s | 0.002834s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.000844s | 0.000862s | 0.000838s | byte equality observed |
| test_include1.test | 10 | 0.000416s | 0.000415s | 0.000806s | byte equality observed |
| test_io.test | 10 | 0.000930s | 0.000944s | 0.000921s | byte equality observed |
| test_io_2.test | 10 | 0.000959s | 0.000947s | 0.000968s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.000958s | 0.000939s | 0.000965s | byte equality observed |
| test_io_no_simd.test | 10 | 0.000955s | 0.000922s | 0.000933s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.000873s | 0.000885s | 0.000882s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.000894s | 0.000887s | 0.000917s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.000893s | 0.000899s | 0.000889s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.000910s | 0.000930s | 0.000903s | byte equality observed |
| test_namespaces.test | 10 | 0.000871s | 0.000874s | 0.000860s | byte equality observed |
| test_nil_generator.test | 10 | 0.000865s | 0.000871s | 0.000883s | byte equality observed |
| test_pragma_pack.test | 10 | 0.000883s | 0.000867s | 0.000866s | byte equality observed |
| test_random_generator.test | 1 | 0.061502s | 0.061534s | 0.061524s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.000859s | 0.000850s | 0.000833s | byte equality observed |
| test_serialization.test | 10 | 0.000935s | 0.000935s | 0.000914s | byte equality observed |
| test_std_unordered.test | 10 | 0.001439s | 0.001455s | 0.001419s | byte equality observed |
| test_string_generator.test | 10 | 0.000917s | 0.000925s | 0.000934s | byte equality observed |
| test_string_generator_2.test | 10 | 0.000893s | 0.000875s | 0.000911s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.000870s | 0.000866s | 0.000881s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.000899s | 0.000891s | 0.000900s | byte equality observed |
| test_tagging.test | 10 | 0.000894s | 0.000899s | 0.000929s | byte equality observed |
| test_time_generator.test | 10 | 0.000899s | 0.000895s | 0.000927s | byte equality observed |
| test_time_generator_v1.test | 10 | 0.001176s | 0.001293s | 0.001326s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.001076s | 0.001117s | 0.001123s | byte equality observed |
| test_time_generator_v1_3.test | 7 | 0.003157s | 0.003068s | 0.003097s | byte equality observed |
| test_time_generator_v6.test | 10 | 0.001215s | 0.001328s | 0.001347s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.001056s | 0.001149s | 0.001145s | byte equality observed |
| test_time_generator_v6_3.test | 6 | 0.003106s | 0.003062s | 0.003155s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.001075s | 0.001105s | 0.001136s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.001236s | 0.001115s | 0.001173s | byte equality observed |
| test_time_generator_v7_3.test | 1 | 0.031400s | 0.030810s | 0.031252s | byte equality observed |
| test_to_chars.test | 10 | 0.000892s | 0.000905s | 0.000943s | byte equality observed |
| test_to_chars_2.test | 10 | 0.000873s | 0.000900s | 0.000922s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.000914s | 0.000911s | 0.000933s | byte equality observed |
| test_to_chars_3.test | 10 | 0.000890s | 0.000893s | 0.000926s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.000923s | 0.000915s | 0.000952s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.000942s | 0.000979s | 0.000997s | byte equality observed |
| test_uuid.test | 10 | 0.000875s | 0.000962s | 0.000936s | byte equality observed |
| test_uuid_2.test | 10 | 0.000889s | 0.000898s | 0.000948s | byte equality observed |
| test_uuid_3.test | 10 | 0.000871s | 0.000910s | 0.000942s | byte equality observed |
| test_uuid_class.test | 9 | 0.000924s | 0.000960s | 0.000963s | byte equality observed |
| test_uuid_clock.test | 10 | 0.000887s | 0.000937s | 0.000937s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.000887s | 0.000943s | 0.000961s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.000869s | 0.000938s | 0.000938s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.000910s | 0.000914s | 0.000947s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.000904s | 0.000942s | 0.000939s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.001030s | 0.001091s | 0.001132s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.000928s | 0.000991s | 0.001029s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.000908s | 0.000922s | 0.000929s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.000902s | 0.000944s | 0.000972s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.000876s | 0.000933s | 0.000943s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52429661755).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
