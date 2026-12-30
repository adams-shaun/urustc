# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.502341 | 1.126103 | 1.501568 | 0.000723 | 0.000767 | 0.001596 |
| test_uuid.test | RUN | 0.316661 | 0.928246 | 1.084106 | 0.001790 | 0.001701 | 0.001663 |
| test_uuid_no_simd.test | RUN | 0.304549 | 0.916213 | 0.958978 | 0.001931 | 0.001644 | 0.001531 |
| test_uuid_2.test | RUN | 0.218170 | 0.673794 | 0.712391 | 0.001540 | 0.001772 | 0.001130 |
| test_uuid_3.test | RUN | 0.174151 | 0.464002 | 0.574725 | 0.001722 | 0.001770 | 0.001629 |
| test_alignment.test | RUN | 0.166724 | 0.428521 | 0.494639 | 0.001628 | 0.001491 | 0.001692 |
| test_alignment_2.test | RUN | 0.165986 | 0.404578 | 0.521911 | 0.001548 | 0.001732 | 0.001443 |
| test_attribute_packed.test | RUN | 0.169266 | 0.420189 | 0.519295 | 0.001678 | 0.001754 | 0.001641 |
| test_pragma_pack.test | RUN | 0.167042 | 0.416771 | 0.521779 | 0.001768 | 0.001730 | 0.001586 |
| test_data.test | RUN | 0.202200 | 0.761324 | 0.743474 | 0.001745 | 0.001578 | 0.001688 |
| test_comparison.test | RUN | 0.276064 | 0.902980 | 1.030917 | 0.001733 | 0.001834 | 0.001726 |
| test_comparison_no_simd.test | RUN | 0.269952 | 1.041908 | 0.888565 | 0.001750 | 0.001689 | 0.001653 |
| test_io.test | RUN | 0.388115 | 1.748481 | 1.578925 | 0.001823 | 0.001885 | 0.001787 |
| test_io_no_simd.test | RUN | 0.377663 | 1.732382 | 1.467355 | 0.001687 | 0.001615 | 0.001753 |
| test_io_2.test | RUN | 0.284277 | 1.790223 | 1.083376 | 0.001868 | 0.001766 | 0.001461 |
| test_io_2_no_simd.test | RUN | 0.268176 | 1.696809 | 0.997754 | 0.001643 | 0.001823 | 0.001764 |
| test_to_chars.test | RUN | 0.261345 | 1.132237 | 0.994118 | 0.001734 | 0.001860 | 0.001762 |
| test_to_chars_no_simd.test | RUN | 0.254447 | 1.146377 | 0.986839 | 0.001244 | 0.001794 | 0.001765 |
| test_to_chars_2.test | RUN | 0.334379 | 2.082456 | 1.205430 | 0.001800 | 0.001668 | 0.001604 |
| test_to_chars_2_no_simd.test | RUN | 0.336989 | 2.210139 | 1.089841 | 0.001582 | 0.001846 | 0.001494 |
| test_to_chars_3.test | RUN | 0.211240 | 0.732535 | 0.726589 | 0.001595 | 0.001819 | 0.001559 |
| test_from_chars.test | RUN | 0.234648 | 1.052899 | 0.815637 | 0.001742 | 0.001465 | 0.001716 |
| test_from_chars_no_simd.test | RUN | 0.200569 | 0.839228 | 0.689850 | 0.001680 | 0.001541 | 0.001614 |
| test_from_chars_2.test | RUN | 0.227101 | 0.982611 | 0.810619 | 0.001922 | 0.001602 | 0.001677 |
| test_from_chars_2_no_simd.test | RUN | 0.187244 | 0.743958 | 0.646287 | 0.001692 | 0.001550 | 0.001621 |
| test_uuid_from_string.test | RUN | 0.277060 | 1.098833 | 0.973347 | 0.001608 | 0.001719 | 0.001467 |
| test_uuid_from_string_2.test | RUN | 0.249091 | 0.997509 | 0.816816 | 0.001828 | 0.002188 | 0.001766 |
| test_uuid_from_string_3.test | RUN | 0.252211 | 0.999697 | 0.860639 | 0.001640 | 0.001343 | 0.001795 |
| test_uuid_clock.test | RUN | 0.153194 | 0.397980 | 0.500971 | 0.001461 | 0.001760 | 0.001575 |
| test_nil_generator.test | RUN | 0.180838 | 0.476672 | 0.577190 | 0.001728 | 0.001799 | 0.001630 |
| test_string_generator.test | RUN | 0.233096 | 0.775764 | 0.823106 | 0.001998 | 0.001888 | 0.001856 |
| test_string_generator_2.test | RUN | 0.251145 | 1.113260 | 0.911489 | 0.001668 | 0.001745 | 0.001702 |
| test_random_generator.test | RUN | 0.384634 | 2.178370 | 1.374128 | 0.003785 | 0.003802 | 0.003817 |
| test_random_generator_2.test | RUN | 0.278596 | 0.815780 | 0.933667 | 0.001720 | 0.001797 | 0.001486 |
| test_name_generator.test | RUN | 0.264225 | 2.663915 | 1.016722 | 0.001584 | 0.001720 | 0.001599 |
| test_namespaces.test | RUN | 0.198071 | 0.588399 | 0.653833 | 0.001706 | 0.001823 | 0.001606 |
| test_name_generator_md5.test | RUN | 0.257142 | 1.340333 | 0.992520 | 0.001586 | 0.001730 | 0.001767 |
| test_name_generator_sha1.test | RUN | 0.248064 | 4.153683 | 0.978273 | 0.001494 | 0.001750 | 0.001732 |
| test_time_generator.test | RUN | 0.267263 | 0.813720 | 0.914398 | 0.001643 | 0.001769 | 0.001687 |
| test_time_generator_v1.test | RUN | 0.309852 | 0.912328 | 0.999280 | 0.002225 | 0.002222 | 0.002264 |
| test_time_generator_v1_2.test | RUN | 0.290983 | 0.853590 | 0.962800 | 0.001889 | 0.002014 | 0.002126 |
| test_time_generator_v1_3.test | RUN | 0.320642 | 0.896576 | 1.072535 | 0.006196 | 0.005397 | 0.005548 |
| test_time_generator_v6.test | RUN | 0.297450 | 0.912353 | 1.029818 | 0.002146 | 0.002278 | 0.002212 |
| test_time_generator_v6_2.test | RUN | 0.289954 | 0.845442 | 0.958066 | 0.002020 | 0.002118 | 0.001744 |
| test_time_generator_v6_3.test | RUN | 0.320037 | 0.909213 | 1.085993 | 0.005951 | 0.005302 | 0.005078 |
| test_time_generator_v7.test | RUN | 0.285671 | 0.904527 | 0.977403 | 0.001844 | 0.002090 | 0.001841 |
| test_time_generator_v7_2.test | RUN | 0.265653 | 0.794720 | 0.898725 | 0.001652 | 0.001836 | 0.001549 |
| test_time_generator_v7_3.test | RUN | 0.270617 | 1.022312 | 0.916145 | 0.002755 | 0.002842 | 0.002683 |
| test_serialization.test | RUN | 0.472754 | 1.531006 | 1.690665 | 0.001962 | 0.001906 | 0.001876 |
| test_tagging.test | RUN | 0.279019 | 0.965689 | 0.931502 | 0.001716 | 0.001754 | 0.001802 |
| test_uuid_class.test | RUN | 0.282544 | 0.856747 | 0.977091 | 0.001528 | 0.001601 | 0.001616 |
| test_uuid_in_map.test | RUN | 0.316179 | 0.973323 | 1.054616 | 0.001578 | 0.001628 | 0.001667 |
| test_hash.test | RUN | 0.311708 | 0.885822 | 0.991075 | 0.001695 | 0.001718 | 0.001648 |
| test_hash_value.test | RUN | 0.223286 | 0.610349 | 0.715999 | 0.005745 | 0.005670 | 0.005568 |
| test_std_unordered.test | RUN | 0.294634 | 0.995567 | 1.013592 | 0.001755 | 0.001671 | 0.001930 |
| test_boost_unordered.test | RUN | 0.418785 | 1.286643 | 1.303891 | 0.001599 | 0.001800 | 0.001619 |
| test_detail_md5.test | RUN | 0.196269 | 0.618480 | 0.708246 | 0.001627 | 0.001702 | 0.001762 |
| test_detail_sha1.test | RUN | 0.185621 | 0.801917 | 0.651815 | 0.011325 | 0.011090 | 0.010186 |
| test_detail_endian.test | RUN | 0.146427 | 0.444099 | 0.475280 | 0.001579 | 0.001764 | 0.001674 |
| test_detail_chacha20.test | RUN | 0.159706 | 0.561567 | 0.511457 | 0.001982 | 0.001739 | 0.001661 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.135268 | 0.312734 | 0.401343 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.136298 | 0.314463 | 0.389754 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.232219 | 0.623134 | 0.679830 | 0.001604 | 0.001801 | 0.001658 |
| test_bench_random.test | RUN | 0.271056 | 0.829028 | 0.948602 | 0.012539 | 0.012699 | 0.012530 |
| test_entropy_error.test | RUN | 0.131121 | 0.367365 | 0.428481 | 0.001498 | 0.001784 | 0.001738 |
| test_detail_random_provider.test | RUN | 0.257607 | 0.637356 | 0.804008 | 0.001753 | 0.001770 | 0.001622 |
| test_constants.test | RUN | 0.204548 | 0.589501 | 0.663500 | 0.001626 | 0.001788 | 0.001473 |
| test_uuid_cx.test | COMPILE | 0.112698 | 0.274812 | 0.334617 | — | — | — |
| test_uuid_cx2.test | RUN | 0.211976 | 0.682473 | 0.712069 | 0.001378 | 0.001794 | 0.001691 |
| test_uuid_cx3.test | RUN | 0.189232 | 0.524196 | 0.654488 | 0.001665 | 0.001296 | 0.001568 |
| test_uuid_cx3_no_simd.test | RUN | 0.175837 | 0.488345 | 0.579966 | 0.001720 | 0.001693 | 0.001424 |
| test_hash_value_cx.test | RUN | 0.175234 | 0.471018 | 0.561588 | 0.001623 | 0.001737 | 0.001158 |
| test_string_generator_cx.test | RUN | 0.200841 | 0.597918 | 0.659795 | 0.001626 | 0.001625 | 0.001666 |
| test_string_generator_cx2.test | RUN | 0.280983 | 0.734986 | 0.774390 | 0.001474 | 0.001738 | 0.001426 |
| test_constants_cx.test | RUN | 0.170503 | 0.396910 | 0.542297 | 0.001560 | 0.001589 | 0.001630 |
| test_from_chars_cx.test | RUN | 0.224092 | 0.779094 | 0.713364 | 0.001666 | 0.001774 | 0.001436 |
| test_from_chars_cx2.test | RUN | 0.227597 | 0.984575 | 0.807635 | 0.001697 | 0.001526 | 0.001707 |
| test_to_chars_cx.test | RUN | 0.229849 | 0.899580 | 0.852884 | 0.001782 | 0.001688 | 0.001208 |
| test_uuid_from_string_cx.test | RUN | 0.244488 | 0.890295 | 0.830109 | 0.001264 | 0.001276 | 0.001149 |
| quick.test | RUN | 0.255234 | 0.699355 | 0.824516 | 0.001187 | 0.001178 | 0.001191 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.995× | 0.995×, 0.995× | 1.002× |
| clang | 0.996× | 0.993×, 0.999× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52760970501).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.001178s | 0.001187s | 0.001187s | byte equality observed |
| test_alignment.test | 10 | 0.001166s | 0.001183s | 0.001182s | byte equality observed |
| test_alignment_2.test | 10 | 0.001159s | 0.001217s | 0.001153s | byte equality observed |
| test_attribute_packed.test | 10 | 0.001150s | 0.001141s | 0.001131s | byte equality observed |
| test_bench_random.test | 2 | 0.012103s | 0.012071s | 0.012110s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.001220s | 0.001222s | 0.001222s | byte equality observed |
| test_comparison.test | 10 | 0.001211s | 0.001200s | 0.001202s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.001227s | 0.001192s | 0.001211s | byte equality observed |
| test_constants.test | 10 | 0.001215s | 0.001228s | 0.001192s | byte equality observed |
| test_constants_cx.test | 10 | 0.001127s | 0.001158s | 0.001169s | byte equality observed |
| test_data.test | 10 | 0.001181s | 0.001180s | 0.001221s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.001181s | 0.001219s | 0.001187s | byte equality observed |
| test_detail_endian.test | 10 | 0.001220s | 0.001189s | 0.001184s | byte equality observed |
| test_detail_md5.test | 10 | 0.001235s | 0.001221s | 0.001209s | byte equality observed |
| test_detail_random_provider.test | 10 | 0.001226s | 0.001228s | 0.001231s | byte equality observed |
| test_detail_sha1.test | 3 | 0.009976s | 0.009856s | 0.008596s | byte equality observed |
| test_entropy_error.test | 10 | 0.001219s | 0.001204s | 0.001184s | byte equality observed |
| test_from_chars.test | 10 | 0.001194s | 0.001182s | 0.001188s | byte equality observed |
| test_from_chars_2.test | 10 | 0.001208s | 0.001201s | 0.001220s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.001209s | 0.001214s | 0.001222s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.001204s | 0.001203s | 0.001197s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.001166s | 0.001194s | 0.001178s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.001199s | 0.001208s | 0.001208s | byte equality observed |
| test_hash.test | 10 | 0.001216s | 0.001214s | 0.001195s | byte equality observed |
| test_hash_value.test | 5 | 0.005031s | 0.004925s | 0.004845s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.001190s | 0.001175s | 0.001164s | byte equality observed |
| test_include1.test | 10 | 0.000524s | 0.000537s | 0.001174s | byte equality observed |
| test_io.test | 10 | 0.001267s | 0.001303s | 0.001273s | byte equality observed |
| test_io_2.test | 10 | 0.001352s | 0.001372s | 0.001328s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.001376s | 0.001372s | 0.001337s | byte equality observed |
| test_io_no_simd.test | 10 | 0.001291s | 0.001295s | 0.001257s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.001215s | 0.001181s | 0.001216s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.001225s | 0.001227s | 0.001224s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.001232s | 0.001222s | 0.001210s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.001250s | 0.001280s | 0.001248s | byte equality observed |
| test_namespaces.test | 10 | 0.001197s | 0.001197s | 0.001189s | byte equality observed |
| test_nil_generator.test | 10 | 0.001164s | 0.001179s | 0.001179s | byte equality observed |
| test_pragma_pack.test | 10 | 0.001169s | 0.001184s | 0.001173s | byte equality observed |
| test_random_generator.test | 6 | 0.003389s | 0.003360s | 0.003354s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.001207s | 0.001168s | 0.001181s | byte equality observed |
| test_serialization.test | 10 | 0.001300s | 0.001345s | 0.001309s | byte equality observed |
| test_std_unordered.test | 10 | 0.001295s | 0.001322s | 0.001283s | byte equality observed |
| test_string_generator.test | 10 | 0.001311s | 0.001334s | 0.001310s | byte equality observed |
| test_string_generator_2.test | 10 | 0.001212s | 0.001224s | 0.001211s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.001206s | 0.001216s | 0.001192s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.001202s | 0.001233s | 0.001202s | byte equality observed |
| test_tagging.test | 10 | 0.001212s | 0.001227s | 0.001184s | byte equality observed |
| test_time_generator.test | 10 | 0.001229s | 0.001238s | 0.001239s | byte equality observed |
| test_time_generator_v1.test | 10 | 0.001741s | 0.001807s | 0.001883s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.001515s | 0.001542s | 0.001548s | byte equality observed |
| test_time_generator_v1_3.test | 4 | 0.004515s | 0.004502s | 0.004663s | byte equality observed |
| test_time_generator_v6.test | 10 | 0.001708s | 0.001825s | 0.001861s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.001511s | 0.001545s | 0.001556s | byte equality observed |
| test_time_generator_v6_3.test | 4 | 0.005020s | 0.004042s | 0.004350s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.001495s | 0.001546s | 0.001557s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.001259s | 0.001253s | 0.001276s | byte equality observed |
| test_time_generator_v7_3.test | 7 | 0.002307s | 0.002288s | 0.002289s | byte equality observed |
| test_to_chars.test | 10 | 0.001258s | 0.001268s | 0.001260s | byte equality observed |
| test_to_chars_2.test | 10 | 0.001210s | 0.001239s | 0.001190s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.001227s | 0.001203s | 0.001232s | byte equality observed |
| test_to_chars_3.test | 10 | 0.001201s | 0.001219s | 0.001174s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.001208s | 0.001211s | 0.001205s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.001269s | 0.001272s | 0.001262s | byte equality observed |
| test_uuid.test | 10 | 0.001184s | 0.001204s | 0.001193s | byte equality observed |
| test_uuid_2.test | 10 | 0.001206s | 0.001217s | 0.001216s | byte equality observed |
| test_uuid_3.test | 10 | 0.001209s | 0.001195s | 0.001203s | byte equality observed |
| test_uuid_class.test | 10 | 0.001221s | 0.001231s | 0.001236s | byte equality observed |
| test_uuid_clock.test | 10 | 0.001179s | 0.001173s | 0.001176s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.001203s | 0.001178s | 0.001191s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.001192s | 0.001202s | 0.001184s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.001188s | 0.001180s | 0.001195s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.001215s | 0.001198s | 0.001198s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.001495s | 0.001521s | 0.001590s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.001275s | 0.001335s | 0.001313s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.001193s | 0.001209s | 0.001209s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.001193s | 0.001203s | 0.001178s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.001193s | 0.001177s | 0.001177s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52760970501).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
