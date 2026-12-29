# libs/optional/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| optional_test.test | RUN | 0.296402 | 1.793911 | 1.025571 | 0.001793 | 0.001668 | 0.001705 |
| optional_test_assign.test | RUN | 0.150174 | 0.372212 | 0.459805 | 0.001596 | 0.001691 | 0.001428 |
| optional_test_swap.test | RUN | 0.156829 | 0.464021 | 0.497878 | 0.001483 | 0.001615 | 0.001345 |
| optional_test_constexpr.test | COMPILE | 0.104583 | 0.250946 | 0.290021 | — | — | — |
| optional_test_wuninitialized.test | COMPILE | 0.165968 | 0.612825 | 0.497528 | — | — | — |
| optional_test_fwd_header.test | COMPILE | 0.107671 | 0.250164 | 0.283149 | — | — | — |
| optional_test_conversions_from_U.test | RUN | 0.172879 | 0.475513 | 0.565672 | 0.001543 | 0.001593 | 0.001580 |
| optional_test_constructors.test | RUN | 0.350947 | 1.790330 | 1.490623 | 0.001598 | 0.001531 | 0.001536 |
| optional_test_convert_from_T.test | RUN | 0.155200 | 0.397841 | 0.481524 | 0.001604 | 0.001629 | 0.001690 |
| optional_test_convert_assign.test | RUN | 0.155457 | 0.375634 | 0.486032 | 0.001416 | 0.001532 | 0.001546 |
| optional_test_empty_braces.test | RUN | 0.151927 | 0.384441 | 0.452415 | 0.001693 | 0.001577 | 0.001582 |
| optional_test_make_optional.test | RUN | 0.209266 | 0.570717 | 0.753612 | 0.001676 | 0.001522 | 0.001584 |
| optional_test_flat_map.test | RUN | 0.224614 | 0.663240 | 0.835776 | 0.001565 | 0.001440 | 0.001508 |
| optional_test_hash.test | RUN | 0.191246 | 0.551066 | 0.619916 | 0.001493 | 0.001539 | 0.001429 |
| optional_test_map.test | RUN | 0.233516 | 0.664698 | 0.872198 | 0.001373 | 0.001512 | 0.001433 |
| optional_test_tie.test | RUN | 0.171829 | 0.427783 | 0.511276 | 0.001528 | 0.001555 | 0.001624 |
| optional_test_ranges_find.test | RUN | 0.151616 | 0.373885 | 0.448822 | 0.001568 | 0.001670 | 0.001566 |
| optional_test_ref_assign_portable_minimum.test | RUN | 0.205456 | 1.110001 | 0.660672 | 0.001456 | 0.001531 | 0.001591 |
| optional_test_ref_assign_mutable_int.test | RUN | 0.161900 | 0.461475 | 0.499192 | 0.001501 | 0.001485 | 0.001467 |
| optional_test_ref_assign_const_int.test | RUN | 0.164692 | 0.481405 | 0.497093 | 0.001627 | 0.001492 | 0.001644 |
| optional_test_ref_converting_ctor.test | RUN | 0.188965 | 0.667751 | 0.555797 | 0.001507 | 0.001698 | 0.001352 |
| optional_test_ref_convert_assign_non_int.test | RUN | 0.156360 | 0.447695 | 0.492066 | 0.001422 | 0.001594 | 0.001636 |
| optional_test_ref_convert_assign_mutable_int.test | RUN | 0.150485 | 0.406994 | 0.464994 | 0.001562 | 0.001586 | 0.001492 |
| optional_test_ref_convert_assign_const_int.test | RUN | 0.148642 | 0.403779 | 0.458895 | 0.001812 | 0.001492 | 0.001516 |
| optional_test_ref_portable_minimum.test | RUN | 0.556749 | 2.188799 | 1.722256 | 0.001584 | 0.001581 | 0.001508 |
| optional_test_ref_move.test | RUN | 0.158202 | 0.414580 | 0.502179 | 0.001606 | 0.001695 | 0.001467 |
| optional_test_ref_to_val.test | RUN | 0.192193 | 0.870958 | 0.686728 | 0.001476 | 0.001434 | 0.001470 |
| optional_test_inplace_factory.test | RUN | 0.198100 | 0.789300 | 0.630307 | 0.001750 | 0.001713 | 0.001638 |
| optional_test_io.test | RUN | 0.188967 | 0.877142 | 0.636913 | 0.001476 | 0.001570 | 0.001520 |
| optional_test_move.test | RUN | 0.183291 | 0.581326 | 0.559250 | 0.001676 | 0.001470 | 0.001536 |
| optional_test_noexcept_move.test | RUN | 0.112847 | 0.250025 | 0.277802 | 0.000533 | 0.000731 | 0.001554 |
| optional_test_cmp_none.test | RUN | 0.158367 | 0.398796 | 0.480031 | 0.001759 | 0.001555 | 0.001811 |
| optional_test_value_access.test | RUN | 0.195809 | 0.701345 | 0.626760 | 0.001726 | 0.001542 | 0.001630 |
| optional_test_emplace.test | RUN | 0.191767 | 0.677684 | 0.655418 | 0.001664 | 0.001642 | 0.001578 |
| optional_test_minimum_requirements.test | RUN | 0.172113 | 0.547788 | 0.573057 | 0.001542 | 0.001527 | 0.001556 |
| optional_test_msvc_bug_workaround.test | RUN | 0.150612 | 0.381013 | 0.452010 | 0.001552 | 0.001518 | 0.001643 |
| optional_test_member_T.test | RUN | 0.151590 | 0.361614 | 0.461613 | 0.001552 | 0.001486 | 0.001611 |
| optional_test_tc_base.test | RUN | 0.151201 | 0.366169 | 0.457004 | 0.001622 | 0.001636 | 0.001504 |
| optional_test_sfinae_friendly_ctor.test | COMPILE | 0.111275 | 0.251269 | 0.311051 | — | — | — |
| optional_test_path_assignment.test | COMPILE | 0.106269 | 0.252747 | 0.288657 | — | — | — |
| optional_test_fail_const_swap.test | COMPILE_FAIL | 0.097831 | 0.231607 | 0.260797 | — | — | — |
| optional_test_ref_convert_assign_const_int_prevented.test | COMPILE_FAIL | 0.134996 | 0.319773 | 0.409658 | — | — | — |
| optional_test_fail1.test | COMPILE_FAIL | 0.098550 | 0.235533 | 0.257041 | — | — | — |
| optional_test_fail3a.test | COMPILE_FAIL | 0.099221 | 0.234720 | 0.270029 | — | — | — |
| optional_test_fail3b.test | COMPILE_FAIL | 0.100619 | 0.235665 | 0.269896 | — | — | — |
| optional_test_ref_fail1.test | COMPILE_FAIL | 0.097648 | 0.230060 | 0.263129 | — | — | — |
| optional_test_ref_fail3.test | COMPILE_FAIL | 0.097130 | 0.229189 | 0.263942 | — | — | — |
| optional_test_ref_fail4.test | COMPILE_FAIL | 0.101032 | 0.229283 | 0.263248 | — | — | — |
| optional_test_ref_fail_convert_from_temporary_optional_T.test | COMPILE_FAIL | 0.100549 | 0.233325 | 0.260673 | — | — | — |
| optional_test_inplace_fail.test | COMPILE_FAIL | 0.167832 | 0.366261 | 0.463045 | — | — | — |
| optional_test_inplace_fail2.test | COMPILE_FAIL | 0.167121 | 0.364050 | 0.467631 | — | — | — |
| optional_test_fail_implicit_bool_convert.test | COMPILE_FAIL | 0.099978 | 0.212514 | 0.262927 | — | — | — |
| optional_test_fail_copying_a_moveable_type.test | COMPILE_FAIL | 0.101234 | 0.236685 | 0.271488 | — | — | — |
| optional_test_fail_optional_rvalue_ref.test | COMPILE_FAIL | 0.097698 | 0.230127 | 0.254162 | — | — | — |
| optional_test_ref_fail_init_from_Trefref.test | COMPILE_FAIL | 0.099649 | 0.230577 | 0.268824 | — | — | — |
| optional_test_ref_fail_init_from_Urefref.test | COMPILE_FAIL | 0.100764 | 0.231835 | 0.272146 | — | — | — |
| optional_test_ref_fail_assign_from_Trefref.test | COMPILE_FAIL | 0.100174 | 0.231952 | 0.263226 | — | — | — |
| optional_test_ref_fail_assign_from_Urefref.test | COMPILE_FAIL | 0.101685 | 0.233569 | 0.262684 | — | — | — |
| optional_test_fail_convert_from_null.test | COMPILE_FAIL | 0.098918 | 0.227533 | 0.265439 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or.test | COMPILE_FAIL | 0.101067 | 0.225224 | 0.263357 | — | — | — |
| optional_test_fail_explicit_convert_in_value_or_call.test | COMPILE_FAIL | 0.097034 | 0.231703 | 0.260116 | — | — | — |
| optional_test_fail_io_without_io.test | COMPILE_FAIL | 0.135598 | 0.305719 | 0.390564 | — | — | — |
| optional_test_fail_none_io_without_io.test | COMPILE_FAIL | 0.109135 | 0.256120 | 0.325607 | — | — | — |
| optional_test_fail_convert_assign_of_enums.test | COMPILE_FAIL | 0.102287 | 0.236629 | 0.275482 | — | — | — |
| optional_test_static_properties.test | RUN | 0.227961 | 0.529527 | 0.678749 | 0.001640 | 0.001727 | 0.001621 |
| optional_test_maybe_uninitialized_warning.test | COMPILE | 0.103563 | 0.262498 | 0.289320 | — | — | — |
| optional_test_deleted_default_ctor.test | COMPILE | 0.105405 | 0.259653 | 0.296449 | — | — | — |
| optional_test_constructible_from_other.test | COMPILE | 0.100526 | 0.244885 | 0.274744 | — | — | — |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | RUN | 0.122706 | 0.318607 | 0.392236 | 0.001650 | 0.001418 | 0.001535 |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_fail.test | RUN_FAIL | 0.120875 | 0.318290 | 0.393394 | 0.001539 | 0.001508 | 0.001291 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | RUN | 0.118257 | 0.313708 | 0.364783 | 0.001572 | 0.001346 | 0.001444 |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_fail.test | RUN_FAIL | 0.121066 | 0.327532 | 0.362449 | 0.001132 | 0.001276 | 0.001170 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | RUN | 0.103429 | 0.228799 | 0.294436 | 0.001135 | 0.001131 | 0.001076 |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_fail.test | COMPILE_FAIL | 0.051725 | 0.215793 | 0.287832 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.002× | 0.992×, 1.013× | 0.997× |
| clang | 1.025× | 1.015×, 1.036× | 1.003× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52452491253).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| optional_test.test | 10 | 0.001068s | 0.001065s | 0.001092s | byte equality observed |
| optional_test_assign.test | 10 | 0.001002s | 0.001037s | 0.001004s | byte equality observed |
| optional_test_cmp_none.test | 10 | 0.000998s | 0.001002s | 0.001041s | byte equality observed |
| optional_test_constructors.test | 10 | 0.001024s | 0.001041s | 0.001056s | byte equality observed |
| optional_test_conversions_from_U.test | 10 | 0.001025s | 0.000999s | 0.001008s | byte equality observed |
| optional_test_convert_assign.test | 10 | 0.001016s | 0.001043s | 0.001035s | byte equality observed |
| optional_test_convert_from_T.test | 10 | 0.001014s | 0.001019s | 0.001001s | byte equality observed |
| optional_test_emplace.test | 10 | 0.001055s | 0.001049s | 0.001076s | byte equality observed |
| optional_test_empty_braces.test | 10 | 0.000994s | 0.000994s | 0.001018s | byte equality observed |
| optional_test_flat_map.test | 10 | 0.001015s | 0.001030s | 0.001017s | byte equality observed |
| optional_test_hash.test | 10 | 0.001014s | 0.001024s | 0.001027s | byte equality observed |
| optional_test_inplace_factory.test | 10 | 0.000989s | 0.001027s | 0.001024s | byte equality observed |
| optional_test_io.test | 10 | 0.001028s | 0.001034s | 0.001046s | byte equality observed |
| optional_test_make_optional.test | 10 | 0.001028s | 0.001056s | 0.001068s | byte equality observed |
| optional_test_map.test | 10 | 0.000993s | 0.000994s | 0.000992s | byte equality observed |
| optional_test_member_T.test | 10 | 0.001024s | 0.001018s | 0.001006s | byte equality observed |
| optional_test_minimum_requirements.test | 10 | 0.001018s | 0.001039s | 0.001087s | byte equality observed |
| optional_test_move.test | 10 | 0.001020s | 0.001028s | 0.001038s | byte equality observed |
| optional_test_msvc_bug_workaround.test | 10 | 0.000998s | 0.001032s | 0.001025s | byte equality observed |
| optional_test_noexcept_move.test | 10 | 0.000464s | 0.000450s | 0.000967s | byte equality observed |
| optional_test_ranges_find.test | 10 | 0.001054s | 0.001038s | 0.001006s | byte equality observed |
| optional_test_ref_assign_const_int.test | 10 | 0.001001s | 0.001021s | 0.001014s | byte equality observed |
| optional_test_ref_assign_mutable_int.test | 10 | 0.001004s | 0.001035s | 0.001012s | byte equality observed |
| optional_test_ref_assign_portable_minimum.test | 10 | 0.001028s | 0.001073s | 0.001019s | byte equality observed |
| optional_test_ref_convert_assign_const_int.test | 10 | 0.001005s | 0.001016s | 0.001011s | byte equality observed |
| optional_test_ref_convert_assign_mutable_int.test | 10 | 0.001026s | 0.001048s | 0.001034s | byte equality observed |
| optional_test_ref_convert_assign_non_int.test | 10 | 0.001021s | 0.000990s | 0.001006s | byte equality observed |
| optional_test_ref_converting_ctor.test | 10 | 0.001026s | 0.000998s | 0.001046s | byte equality observed |
| optional_test_ref_move.test | 10 | 0.001062s | 0.001016s | 0.000988s | byte equality observed |
| optional_test_ref_portable_minimum.test | 10 | 0.001062s | 0.001017s | 0.001028s | byte equality observed |
| optional_test_ref_to_val.test | 10 | 0.001047s | 0.001018s | 0.001030s | byte equality observed |
| optional_test_static_properties.test | 10 | 0.001009s | 0.001013s | 0.000996s | byte equality observed |
| optional_test_swap.test | 10 | 0.001021s | 0.001050s | 0.000993s | byte equality observed |
| optional_test_tc_base.test | 10 | 0.001029s | 0.001047s | 0.001056s | byte equality observed |
| optional_test_tie.test | 10 | 0.001024s | 0.001057s | 0.000997s | byte equality observed |
| optional_test_value_access.test | 10 | 0.001042s | 0.001077s | 0.001070s | byte equality observed |
| optional_xconfig_NO_LEGAL_CONVERT_FROM_REF_pass.test | 10 | 0.001005s | 0.001007s | 0.001015s | byte equality observed |
| optional_xconfig_NO_PROPER_ASSIGN_FROM_CONST_INT_pass.test | 10 | 0.000999s | 0.001008s | 0.001016s | byte equality observed |
| optional_xconfig_NO_PROPER_CONVERT_FROM_CONST_INT_pass.test | 10 | 0.001009s | 0.001021s | 0.001009s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52452491253).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
