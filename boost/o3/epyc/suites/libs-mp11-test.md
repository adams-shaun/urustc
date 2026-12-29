# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.031433 | 0.057444 | 0.081012 | — | — | — |
| complex_h.test | COMPILE | 0.125709 | 0.253260 | 0.331472 | — | — | — |
| mp_size.test | RUN | 0.145074 | 0.783536 | 0.429724 | 0.001523 | 0.001534 | 0.001429 |
| mp_size_2.test | RUN | 0.013387 | 0.029851 | 0.040670 | 0.000794 | 0.000771 | 0.001524 |
| mp_empty.test | RUN | 0.136782 | 0.507999 | 0.400503 | 0.001675 | 0.001621 | 0.001395 |
| mp_empty_2.test | RUN | 0.013406 | 0.031378 | 0.045325 | 0.000579 | 0.000615 | 0.001562 |
| mp_assign.test | RUN | 0.148585 | 1.027198 | 0.545757 | 0.001669 | 0.001531 | 0.001537 |
| mp_assign_2.test | RUN | 0.013542 | 0.030918 | 0.042263 | 0.000685 | 0.000777 | 0.001166 |
| mp_clear.test | RUN | 0.137867 | 0.455356 | 0.422417 | 0.001706 | 0.001534 | 0.001531 |
| mp_clear_2.test | RUN | 0.013614 | 0.031851 | 0.042159 | 0.000739 | 0.000782 | 0.001616 |
| mp_front.test | RUN | 0.146587 | 0.715367 | 0.444368 | 0.001646 | 0.001683 | 0.001737 |
| mp_front_2.test | RUN | 0.013236 | 0.031057 | 0.044413 | 0.000775 | 0.000740 | 0.001337 |
| mp_pop_front.test | RUN | 0.148675 | 0.730557 | 0.470275 | 0.001778 | 0.001538 | 0.001702 |
| mp_pop_front_2.test | RUN | 0.013484 | 0.031707 | 0.043041 | 0.000632 | 0.000764 | 0.001619 |
| mp_second.test | RUN | 0.140051 | 0.472860 | 0.463009 | 0.001584 | 0.001399 | 0.001472 |
| mp_second_2.test | RUN | 0.013899 | 0.032500 | 0.046960 | 0.000658 | 0.000751 | 0.001544 |
| mp_third.test | RUN | 0.143551 | 0.422919 | 0.454103 | 0.001469 | 0.001283 | 0.001729 |
| mp_third_2.test | RUN | 0.013602 | 0.030855 | 0.045787 | 0.000760 | 0.000591 | 0.001358 |
| mp_push_front.test | RUN | 0.175840 | 1.575086 | 0.773256 | 0.001697 | 0.001555 | 0.001132 |
| mp_push_front_2.test | RUN | 0.013546 | 0.028662 | 0.046624 | 0.000510 | 0.000750 | 0.001458 |
| mp_push_back.test | RUN | 0.178835 | 1.562094 | 0.806407 | 0.001762 | 0.001612 | 0.001497 |
| mp_push_back_2.test | RUN | 0.013021 | 0.028849 | 0.046242 | 0.000789 | 0.000795 | 0.001732 |
| mp_rename.test | RUN | 0.164021 | 1.466098 | 0.691253 | 0.001519 | 0.001731 | 0.001627 |
| mp_rename_2.test | RUN | 0.014307 | 0.029668 | 0.046456 | 0.000660 | 0.000768 | 0.001478 |
| mp_append.test | RUN | 0.180835 | 1.667465 | 0.754394 | 0.001503 | 0.001668 | 0.001594 |
| mp_append_2.test | RUN | 0.373865 | 3.702069 | 1.020613 | 0.001501 | 0.001802 | 0.001639 |
| mp_append_3.test | RUN | 0.013966 | 0.030000 | 0.043130 | 0.000697 | 0.000773 | 0.001624 |
| mp_append_sf.test | RUN | 0.138329 | 0.412302 | 0.396248 | 0.001738 | 0.001417 | 0.001418 |
| mp_replace_front.test | RUN | 0.157974 | 1.183026 | 0.588700 | 0.001731 | 0.001851 | 0.001417 |
| mp_replace_front_2.test | RUN | 0.013185 | 0.030995 | 0.047103 | 0.000611 | 0.000849 | 0.001446 |
| mp_replace_second.test | RUN | 0.161291 | 0.758593 | 0.565313 | 0.001717 | 0.001801 | 0.001680 |
| mp_replace_second_2.test | RUN | 0.013281 | 0.031471 | 0.044871 | 0.000586 | 0.000764 | 0.001704 |
| mp_replace_third.test | RUN | 0.150153 | 0.639524 | 0.514093 | 0.001698 | 0.001757 | 0.001715 |
| mp_replace_third_2.test | RUN | 0.013782 | 0.031842 | 0.043538 | 0.000656 | 0.000753 | 0.001618 |
| mp_apply_q.test | RUN | 0.165115 | 1.417559 | 0.675730 | 0.001416 | 0.001421 | 0.001742 |
| mp_apply_q_sf.test | RUN | 0.135220 | 0.411449 | 0.425622 | 0.001350 | 0.001661 | 0.001640 |
| mp_is_list.test | RUN | 0.134630 | 0.497069 | 0.419250 | 0.001736 | 0.001749 | 0.001497 |
| mp_list_c.test | RUN | 0.141673 | 0.613399 | 0.476116 | 0.001869 | 0.001722 | 0.001868 |
| mp_transform_front.test | RUN | 0.157361 | 1.171044 | 0.575809 | 0.001558 | 0.001632 | 0.001439 |
| mp_transform_front_2.test | RUN | 0.013817 | 0.031156 | 0.050625 | 0.000567 | 0.000878 | 0.001454 |
| mp_transform_second.test | RUN | 0.157332 | 1.056313 | 0.554240 | 0.001644 | 0.001825 | 0.001727 |
| mp_transform_second_2.test | RUN | 0.014535 | 0.035864 | 0.048732 | 0.000782 | 0.000701 | 0.001696 |
| mp_transform_third.test | RUN | 0.149610 | 0.826823 | 0.503964 | 0.001721 | 0.001812 | 0.001767 |
| mp_transform_third_2.test | RUN | 0.013416 | 0.029338 | 0.048949 | 0.000553 | 0.000749 | 0.001356 |
| mp_list_v.test | RUN | 0.013852 | 0.034261 | 0.045020 | 0.000646 | 0.000747 | 0.001450 |
| mp_rename_v.test | RUN | 0.013271 | 0.033777 | 0.046380 | 0.000650 | 0.000602 | 0.001409 |
| mp_is_value_list.test | RUN | 0.135243 | 0.342031 | 0.384121 | 0.001719 | 0.001762 | 0.001713 |
| mp_transform.test | RUN | 0.303790 | 2.532680 | 1.310997 | 0.001613 | 0.001776 | 0.001348 |
| mp_transform_2.test | RUN | 0.127487 | 0.303106 | 0.359136 | 0.001722 | 0.001756 | 0.001694 |
| mp_transform_q.test | RUN | 0.293397 | 2.429972 | 1.246037 | 0.001672 | 0.001833 | 0.001733 |
| mp_transform_q_2.test | RUN | 0.315739 | 0.765350 | 1.665223 | 0.001447 | 0.001761 | 0.001354 |
| mp_transform_sf.test | RUN | 0.140792 | 0.435841 | 0.463673 | 0.001742 | 0.001862 | 0.001758 |
| mp_transform_if.test | RUN | 0.178310 | 1.202940 | 0.661227 | 0.001115 | 0.001592 | 0.001588 |
| mp_transform_if_q.test | RUN | 0.178296 | 1.247441 | 0.688937 | 0.001649 | 0.001774 | 0.001350 |
| mp_filter.test | RUN | 0.153094 | 0.721403 | 0.512079 | 0.001765 | 0.001534 | 0.001563 |
| mp_fill.test | RUN | 0.147309 | 0.543845 | 0.493426 | 0.001533 | 0.001758 | 0.001665 |
| mp_fill_2.test | RUN | 0.023082 | 0.048880 | 0.072393 | 0.001322 | 0.000845 | 0.001348 |
| mp_count.test | RUN | 0.357790 | 1.336418 | 0.750834 | 0.001513 | 0.001584 | 0.001768 |
| mp_count_if.test | RUN | 0.326853 | 1.358030 | 0.808948 | 0.001868 | 0.001806 | 0.001353 |
| mp_count_if_q.test | RUN | 0.162018 | 0.894434 | 0.481527 | 0.001598 | 0.001906 | 0.001528 |
| mp_contains.test | RUN | 0.156044 | 0.575673 | 0.461291 | 0.001536 | 0.001835 | 0.001693 |
| mp_starts_with.test | RUN | 0.157616 | 0.517912 | 0.432207 | 0.001485 | 0.001553 | 0.001427 |
| mp_starts_with_sf.test | RUN | 0.149075 | 0.443123 | 0.447188 | 0.001402 | 0.001696 | 0.001444 |
| mp_repeat.test | RUN | 0.199063 | 2.133432 | 0.874205 | 0.001776 | 0.001812 | 0.001856 |
| mp_repeat_2.test | RUN | 0.025076 | 0.048772 | 0.078158 | 0.000584 | 0.000802 | 0.001553 |
| mp_repeat_3.test | RUN | 0.194690 | 0.294355 | 0.448831 | 0.001754 | 0.001847 | 0.001788 |
| mp_product.test | RUN | 0.176089 | 1.324559 | 0.629010 | 0.001573 | 0.001790 | 0.001712 |
| mp_drop.test | RUN | 0.183040 | 1.627262 | 0.695474 | 0.001517 | 0.001952 | 0.001722 |
| mp_drop_2.test | RUN | 0.024202 | 0.049682 | 0.076530 | 0.000627 | 0.000749 | 0.001581 |
| mp_iota.test | RUN | 0.181984 | 1.369729 | 0.659954 | 0.001776 | 0.001753 | 0.001705 |
| mp_iota_2.test | RUN | 0.189307 | 1.613274 | 0.720787 | 0.001636 | 0.002242 | 0.001799 |
| mp_at.test | RUN | 0.161971 | 0.730857 | 0.542360 | 0.001736 | 0.001819 | 0.001444 |
| mp_at_2.test | RUN | 0.025309 | 0.045088 | 0.078339 | 0.000838 | 0.000711 | 0.001786 |
| mp_at_sf.test | RUN | 0.157708 | 0.443720 | 0.430456 | 0.001760 | 0.001660 | 0.001432 |
| mp_take.test | RUN | 0.228381 | 2.135671 | 0.867857 | 0.001619 | 0.001473 | 0.001700 |
| mp_take_2.test | RUN | 0.024870 | 0.047818 | 0.074472 | 0.000671 | 0.000797 | 0.001494 |
| mp_slice.test | RUN | 0.291044 | 2.203267 | 1.125395 | 0.001770 | 0.001820 | 0.001641 |
| mp_slice_2.test | RUN | 0.025261 | 0.047889 | 0.071329 | 0.000508 | 0.000780 | 0.001731 |
| mp_replace.test | RUN | 0.180863 | 1.100035 | 0.683569 | 0.001920 | 0.001720 | 0.001647 |
| mp_replace_if.test | RUN | 0.174723 | 0.955844 | 0.652012 | 0.001584 | 0.001485 | 0.001477 |
| mp_replace_if_q.test | RUN | 0.167657 | 0.953933 | 0.640914 | 0.001558 | 0.001822 | 0.001711 |
| mp_copy_if.test | RUN | 0.178996 | 1.348765 | 0.622366 | 0.001859 | 0.001871 | 0.001751 |
| mp_copy_if_q.test | RUN | 0.177064 | 1.327362 | 0.622496 | 0.001776 | 0.001640 | 0.001736 |
| mp_remove.test | RUN | 0.175324 | 0.908110 | 0.621389 | 0.001390 | 0.001914 | 0.001540 |
| mp_remove_if.test | RUN | 0.173399 | 1.433711 | 0.650895 | 0.001814 | 0.001824 | 0.001766 |
| mp_remove_if_q.test | RUN | 0.194128 | 1.435546 | 0.650180 | 0.001927 | 0.001678 | 0.001735 |
| mp_partition.test | RUN | 0.178576 | 1.317366 | 0.664905 | 0.001848 | 0.001679 | 0.001728 |
| mp_partition_q.test | RUN | 0.185881 | 1.308380 | 0.719495 | 0.001384 | 0.001815 | 0.001717 |
| mp_sort.test | RUN | 0.175662 | 0.926590 | 0.615873 | 0.001730 | 0.001778 | 0.001825 |
| mp_sort_q.test | RUN | 0.173273 | 0.929967 | 0.606082 | 0.001802 | 0.001639 | 0.001768 |
| mp_find.test | RUN | 0.167072 | 0.981453 | 0.533823 | 0.001803 | 0.001664 | 0.001644 |
| mp_find_if.test | RUN | 0.160491 | 0.915399 | 0.465708 | 0.001519 | 0.001699 | 0.001486 |
| mp_find_if_q.test | RUN | 0.176857 | 1.047789 | 0.589365 | 0.001568 | 0.001828 | 0.001702 |
| mp_reverse.test | RUN | 0.325958 | 2.841108 | 1.233394 | 0.001846 | 0.001898 | 0.001560 |
| mp_fold.test | RUN | 0.554572 | 2.242410 | 3.207441 | 0.002026 | 0.001839 | 0.001688 |
| mp_fold_q.test | RUN | 0.168298 | 0.980087 | 0.557002 | 0.001834 | 0.001775 | 0.001688 |
| mp_fold_q_sf.test | RUN | 0.159428 | 0.468198 | 0.431438 | 0.001577 | 0.001680 | 0.001676 |
| mp_reverse_fold.test | RUN | 0.283476 | 2.125522 | 0.859613 | 0.001547 | 0.001920 | 0.001551 |
| mp_reverse_fold_q.test | RUN | 0.168951 | 1.165706 | 0.627813 | 0.001688 | 0.001794 | 0.001393 |
| mp_unique.test | RUN | 0.166535 | 1.063988 | 0.627473 | 0.001461 | 0.001653 | 0.001695 |
| mp_unique_if.test | RUN | 0.297765 | 2.262730 | 0.963142 | 0.001762 | 0.001618 | 0.001614 |
| mp_unique_if_q.test | RUN | 0.267318 | 2.238992 | 0.782685 | 0.001950 | 0.001502 | 0.001471 |
| mp_all_of.test | RUN | 0.436246 | 1.282372 | 1.011314 | 0.001588 | 0.001738 | 0.001673 |
| mp_all_of_q.test | RUN | 0.144879 | 0.576373 | 0.437397 | 0.001995 | 0.001775 | 0.001638 |
| mp_any_of.test | RUN | 0.420849 | 1.259959 | 1.006982 | 0.001329 | 0.001703 | 0.001371 |
| mp_any_of_q.test | RUN | 0.152445 | 0.506156 | 0.445964 | 0.001754 | 0.001724 | 0.001728 |
| mp_none_of.test | RUN | 0.415858 | 1.226648 | 1.010086 | 0.001533 | 0.001792 | 0.001826 |
| mp_none_of_q.test | RUN | 0.153760 | 0.514802 | 0.450537 | 0.001406 | 0.001702 | 0.001608 |
| mp_replace_at.test | RUN | 0.176027 | 1.045455 | 0.687293 | 0.001737 | 0.001661 | 0.001702 |
| mp_replace_at_c.test | RUN | 0.177103 | 1.074795 | 0.695093 | 0.001478 | 0.001610 | 0.001674 |
| mp_for_each.test | RUN | 0.187401 | 0.687102 | 0.767663 | 0.001497 | 0.001736 | 0.001682 |
| mp_insert.test | RUN | 0.272098 | 2.222242 | 0.959448 | 0.001574 | 0.001864 | 0.001596 |
| mp_insert_2.test | RUN | 0.022551 | 0.068772 | 0.067877 | 0.000801 | 0.000864 | 0.001476 |
| mp_erase.test | RUN | 0.301005 | 2.320562 | 1.173873 | 0.001764 | 0.001849 | 0.001765 |
| mp_erase_2.test | RUN | 0.024130 | 0.048326 | 0.074740 | 0.000779 | 0.000845 | 0.001606 |
| mp_with_index.test | RUN | 0.393931 | 4.686311 | 2.556372 | 0.002347 | 0.002257 | 0.002105 |
| mp_with_index_cx.test | RUN | 0.003360 | 0.017056 | 0.024968 | 0.000761 | 0.000831 | 0.001572 |
| mp_from_sequence.test | RUN | 0.175626 | 1.233482 | 0.655008 | 0.001820 | 0.001544 | 0.001558 |
| mp_from_sequence_2.test | RUN | 0.178275 | 1.404974 | 0.720875 | 0.001568 | 0.001722 | 0.001650 |
| mp_from_sequence_3.test | RUN | 0.145796 | 0.647306 | 0.499325 | 0.001706 | 0.001765 | 0.001728 |
| mp_min_element.test | RUN | 0.150329 | 0.595947 | 0.439948 | 0.001735 | 0.001860 | 0.001513 |
| mp_min_element_2.test | RUN | 0.022786 | 0.050740 | 0.075948 | 0.000536 | 0.000801 | 0.001784 |
| mp_min_element_q.test | RUN | 0.145534 | 0.570232 | 0.483322 | 0.001513 | 0.001613 | 0.001694 |
| mp_min_element_q_2.test | RUN | 0.022908 | 0.048261 | 0.071784 | 0.000818 | 0.000688 | 0.001720 |
| mp_max_element.test | RUN | 0.147063 | 0.568169 | 0.473945 | 0.001690 | 0.001880 | 0.001645 |
| mp_max_element_2.test | RUN | 0.023929 | 0.048288 | 0.075562 | 0.000591 | 0.000818 | 0.001674 |
| mp_max_element_q.test | RUN | 0.150703 | 0.589375 | 0.448612 | 0.001760 | 0.001840 | 0.001686 |
| mp_max_element_q_2.test | RUN | 0.024150 | 0.049993 | 0.066598 | 0.001947 | 0.000846 | 0.001685 |
| mp_nth_element.test | RUN | 0.206184 | 0.806018 | 0.587178 | 0.001755 | 0.001608 | 0.001322 |
| mp_nth_element_q.test | RUN | 0.205724 | 0.795090 | 0.593687 | 0.001653 | 0.001726 | 0.001603 |
| mp_back.test | RUN | 0.163498 | 0.668937 | 0.514889 | 0.001788 | 0.001759 | 0.001512 |
| mp_back_2.test | RUN | 0.023279 | 0.048628 | 0.073074 | 0.000581 | 0.000663 | 0.001426 |
| mp_pop_back.test | RUN | 0.428061 | 4.512260 | 1.217868 | 0.001598 | 0.001789 | 0.001751 |
| mp_pop_back_2.test | RUN | 0.025123 | 0.048518 | 0.069738 | 0.000820 | 0.000688 | 0.001640 |
| mp_flatten.test | RUN | 0.190163 | 1.642208 | 0.794069 | 0.001694 | 0.001788 | 0.001760 |
| mp_rotate_left.test | RUN | 0.188505 | 1.764280 | 0.770875 | 0.001870 | 0.001757 | 0.001466 |
| mp_rotate_right.test | RUN | 0.186063 | 1.767094 | 0.780159 | 0.001522 | 0.001886 | 0.001672 |
| mp_power_set.test | RUN | 0.182492 | 1.593088 | 0.742346 | 0.001607 | 0.001827 | 0.001728 |
| mp_partial_sum.test | RUN | 0.254121 | 2.142156 | 0.874073 | 0.001543 | 0.001565 | 0.001526 |
| mp_iterate.test | RUN | 0.175426 | 0.652126 | 0.601754 | 0.001509 | 0.001840 | 0.001359 |
| mp_pairwise_fold.test | RUN | 0.182626 | 1.473024 | 0.760623 | 0.001400 | 0.001852 | 0.001713 |
| mp_pairwise_fold_q.test | RUN | 0.152904 | 0.459302 | 0.459148 | 0.001834 | 0.001688 | 0.001725 |
| mp_sliding_fold.test | RUN | 0.345230 | 2.773343 | 1.479364 | 0.001797 | 0.001854 | 0.001490 |
| mp_sliding_fold_q.test | RUN | 0.350106 | 2.801305 | 1.479303 | 0.001563 | 0.001616 | 0.001534 |
| mp_intersperse.test | RUN | 0.171957 | 1.053016 | 0.674557 | 0.001792 | 0.001820 | 0.001650 |
| mp_split.test | RUN | 0.261699 | 1.991448 | 0.949003 | 0.001729 | 0.001754 | 0.001660 |
| mp_join.test | RUN | 0.188342 | 1.651890 | 0.818043 | 0.001543 | 0.001848 | 0.001918 |
| integral.test | RUN | 0.155204 | 0.755729 | 0.509552 | 0.001821 | 0.001876 | 0.001708 |
| mp_value.test | RUN | 0.010484 | 0.026917 | 0.039945 | 0.000574 | 0.000792 | 0.001586 |
| mp_identity.test | RUN | 0.141903 | 0.701840 | 0.490500 | 0.001605 | 0.001562 | 0.001704 |
| mp_inherit.test | RUN | 0.140207 | 0.497426 | 0.434432 | 0.001611 | 0.001763 | 0.001735 |
| mp_if.test | RUN | 0.143513 | 0.572970 | 0.437870 | 0.001665 | 0.001841 | 0.001368 |
| mp_if_sf.test | RUN | 0.134866 | 0.424251 | 0.415872 | 0.001926 | 0.001586 | 0.001694 |
| mp_eval_if.test | RUN | 0.147419 | 0.606529 | 0.463815 | 0.001625 | 0.001670 | 0.001617 |
| mp_eval_if_sf.test | RUN | 0.146626 | 0.423996 | 0.397185 | 0.001536 | 0.001625 | 0.001693 |
| mp_valid.test | RUN | 0.144866 | 0.441093 | 0.404782 | 0.001472 | 0.001891 | 0.001687 |
| mp_defer.test | RUN | 0.148957 | 0.716861 | 0.508250 | 0.001954 | 0.001822 | 0.001735 |
| mp_quote.test | RUN | 0.151146 | 0.743797 | 0.535524 | 0.001798 | 0.001812 | 0.001795 |
| mp_invoke_q.test | RUN | 0.168159 | 0.963552 | 0.568487 | 0.001420 | 0.001910 | 0.001470 |
| mp_invoke_q_sf.test | RUN | 0.147756 | 0.418745 | 0.401709 | 0.001436 | 0.001785 | 0.001349 |
| mp_quote_trait.test | RUN | 0.152409 | 0.804389 | 0.542393 | 0.001748 | 0.001449 | 0.001765 |
| mp_cond.test | RUN | 0.146272 | 0.508765 | 0.461366 | 0.001833 | 0.001538 | 0.001432 |
| mp_cond_sf.test | RUN | 0.142206 | 0.427447 | 0.407694 | 0.001557 | 0.001676 | 0.001552 |
| mp_not_fn.test | RUN | 0.138909 | 0.422892 | 0.414600 | 0.001524 | 0.001701 | 0.001470 |
| mp_eval_if_not.test | RUN | 0.150215 | 0.594079 | 0.453980 | 0.001758 | 0.001786 | 0.001718 |
| mp_eval_or.test | RUN | 0.140884 | 0.327195 | 0.420882 | 0.001550 | 0.001738 | 0.001568 |
| mp_compose.test | RUN | 0.155752 | 0.983635 | 0.535624 | 0.001549 | 0.001754 | 0.001536 |
| mp_valid_and_true.test | RUN | 0.135651 | 0.509722 | 0.427425 | 0.001520 | 0.001760 | 0.001423 |
| mp_compose_sf.test | COMPILE | 0.033901 | 0.060547 | 0.097625 | — | — | — |
| integer_sequence.test | RUN | 0.168541 | 0.996159 | 0.628388 | 0.001646 | 0.001825 | 0.001660 |
| tuple_for_each.test | RUN | 0.151708 | 0.359203 | 0.434159 | 0.001524 | 0.001523 | 0.001526 |
| tuple_for_each_cx.test | COMPILE | 0.028521 | 0.055684 | 0.081748 | — | — | — |
| tuple_apply.test | RUN | 0.156361 | 0.367409 | 0.458104 | 0.001633 | 0.001828 | 0.001532 |
| tuple_apply_cx.test | COMPILE | 0.042273 | 0.077248 | 0.107648 | — | — | — |
| construct_from_tuple.test | RUN | 0.157298 | 0.397209 | 0.431663 | 0.001820 | 0.001696 | 0.001447 |
| construct_from_tuple_cx.test | COMPILE | 0.041636 | 0.076798 | 0.102091 | — | — | — |
| tuple_transform.test | RUN | 0.234298 | 0.832737 | 0.850929 | 0.001671 | 0.001560 | 0.001476 |
| tuple_transform_2.test | RUN | 0.206423 | 0.597681 | 0.767733 | 0.001524 | 0.001804 | 0.001673 |
| tuple_transform_cx.test | COMPILE | 0.034701 | 0.072111 | 0.107633 | — | — | — |
| mp_set_contains.test | RUN | 0.151767 | 0.545421 | 0.436480 | 0.001618 | 0.001460 | 0.001448 |
| mp_set_push_back.test | RUN | 0.184476 | 1.633568 | 0.760136 | 0.001790 | 0.001758 | 0.001770 |
| mp_set_push_front.test | RUN | 0.244119 | 1.900852 | 0.868679 | 0.001427 | 0.001848 | 0.001513 |
| mp_is_set.test | RUN | 0.143900 | 0.506679 | 0.452292 | 0.001718 | 0.001841 | 0.001682 |
| mp_set_union.test | RUN | 0.173643 | 1.358811 | 0.708701 | 0.001570 | 0.001882 | 0.001386 |
| mp_set_union_sf.test | RUN | 0.144393 | 0.429981 | 0.424912 | 0.001847 | 0.001894 | 0.001574 |
| mp_set_difference.test | RUN | 0.170292 | 1.100487 | 0.611594 | 0.001451 | 0.001704 | 0.001538 |
| mp_set_difference_sf.test | RUN | 0.147732 | 0.417848 | 0.415164 | 0.001677 | 0.001795 | 0.001548 |
| mp_set_intersection.test | RUN | 0.166741 | 1.086244 | 0.598384 | 0.001666 | 0.001658 | 0.001691 |
| mp_set_intersection_sf.test | RUN | 0.150127 | 0.419553 | 0.414338 | 0.001778 | 0.001778 | 0.001523 |
| mp_all.test | RUN | 0.149654 | 0.539305 | 0.426748 | 0.001660 | 0.001746 | 0.001692 |
| mp_all_2.test | RUN | 0.457621 | 1.173021 | 1.005735 | 0.001758 | 0.001942 | 0.001784 |
| mp_and.test | RUN | 0.154710 | 0.541863 | 0.431766 | 0.001831 | 0.001573 | 0.001474 |
| mp_any.test | RUN | 0.150521 | 0.544111 | 0.441085 | 0.001898 | 0.001721 | 0.001829 |
| mp_any_2.test | RUN | 0.455911 | 1.182034 | 1.015103 | 0.001682 | 0.001585 | 0.001376 |
| mp_or.test | RUN | 0.152224 | 0.580317 | 0.433735 | 0.001748 | 0.001782 | 0.001798 |
| mp_same.test | RUN | 0.299193 | 0.940481 | 0.698025 | 0.001602 | 0.001810 | 0.001614 |
| mp_plus.test | RUN | 0.150186 | 0.609412 | 0.499789 | 0.001475 | 0.001572 | 0.001533 |
| mp_less.test | RUN | 0.146721 | 0.519355 | 0.431932 | 0.001734 | 0.001596 | 0.001646 |
| mp_min.test | RUN | 0.144082 | 0.468651 | 0.434067 | 0.001660 | 0.001658 | 0.001365 |
| mp_max.test | RUN | 0.143174 | 0.530809 | 0.439962 | 0.001557 | 0.001630 | 0.001370 |
| mp_similar.test | RUN | 0.145093 | 0.521281 | 0.435680 | 0.001575 | 0.001648 | 0.001719 |
| mp_map_find.test | RUN | 0.167438 | 0.944631 | 0.566732 | 0.001904 | 0.001537 | 0.001626 |
| mp_map_find_2.test | RUN | 0.161692 | 0.369832 | 0.503790 | 0.001576 | 0.001813 | 0.001411 |
| mp_map_find_3.test | RUN | 0.166334 | 0.368310 | 0.491583 | 0.001635 | 0.001581 | 0.001466 |
| mp_map_find_4.test | RUN | 0.153498 | 0.345138 | 0.438588 | 0.001580 | 0.001569 | 0.001345 |
| mp_map_contains.test | RUN | 0.154660 | 0.530222 | 0.448394 | 0.001816 | 0.001850 | 0.001658 |
| mp_map_insert.test | RUN | 0.199443 | 1.858025 | 0.809949 | 0.001916 | 0.001804 | 0.001638 |
| mp_map_replace.test | RUN | 0.266763 | 2.088896 | 0.959941 | 0.001828 | 0.001918 | 0.001824 |
| mp_map_erase.test | RUN | 0.189227 | 1.543106 | 0.798679 | 0.001832 | 0.001802 | 0.001518 |
| mp_map_update.test | RUN | 0.175077 | 1.031233 | 0.618651 | 0.001531 | 0.001808 | 0.001367 |
| mp_map_update_q.test | RUN | 0.171574 | 1.014347 | 0.617166 | 0.001691 | 0.001806 | 0.001456 |
| mp_map_keys.test | RUN | 0.171211 | 0.884299 | 0.596849 | 0.001811 | 0.001811 | 0.001020 |
| mp_is_map.test | RUN | 0.156480 | 0.541931 | 0.470867 | 0.001620 | 0.001524 | 0.001635 |
| mp_bind.test | RUN | 0.184174 | 1.563269 | 0.712290 | 0.001651 | 0.001638 | 0.001669 |
| mp_bind_q.test | RUN | 0.172371 | 0.960846 | 0.559238 | 0.001672 | 0.001443 | 0.001751 |
| mp_bind_front.test | RUN | 0.165330 | 1.046121 | 0.560250 | 0.001714 | 0.001444 | 0.001402 |
| mp_bind_back.test | RUN | 0.165199 | 1.068834 | 0.557375 | 0.001740 | 0.001762 | 0.001288 |
| mp_lambda.test | RUN | 0.358467 | 3.332083 | 1.536694 | 0.001718 | 0.001364 | 0.001571 |
| mpl.test | RUN | 0.318608 | 0.885408 | 1.210274 | 0.001649 | 0.001872 | 0.001664 |
| mpl_list.test | RUN | 0.182580 | 0.649143 | 0.551356 | 0.001776 | 0.001847 | 0.001752 |
| mpl_tuple.test | RUN | 0.190314 | 0.655479 | 0.546159 | 0.001820 | 0.001545 | 0.001284 |
| version.test | RUN | 0.093326 | 0.228046 | 0.295386 | 0.001722 | 0.001873 | 0.001388 |
| mp11_version.test | RUN | 0.116310 | 0.331559 | 0.326257 | 0.001721 | 0.001750 | 0.001339 |
| list_version.test | RUN | 0.099756 | 0.296282 | 0.269903 | 0.001443 | 0.001760 | 0.001670 |
| algorithm_version.test | RUN | 0.106777 | 0.238700 | 0.308323 | 0.001684 | 0.001588 | 0.001550 |
| integral_version.test | RUN | 0.093813 | 0.218346 | 0.284799 | 0.001719 | 0.001635 | 0.001355 |
| utility_version.test | RUN | 0.093339 | 0.231522 | 0.267695 | 0.001661 | 0.001648 | 0.001438 |
| function_version.test | RUN | 0.094622 | 0.221970 | 0.277670 | 0.001440 | 0.001756 | 0.001522 |
| map_version.test | RUN | 0.105816 | 0.240430 | 0.308663 | 0.001343 | 0.001748 | 0.001606 |
| set_version.test | RUN | 0.093910 | 0.229052 | 0.292367 | 0.001647 | 0.001784 | 0.001312 |
| bind_version.test | RUN | 0.101173 | 0.244180 | 0.291302 | 0.001799 | 0.001767 | 0.001553 |
| integer_sequence_version.test | RUN | 0.089108 | 0.231804 | 0.270413 | 0.001558 | 0.001774 | 0.001265 |
| tuple_version.test | RUN | 0.101753 | 0.238792 | 0.192484 | 0.001399 | 0.001858 | 0.001003 |
| mpl_version.test | RUN | 0.102956 | 0.228949 | 0.287668 | 0.001292 | 0.001395 | 0.001264 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.014× | 0.997×, 1.030× | 1.009× |
| clang | 1.059×† | 1.092×, 1.026× | 1.031× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52429661755).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.000850s | 0.000812s | 0.000837s | byte equality observed |
| bind_version.test | 7 | 0.000854s | 0.000821s | 0.000871s | byte equality observed |
| construct_from_tuple.test | 9 | 0.000846s | 0.000827s | 0.000856s | byte equality observed |
| function_version.test | 10 | 0.000847s | 0.000838s | 0.000855s | byte equality observed |
| integer_sequence.test | 10 | 0.000845s | 0.000834s | 0.000845s | byte equality observed |
| integer_sequence_version.test | 10 | 0.000851s | 0.000824s | 0.000902s | byte equality observed |
| integral.test | 10 | 0.000849s | 0.000849s | 0.000882s | byte equality observed |
| integral_version.test | 10 | 0.000847s | 0.000842s | 0.000883s | byte equality observed |
| list_version.test | 10 | 0.000843s | 0.000834s | 0.000861s | byte equality observed |
| map_version.test | 10 | 0.000846s | 0.000833s | 0.000877s | byte equality observed |
| mp11_version.test | 10 | 0.000855s | 0.000854s | 0.000869s | byte equality observed |
| mp_all.test | 10 | 0.000853s | 0.000863s | 0.000866s | byte equality observed |
| mp_all_2.test | 10 | 0.000841s | 0.000854s | 0.000868s | byte equality observed |
| mp_all_of.test | 10 | 0.000889s | 0.000857s | 0.000865s | byte equality observed |
| mp_all_of_q.test | 10 | 0.000875s | 0.000875s | 0.000858s | byte equality observed |
| mp_and.test | 10 | 0.000874s | 0.000854s | 0.000878s | byte equality observed |
| mp_any.test | 10 | 0.000874s | 0.000856s | 0.000912s | byte equality observed |
| mp_any_2.test | 10 | 0.000869s | 0.000874s | 0.000888s | byte equality observed |
| mp_any_of.test | 9 | 0.000886s | 0.000850s | 0.000894s | byte equality observed |
| mp_any_of_q.test | 10 | 0.000872s | 0.000866s | 0.000887s | byte equality observed |
| mp_append.test | 9 | 0.000872s | 0.000874s | 0.000891s | byte equality observed |
| mp_append_2.test | 10 | 0.000920s | 0.000887s | 0.000887s | byte equality observed |
| mp_append_3.test | 10 | 0.000412s | 0.000401s | 0.000863s | byte equality observed |
| mp_append_sf.test | 9 | 0.000889s | 0.000857s | 0.000855s | byte equality observed |
| mp_apply_q.test | 7 | 0.000875s | 0.000896s | 0.000875s | byte equality observed |
| mp_apply_q_sf.test | 7 | 0.000885s | 0.000869s | 0.000901s | byte equality observed |
| mp_assign.test | 8 | 0.000886s | 0.000883s | 0.000874s | byte equality observed |
| mp_assign_2.test | 10 | 0.000414s | 0.000415s | 0.000844s | byte equality observed |
| mp_at.test | 9 | 0.000896s | 0.000887s | 0.000881s | byte equality observed |
| mp_at_2.test | 10 | 0.000415s | 0.000420s | 0.000843s | byte equality observed |
| mp_at_sf.test | 10 | 0.000889s | 0.000878s | 0.000876s | byte equality observed |
| mp_back.test | 9 | 0.000891s | 0.000869s | 0.000877s | byte equality observed |
| mp_back_2.test | 10 | 0.000423s | 0.000420s | 0.000855s | byte equality observed |
| mp_bind.test | 10 | 0.000877s | 0.000879s | 0.000881s | byte equality observed |
| mp_bind_back.test | 9 | 0.000882s | 0.000863s | 0.000879s | byte equality observed |
| mp_bind_front.test | 10 | 0.000870s | 0.000860s | 0.000881s | byte equality observed |
| mp_bind_q.test | 9 | 0.000877s | 0.000897s | 0.000888s | byte equality observed |
| mp_clear.test | 10 | 0.000895s | 0.000865s | 0.000906s | byte equality observed |
| mp_clear_2.test | 10 | 0.000418s | 0.000409s | 0.000872s | byte equality observed |
| mp_compose.test | 10 | 0.000878s | 0.000866s | 0.000866s | byte equality observed |
| mp_cond.test | 10 | 0.000863s | 0.000872s | 0.000872s | byte equality observed |
| mp_cond_sf.test | 10 | 0.000868s | 0.000859s | 0.000885s | byte equality observed |
| mp_contains.test | 10 | 0.000858s | 0.000874s | 0.000868s | byte equality observed |
| mp_copy_if.test | 10 | 0.000882s | 0.000866s | 0.000859s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.000879s | 0.000870s | 0.000859s | byte equality observed |
| mp_count.test | 10 | 0.000870s | 0.000883s | 0.000881s | byte equality observed |
| mp_count_if.test | 10 | 0.000875s | 0.000868s | 0.000867s | byte equality observed |
| mp_count_if_q.test | 10 | 0.000872s | 0.000859s | 0.000903s | byte equality observed |
| mp_defer.test | 10 | 0.000874s | 0.000864s | 0.000882s | byte equality observed |
| mp_drop.test | 10 | 0.000884s | 0.000872s | 0.000869s | byte equality observed |
| mp_drop_2.test | 10 | 0.000420s | 0.000415s | 0.000860s | byte equality observed |
| mp_empty.test | 10 | 0.000875s | 0.000860s | 0.000873s | byte equality observed |
| mp_empty_2.test | 10 | 0.000416s | 0.000408s | 0.000866s | byte equality observed |
| mp_erase.test | 10 | 0.000915s | 0.000883s | 0.000864s | byte equality observed |
| mp_erase_2.test | 10 | 0.000417s | 0.000403s | 0.000855s | byte equality observed |
| mp_eval_if.test | 10 | 0.000874s | 0.000869s | 0.000874s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.000881s | 0.000870s | 0.000877s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.000865s | 0.000882s | 0.000888s | byte equality observed |
| mp_eval_or.test | 10 | 0.000868s | 0.000857s | 0.000867s | byte equality observed |
| mp_fill.test | 10 | 0.000886s | 0.000874s | 0.000871s | byte equality observed |
| mp_fill_2.test | 10 | 0.000414s | 0.000400s | 0.000865s | byte equality observed |
| mp_filter.test | 10 | 0.000866s | 0.000854s | 0.000883s | byte equality observed |
| mp_find.test | 10 | 0.000874s | 0.000870s | 0.000878s | byte equality observed |
| mp_find_if.test | 10 | 0.000868s | 0.000868s | 0.000871s | byte equality observed |
| mp_find_if_q.test | 10 | 0.000879s | 0.000854s | 0.000878s | byte equality observed |
| mp_flatten.test | 10 | 0.000870s | 0.000901s | 0.000876s | byte equality observed |
| mp_fold.test | 10 | 0.000899s | 0.000868s | 0.000889s | byte equality observed |
| mp_fold_q.test | 10 | 0.000874s | 0.000876s | 0.000861s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.000872s | 0.000859s | 0.000889s | byte equality observed |
| mp_for_each.test | 10 | 0.000871s | 0.000865s | 0.000873s | byte equality observed |
| mp_from_sequence.test | 10 | 0.000870s | 0.000876s | 0.000885s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.000888s | 0.000881s | 0.000863s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.000862s | 0.000912s | 0.000871s | byte equality observed |
| mp_front.test | 10 | 0.000883s | 0.000895s | 0.000864s | byte equality observed |
| mp_front_2.test | 10 | 0.000404s | 0.000424s | 0.000839s | byte equality observed |
| mp_identity.test | 10 | 0.000852s | 0.000885s | 0.000875s | byte equality observed |
| mp_if.test | 10 | 0.000883s | 0.000870s | 0.000858s | byte equality observed |
| mp_if_sf.test | 10 | 0.000864s | 0.000870s | 0.000893s | byte equality observed |
| mp_inherit.test | 10 | 0.000860s | 0.000866s | 0.000877s | byte equality observed |
| mp_insert.test | 10 | 0.000894s | 0.000887s | 0.000863s | byte equality observed |
| mp_insert_2.test | 10 | 0.000411s | 0.000402s | 0.000855s | byte equality observed |
| mp_intersperse.test | 10 | 0.000873s | 0.000873s | 0.000875s | byte equality observed |
| mp_invoke_q.test | 10 | 0.000859s | 0.000886s | 0.000904s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.000872s | 0.000876s | 0.000848s | byte equality observed |
| mp_iota.test | 10 | 0.000866s | 0.000884s | 0.000882s | byte equality observed |
| mp_iota_2.test | 10 | 0.000883s | 0.000889s | 0.000871s | byte equality observed |
| mp_is_list.test | 10 | 0.000874s | 0.000850s | 0.000872s | byte equality observed |
| mp_is_map.test | 10 | 0.000872s | 0.000850s | 0.000868s | byte equality observed |
| mp_is_set.test | 10 | 0.000863s | 0.000881s | 0.000891s | byte equality observed |
| mp_is_value_list.test | 10 | 0.000858s | 0.000872s | 0.000901s | byte equality observed |
| mp_iterate.test | 10 | 0.000868s | 0.000869s | 0.000867s | byte equality observed |
| mp_join.test | 10 | 0.000881s | 0.000858s | 0.000876s | byte equality observed |
| mp_lambda.test | 10 | 0.000889s | 0.000889s | 0.000869s | byte equality observed |
| mp_less.test | 10 | 0.000862s | 0.000873s | 0.000882s | byte equality observed |
| mp_list_c.test | 10 | 0.000879s | 0.000877s | 0.000885s | byte equality observed |
| mp_list_v.test | 10 | 0.000407s | 0.000412s | 0.000867s | byte equality observed |
| mp_map_contains.test | 10 | 0.000888s | 0.000877s | 0.000880s | byte equality observed |
| mp_map_erase.test | 10 | 0.000871s | 0.000885s | 0.000908s | byte equality observed |
| mp_map_find.test | 10 | 0.000890s | 0.000858s | 0.000883s | byte equality observed |
| mp_map_find_2.test | 10 | 0.000870s | 0.000875s | 0.000884s | byte equality observed |
| mp_map_find_3.test | 10 | 0.000866s | 0.000883s | 0.000876s | byte equality observed |
| mp_map_find_4.test | 10 | 0.000868s | 0.000869s | 0.000893s | byte equality observed |
| mp_map_insert.test | 10 | 0.000875s | 0.000896s | 0.000891s | byte equality observed |
| mp_map_keys.test | 10 | 0.000885s | 0.000873s | 0.000876s | byte equality observed |
| mp_map_replace.test | 10 | 0.000907s | 0.000875s | 0.000903s | byte equality observed |
| mp_map_update.test | 10 | 0.000909s | 0.000890s | 0.000882s | byte equality observed |
| mp_map_update_q.test | 10 | 0.000896s | 0.000870s | 0.000886s | byte equality observed |
| mp_max.test | 10 | 0.000889s | 0.000903s | 0.000901s | byte equality observed |
| mp_max_element.test | 10 | 0.000888s | 0.000888s | 0.000881s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000422s | 0.000410s | 0.000844s | byte equality observed |
| mp_max_element_q.test | 10 | 0.000900s | 0.000880s | 0.000876s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000417s | 0.000418s | 0.000856s | byte equality observed |
| mp_min.test | 10 | 0.000874s | 0.000864s | 0.000891s | byte equality observed |
| mp_min_element.test | 10 | 0.000893s | 0.000871s | 0.000872s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000418s | 0.000407s | 0.000866s | byte equality observed |
| mp_min_element_q.test | 10 | 0.000895s | 0.000862s | 0.000869s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000410s | 0.000415s | 0.000849s | byte equality observed |
| mp_none_of.test | 10 | 0.000860s | 0.000884s | 0.000859s | byte equality observed |
| mp_none_of_q.test | 10 | 0.000881s | 0.000876s | 0.000876s | byte equality observed |
| mp_not_fn.test | 10 | 0.000870s | 0.000857s | 0.000879s | byte equality observed |
| mp_nth_element.test | 10 | 0.000881s | 0.000861s | 0.000894s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.000867s | 0.000878s | 0.000866s | byte equality observed |
| mp_or.test | 10 | 0.000865s | 0.000864s | 0.000868s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.000877s | 0.000856s | 0.000894s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.000863s | 0.000852s | 0.000892s | byte equality observed |
| mp_partial_sum.test | 10 | 0.000906s | 0.000860s | 0.000859s | byte equality observed |
| mp_partition.test | 10 | 0.000865s | 0.000886s | 0.000869s | byte equality observed |
| mp_partition_q.test | 10 | 0.000875s | 0.000860s | 0.000851s | byte equality observed |
| mp_plus.test | 10 | 0.000862s | 0.000876s | 0.000891s | byte equality observed |
| mp_pop_back.test | 10 | 0.000881s | 0.000890s | 0.000864s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000414s | 0.000413s | 0.000846s | byte equality observed |
| mp_pop_front.test | 10 | 0.000874s | 0.000873s | 0.000863s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000414s | 0.000403s | 0.000850s | byte equality observed |
| mp_power_set.test | 10 | 0.000864s | 0.000855s | 0.000874s | byte equality observed |
| mp_product.test | 10 | 0.000878s | 0.000863s | 0.000866s | byte equality observed |
| mp_push_back.test | 10 | 0.000878s | 0.000863s | 0.000862s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000407s | 0.000411s | 0.000835s | byte equality observed |
| mp_push_front.test | 10 | 0.000878s | 0.000876s | 0.000875s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000420s | 0.000417s | 0.000848s | byte equality observed |
| mp_quote.test | 10 | 0.000884s | 0.000865s | 0.000877s | byte equality observed |
| mp_quote_trait.test | 10 | 0.000883s | 0.000882s | 0.000869s | byte equality observed |
| mp_remove.test | 10 | 0.000880s | 0.000850s | 0.000880s | byte equality observed |
| mp_remove_if.test | 10 | 0.000878s | 0.000876s | 0.000858s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.000875s | 0.000868s | 0.000860s | byte equality observed |
| mp_rename.test | 10 | 0.000905s | 0.000867s | 0.000855s | byte equality observed |
| mp_rename_2.test | 10 | 0.000429s | 0.000411s | 0.000834s | byte equality observed |
| mp_rename_v.test | 10 | 0.000419s | 0.000427s | 0.000858s | byte equality observed |
| mp_repeat.test | 10 | 0.000883s | 0.000879s | 0.000878s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000419s | 0.000405s | 0.000847s | byte equality observed |
| mp_repeat_3.test | 10 | 0.000870s | 0.000843s | 0.000872s | byte equality observed |
| mp_replace.test | 10 | 0.000884s | 0.000865s | 0.000852s | byte equality observed |
| mp_replace_at.test | 10 | 0.000877s | 0.000877s | 0.000869s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.000869s | 0.000853s | 0.000882s | byte equality observed |
| mp_replace_front.test | 10 | 0.000876s | 0.000856s | 0.000854s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000418s | 0.000407s | 0.000837s | byte equality observed |
| mp_replace_if.test | 10 | 0.000866s | 0.000871s | 0.000889s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.000885s | 0.000850s | 0.000880s | byte equality observed |
| mp_replace_second.test | 10 | 0.000878s | 0.000868s | 0.000876s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000421s | 0.000409s | 0.000866s | byte equality observed |
| mp_replace_third.test | 10 | 0.000874s | 0.000866s | 0.000881s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000410s | 0.000402s | 0.000869s | byte equality observed |
| mp_reverse.test | 10 | 0.000902s | 0.000873s | 0.000869s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.000884s | 0.000869s | 0.000879s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.000877s | 0.000850s | 0.000885s | byte equality observed |
| mp_rotate_left.test | 10 | 0.000873s | 0.000863s | 0.000876s | byte equality observed |
| mp_rotate_right.test | 10 | 0.000887s | 0.000852s | 0.000912s | byte equality observed |
| mp_same.test | 10 | 0.000888s | 0.000844s | 0.000867s | byte equality observed |
| mp_second.test | 10 | 0.000875s | 0.000857s | 0.000869s | byte equality observed |
| mp_second_2.test | 10 | 0.000413s | 0.000414s | 0.000855s | byte equality observed |
| mp_set_contains.test | 10 | 0.000865s | 0.000857s | 0.000860s | byte equality observed |
| mp_set_difference.test | 10 | 0.000877s | 0.000859s | 0.000856s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.000875s | 0.000867s | 0.000862s | byte equality observed |
| mp_set_intersection.test | 10 | 0.000887s | 0.000861s | 0.000876s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.000877s | 0.000868s | 0.000860s | byte equality observed |
| mp_set_push_back.test | 10 | 0.000876s | 0.000885s | 0.000879s | byte equality observed |
| mp_set_push_front.test | 10 | 0.000885s | 0.000875s | 0.000871s | byte equality observed |
| mp_set_union.test | 10 | 0.000882s | 0.000886s | 0.000881s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.000883s | 0.000859s | 0.000894s | byte equality observed |
| mp_similar.test | 10 | 0.000854s | 0.000868s | 0.000872s | byte equality observed |
| mp_size.test | 10 | 0.000870s | 0.000881s | 0.000873s | byte equality observed |
| mp_size_2.test | 10 | 0.000419s | 0.000409s | 0.000847s | byte equality observed |
| mp_slice.test | 10 | 0.000895s | 0.000893s | 0.000882s | byte equality observed |
| mp_slice_2.test | 10 | 0.000420s | 0.000411s | 0.000862s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.000874s | 0.000878s | 0.000902s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.000887s | 0.000874s | 0.000892s | byte equality observed |
| mp_sort.test | 10 | 0.000878s | 0.000864s | 0.000883s | byte equality observed |
| mp_sort_q.test | 10 | 0.000864s | 0.000848s | 0.000899s | byte equality observed |
| mp_split.test | 10 | 0.000898s | 0.000870s | 0.000890s | byte equality observed |
| mp_starts_with.test | 10 | 0.000886s | 0.000847s | 0.000879s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.000901s | 0.000840s | 0.000895s | byte equality observed |
| mp_take.test | 10 | 0.000891s | 0.000872s | 0.000871s | byte equality observed |
| mp_take_2.test | 10 | 0.000422s | 0.000411s | 0.000850s | byte equality observed |
| mp_third.test | 10 | 0.000888s | 0.000868s | 0.000868s | byte equality observed |
| mp_third_2.test | 10 | 0.000423s | 0.000409s | 0.000849s | byte equality observed |
| mp_transform.test | 10 | 0.000892s | 0.000900s | 0.000874s | byte equality observed |
| mp_transform_2.test | 10 | 0.000843s | 0.000830s | 0.000849s | byte equality observed |
| mp_transform_front.test | 10 | 0.000879s | 0.000854s | 0.000879s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000418s | 0.000415s | 0.000861s | byte equality observed |
| mp_transform_if.test | 10 | 0.000880s | 0.000856s | 0.000905s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.000887s | 0.000860s | 0.000873s | byte equality observed |
| mp_transform_q.test | 10 | 0.000897s | 0.000862s | 0.000890s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.000894s | 0.000859s | 0.000884s | byte equality observed |
| mp_transform_second.test | 10 | 0.000898s | 0.000873s | 0.000876s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000419s | 0.000395s | 0.000847s | byte equality observed |
| mp_transform_sf.test | 10 | 0.000893s | 0.000867s | 0.000888s | byte equality observed |
| mp_transform_third.test | 10 | 0.000886s | 0.000869s | 0.000883s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000412s | 0.000415s | 0.000851s | byte equality observed |
| mp_unique.test | 10 | 0.000897s | 0.000863s | 0.000865s | byte equality observed |
| mp_unique_if.test | 10 | 0.000882s | 0.000875s | 0.000864s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.000878s | 0.000877s | 0.000868s | byte equality observed |
| mp_valid.test | 10 | 0.000877s | 0.000870s | 0.000879s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.000875s | 0.000884s | 0.000906s | byte equality observed |
| mp_value.test | 10 | 0.000413s | 0.000416s | 0.000847s | byte equality observed |
| mp_with_index.test | 10 | 0.001309s | 0.001232s | 0.001188s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000409s | 0.000414s | 0.000868s | byte equality observed |
| mpl.test | 10 | 0.000907s | 0.000861s | 0.000874s | byte equality observed |
| mpl_list.test | 10 | 0.000888s | 0.000848s | 0.000900s | byte equality observed |
| mpl_tuple.test | 10 | 0.000888s | 0.000857s | 0.000870s | byte equality observed |
| mpl_version.test | 10 | 0.000887s | 0.000839s | 0.000867s | byte equality observed |
| set_version.test | 10 | 0.000898s | 0.000844s | 0.000860s | byte equality observed |
| tuple_apply.test | 10 | 0.000896s | 0.000864s | 0.000886s | byte equality observed |
| tuple_for_each.test | 10 | 0.000881s | 0.000857s | 0.000871s | byte equality observed |
| tuple_transform.test | 10 | 0.000889s | 0.000869s | 0.000874s | byte equality observed |
| tuple_transform_2.test | 10 | 0.000914s | 0.000873s | 0.000873s | byte equality observed |
| tuple_version.test | 10 | 0.000876s | 0.000877s | 0.000861s | byte equality observed |
| utility_version.test | 10 | 0.000882s | 0.000856s | 0.000869s | byte equality observed |
| version.test | 10 | 0.000896s | 0.000848s | 0.000885s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52429661755).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
