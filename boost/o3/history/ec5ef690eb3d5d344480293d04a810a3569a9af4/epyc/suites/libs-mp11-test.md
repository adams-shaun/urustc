# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.029749 | 0.057489 | 0.087227 | — | — | — |
| complex_h.test | COMPILE | 0.120744 | 0.245160 | 0.316109 | — | — | — |
| mp_size.test | RUN | 0.139430 | 0.765912 | 0.465505 | 0.001564 | 0.001789 | 0.001533 |
| mp_size_2.test | RUN | 0.012927 | 0.029635 | 0.043117 | 0.000739 | 0.000782 | 0.001643 |
| mp_empty.test | RUN | 0.133626 | 0.487673 | 0.432323 | 0.001402 | 0.001616 | 0.001596 |
| mp_empty_2.test | RUN | 0.013470 | 0.032446 | 0.042183 | 0.000603 | 0.000765 | 0.001587 |
| mp_assign.test | RUN | 0.141874 | 1.051526 | 0.544436 | 0.001574 | 0.001507 | 0.001534 |
| mp_assign_2.test | RUN | 0.013114 | 0.032582 | 0.045428 | 0.000562 | 0.000756 | 0.001200 |
| mp_clear.test | RUN | 0.132371 | 0.452540 | 0.401709 | 0.001552 | 0.001393 | 0.001622 |
| mp_clear_2.test | RUN | 0.013182 | 0.032473 | 0.045176 | 0.000699 | 0.000762 | 0.001812 |
| mp_front.test | RUN | 0.142533 | 0.715686 | 0.485660 | 0.001496 | 0.001725 | 0.001573 |
| mp_front_2.test | RUN | 0.012920 | 0.032643 | 0.043115 | 0.000614 | 0.000561 | 0.001600 |
| mp_pop_front.test | RUN | 0.137261 | 0.728807 | 0.485276 | 0.001368 | 0.001533 | 0.001670 |
| mp_pop_front_2.test | RUN | 0.012946 | 0.030190 | 0.044246 | 0.000545 | 0.000758 | 0.001447 |
| mp_second.test | RUN | 0.134273 | 0.457975 | 0.461955 | 0.001428 | 0.001686 | 0.001505 |
| mp_second_2.test | RUN | 0.013078 | 0.032039 | 0.049412 | 0.000560 | 0.000601 | 0.001573 |
| mp_third.test | RUN | 0.130669 | 0.454258 | 0.447831 | 0.001586 | 0.001526 | 0.001507 |
| mp_third_2.test | RUN | 0.013015 | 0.032084 | 0.044508 | 0.000585 | 0.000729 | 0.001368 |
| mp_push_front.test | RUN | 0.173552 | 1.635009 | 0.783878 | 0.001620 | 0.001764 | 0.001666 |
| mp_push_front_2.test | RUN | 0.012786 | 0.030970 | 0.046975 | 0.000720 | 0.000734 | 0.001308 |
| mp_push_back.test | RUN | 0.176446 | 1.615041 | 0.765916 | 0.001458 | 0.001702 | 0.001602 |
| mp_push_back_2.test | RUN | 0.013598 | 0.030028 | 0.045688 | 0.000568 | 0.000782 | 0.001604 |
| mp_rename.test | RUN | 0.165610 | 1.503700 | 0.668550 | 0.001587 | 0.001972 | 0.001546 |
| mp_rename_2.test | RUN | 0.013445 | 0.031625 | 0.046036 | 0.000765 | 0.000778 | 0.001428 |
| mp_append.test | RUN | 0.172443 | 1.703803 | 0.718447 | 0.001451 | 0.001604 | 0.001380 |
| mp_append_2.test | RUN | 0.370765 | 3.796493 | 0.991703 | 0.001640 | 0.001651 | 0.001591 |
| mp_append_3.test | RUN | 0.013258 | 0.032940 | 0.045882 | 0.000641 | 0.000789 | 0.001604 |
| mp_append_sf.test | RUN | 0.132622 | 0.415153 | 0.400517 | 0.001517 | 0.001606 | 0.001486 |
| mp_replace_front.test | RUN | 0.159059 | 1.212566 | 0.629285 | 0.001544 | 0.001764 | 0.001491 |
| mp_replace_front_2.test | RUN | 0.012696 | 0.030879 | 0.044793 | 0.000671 | 0.000824 | 0.001597 |
| mp_replace_second.test | RUN | 0.154439 | 0.761499 | 0.573790 | 0.001586 | 0.001552 | 0.001743 |
| mp_replace_second_2.test | RUN | 0.013216 | 0.031746 | 0.048640 | 0.000597 | 0.000820 | 0.001584 |
| mp_replace_third.test | RUN | 0.145376 | 0.641044 | 0.524955 | 0.001526 | 0.001709 | 0.001662 |
| mp_replace_third_2.test | RUN | 0.013010 | 0.031344 | 0.043755 | 0.000573 | 0.000629 | 0.001646 |
| mp_apply_q.test | RUN | 0.161182 | 1.528580 | 0.686327 | 0.001660 | 0.001576 | 0.001681 |
| mp_apply_q_sf.test | RUN | 0.136076 | 0.448264 | 0.390280 | 0.001655 | 0.001826 | 0.001683 |
| mp_is_list.test | RUN | 0.134427 | 0.564723 | 0.461690 | 0.001450 | 0.001843 | 0.001538 |
| mp_list_c.test | RUN | 0.134833 | 0.602903 | 0.488979 | 0.001517 | 0.001671 | 0.001456 |
| mp_transform_front.test | RUN | 0.156528 | 1.193919 | 0.580162 | 0.001640 | 0.001747 | 0.001520 |
| mp_transform_front_2.test | RUN | 0.012648 | 0.031846 | 0.046322 | 0.000506 | 0.000800 | 0.001225 |
| mp_transform_second.test | RUN | 0.151149 | 1.051554 | 0.521781 | 0.001475 | 0.001497 | 0.001528 |
| mp_transform_second_2.test | RUN | 0.013134 | 0.030210 | 0.045992 | 0.000667 | 0.000526 | 0.001615 |
| mp_transform_third.test | RUN | 0.144759 | 0.776589 | 0.475510 | 0.001408 | 0.001485 | 0.001484 |
| mp_transform_third_2.test | RUN | 0.012427 | 0.033456 | 0.047943 | 0.000599 | 0.000799 | 0.001476 |
| mp_list_v.test | RUN | 0.012552 | 0.030875 | 0.047606 | 0.000537 | 0.000827 | 0.001533 |
| mp_rename_v.test | RUN | 0.012575 | 0.030047 | 0.048267 | 0.000574 | 0.000762 | 0.001608 |
| mp_is_value_list.test | RUN | 0.127630 | 0.312435 | 0.394228 | 0.001626 | 0.001870 | 0.001716 |
| mp_transform.test | RUN | 0.322037 | 2.481713 | 1.279870 | 0.001632 | 0.001850 | 0.001580 |
| mp_transform_2.test | RUN | 0.122698 | 0.282344 | 0.355085 | 0.001337 | 0.003220 | 0.001519 |
| mp_transform_q.test | RUN | 0.314522 | 2.385778 | 1.232103 | 0.002374 | 0.001788 | 0.001533 |
| mp_transform_q_2.test | RUN | 0.320176 | 0.785977 | 1.544172 | 0.001610 | 0.001740 | 0.001548 |
| mp_transform_sf.test | RUN | 0.142447 | 0.435411 | 0.418389 | 0.001524 | 0.001552 | 0.001672 |
| mp_transform_if.test | RUN | 0.174032 | 1.182123 | 0.664633 | 0.001594 | 0.001608 | 0.001477 |
| mp_transform_if_q.test | RUN | 0.158866 | 1.174507 | 0.661825 | 0.001395 | 0.001443 | 0.001408 |
| mp_filter.test | RUN | 0.149848 | 0.708481 | 0.508326 | 0.001432 | 0.001560 | 0.001311 |
| mp_fill.test | RUN | 0.142103 | 0.535896 | 0.478275 | 0.001435 | 0.001664 | 0.001613 |
| mp_fill_2.test | RUN | 0.019368 | 0.046487 | 0.069577 | 0.000647 | 0.000773 | 0.001575 |
| mp_count.test | RUN | 0.269563 | 1.302068 | 0.739114 | 0.001481 | 0.001798 | 0.001438 |
| mp_count_if.test | RUN | 0.286860 | 1.340179 | 0.819209 | 0.001467 | 0.001653 | 0.001647 |
| mp_count_if_q.test | RUN | 0.143080 | 0.868041 | 0.460087 | 0.001438 | 0.001144 | 0.001656 |
| mp_contains.test | RUN | 0.134938 | 0.526447 | 0.441296 | 0.001367 | 0.001682 | 0.001628 |
| mp_starts_with.test | RUN | 0.139828 | 0.528528 | 0.467640 | 0.001452 | 0.001928 | 0.001779 |
| mp_starts_with_sf.test | RUN | 0.135339 | 0.451475 | 0.414556 | 0.001332 | 0.001782 | 0.001479 |
| mp_repeat.test | RUN | 0.180344 | 2.064358 | 0.868267 | 0.001466 | 0.001551 | 0.001792 |
| mp_repeat_2.test | RUN | 0.021936 | 0.046345 | 0.072288 | 0.000577 | 0.000841 | 0.001879 |
| mp_repeat_3.test | RUN | 0.194915 | 0.279955 | 0.437003 | 0.001796 | 0.001727 | 0.001533 |
| mp_product.test | RUN | 0.184023 | 1.229115 | 0.640530 | 0.001454 | 0.001738 | 0.001524 |
| mp_drop.test | RUN | 0.195430 | 1.551521 | 0.714072 | 0.001370 | 0.001432 | 0.001789 |
| mp_drop_2.test | RUN | 0.024738 | 0.047074 | 0.076305 | 0.000584 | 0.000765 | 0.001657 |
| mp_iota.test | RUN | 0.164637 | 1.284147 | 0.663805 | 0.001508 | 0.001596 | 0.001519 |
| mp_iota_2.test | RUN | 0.170570 | 1.545269 | 0.748723 | 0.001512 | 0.001660 | 0.001521 |
| mp_at.test | RUN | 0.144531 | 0.681858 | 0.490760 | 0.001498 | 0.001647 | 0.001574 |
| mp_at_2.test | RUN | 0.022304 | 0.043875 | 0.073772 | 0.000680 | 0.000702 | 0.001690 |
| mp_at_sf.test | RUN | 0.136684 | 0.436438 | 0.440130 | 0.001444 | 0.001708 | 0.001772 |
| mp_take.test | RUN | 0.214371 | 2.026362 | 0.808190 | 0.001717 | 0.001631 | 0.001666 |
| mp_take_2.test | RUN | 0.021894 | 0.046503 | 0.070420 | 0.000576 | 0.000756 | 0.001231 |
| mp_slice.test | RUN | 0.269549 | 2.101984 | 1.100255 | 0.001630 | 0.001735 | 0.001606 |
| mp_slice_2.test | RUN | 0.023063 | 0.046670 | 0.073280 | 0.000573 | 0.000733 | 0.001722 |
| mp_replace.test | RUN | 0.167325 | 1.043552 | 0.706200 | 0.001604 | 0.001643 | 0.001303 |
| mp_replace_if.test | RUN | 0.161065 | 0.930668 | 0.624682 | 0.001473 | 0.001664 | 0.001482 |
| mp_replace_if_q.test | RUN | 0.158779 | 0.921040 | 0.635934 | 0.001311 | 0.001713 | 0.001511 |
| mp_copy_if.test | RUN | 0.164204 | 1.254944 | 0.585829 | 0.001736 | 0.001742 | 0.001467 |
| mp_copy_if_q.test | RUN | 0.162449 | 1.283696 | 0.609567 | 0.001418 | 0.001664 | 0.001504 |
| mp_remove.test | RUN | 0.160441 | 0.872285 | 0.588806 | 0.001523 | 0.001692 | 0.001442 |
| mp_remove_if.test | RUN | 0.168344 | 1.369451 | 0.609199 | 0.001445 | 0.001819 | 0.001432 |
| mp_remove_if_q.test | RUN | 0.166817 | 1.367695 | 0.625178 | 0.001600 | 0.001381 | 0.001598 |
| mp_partition.test | RUN | 0.165362 | 1.281682 | 0.678336 | 0.001360 | 0.001609 | 0.001339 |
| mp_partition_q.test | RUN | 0.166022 | 1.313254 | 0.692174 | 0.001171 | 0.001822 | 0.001569 |
| mp_sort.test | RUN | 0.154607 | 0.931475 | 0.591529 | 0.001491 | 0.001821 | 0.001527 |
| mp_sort_q.test | RUN | 0.162951 | 0.925953 | 0.594784 | 0.001602 | 0.001712 | 0.001584 |
| mp_find.test | RUN | 0.153482 | 1.008175 | 0.490100 | 0.001599 | 0.001844 | 0.001491 |
| mp_find_if.test | RUN | 0.152611 | 0.914495 | 0.477569 | 0.001524 | 0.001840 | 0.001641 |
| mp_find_if_q.test | RUN | 0.169249 | 1.024200 | 0.571319 | 0.001392 | 0.001811 | 0.001542 |
| mp_reverse.test | RUN | 0.306386 | 2.764878 | 1.144759 | 0.001576 | 0.001601 | 0.001748 |
| mp_fold.test | RUN | 0.527047 | 2.194882 | 3.043856 | 0.001520 | 0.001799 | 0.001622 |
| mp_fold_q.test | RUN | 0.154689 | 0.935928 | 0.557586 | 0.001116 | 0.001766 | 0.001603 |
| mp_fold_q_sf.test | RUN | 0.139722 | 0.452265 | 0.420881 | 0.001448 | 0.001857 | 0.001633 |
| mp_reverse_fold.test | RUN | 0.272558 | 2.090247 | 0.806569 | 0.001636 | 0.001654 | 0.001594 |
| mp_reverse_fold_q.test | RUN | 0.154960 | 1.171013 | 0.589690 | 0.001404 | 0.001528 | 0.001723 |
| mp_unique.test | RUN | 0.152196 | 1.009019 | 0.576145 | 0.001349 | 0.001415 | 0.001681 |
| mp_unique_if.test | RUN | 0.283332 | 2.091283 | 0.914259 | 0.001418 | 0.001555 | 0.001428 |
| mp_unique_if_q.test | RUN | 0.235164 | 2.073312 | 0.776244 | 0.001203 | 0.001479 | 0.001442 |
| mp_all_of.test | RUN | 0.391595 | 1.156737 | 0.977714 | 0.001832 | 0.001636 | 0.001394 |
| mp_all_of_q.test | RUN | 0.145007 | 0.512113 | 0.414082 | 0.001372 | 0.001738 | 0.001563 |
| mp_any_of.test | RUN | 0.389756 | 1.224757 | 0.948133 | 0.001600 | 0.001413 | 0.001469 |
| mp_any_of_q.test | RUN | 0.142506 | 0.529852 | 0.445911 | 0.001629 | 0.001878 | 0.001587 |
| mp_none_of.test | RUN | 0.417281 | 1.211450 | 0.967507 | 0.001391 | 0.001768 | 0.001566 |
| mp_none_of_q.test | RUN | 0.139268 | 0.506486 | 0.444970 | 0.001470 | 0.001683 | 0.001536 |
| mp_replace_at.test | RUN | 0.171378 | 1.026514 | 0.629685 | 0.001621 | 0.001565 | 0.001563 |
| mp_replace_at_c.test | RUN | 0.173284 | 1.050826 | 0.661362 | 0.001626 | 0.003274 | 0.001584 |
| mp_for_each.test | RUN | 0.166536 | 0.702576 | 0.704476 | 0.001430 | 0.001868 | 0.001702 |
| mp_insert.test | RUN | 0.258309 | 2.181960 | 0.929971 | 0.001548 | 0.001692 | 0.001594 |
| mp_insert_2.test | RUN | 0.022297 | 0.048658 | 0.064733 | 0.000621 | 0.000746 | 0.001644 |
| mp_erase.test | RUN | 0.279491 | 2.277354 | 1.111437 | 0.001488 | 0.001803 | 0.001507 |
| mp_erase_2.test | RUN | 0.022237 | 0.046395 | 0.071277 | 0.000696 | 0.000819 | 0.001475 |
| mp_with_index.test | RUN | 0.366790 | 4.574281 | 2.350924 | 0.001924 | 0.002394 | 0.001884 |
| mp_with_index_cx.test | RUN | 0.003166 | 0.016934 | 0.025944 | 0.000577 | 0.000816 | 0.001880 |
| mp_from_sequence.test | RUN | 0.171453 | 1.183443 | 0.648644 | 0.001705 | 0.001719 | 0.001533 |
| mp_from_sequence_2.test | RUN | 0.171914 | 1.419775 | 0.687184 | 0.001462 | 0.001531 | 0.001676 |
| mp_from_sequence_3.test | RUN | 0.150159 | 0.670028 | 0.498494 | 0.001500 | 0.001862 | 0.001596 |
| mp_min_element.test | RUN | 0.145277 | 0.604169 | 0.483419 | 0.001880 | 0.001733 | 0.001688 |
| mp_min_element_2.test | RUN | 0.022265 | 0.048208 | 0.068180 | 0.000637 | 0.000631 | 0.001544 |
| mp_min_element_q.test | RUN | 0.143931 | 0.606081 | 0.454228 | 0.001628 | 0.001740 | 0.001554 |
| mp_min_element_q_2.test | RUN | 0.023056 | 0.047030 | 0.071996 | 0.000557 | 0.000719 | 0.001568 |
| mp_max_element.test | RUN | 0.147238 | 0.543769 | 0.460168 | 0.001509 | 0.001790 | 0.001433 |
| mp_max_element_2.test | RUN | 0.022285 | 0.045502 | 0.069385 | 0.000538 | 0.000791 | 0.001520 |
| mp_max_element_q.test | RUN | 0.146204 | 0.573223 | 0.485714 | 0.001495 | 0.001738 | 0.001707 |
| mp_max_element_q_2.test | RUN | 0.022486 | 0.047588 | 0.064532 | 0.000665 | 0.000763 | 0.001525 |
| mp_nth_element.test | RUN | 0.159274 | 0.793785 | 0.584310 | 0.001517 | 0.001721 | 0.001463 |
| mp_nth_element_q.test | RUN | 0.157193 | 0.797843 | 0.602843 | 0.001428 | 0.001676 | 0.001391 |
| mp_back.test | RUN | 0.155888 | 0.649588 | 0.545610 | 0.001484 | 0.001672 | 0.001263 |
| mp_back_2.test | RUN | 0.022919 | 0.048197 | 0.072972 | 0.000518 | 0.000677 | 0.001015 |
| mp_pop_back.test | RUN | 0.411789 | 4.422066 | 1.090878 | 0.001408 | 0.001726 | 0.001444 |
| mp_pop_back_2.test | RUN | 0.022169 | 0.047414 | 0.064483 | 0.000715 | 0.000531 | 0.001726 |
| mp_flatten.test | RUN | 0.177014 | 1.517011 | 0.732669 | 0.001695 | 0.001748 | 0.001212 |
| mp_rotate_left.test | RUN | 0.181240 | 1.679975 | 0.714949 | 0.001495 | 0.001750 | 0.001411 |
| mp_rotate_right.test | RUN | 0.179126 | 1.663055 | 0.739198 | 0.001651 | 0.001305 | 0.001292 |
| mp_power_set.test | RUN | 0.179474 | 1.625388 | 0.722322 | 0.001693 | 0.001841 | 0.001397 |
| mp_partial_sum.test | RUN | 0.249184 | 2.173723 | 0.817482 | 0.001314 | 0.001466 | 0.001566 |
| mp_iterate.test | RUN | 0.154613 | 0.693413 | 0.548408 | 0.001532 | 0.001870 | 0.001346 |
| mp_pairwise_fold.test | RUN | 0.175733 | 1.472246 | 0.721133 | 0.001472 | 0.001761 | 0.001461 |
| mp_pairwise_fold_q.test | RUN | 0.141679 | 0.439202 | 0.413003 | 0.001740 | 0.001840 | 0.001520 |
| mp_sliding_fold.test | RUN | 0.354991 | 2.820550 | 1.357468 | 0.001411 | 0.001883 | 0.001518 |
| mp_sliding_fold_q.test | RUN | 0.340932 | 2.850634 | 1.361758 | 0.001624 | 0.001755 | 0.001500 |
| mp_intersperse.test | RUN | 0.169635 | 1.062629 | 0.635364 | 0.001606 | 0.001778 | 0.001487 |
| mp_split.test | RUN | 0.252825 | 2.045608 | 0.883407 | 0.001601 | 0.001784 | 0.001223 |
| mp_join.test | RUN | 0.186856 | 1.713509 | 0.765613 | 0.001485 | 0.001800 | 0.001487 |
| integral.test | RUN | 0.143249 | 0.758204 | 0.491761 | 0.001450 | 0.001958 | 0.001376 |
| mp_value.test | RUN | 0.009910 | 0.029518 | 0.035158 | 0.000742 | 0.000567 | 0.001495 |
| mp_identity.test | RUN | 0.138546 | 0.699564 | 0.441832 | 0.001558 | 0.002847 | 0.001301 |
| mp_inherit.test | RUN | 0.133155 | 0.474569 | 0.410214 | 0.001650 | 0.001789 | 0.001491 |
| mp_if.test | RUN | 0.132626 | 0.580491 | 0.416017 | 0.001399 | 0.001892 | 0.001539 |
| mp_if_sf.test | RUN | 0.128635 | 0.428460 | 0.364236 | 0.001564 | 0.001917 | 0.001446 |
| mp_eval_if.test | RUN | 0.138765 | 0.640853 | 0.435018 | 0.001958 | 0.001529 | 0.001423 |
| mp_eval_if_sf.test | RUN | 0.132072 | 0.437678 | 0.387443 | 0.001737 | 0.001558 | 0.001638 |
| mp_valid.test | RUN | 0.138636 | 0.451958 | 0.409452 | 0.001542 | 0.001694 | 0.001535 |
| mp_defer.test | RUN | 0.186212 | 0.734632 | 0.500156 | 0.001720 | 0.001903 | 0.001563 |
| mp_quote.test | RUN | 0.160814 | 0.725359 | 0.503168 | 0.001483 | 0.001898 | 0.001657 |
| mp_invoke_q.test | RUN | 0.158088 | 0.985624 | 0.536580 | 0.001550 | 0.001898 | 0.001442 |
| mp_invoke_q_sf.test | RUN | 0.131721 | 0.447837 | 0.386798 | 0.001327 | 0.001852 | 0.001382 |
| mp_quote_trait.test | RUN | 0.140006 | 0.905751 | 0.464972 | 0.001553 | 0.001626 | 0.001547 |
| mp_cond.test | RUN | 0.135218 | 0.555311 | 0.405861 | 0.001408 | 0.001707 | 0.001290 |
| mp_cond_sf.test | RUN | 0.133961 | 0.506518 | 0.382345 | 0.001688 | 0.001791 | 0.001238 |
| mp_not_fn.test | RUN | 0.135279 | 0.478554 | 0.364218 | 0.001519 | 0.001796 | 0.001466 |
| mp_eval_if_not.test | RUN | 0.143120 | 0.585667 | 0.426015 | 0.001600 | 0.001605 | 0.001487 |
| mp_eval_or.test | RUN | 0.136695 | 0.321585 | 0.391596 | 0.001486 | 0.001744 | 0.001383 |
| mp_compose.test | RUN | 0.150093 | 0.952700 | 0.516054 | 0.001726 | 0.001736 | 0.001419 |
| mp_valid_and_true.test | RUN | 0.136727 | 0.479349 | 0.380147 | 0.001510 | 0.001766 | 0.001237 |
| mp_compose_sf.test | COMPILE | 0.033218 | 0.059140 | 0.099469 | — | — | — |
| integer_sequence.test | RUN | 0.161222 | 0.955406 | 0.588619 | 0.001852 | 0.001710 | 0.001323 |
| tuple_for_each.test | RUN | 0.138934 | 0.348297 | 0.422140 | 0.001402 | 0.001507 | 0.001344 |
| tuple_for_each_cx.test | COMPILE | 0.027106 | 0.051256 | 0.068695 | — | — | — |
| tuple_apply.test | RUN | 0.141071 | 0.365189 | 0.416378 | 0.001523 | 0.001607 | 0.001293 |
| tuple_apply_cx.test | COMPILE | 0.039103 | 0.073403 | 0.092140 | — | — | — |
| construct_from_tuple.test | RUN | 0.140251 | 0.381663 | 0.414512 | 0.001679 | 0.001478 | 0.001461 |
| construct_from_tuple_cx.test | COMPILE | 0.036968 | 0.071759 | 0.094905 | — | — | — |
| tuple_transform.test | RUN | 0.212838 | 0.760999 | 0.784805 | 0.001680 | 0.001632 | 0.001531 |
| tuple_transform_2.test | RUN | 0.186413 | 0.584259 | 0.725953 | 0.001573 | 0.001590 | 0.001250 |
| tuple_transform_cx.test | COMPILE | 0.032273 | 0.070481 | 0.093615 | — | — | — |
| mp_set_contains.test | RUN | 0.142021 | 0.509622 | 0.419801 | 0.001696 | 0.001650 | 0.001522 |
| mp_set_push_back.test | RUN | 0.181248 | 1.569881 | 0.709298 | 0.001735 | 0.001781 | 0.001605 |
| mp_set_push_front.test | RUN | 0.244577 | 1.896775 | 0.855650 | 0.001514 | 0.001528 | 0.001530 |
| mp_is_set.test | RUN | 0.140924 | 0.514163 | 0.435732 | 0.001722 | 0.001826 | 0.001323 |
| mp_set_union.test | RUN | 0.177869 | 1.344996 | 0.722167 | 0.001579 | 0.001886 | 0.001514 |
| mp_set_union_sf.test | RUN | 0.134055 | 0.435971 | 0.394052 | 0.001563 | 0.001844 | 0.001503 |
| mp_set_difference.test | RUN | 0.156189 | 1.058580 | 0.576649 | 0.003565 | 0.001772 | 0.001374 |
| mp_set_difference_sf.test | RUN | 0.135008 | 0.415235 | 0.377304 | 0.001435 | 0.001636 | 0.002266 |
| mp_set_intersection.test | RUN | 0.178688 | 1.038449 | 0.599880 | 0.001626 | 0.001629 | 0.001529 |
| mp_set_intersection_sf.test | RUN | 0.171401 | 0.411599 | 0.402273 | 0.001443 | 0.001542 | 0.001510 |
| mp_all.test | RUN | 0.140564 | 0.502343 | 0.407335 | 0.001544 | 0.001548 | 0.001549 |
| mp_all_2.test | RUN | 0.401723 | 1.084073 | 0.944391 | 0.001681 | 0.001720 | 0.001606 |
| mp_and.test | RUN | 0.135245 | 0.481175 | 0.401772 | 0.001552 | 0.001524 | 0.001610 |
| mp_any.test | RUN | 0.131679 | 0.503309 | 0.403748 | 0.001406 | 0.001704 | 0.001569 |
| mp_any_2.test | RUN | 0.394305 | 1.072434 | 0.937452 | 0.001604 | 0.001614 | 0.001506 |
| mp_or.test | RUN | 0.139451 | 0.508264 | 0.404379 | 0.001713 | 0.001625 | 0.001518 |
| mp_same.test | RUN | 0.270293 | 0.856838 | 0.649191 | 0.001435 | 0.001565 | 0.001462 |
| mp_plus.test | RUN | 0.144211 | 0.609762 | 0.454637 | 0.001473 | 0.001612 | 0.001350 |
| mp_less.test | RUN | 0.137489 | 0.505367 | 0.394800 | 0.001674 | 0.001651 | 0.001484 |
| mp_min.test | RUN | 0.136383 | 0.442637 | 0.409878 | 0.001716 | 0.001574 | 0.001415 |
| mp_max.test | RUN | 0.138511 | 0.511925 | 0.415964 | 0.001508 | 0.001663 | 0.001532 |
| mp_similar.test | RUN | 0.139557 | 0.503893 | 0.406132 | 0.001718 | 0.001798 | 0.001532 |
| mp_map_find.test | RUN | 0.165945 | 0.908161 | 0.541229 | 0.001710 | 0.001396 | 0.001558 |
| mp_map_find_2.test | RUN | 0.147327 | 0.374457 | 0.473397 | 0.001686 | 0.001564 | 0.001309 |
| mp_map_find_3.test | RUN | 0.147187 | 0.352013 | 0.474411 | 0.001379 | 0.001777 | 0.001350 |
| mp_map_find_4.test | RUN | 0.140152 | 0.339977 | 0.419634 | 0.001387 | 0.001689 | 0.001374 |
| mp_map_contains.test | RUN | 0.141874 | 0.515772 | 0.433038 | 0.001729 | 0.001752 | 0.001480 |
| mp_map_insert.test | RUN | 0.183033 | 1.737671 | 0.790371 | 0.001600 | 0.001811 | 0.001476 |
| mp_map_replace.test | RUN | 0.258752 | 1.986657 | 0.913163 | 0.001364 | 0.001863 | 0.001453 |
| mp_map_erase.test | RUN | 0.183860 | 1.464457 | 0.742993 | 0.001412 | 0.001810 | 0.001320 |
| mp_map_update.test | RUN | 0.158533 | 0.940702 | 0.575864 | 0.001650 | 0.003270 | 0.001355 |
| mp_map_update_q.test | RUN | 0.153891 | 0.948591 | 0.575736 | 0.001618 | 0.001623 | 0.001286 |
| mp_map_keys.test | RUN | 0.152000 | 0.858283 | 0.559808 | 0.001384 | 0.001789 | 0.001358 |
| mp_is_map.test | RUN | 0.143413 | 0.531259 | 0.444975 | 0.001418 | 0.001544 | 0.001415 |
| mp_bind.test | RUN | 0.166992 | 1.578684 | 0.677811 | 0.001634 | 0.001642 | 0.001482 |
| mp_bind_q.test | RUN | 0.159159 | 0.957592 | 0.535002 | 0.001479 | 0.001676 | 0.001518 |
| mp_bind_front.test | RUN | 0.154331 | 1.051535 | 0.533404 | 0.001406 | 0.001440 | 0.001268 |
| mp_bind_back.test | RUN | 0.154168 | 1.043376 | 0.527761 | 0.001532 | 0.001725 | 0.001323 |
| mp_lambda.test | RUN | 0.353936 | 3.167108 | 1.414245 | 0.001623 | 0.001268 | 0.001470 |
| mpl.test | RUN | 0.301908 | 0.814241 | 1.086302 | 0.001491 | 0.001595 | 0.001176 |
| mpl_list.test | RUN | 0.171239 | 0.623633 | 0.498134 | 0.001208 | 0.001594 | 0.001475 |
| mpl_tuple.test | RUN | 0.178296 | 0.615609 | 0.515423 | 0.001372 | 0.001442 | 0.001273 |
| version.test | RUN | 0.096997 | 0.224059 | 0.273338 | 0.002404 | 0.001778 | 0.001338 |
| mp11_version.test | RUN | 0.115921 | 0.266472 | 0.297048 | 0.002589 | 0.001575 | 0.001327 |
| list_version.test | RUN | 0.098171 | 0.235406 | 0.267631 | 0.001545 | 0.001402 | 0.001620 |
| algorithm_version.test | RUN | 0.109007 | 0.259040 | 0.284940 | 0.001590 | 0.001678 | 0.001022 |
| integral_version.test | RUN | 0.096976 | 0.223479 | 0.262684 | 0.001579 | 0.001411 | 0.001243 |
| utility_version.test | RUN | 0.097027 | 0.230270 | 0.270897 | 0.001665 | 0.001379 | 0.001221 |
| function_version.test | RUN | 0.100590 | 0.222314 | 0.267891 | 0.001458 | 0.001746 | 0.001396 |
| map_version.test | RUN | 0.113366 | 0.245276 | 0.282929 | 0.001735 | 0.001312 | 0.001335 |
| set_version.test | RUN | 0.099919 | 0.225692 | 0.267254 | 0.001612 | 0.001386 | 0.001349 |
| bind_version.test | RUN | 0.110463 | 0.237433 | 0.279586 | 0.001376 | 0.001554 | 0.001285 |
| integer_sequence_version.test | RUN | 0.095740 | 0.221402 | 0.242764 | 0.001256 | 0.001370 | 0.001089 |
| tuple_version.test | RUN | 0.114994 | 0.243579 | 0.182515 | 0.001452 | 0.001618 | 0.001292 |
| mpl_version.test | RUN | 0.083878 | 0.170454 | 0.283555 | 0.001364 | 0.001293 | 0.001050 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.031× | 1.051×, 1.011× | 1.026× |
| clang | 1.094× | 1.099×, 1.089× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52746381823).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.000861s | 0.000877s | 0.000899s | byte equality observed |
| bind_version.test | 10 | 0.000858s | 0.000886s | 0.000924s | byte equality observed |
| construct_from_tuple.test | 10 | 0.000879s | 0.000893s | 0.000912s | byte equality observed |
| function_version.test | 10 | 0.000856s | 0.000904s | 0.000911s | byte equality observed |
| integer_sequence.test | 10 | 0.000864s | 0.000918s | 0.000917s | byte equality observed |
| integer_sequence_version.test | 10 | 0.000851s | 0.000899s | 0.000915s | byte equality observed |
| integral.test | 10 | 0.000850s | 0.000908s | 0.000898s | byte equality observed |
| integral_version.test | 10 | 0.000861s | 0.000885s | 0.000909s | byte equality observed |
| list_version.test | 10 | 0.000855s | 0.000908s | 0.000908s | byte equality observed |
| map_version.test | 10 | 0.000851s | 0.000930s | 0.000904s | byte equality observed |
| mp11_version.test | 10 | 0.000860s | 0.000911s | 0.000888s | byte equality observed |
| mp_all.test | 10 | 0.000893s | 0.000908s | 0.000907s | byte equality observed |
| mp_all_2.test | 10 | 0.000886s | 0.000939s | 0.000904s | byte equality observed |
| mp_all_of.test | 10 | 0.000894s | 0.000907s | 0.000906s | byte equality observed |
| mp_all_of_q.test | 10 | 0.000880s | 0.000930s | 0.000884s | byte equality observed |
| mp_and.test | 10 | 0.000888s | 0.000908s | 0.000894s | byte equality observed |
| mp_any.test | 10 | 0.000887s | 0.000923s | 0.000894s | byte equality observed |
| mp_any_2.test | 10 | 0.000866s | 0.000922s | 0.000911s | byte equality observed |
| mp_any_of.test | 10 | 0.000900s | 0.000898s | 0.000908s | byte equality observed |
| mp_any_of_q.test | 10 | 0.000891s | 0.000939s | 0.000933s | byte equality observed |
| mp_append.test | 10 | 0.000882s | 0.000923s | 0.000903s | byte equality observed |
| mp_append_2.test | 10 | 0.000915s | 0.000943s | 0.000877s | byte equality observed |
| mp_append_3.test | 10 | 0.000415s | 0.000433s | 0.000891s | byte equality observed |
| mp_append_sf.test | 10 | 0.000898s | 0.000922s | 0.000891s | byte equality observed |
| mp_apply_q.test | 10 | 0.000917s | 0.000901s | 0.000896s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.000892s | 0.000911s | 0.000904s | byte equality observed |
| mp_assign.test | 10 | 0.000900s | 0.000922s | 0.000900s | byte equality observed |
| mp_assign_2.test | 10 | 0.000424s | 0.000435s | 0.000886s | byte equality observed |
| mp_at.test | 10 | 0.000896s | 0.000948s | 0.000908s | byte equality observed |
| mp_at_2.test | 10 | 0.000421s | 0.000432s | 0.000870s | byte equality observed |
| mp_at_sf.test | 10 | 0.000881s | 0.000913s | 0.000899s | byte equality observed |
| mp_back.test | 10 | 0.000884s | 0.000931s | 0.000903s | byte equality observed |
| mp_back_2.test | 10 | 0.000421s | 0.000442s | 0.000876s | byte equality observed |
| mp_bind.test | 10 | 0.000889s | 0.000931s | 0.000907s | byte equality observed |
| mp_bind_back.test | 10 | 0.000913s | 0.000928s | 0.000896s | byte equality observed |
| mp_bind_front.test | 10 | 0.000913s | 0.000943s | 0.000908s | byte equality observed |
| mp_bind_q.test | 10 | 0.000892s | 0.000914s | 0.000903s | byte equality observed |
| mp_clear.test | 10 | 0.000906s | 0.000917s | 0.000893s | byte equality observed |
| mp_clear_2.test | 10 | 0.000422s | 0.000447s | 0.000889s | byte equality observed |
| mp_compose.test | 10 | 0.000891s | 0.000942s | 0.000914s | byte equality observed |
| mp_cond.test | 10 | 0.000895s | 0.000928s | 0.000898s | byte equality observed |
| mp_cond_sf.test | 10 | 0.000904s | 0.000931s | 0.000924s | byte equality observed |
| mp_contains.test | 10 | 0.000873s | 0.000902s | 0.000886s | byte equality observed |
| mp_copy_if.test | 10 | 0.000873s | 0.000906s | 0.000888s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.000900s | 0.000927s | 0.000892s | byte equality observed |
| mp_count.test | 10 | 0.000877s | 0.000921s | 0.000906s | byte equality observed |
| mp_count_if.test | 10 | 0.000882s | 0.000910s | 0.000892s | byte equality observed |
| mp_count_if_q.test | 10 | 0.000884s | 0.000914s | 0.000897s | byte equality observed |
| mp_defer.test | 10 | 0.000900s | 0.000955s | 0.000885s | byte equality observed |
| mp_drop.test | 10 | 0.000891s | 0.000928s | 0.000925s | byte equality observed |
| mp_drop_2.test | 10 | 0.000435s | 0.000439s | 0.000885s | byte equality observed |
| mp_empty.test | 10 | 0.000894s | 0.000934s | 0.000875s | byte equality observed |
| mp_empty_2.test | 10 | 0.000425s | 0.000436s | 0.000874s | byte equality observed |
| mp_erase.test | 10 | 0.000914s | 0.000955s | 0.000904s | byte equality observed |
| mp_erase_2.test | 10 | 0.000419s | 0.000431s | 0.000867s | byte equality observed |
| mp_eval_if.test | 10 | 0.000881s | 0.000922s | 0.000885s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.000889s | 0.000926s | 0.000901s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.000900s | 0.000909s | 0.000887s | byte equality observed |
| mp_eval_or.test | 10 | 0.000901s | 0.000959s | 0.000910s | byte equality observed |
| mp_fill.test | 10 | 0.000897s | 0.000923s | 0.000882s | byte equality observed |
| mp_fill_2.test | 10 | 0.000432s | 0.000443s | 0.000861s | byte equality observed |
| mp_filter.test | 10 | 0.000899s | 0.000926s | 0.000903s | byte equality observed |
| mp_find.test | 10 | 0.000896s | 0.000916s | 0.000890s | byte equality observed |
| mp_find_if.test | 10 | 0.000878s | 0.000923s | 0.000881s | byte equality observed |
| mp_find_if_q.test | 10 | 0.000908s | 0.000946s | 0.000907s | byte equality observed |
| mp_flatten.test | 10 | 0.000897s | 0.000931s | 0.000892s | byte equality observed |
| mp_fold.test | 10 | 0.000922s | 0.000963s | 0.000908s | byte equality observed |
| mp_fold_q.test | 10 | 0.000881s | 0.000948s | 0.000899s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.000893s | 0.000904s | 0.000882s | byte equality observed |
| mp_for_each.test | 10 | 0.000891s | 0.000914s | 0.000926s | byte equality observed |
| mp_from_sequence.test | 10 | 0.000889s | 0.000926s | 0.000879s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.000874s | 0.000928s | 0.000886s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.000872s | 0.000915s | 0.000909s | byte equality observed |
| mp_front.test | 10 | 0.000906s | 0.000919s | 0.000886s | byte equality observed |
| mp_front_2.test | 10 | 0.000437s | 0.000434s | 0.000885s | byte equality observed |
| mp_identity.test | 10 | 0.000881s | 0.000930s | 0.000929s | byte equality observed |
| mp_if.test | 10 | 0.000910s | 0.000897s | 0.000890s | byte equality observed |
| mp_if_sf.test | 10 | 0.000903s | 0.000911s | 0.000896s | byte equality observed |
| mp_inherit.test | 10 | 0.000885s | 0.000913s | 0.000902s | byte equality observed |
| mp_insert.test | 10 | 0.000921s | 0.000943s | 0.000906s | byte equality observed |
| mp_insert_2.test | 10 | 0.000423s | 0.000438s | 0.000856s | byte equality observed |
| mp_intersperse.test | 10 | 0.000897s | 0.000924s | 0.000887s | byte equality observed |
| mp_invoke_q.test | 10 | 0.000909s | 0.000914s | 0.000880s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.000880s | 0.000897s | 0.000907s | byte equality observed |
| mp_iota.test | 10 | 0.000913s | 0.000892s | 0.000895s | byte equality observed |
| mp_iota_2.test | 10 | 0.000897s | 0.000931s | 0.000889s | byte equality observed |
| mp_is_list.test | 10 | 0.000901s | 0.000910s | 0.000889s | byte equality observed |
| mp_is_map.test | 10 | 0.000887s | 0.000933s | 0.000890s | byte equality observed |
| mp_is_set.test | 10 | 0.000900s | 0.000908s | 0.000877s | byte equality observed |
| mp_is_value_list.test | 10 | 0.000887s | 0.000892s | 0.000896s | byte equality observed |
| mp_iterate.test | 10 | 0.000884s | 0.000896s | 0.000886s | byte equality observed |
| mp_join.test | 10 | 0.000904s | 0.000909s | 0.000878s | byte equality observed |
| mp_lambda.test | 10 | 0.000905s | 0.000931s | 0.000896s | byte equality observed |
| mp_less.test | 10 | 0.000892s | 0.000891s | 0.000888s | byte equality observed |
| mp_list_c.test | 10 | 0.000886s | 0.000914s | 0.000877s | byte equality observed |
| mp_list_v.test | 10 | 0.000424s | 0.000430s | 0.000881s | byte equality observed |
| mp_map_contains.test | 10 | 0.000882s | 0.000916s | 0.000887s | byte equality observed |
| mp_map_erase.test | 10 | 0.000878s | 0.000905s | 0.000922s | byte equality observed |
| mp_map_find.test | 10 | 0.000883s | 0.000902s | 0.000888s | byte equality observed |
| mp_map_find_2.test | 10 | 0.000880s | 0.000887s | 0.000906s | byte equality observed |
| mp_map_find_3.test | 10 | 0.000892s | 0.000926s | 0.000884s | byte equality observed |
| mp_map_find_4.test | 10 | 0.000881s | 0.000880s | 0.000911s | byte equality observed |
| mp_map_insert.test | 10 | 0.000899s | 0.000887s | 0.000920s | byte equality observed |
| mp_map_keys.test | 10 | 0.000914s | 0.000934s | 0.000891s | byte equality observed |
| mp_map_replace.test | 10 | 0.000894s | 0.000911s | 0.000904s | byte equality observed |
| mp_map_update.test | 10 | 0.000900s | 0.000898s | 0.000879s | byte equality observed |
| mp_map_update_q.test | 10 | 0.000887s | 0.000900s | 0.000897s | byte equality observed |
| mp_max.test | 10 | 0.000896s | 0.000904s | 0.000902s | byte equality observed |
| mp_max_element.test | 10 | 0.000893s | 0.000915s | 0.000878s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000427s | 0.000432s | 0.000876s | byte equality observed |
| mp_max_element_q.test | 10 | 0.000894s | 0.000901s | 0.000880s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000420s | 0.000421s | 0.000886s | byte equality observed |
| mp_min.test | 10 | 0.000885s | 0.000896s | 0.000883s | byte equality observed |
| mp_min_element.test | 10 | 0.000891s | 0.000914s | 0.000883s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000429s | 0.000424s | 0.000871s | byte equality observed |
| mp_min_element_q.test | 10 | 0.000897s | 0.000912s | 0.000869s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000420s | 0.000426s | 0.000862s | byte equality observed |
| mp_none_of.test | 10 | 0.000914s | 0.000894s | 0.000896s | byte equality observed |
| mp_none_of_q.test | 10 | 0.000883s | 0.000897s | 0.000919s | byte equality observed |
| mp_not_fn.test | 10 | 0.000896s | 0.000898s | 0.000888s | byte equality observed |
| mp_nth_element.test | 10 | 0.000889s | 0.000904s | 0.000880s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.000885s | 0.000905s | 0.000880s | byte equality observed |
| mp_or.test | 10 | 0.000881s | 0.000884s | 0.000883s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.000914s | 0.000939s | 0.000887s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.000887s | 0.000881s | 0.000878s | byte equality observed |
| mp_partial_sum.test | 10 | 0.000906s | 0.000930s | 0.000887s | byte equality observed |
| mp_partition.test | 10 | 0.000893s | 0.000922s | 0.000884s | byte equality observed |
| mp_partition_q.test | 10 | 0.000888s | 0.000921s | 0.000897s | byte equality observed |
| mp_plus.test | 10 | 0.000884s | 0.000908s | 0.000895s | byte equality observed |
| mp_pop_back.test | 10 | 0.000925s | 0.000923s | 0.000905s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000431s | 0.000437s | 0.000886s | byte equality observed |
| mp_pop_front.test | 10 | 0.000911s | 0.000926s | 0.000907s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000429s | 0.000416s | 0.000870s | byte equality observed |
| mp_power_set.test | 10 | 0.000913s | 0.000897s | 0.000921s | byte equality observed |
| mp_product.test | 10 | 0.000914s | 0.000893s | 0.000897s | byte equality observed |
| mp_push_back.test | 10 | 0.000916s | 0.000921s | 0.000887s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000427s | 0.000420s | 0.000880s | byte equality observed |
| mp_push_front.test | 10 | 0.000912s | 0.000911s | 0.000896s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000430s | 0.000415s | 0.000862s | byte equality observed |
| mp_quote.test | 10 | 0.000885s | 0.000895s | 0.000922s | byte equality observed |
| mp_quote_trait.test | 10 | 0.000893s | 0.000902s | 0.000906s | byte equality observed |
| mp_remove.test | 10 | 0.000886s | 0.000898s | 0.000894s | byte equality observed |
| mp_remove_if.test | 10 | 0.000903s | 0.000924s | 0.000888s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.000898s | 0.000893s | 0.000890s | byte equality observed |
| mp_rename.test | 10 | 0.000892s | 0.000907s | 0.000882s | byte equality observed |
| mp_rename_2.test | 10 | 0.000437s | 0.000423s | 0.000875s | byte equality observed |
| mp_rename_v.test | 10 | 0.000435s | 0.000426s | 0.000864s | byte equality observed |
| mp_repeat.test | 10 | 0.000918s | 0.000923s | 0.000879s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000431s | 0.000425s | 0.000882s | byte equality observed |
| mp_repeat_3.test | 10 | 0.000899s | 0.000900s | 0.000874s | byte equality observed |
| mp_replace.test | 10 | 0.000888s | 0.000902s | 0.000907s | byte equality observed |
| mp_replace_at.test | 10 | 0.000899s | 0.000904s | 0.000909s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.000875s | 0.000935s | 0.000884s | byte equality observed |
| mp_replace_front.test | 10 | 0.000883s | 0.000916s | 0.000896s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000424s | 0.000427s | 0.000859s | byte equality observed |
| mp_replace_if.test | 10 | 0.000892s | 0.000916s | 0.000900s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.000891s | 0.000947s | 0.000888s | byte equality observed |
| mp_replace_second.test | 10 | 0.000906s | 0.000917s | 0.000895s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000429s | 0.000433s | 0.000858s | byte equality observed |
| mp_replace_third.test | 10 | 0.000908s | 0.000915s | 0.000887s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000424s | 0.000423s | 0.000868s | byte equality observed |
| mp_reverse.test | 10 | 0.000931s | 0.000915s | 0.000893s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.000927s | 0.000912s | 0.000880s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.000892s | 0.000918s | 0.000965s | byte equality observed |
| mp_rotate_left.test | 10 | 0.000885s | 0.000957s | 0.000894s | byte equality observed |
| mp_rotate_right.test | 10 | 0.000901s | 0.000920s | 0.000943s | byte equality observed |
| mp_same.test | 10 | 0.000887s | 0.000916s | 0.000936s | byte equality observed |
| mp_second.test | 10 | 0.000898s | 0.000922s | 0.000895s | byte equality observed |
| mp_second_2.test | 10 | 0.000422s | 0.000430s | 0.000877s | byte equality observed |
| mp_set_contains.test | 10 | 0.000901s | 0.000893s | 0.000874s | byte equality observed |
| mp_set_difference.test | 10 | 0.000891s | 0.000889s | 0.000917s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.000902s | 0.000909s | 0.000902s | byte equality observed |
| mp_set_intersection.test | 10 | 0.000892s | 0.000922s | 0.000881s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.000870s | 0.000925s | 0.000909s | byte equality observed |
| mp_set_push_back.test | 10 | 0.000905s | 0.000917s | 0.000901s | byte equality observed |
| mp_set_push_front.test | 10 | 0.000895s | 0.000930s | 0.000888s | byte equality observed |
| mp_set_union.test | 10 | 0.000891s | 0.000928s | 0.000893s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.000890s | 0.000923s | 0.000873s | byte equality observed |
| mp_similar.test | 10 | 0.000881s | 0.000897s | 0.000889s | byte equality observed |
| mp_size.test | 10 | 0.000912s | 0.000928s | 0.000922s | byte equality observed |
| mp_size_2.test | 10 | 0.000420s | 0.000439s | 0.000855s | byte equality observed |
| mp_slice.test | 10 | 0.000914s | 0.000937s | 0.000903s | byte equality observed |
| mp_slice_2.test | 10 | 0.000422s | 0.000433s | 0.000908s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.000922s | 0.000941s | 0.000885s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.000914s | 0.000919s | 0.000882s | byte equality observed |
| mp_sort.test | 10 | 0.000877s | 0.000924s | 0.000907s | byte equality observed |
| mp_sort_q.test | 10 | 0.000884s | 0.000927s | 0.000882s | byte equality observed |
| mp_split.test | 10 | 0.000904s | 0.000911s | 0.000877s | byte equality observed |
| mp_starts_with.test | 10 | 0.000880s | 0.000951s | 0.000930s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.000887s | 0.000944s | 0.000920s | byte equality observed |
| mp_take.test | 10 | 0.000900s | 0.000927s | 0.000920s | byte equality observed |
| mp_take_2.test | 10 | 0.000439s | 0.000436s | 0.000896s | byte equality observed |
| mp_third.test | 10 | 0.000901s | 0.000911s | 0.000900s | byte equality observed |
| mp_third_2.test | 10 | 0.000430s | 0.000424s | 0.000898s | byte equality observed |
| mp_transform.test | 10 | 0.000906s | 0.000928s | 0.000910s | byte equality observed |
| mp_transform_2.test | 10 | 0.000885s | 0.000860s | 0.000901s | byte equality observed |
| mp_transform_front.test | 10 | 0.000913s | 0.000910s | 0.000910s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000426s | 0.000431s | 0.000904s | byte equality observed |
| mp_transform_if.test | 10 | 0.000888s | 0.000917s | 0.000920s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.000901s | 0.000912s | 0.000939s | byte equality observed |
| mp_transform_q.test | 10 | 0.000914s | 0.000923s | 0.000915s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.000890s | 0.000897s | 0.000904s | byte equality observed |
| mp_transform_second.test | 10 | 0.000899s | 0.000929s | 0.000870s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000424s | 0.000435s | 0.000892s | byte equality observed |
| mp_transform_sf.test | 10 | 0.000918s | 0.000903s | 0.000884s | byte equality observed |
| mp_transform_third.test | 10 | 0.000903s | 0.000921s | 0.000919s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000424s | 0.000419s | 0.000857s | byte equality observed |
| mp_unique.test | 10 | 0.000899s | 0.000905s | 0.000886s | byte equality observed |
| mp_unique_if.test | 10 | 0.000915s | 0.000910s | 0.000899s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.000925s | 0.000930s | 0.000904s | byte equality observed |
| mp_valid.test | 10 | 0.000883s | 0.000924s | 0.000894s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.000892s | 0.000934s | 0.000902s | byte equality observed |
| mp_value.test | 10 | 0.000423s | 0.000438s | 0.000896s | byte equality observed |
| mp_with_index.test | 10 | 0.001286s | 0.001319s | 0.001233s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000419s | 0.000427s | 0.000886s | byte equality observed |
| mpl.test | 10 | 0.000905s | 0.000917s | 0.000907s | byte equality observed |
| mpl_list.test | 10 | 0.000900s | 0.000921s | 0.000914s | byte equality observed |
| mpl_tuple.test | 10 | 0.000897s | 0.000904s | 0.000889s | byte equality observed |
| mpl_version.test | 10 | 0.000893s | 0.000922s | 0.000892s | byte equality observed |
| set_version.test | 10 | 0.000884s | 0.000908s | 0.000890s | byte equality observed |
| tuple_apply.test | 10 | 0.000927s | 0.000919s | 0.000888s | byte equality observed |
| tuple_for_each.test | 10 | 0.000909s | 0.000920s | 0.000903s | byte equality observed |
| tuple_transform.test | 10 | 0.000923s | 0.000923s | 0.000891s | byte equality observed |
| tuple_transform_2.test | 10 | 0.000922s | 0.000942s | 0.000906s | byte equality observed |
| tuple_version.test | 10 | 0.000883s | 0.000920s | 0.000897s | byte equality observed |
| utility_version.test | 10 | 0.000910s | 0.000909s | 0.000888s | byte equality observed |
| version.test | 10 | 0.000907s | 0.000887s | 0.000937s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52746381823).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
