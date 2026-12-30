# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.029792 | 0.053780 | 0.086645 | — | — | — |
| complex_h.test | COMPILE | 0.121867 | 0.244764 | 0.309866 | — | — | — |
| mp_size.test | RUN | 0.140272 | 0.767977 | 0.432829 | 0.001574 | 0.001622 | 0.001682 |
| mp_size_2.test | RUN | 0.012820 | 0.030639 | 0.041942 | 0.000620 | 0.000596 | 0.001566 |
| mp_empty.test | RUN | 0.136776 | 0.469878 | 0.416277 | 0.001522 | 0.001708 | 0.001492 |
| mp_empty_2.test | RUN | 0.013550 | 0.030126 | 0.043923 | 0.000566 | 0.000768 | 0.001298 |
| mp_assign.test | RUN | 0.151606 | 1.026072 | 0.554150 | 0.001479 | 0.001318 | 0.001434 |
| mp_assign_2.test | RUN | 0.012696 | 0.031137 | 0.042550 | 0.000705 | 0.000735 | 0.001210 |
| mp_clear.test | RUN | 0.136132 | 0.427323 | 0.418352 | 0.001414 | 0.001457 | 0.001682 |
| mp_clear_2.test | RUN | 0.012394 | 0.030621 | 0.043588 | 0.000614 | 0.000645 | 0.001572 |
| mp_front.test | RUN | 0.139614 | 0.684524 | 0.456394 | 0.001572 | 0.001574 | 0.001456 |
| mp_front_2.test | RUN | 0.012891 | 0.029847 | 0.045863 | 0.000620 | 0.000613 | 0.001427 |
| mp_pop_front.test | RUN | 0.141841 | 0.719756 | 0.475772 | 0.001471 | 0.001397 | 0.001631 |
| mp_pop_front_2.test | RUN | 0.013538 | 0.030360 | 0.043429 | 0.000608 | 0.000641 | 0.001242 |
| mp_second.test | RUN | 0.141874 | 0.459183 | 0.442054 | 0.001398 | 0.001418 | 0.001401 |
| mp_second_2.test | RUN | 0.011905 | 0.029761 | 0.044519 | 0.000646 | 0.000601 | 0.001588 |
| mp_third.test | RUN | 0.136373 | 0.415130 | 0.410258 | 0.001634 | 0.001695 | 0.001465 |
| mp_third_2.test | RUN | 0.013577 | 0.029689 | 0.044726 | 0.000705 | 0.000568 | 0.001507 |
| mp_push_front.test | RUN | 0.177950 | 1.517940 | 0.786074 | 0.001520 | 0.001601 | 0.001413 |
| mp_push_front_2.test | RUN | 0.013273 | 0.029541 | 0.041712 | 0.000544 | 0.000621 | 0.001284 |
| mp_push_back.test | RUN | 0.179401 | 1.514078 | 0.771438 | 0.001479 | 0.001314 | 0.001555 |
| mp_push_back_2.test | RUN | 0.012945 | 0.030898 | 0.042740 | 0.000570 | 0.000773 | 0.001557 |
| mp_rename.test | RUN | 0.167089 | 1.397246 | 0.634115 | 0.001368 | 0.001616 | 0.001584 |
| mp_rename_2.test | RUN | 0.013124 | 0.029410 | 0.043762 | 0.000682 | 0.000736 | 0.001433 |
| mp_append.test | RUN | 0.172347 | 1.591575 | 0.730635 | 0.001471 | 0.001636 | 0.001536 |
| mp_append_2.test | RUN | 0.375825 | 3.625839 | 0.974944 | 0.001535 | 0.001766 | 0.001448 |
| mp_append_3.test | RUN | 0.013400 | 0.031023 | 0.044088 | 0.000745 | 0.000663 | 0.001604 |
| mp_append_sf.test | RUN | 0.133425 | 0.383578 | 0.405740 | 0.001653 | 0.001394 | 0.001600 |
| mp_replace_front.test | RUN | 0.158788 | 1.138490 | 0.612788 | 0.001502 | 0.002912 | 0.001254 |
| mp_replace_front_2.test | RUN | 0.014060 | 0.031964 | 0.042804 | 0.000568 | 0.000755 | 0.001651 |
| mp_replace_second.test | RUN | 0.150200 | 0.744536 | 0.513091 | 0.001686 | 0.001734 | 0.001531 |
| mp_replace_second_2.test | RUN | 0.013093 | 0.030717 | 0.044251 | 0.000637 | 0.000700 | 0.001368 |
| mp_replace_third.test | RUN | 0.151946 | 0.623983 | 0.490324 | 0.001546 | 0.001672 | 0.001530 |
| mp_replace_third_2.test | RUN | 0.012691 | 0.031474 | 0.045669 | 0.000666 | 0.000687 | 0.001378 |
| mp_apply_q.test | RUN | 0.160723 | 1.406406 | 0.640223 | 0.001607 | 0.001647 | 0.001552 |
| mp_apply_q_sf.test | RUN | 0.134853 | 0.418410 | 0.386389 | 0.001452 | 0.001723 | 0.001444 |
| mp_is_list.test | RUN | 0.133501 | 0.492498 | 0.399960 | 0.001371 | 0.001659 | 0.001419 |
| mp_list_c.test | RUN | 0.144495 | 0.589790 | 0.453498 | 0.001465 | 0.001647 | 0.001435 |
| mp_transform_front.test | RUN | 0.155021 | 1.180241 | 0.597802 | 0.001631 | 0.001541 | 0.001284 |
| mp_transform_front_2.test | RUN | 0.012642 | 0.030273 | 0.044253 | 0.000564 | 0.000728 | 0.001520 |
| mp_transform_second.test | RUN | 0.150191 | 0.998923 | 0.560378 | 0.001499 | 0.001819 | 0.001469 |
| mp_transform_second_2.test | RUN | 0.013481 | 0.031410 | 0.040102 | 0.000732 | 0.000738 | 0.001580 |
| mp_transform_third.test | RUN | 0.145939 | 0.742020 | 0.447866 | 0.001354 | 0.002494 | 0.001272 |
| mp_transform_third_2.test | RUN | 0.013834 | 0.031644 | 0.044957 | 0.000644 | 0.000575 | 0.001438 |
| mp_list_v.test | RUN | 0.013321 | 0.030004 | 0.042675 | 0.000505 | 0.000619 | 0.001241 |
| mp_rename_v.test | RUN | 0.013266 | 0.030182 | 0.043089 | 0.000583 | 0.000565 | 0.001383 |
| mp_is_value_list.test | RUN | 0.131287 | 0.321154 | 0.379980 | 0.001744 | 0.001791 | 0.001637 |
| mp_transform.test | RUN | 0.317183 | 2.432198 | 1.242910 | 0.001601 | 0.001333 | 0.001634 |
| mp_transform_2.test | RUN | 0.122265 | 0.292229 | 0.357254 | 0.001650 | 0.001705 | 0.001557 |
| mp_transform_q.test | RUN | 0.303975 | 2.317106 | 1.196431 | 0.001457 | 0.001412 | 0.001518 |
| mp_transform_q_2.test | RUN | 0.323351 | 0.750279 | 1.610905 | 0.001604 | 0.001480 | 0.001569 |
| mp_transform_sf.test | RUN | 0.147257 | 0.423047 | 0.442539 | 0.001603 | 0.001700 | 0.001475 |
| mp_transform_if.test | RUN | 0.166468 | 1.127594 | 0.640795 | 0.001530 | 0.001394 | 0.001459 |
| mp_transform_if_q.test | RUN | 0.175611 | 1.150219 | 0.653931 | 0.001401 | 0.001460 | 0.001562 |
| mp_filter.test | RUN | 0.151555 | 0.691132 | 0.495538 | 0.001560 | 0.001525 | 0.001345 |
| mp_fill.test | RUN | 0.143641 | 0.521508 | 0.469803 | 0.001683 | 0.001560 | 0.001607 |
| mp_fill_2.test | RUN | 0.023874 | 0.044932 | 0.071795 | 0.000585 | 0.000757 | 0.001672 |
| mp_count.test | RUN | 0.288232 | 1.238487 | 0.716752 | 0.001930 | 0.001582 | 0.001366 |
| mp_count_if.test | RUN | 0.303043 | 1.276368 | 0.804287 | 0.001534 | 0.001450 | 0.001600 |
| mp_count_if_q.test | RUN | 0.149996 | 0.830456 | 0.450178 | 0.002312 | 0.001495 | 0.001543 |
| mp_contains.test | RUN | 0.147563 | 0.497378 | 0.425886 | 0.001511 | 0.003196 | 0.001604 |
| mp_starts_with.test | RUN | 0.147389 | 0.508713 | 0.451809 | 0.001341 | 0.001548 | 0.001415 |
| mp_starts_with_sf.test | RUN | 0.138538 | 0.433388 | 0.434081 | 0.001308 | 0.001568 | 0.001297 |
| mp_repeat.test | RUN | 0.186313 | 2.056594 | 0.799004 | 0.001745 | 0.001526 | 0.001474 |
| mp_repeat_2.test | RUN | 0.022028 | 0.044953 | 0.072598 | 0.000656 | 0.000726 | 0.001622 |
| mp_repeat_3.test | RUN | 0.176550 | 0.268368 | 0.420772 | 0.001480 | 0.001720 | 0.001452 |
| mp_product.test | RUN | 0.157881 | 1.210396 | 0.629903 | 0.001378 | 0.001750 | 0.001253 |
| mp_drop.test | RUN | 0.176232 | 1.549500 | 0.697873 | 0.001354 | 0.001701 | 0.001632 |
| mp_drop_2.test | RUN | 0.024457 | 0.046449 | 0.064965 | 0.000572 | 0.000722 | 0.001766 |
| mp_iota.test | RUN | 0.165987 | 1.301271 | 0.604076 | 0.001421 | 0.001702 | 0.001462 |
| mp_iota_2.test | RUN | 0.176817 | 1.588148 | 0.686948 | 0.001422 | 0.001774 | 0.001494 |
| mp_at.test | RUN | 0.146347 | 0.690908 | 0.459634 | 0.001550 | 0.001478 | 0.001688 |
| mp_at_2.test | RUN | 0.022300 | 0.046176 | 0.070107 | 0.000738 | 0.000615 | 0.001546 |
| mp_at_sf.test | RUN | 0.140439 | 0.431591 | 0.405616 | 0.001648 | 0.001734 | 0.001321 |
| mp_take.test | RUN | 0.227118 | 2.046320 | 0.798410 | 0.001500 | 0.001428 | 0.001541 |
| mp_take_2.test | RUN | 0.022485 | 0.045209 | 0.069587 | 0.000619 | 0.000739 | 0.001469 |
| mp_slice.test | RUN | 0.270419 | 2.054395 | 1.053445 | 0.001643 | 0.001680 | 0.001420 |
| mp_slice_2.test | RUN | 0.022027 | 0.046499 | 0.070984 | 0.000640 | 0.000725 | 0.001619 |
| mp_replace.test | RUN | 0.172269 | 1.040923 | 0.672032 | 0.001724 | 0.001450 | 0.001554 |
| mp_replace_if.test | RUN | 0.163226 | 0.910388 | 0.597931 | 0.001485 | 0.001330 | 0.001641 |
| mp_replace_if_q.test | RUN | 0.159370 | 0.898482 | 0.607626 | 0.001396 | 0.001728 | 0.001642 |
| mp_copy_if.test | RUN | 0.167870 | 1.246979 | 0.577311 | 0.001704 | 0.001654 | 0.001703 |
| mp_copy_if_q.test | RUN | 0.169166 | 1.270831 | 0.586667 | 0.001660 | 0.001580 | 0.001686 |
| mp_remove.test | RUN | 0.162981 | 0.868919 | 0.609248 | 0.001498 | 0.001725 | 0.001533 |
| mp_remove_if.test | RUN | 0.171279 | 1.341216 | 0.629108 | 0.001392 | 0.001681 | 0.002199 |
| mp_remove_if_q.test | RUN | 0.173275 | 1.330940 | 0.625866 | 0.001752 | 0.001317 | 0.001636 |
| mp_partition.test | RUN | 0.172659 | 1.267850 | 0.688112 | 0.001750 | 0.001594 | 0.001555 |
| mp_partition_q.test | RUN | 0.178729 | 1.263057 | 0.720472 | 0.001556 | 0.001664 | 0.001586 |
| mp_sort.test | RUN | 0.164499 | 0.907296 | 0.582703 | 0.001486 | 0.001668 | 0.001661 |
| mp_sort_q.test | RUN | 0.163630 | 0.890369 | 0.574660 | 0.001598 | 0.001641 | 0.001747 |
| mp_find.test | RUN | 0.156986 | 0.960905 | 0.515221 | 0.001544 | 0.001699 | 0.001331 |
| mp_find_if.test | RUN | 0.153565 | 0.901362 | 0.502983 | 0.001562 | 0.001790 | 0.001636 |
| mp_find_if_q.test | RUN | 0.164718 | 1.015042 | 0.589685 | 0.001515 | 0.001753 | 0.001686 |
| mp_reverse.test | RUN | 0.312845 | 2.684097 | 1.177186 | 0.001706 | 0.001585 | 0.001498 |
| mp_fold.test | RUN | 0.545565 | 2.103011 | 3.024887 | 0.001925 | 0.001751 | 0.001439 |
| mp_fold_q.test | RUN | 0.164382 | 0.917766 | 0.559003 | 0.001792 | 0.001341 | 0.001512 |
| mp_fold_q_sf.test | RUN | 0.141789 | 0.436330 | 0.423191 | 0.001499 | 0.001528 | 0.001627 |
| mp_reverse_fold.test | RUN | 0.288102 | 2.059793 | 0.824056 | 0.001428 | 0.001518 | 0.001571 |
| mp_reverse_fold_q.test | RUN | 0.165745 | 1.093562 | 0.603259 | 0.001568 | 0.001748 | 0.001515 |
| mp_unique.test | RUN | 0.172482 | 1.033648 | 0.593942 | 0.001408 | 0.001598 | 0.001526 |
| mp_unique_if.test | RUN | 0.303712 | 2.098196 | 0.925445 | 0.001648 | 0.001750 | 0.001334 |
| mp_unique_if_q.test | RUN | 0.255531 | 2.077029 | 0.772853 | 0.001743 | 0.001498 | 0.001384 |
| mp_all_of.test | RUN | 0.415537 | 1.147378 | 0.969760 | 0.001724 | 0.001744 | 0.001604 |
| mp_all_of_q.test | RUN | 0.142759 | 0.506226 | 0.429031 | 0.001411 | 0.001713 | 0.001540 |
| mp_any_of.test | RUN | 0.402164 | 1.173946 | 0.968273 | 0.001380 | 0.001427 | 0.001544 |
| mp_any_of_q.test | RUN | 0.146132 | 0.498835 | 0.440683 | 0.001664 | 0.001728 | 0.001596 |
| mp_none_of.test | RUN | 0.402922 | 1.149385 | 0.982324 | 0.001648 | 0.001568 | 0.001643 |
| mp_none_of_q.test | RUN | 0.139404 | 0.495796 | 0.420963 | 0.001531 | 0.001674 | 0.001687 |
| mp_replace_at.test | RUN | 0.169152 | 0.998272 | 0.648201 | 0.001460 | 0.001540 | 0.001773 |
| mp_replace_at_c.test | RUN | 0.167721 | 1.005490 | 0.686708 | 0.001347 | 0.001356 | 0.001236 |
| mp_for_each.test | RUN | 0.170368 | 0.645775 | 0.750274 | 0.001509 | 0.001717 | 0.001652 |
| mp_insert.test | RUN | 0.269603 | 2.020881 | 0.962226 | 0.001450 | 0.001571 | 0.001510 |
| mp_insert_2.test | RUN | 0.023612 | 0.045192 | 0.075751 | 0.000757 | 0.000624 | 0.001315 |
| mp_erase.test | RUN | 0.285837 | 2.133588 | 1.088574 | 0.001548 | 0.001692 | 0.001454 |
| mp_erase_2.test | RUN | 0.021881 | 0.043353 | 0.074352 | 0.000704 | 0.000743 | 0.001649 |
| mp_with_index.test | RUN | 0.370197 | 4.331873 | 2.335867 | 0.002016 | 0.002078 | 0.001898 |
| mp_with_index_cx.test | RUN | 0.002937 | 0.016143 | 0.025727 | 0.000681 | 0.000746 | 0.001540 |
| mp_from_sequence.test | RUN | 0.165860 | 1.124413 | 0.624507 | 0.001634 | 0.001629 | 0.001549 |
| mp_from_sequence_2.test | RUN | 0.174141 | 1.334300 | 0.685652 | 0.001439 | 0.001668 | 0.001625 |
| mp_from_sequence_3.test | RUN | 0.143179 | 0.576237 | 0.460339 | 0.001379 | 0.001694 | 0.001547 |
| mp_min_element.test | RUN | 0.139049 | 0.535574 | 0.445696 | 0.001507 | 0.001754 | 0.001600 |
| mp_min_element_2.test | RUN | 0.021785 | 0.046474 | 0.069767 | 0.000590 | 0.000702 | 0.001560 |
| mp_min_element_q.test | RUN | 0.138022 | 0.531289 | 0.412423 | 0.001451 | 0.001415 | 0.001448 |
| mp_min_element_q_2.test | RUN | 0.021588 | 0.047499 | 0.068050 | 0.000559 | 0.000667 | 0.001574 |
| mp_max_element.test | RUN | 0.145830 | 0.544215 | 0.451803 | 0.001140 | 0.001660 | 0.001468 |
| mp_max_element_2.test | RUN | 0.022521 | 0.046406 | 0.060700 | 0.000586 | 0.000673 | 0.001594 |
| mp_max_element_q.test | RUN | 0.140154 | 0.523246 | 0.436029 | 0.001420 | 0.001689 | 0.001542 |
| mp_max_element_q_2.test | RUN | 0.022581 | 0.043156 | 0.071751 | 0.000698 | 0.000759 | 0.001437 |
| mp_nth_element.test | RUN | 0.157423 | 0.745433 | 0.520810 | 0.001431 | 0.001768 | 0.001589 |
| mp_nth_element_q.test | RUN | 0.154693 | 0.749690 | 0.538399 | 0.001327 | 0.001578 | 0.001355 |
| mp_back.test | RUN | 0.146514 | 0.630365 | 0.521174 | 0.001434 | 0.001444 | 0.001323 |
| mp_back_2.test | RUN | 0.022202 | 0.046014 | 0.066831 | 0.000524 | 0.000801 | 0.001512 |
| mp_pop_back.test | RUN | 0.417443 | 4.120986 | 1.118324 | 0.001369 | 0.001729 | 0.001577 |
| mp_pop_back_2.test | RUN | 0.022812 | 0.046803 | 0.064946 | 0.000664 | 0.000634 | 0.001560 |
| mp_flatten.test | RUN | 0.177451 | 1.456381 | 0.727652 | 0.001623 | 0.001595 | 0.001662 |
| mp_rotate_left.test | RUN | 0.172712 | 1.501447 | 0.741381 | 0.001427 | 0.001584 | 0.001404 |
| mp_rotate_right.test | RUN | 0.183716 | 1.501075 | 0.738511 | 0.001522 | 0.001344 | 0.001547 |
| mp_power_set.test | RUN | 0.175309 | 1.500334 | 0.715027 | 0.001590 | 0.001703 | 0.001581 |
| mp_partial_sum.test | RUN | 0.243610 | 2.005377 | 0.824235 | 0.001519 | 0.001709 | 0.001457 |
| mp_iterate.test | RUN | 0.150702 | 0.585579 | 0.576638 | 0.001636 | 0.001699 | 0.001238 |
| mp_pairwise_fold.test | RUN | 0.174495 | 1.405530 | 0.728949 | 0.001450 | 0.001598 | 0.001641 |
| mp_pairwise_fold_q.test | RUN | 0.140038 | 0.408033 | 0.403604 | 0.001668 | 0.001519 | 0.001544 |
| mp_sliding_fold.test | RUN | 0.360839 | 2.681611 | 1.412136 | 0.001480 | 0.001602 | 0.001387 |
| mp_sliding_fold_q.test | RUN | 0.352280 | 2.691195 | 1.404824 | 0.001485 | 0.001504 | 0.001260 |
| mp_intersperse.test | RUN | 0.173469 | 0.995694 | 0.624236 | 0.001564 | 0.001709 | 0.001636 |
| mp_split.test | RUN | 0.267276 | 1.925943 | 0.898966 | 0.001506 | 0.001615 | 0.001412 |
| mp_join.test | RUN | 0.179615 | 1.621311 | 0.843600 | 0.001498 | 0.001393 | 0.001681 |
| integral.test | RUN | 0.145234 | 0.715405 | 0.491652 | 0.001586 | 0.001527 | 0.001767 |
| mp_value.test | RUN | 0.009942 | 0.026325 | 0.036464 | 0.000696 | 0.000590 | 0.001702 |
| mp_identity.test | RUN | 0.140393 | 0.661153 | 0.456024 | 0.001510 | 0.001241 | 0.001490 |
| mp_inherit.test | RUN | 0.133923 | 0.466441 | 0.426314 | 0.001585 | 0.001319 | 0.001621 |
| mp_if.test | RUN | 0.138310 | 0.535477 | 0.412718 | 0.001606 | 0.001481 | 0.001355 |
| mp_if_sf.test | RUN | 0.132412 | 0.398288 | 0.405794 | 0.001463 | 0.001446 | 0.001565 |
| mp_eval_if.test | RUN | 0.138881 | 0.575255 | 0.440026 | 0.001569 | 0.001788 | 0.001569 |
| mp_eval_if_sf.test | RUN | 0.127425 | 0.409110 | 0.385544 | 0.001492 | 0.001658 | 0.001628 |
| mp_valid.test | RUN | 0.132273 | 0.417012 | 0.377935 | 0.001523 | 0.001462 | 0.001568 |
| mp_defer.test | RUN | 0.136971 | 0.704060 | 0.477184 | 0.001426 | 0.001810 | 0.001622 |
| mp_quote.test | RUN | 0.139345 | 0.723590 | 0.507914 | 0.001506 | 0.001721 | 0.001359 |
| mp_invoke_q.test | RUN | 0.150066 | 0.957831 | 0.537056 | 0.001589 | 0.001824 | 0.001390 |
| mp_invoke_q_sf.test | RUN | 0.129109 | 0.426270 | 0.377743 | 0.001428 | 0.001606 | 0.001395 |
| mp_quote_trait.test | RUN | 0.143697 | 0.812665 | 0.463097 | 0.001569 | 0.001820 | 0.001632 |
| mp_cond.test | RUN | 0.140878 | 0.489305 | 0.413410 | 0.001494 | 0.001681 | 0.001172 |
| mp_cond_sf.test | RUN | 0.135457 | 0.441605 | 0.389269 | 0.001557 | 0.001847 | 0.001427 |
| mp_not_fn.test | RUN | 0.128838 | 0.418069 | 0.369530 | 0.001314 | 0.001708 | 0.001237 |
| mp_eval_if_not.test | RUN | 0.136269 | 0.588639 | 0.447032 | 0.001531 | 0.001500 | 0.001460 |
| mp_eval_or.test | RUN | 0.129057 | 0.315299 | 0.407498 | 0.001464 | 0.001789 | 0.001496 |
| mp_compose.test | RUN | 0.145852 | 0.965849 | 0.529027 | 0.001465 | 0.001385 | 0.001466 |
| mp_valid_and_true.test | RUN | 0.131960 | 0.486210 | 0.415935 | 0.001414 | 0.001750 | 0.001498 |
| mp_compose_sf.test | COMPILE | 0.031711 | 0.060024 | 0.098677 | — | — | — |
| integer_sequence.test | RUN | 0.149935 | 0.965858 | 0.582691 | 0.001233 | 0.001561 | 0.001529 |
| tuple_for_each.test | RUN | 0.132019 | 0.347102 | 0.422776 | 0.001418 | 0.001605 | 0.001632 |
| tuple_for_each_cx.test | COMPILE | 0.026576 | 0.052885 | 0.077294 | — | — | — |
| tuple_apply.test | RUN | 0.135258 | 0.369963 | 0.427683 | 0.001555 | 0.001428 | 0.001442 |
| tuple_apply_cx.test | COMPILE | 0.035302 | 0.070011 | 0.101704 | — | — | — |
| construct_from_tuple.test | RUN | 0.140258 | 0.361356 | 0.421374 | 0.001449 | 0.001716 | 0.001438 |
| construct_from_tuple_cx.test | COMPILE | 0.035450 | 0.071614 | 0.097449 | — | — | — |
| tuple_transform.test | RUN | 0.231647 | 0.745384 | 0.834107 | 0.001587 | 0.001465 | 0.001435 |
| tuple_transform_2.test | RUN | 0.194799 | 0.539376 | 0.757241 | 0.001534 | 0.001608 | 0.001663 |
| tuple_transform_cx.test | COMPILE | 0.040028 | 0.067820 | 0.103174 | — | — | — |
| mp_set_contains.test | RUN | 0.137192 | 0.484058 | 0.428830 | 0.001444 | 0.001410 | 0.001591 |
| mp_set_push_back.test | RUN | 0.173402 | 1.522501 | 0.732212 | 0.001638 | 0.001590 | 0.001539 |
| mp_set_push_front.test | RUN | 0.241181 | 1.843096 | 0.855208 | 0.001472 | 0.001709 | 0.001455 |
| mp_is_set.test | RUN | 0.132722 | 0.492045 | 0.444607 | 0.001697 | 0.001771 | 0.001519 |
| mp_set_union.test | RUN | 0.173145 | 1.284914 | 0.694850 | 0.001459 | 0.001726 | 0.001560 |
| mp_set_union_sf.test | RUN | 0.125891 | 0.406676 | 0.408713 | 0.001552 | 0.001641 | 0.001333 |
| mp_set_difference.test | RUN | 0.154875 | 1.019430 | 0.605275 | 0.001374 | 0.001748 | 0.001454 |
| mp_set_difference_sf.test | RUN | 0.132125 | 0.393908 | 0.401325 | 0.001406 | 0.001786 | 0.001338 |
| mp_set_intersection.test | RUN | 0.155790 | 1.007928 | 0.579756 | 0.001533 | 0.001525 | 0.001592 |
| mp_set_intersection_sf.test | RUN | 0.133271 | 0.415592 | 0.392953 | 0.001339 | 0.001769 | 0.001471 |
| mp_all.test | RUN | 0.133313 | 0.496354 | 0.437394 | 0.001470 | 0.001494 | 0.001546 |
| mp_all_2.test | RUN | 0.422259 | 1.076314 | 0.956889 | 0.001717 | 0.001654 | 0.001662 |
| mp_and.test | RUN | 0.140695 | 0.498333 | 0.427087 | 0.001639 | 0.001682 | 0.001420 |
| mp_any.test | RUN | 0.141020 | 0.479818 | 0.418096 | 0.001356 | 0.001696 | 0.001594 |
| mp_any_2.test | RUN | 0.406901 | 1.086127 | 0.982937 | 0.001316 | 0.001504 | 0.001642 |
| mp_or.test | RUN | 0.132400 | 0.492601 | 0.431939 | 0.001584 | 0.001651 | 0.001686 |
| mp_same.test | RUN | 0.274637 | 0.831875 | 0.654775 | 0.001572 | 0.001684 | 0.001487 |
| mp_plus.test | RUN | 0.138083 | 0.573689 | 0.499636 | 0.001119 | 0.001706 | 0.001359 |
| mp_less.test | RUN | 0.134462 | 0.485215 | 0.446481 | 0.001572 | 0.001578 | 0.001384 |
| mp_min.test | RUN | 0.131386 | 0.452887 | 0.421706 | 0.001338 | 0.001424 | 0.001431 |
| mp_max.test | RUN | 0.133824 | 0.506184 | 0.421216 | 0.001534 | 0.001628 | 0.001420 |
| mp_similar.test | RUN | 0.132070 | 0.500662 | 0.427421 | 0.001269 | 0.001357 | 0.001520 |
| mp_map_find.test | RUN | 0.153939 | 0.891657 | 0.560383 | 0.001694 | 0.001092 | 0.001676 |
| mp_map_find_2.test | RUN | 0.146811 | 0.346723 | 0.486316 | 0.001490 | 0.001394 | 0.001272 |
| mp_map_find_3.test | RUN | 0.143593 | 0.351952 | 0.486718 | 0.001395 | 0.001768 | 0.001313 |
| mp_map_find_4.test | RUN | 0.137867 | 0.336564 | 0.428482 | 0.001317 | 0.001453 | 0.001534 |
| mp_map_contains.test | RUN | 0.139023 | 0.515182 | 0.441224 | 0.001767 | 0.001804 | 0.001745 |
| mp_map_insert.test | RUN | 0.177238 | 1.687823 | 0.806606 | 0.001438 | 0.001710 | 0.001595 |
| mp_map_replace.test | RUN | 0.245813 | 1.943559 | 0.938442 | 0.001560 | 0.001784 | 0.001584 |
| mp_map_erase.test | RUN | 0.176542 | 1.438354 | 0.789054 | 0.001109 | 0.001723 | 0.001484 |
| mp_map_update.test | RUN | 0.149716 | 0.942216 | 0.605803 | 0.001764 | 0.001728 | 0.001599 |
| mp_map_update_q.test | RUN | 0.156465 | 0.946140 | 0.587850 | 0.001455 | 0.001756 | 0.001551 |
| mp_map_keys.test | RUN | 0.155573 | 0.830542 | 0.577325 | 0.001432 | 0.001754 | 0.001277 |
| mp_is_map.test | RUN | 0.141422 | 0.503404 | 0.464519 | 0.001407 | 0.001435 | 0.001319 |
| mp_bind.test | RUN | 0.171583 | 1.504546 | 0.689624 | 0.001686 | 0.001480 | 0.001673 |
| mp_bind_q.test | RUN | 0.154224 | 0.933119 | 0.549980 | 0.001494 | 0.001661 | 0.001652 |
| mp_bind_front.test | RUN | 0.151207 | 0.995568 | 0.550077 | 0.001088 | 0.001575 | 0.001338 |
| mp_bind_back.test | RUN | 0.154353 | 0.996109 | 0.545582 | 0.001575 | 0.001367 | 0.001251 |
| mp_lambda.test | RUN | 0.353982 | 3.125225 | 1.434407 | 0.001353 | 0.001331 | 0.001564 |
| mpl.test | RUN | 0.298418 | 0.807357 | 1.154374 | 0.001444 | 0.001696 | 0.001639 |
| mpl_list.test | RUN | 0.169018 | 0.596687 | 0.521638 | 0.001454 | 0.001529 | 0.001407 |
| mpl_tuple.test | RUN | 0.173598 | 0.597786 | 0.518604 | 0.001366 | 0.001335 | 0.001354 |
| version.test | RUN | 0.088310 | 0.216927 | 0.268641 | 0.001559 | 0.001582 | 0.001340 |
| mp11_version.test | RUN | 0.108769 | 0.251789 | 0.306764 | 0.001454 | 0.001646 | 0.001338 |
| list_version.test | RUN | 0.091740 | 0.231249 | 0.275828 | 0.001348 | 0.001666 | 0.001404 |
| algorithm_version.test | RUN | 0.100450 | 0.236702 | 0.287120 | 0.001516 | 0.001740 | 0.001336 |
| integral_version.test | RUN | 0.089166 | 0.228702 | 0.271799 | 0.001502 | 0.001530 | 0.001361 |
| utility_version.test | RUN | 0.091984 | 0.218547 | 0.274667 | 0.001476 | 0.001692 | 0.001524 |
| function_version.test | RUN | 0.091632 | 0.223877 | 0.270133 | 0.001293 | 0.001684 | 0.001536 |
| map_version.test | RUN | 0.103159 | 0.256752 | 0.296974 | 0.001505 | 0.001771 | 0.001380 |
| set_version.test | RUN | 0.092756 | 0.232433 | 0.279278 | 0.001431 | 0.001520 | 0.001338 |
| bind_version.test | RUN | 0.099546 | 0.240698 | 0.288941 | 0.001282 | 0.001630 | 0.001508 |
| integer_sequence_version.test | RUN | 0.087553 | 0.228866 | 0.266878 | 0.001218 | 0.001633 | 0.001161 |
| tuple_version.test | RUN | 0.098347 | 0.236049 | 0.194652 | 0.001284 | 0.001356 | 0.001530 |
| mpl_version.test | RUN | 0.088930 | 0.196952 | 0.280735 | 0.001118 | 0.001392 | 0.001094 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.005× | 1.008×, 1.002× | 1.007× |
| clang | 1.088× | 1.086×, 1.089× | 1.016× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52744780904).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.000872s | 0.000885s | 0.000910s | byte equality observed |
| bind_version.test | 10 | 0.000871s | 0.000853s | 0.000934s | byte equality observed |
| construct_from_tuple.test | 10 | 0.000882s | 0.000880s | 0.000960s | byte equality observed |
| function_version.test | 10 | 0.000875s | 0.000860s | 0.000932s | byte equality observed |
| integer_sequence.test | 10 | 0.000878s | 0.000868s | 0.000946s | byte equality observed |
| integer_sequence_version.test | 10 | 0.000869s | 0.000876s | 0.000922s | byte equality observed |
| integral.test | 10 | 0.000877s | 0.000893s | 0.000927s | byte equality observed |
| integral_version.test | 10 | 0.000875s | 0.000890s | 0.000919s | byte equality observed |
| list_version.test | 10 | 0.000872s | 0.000885s | 0.000908s | byte equality observed |
| map_version.test | 10 | 0.000904s | 0.000901s | 0.000904s | byte equality observed |
| mp11_version.test | 10 | 0.000912s | 0.000886s | 0.000905s | byte equality observed |
| mp_all.test | 10 | 0.000910s | 0.000895s | 0.000928s | byte equality observed |
| mp_all_2.test | 10 | 0.000917s | 0.000911s | 0.000915s | byte equality observed |
| mp_all_of.test | 10 | 0.000915s | 0.000881s | 0.000901s | byte equality observed |
| mp_all_of_q.test | 10 | 0.000925s | 0.000930s | 0.000906s | byte equality observed |
| mp_and.test | 10 | 0.000905s | 0.000889s | 0.000909s | byte equality observed |
| mp_any.test | 10 | 0.000903s | 0.000894s | 0.000927s | byte equality observed |
| mp_any_2.test | 10 | 0.000911s | 0.000945s | 0.000914s | byte equality observed |
| mp_any_of.test | 10 | 0.000897s | 0.000926s | 0.000907s | byte equality observed |
| mp_any_of_q.test | 10 | 0.000911s | 0.000921s | 0.000905s | byte equality observed |
| mp_append.test | 10 | 0.000901s | 0.000931s | 0.000922s | byte equality observed |
| mp_append_2.test | 10 | 0.000945s | 0.000921s | 0.000905s | byte equality observed |
| mp_append_3.test | 10 | 0.000425s | 0.000443s | 0.000884s | byte equality observed |
| mp_append_sf.test | 10 | 0.000911s | 0.000915s | 0.000909s | byte equality observed |
| mp_apply_q.test | 10 | 0.000909s | 0.000912s | 0.000921s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.000909s | 0.000912s | 0.000959s | byte equality observed |
| mp_assign.test | 10 | 0.000933s | 0.000954s | 0.000908s | byte equality observed |
| mp_assign_2.test | 10 | 0.000432s | 0.000431s | 0.000911s | byte equality observed |
| mp_at.test | 10 | 0.000921s | 0.000932s | 0.000914s | byte equality observed |
| mp_at_2.test | 10 | 0.000428s | 0.000420s | 0.000902s | byte equality observed |
| mp_at_sf.test | 10 | 0.000904s | 0.000935s | 0.000913s | byte equality observed |
| mp_back.test | 10 | 0.000908s | 0.000931s | 0.000898s | byte equality observed |
| mp_back_2.test | 10 | 0.000428s | 0.000427s | 0.000908s | byte equality observed |
| mp_bind.test | 10 | 0.000915s | 0.000905s | 0.000922s | byte equality observed |
| mp_bind_back.test | 10 | 0.000901s | 0.000909s | 0.000924s | byte equality observed |
| mp_bind_front.test | 10 | 0.000899s | 0.000899s | 0.000923s | byte equality observed |
| mp_bind_q.test | 10 | 0.000893s | 0.000909s | 0.000918s | byte equality observed |
| mp_clear.test | 10 | 0.000911s | 0.000916s | 0.000919s | byte equality observed |
| mp_clear_2.test | 10 | 0.000428s | 0.000431s | 0.000902s | byte equality observed |
| mp_compose.test | 10 | 0.000899s | 0.000906s | 0.000899s | byte equality observed |
| mp_cond.test | 10 | 0.000903s | 0.000893s | 0.000900s | byte equality observed |
| mp_cond_sf.test | 10 | 0.000898s | 0.000889s | 0.000912s | byte equality observed |
| mp_contains.test | 10 | 0.000923s | 0.000922s | 0.000906s | byte equality observed |
| mp_copy_if.test | 10 | 0.000924s | 0.000896s | 0.000932s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.000910s | 0.000907s | 0.000927s | byte equality observed |
| mp_count.test | 10 | 0.000933s | 0.000885s | 0.000907s | byte equality observed |
| mp_count_if.test | 10 | 0.000916s | 0.000896s | 0.000936s | byte equality observed |
| mp_count_if_q.test | 10 | 0.000919s | 0.000890s | 0.000909s | byte equality observed |
| mp_defer.test | 10 | 0.000898s | 0.000885s | 0.000919s | byte equality observed |
| mp_drop.test | 10 | 0.000914s | 0.000911s | 0.000921s | byte equality observed |
| mp_drop_2.test | 10 | 0.000437s | 0.000426s | 0.000881s | byte equality observed |
| mp_empty.test | 10 | 0.000923s | 0.000912s | 0.000910s | byte equality observed |
| mp_empty_2.test | 10 | 0.000433s | 0.000422s | 0.000886s | byte equality observed |
| mp_erase.test | 10 | 0.000938s | 0.000928s | 0.000940s | byte equality observed |
| mp_erase_2.test | 10 | 0.000431s | 0.000422s | 0.000914s | byte equality observed |
| mp_eval_if.test | 10 | 0.000910s | 0.000897s | 0.000889s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.000893s | 0.000893s | 0.000909s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.000894s | 0.000884s | 0.000915s | byte equality observed |
| mp_eval_or.test | 10 | 0.000890s | 0.000878s | 0.000910s | byte equality observed |
| mp_fill.test | 10 | 0.000930s | 0.000903s | 0.000900s | byte equality observed |
| mp_fill_2.test | 10 | 0.000436s | 0.000419s | 0.000885s | byte equality observed |
| mp_filter.test | 10 | 0.000903s | 0.000898s | 0.000927s | byte equality observed |
| mp_find.test | 10 | 0.000890s | 0.000912s | 0.000894s | byte equality observed |
| mp_find_if.test | 10 | 0.000900s | 0.000903s | 0.000905s | byte equality observed |
| mp_find_if_q.test | 10 | 0.000898s | 0.000901s | 0.000901s | byte equality observed |
| mp_flatten.test | 10 | 0.000923s | 0.000911s | 0.000899s | byte equality observed |
| mp_fold.test | 10 | 0.000920s | 0.000930s | 0.000907s | byte equality observed |
| mp_fold_q.test | 10 | 0.000894s | 0.000899s | 0.000917s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.000901s | 0.000893s | 0.000914s | byte equality observed |
| mp_for_each.test | 10 | 0.000882s | 0.000884s | 0.000916s | byte equality observed |
| mp_from_sequence.test | 10 | 0.000911s | 0.000900s | 0.000897s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.000901s | 0.000909s | 0.000892s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.000905s | 0.000911s | 0.000909s | byte equality observed |
| mp_front.test | 10 | 0.000924s | 0.000919s | 0.000891s | byte equality observed |
| mp_front_2.test | 10 | 0.000429s | 0.000428s | 0.000872s | byte equality observed |
| mp_identity.test | 10 | 0.000930s | 0.000896s | 0.000881s | byte equality observed |
| mp_if.test | 10 | 0.000920s | 0.000924s | 0.000889s | byte equality observed |
| mp_if_sf.test | 10 | 0.000925s | 0.000909s | 0.000902s | byte equality observed |
| mp_inherit.test | 10 | 0.000905s | 0.000903s | 0.000905s | byte equality observed |
| mp_insert.test | 10 | 0.000946s | 0.000924s | 0.000916s | byte equality observed |
| mp_insert_2.test | 10 | 0.000436s | 0.000428s | 0.000904s | byte equality observed |
| mp_intersperse.test | 10 | 0.000914s | 0.000915s | 0.000930s | byte equality observed |
| mp_invoke_q.test | 10 | 0.000919s | 0.000905s | 0.000939s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.000906s | 0.000908s | 0.000890s | byte equality observed |
| mp_iota.test | 10 | 0.000907s | 0.000914s | 0.000918s | byte equality observed |
| mp_iota_2.test | 10 | 0.000918s | 0.000892s | 0.000921s | byte equality observed |
| mp_is_list.test | 10 | 0.000922s | 0.000901s | 0.000911s | byte equality observed |
| mp_is_map.test | 10 | 0.000911s | 0.000908s | 0.000892s | byte equality observed |
| mp_is_set.test | 10 | 0.000891s | 0.000920s | 0.000893s | byte equality observed |
| mp_is_value_list.test | 10 | 0.000924s | 0.000916s | 0.000895s | byte equality observed |
| mp_iterate.test | 10 | 0.000908s | 0.000896s | 0.000899s | byte equality observed |
| mp_join.test | 10 | 0.000904s | 0.000901s | 0.000910s | byte equality observed |
| mp_lambda.test | 10 | 0.000932s | 0.000944s | 0.000916s | byte equality observed |
| mp_less.test | 10 | 0.000900s | 0.000907s | 0.000922s | byte equality observed |
| mp_list_c.test | 10 | 0.000909s | 0.000910s | 0.000917s | byte equality observed |
| mp_list_v.test | 10 | 0.000430s | 0.000430s | 0.000915s | byte equality observed |
| mp_map_contains.test | 10 | 0.000907s | 0.000903s | 0.000913s | byte equality observed |
| mp_map_erase.test | 10 | 0.000899s | 0.000903s | 0.000901s | byte equality observed |
| mp_map_find.test | 10 | 0.000884s | 0.000911s | 0.000923s | byte equality observed |
| mp_map_find_2.test | 10 | 0.000881s | 0.000904s | 0.000931s | byte equality observed |
| mp_map_find_3.test | 10 | 0.000906s | 0.000900s | 0.000911s | byte equality observed |
| mp_map_find_4.test | 10 | 0.000911s | 0.000930s | 0.000927s | byte equality observed |
| mp_map_insert.test | 10 | 0.000900s | 0.000936s | 0.000924s | byte equality observed |
| mp_map_keys.test | 10 | 0.000900s | 0.000911s | 0.000907s | byte equality observed |
| mp_map_replace.test | 10 | 0.000924s | 0.000924s | 0.000915s | byte equality observed |
| mp_map_update.test | 10 | 0.000911s | 0.000912s | 0.000911s | byte equality observed |
| mp_map_update_q.test | 10 | 0.000921s | 0.000919s | 0.000927s | byte equality observed |
| mp_max.test | 10 | 0.000898s | 0.000917s | 0.000925s | byte equality observed |
| mp_max_element.test | 10 | 0.000923s | 0.000912s | 0.000909s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000432s | 0.000419s | 0.000906s | byte equality observed |
| mp_max_element_q.test | 10 | 0.000927s | 0.000899s | 0.000902s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000441s | 0.000419s | 0.000900s | byte equality observed |
| mp_min.test | 10 | 0.000899s | 0.000877s | 0.000908s | byte equality observed |
| mp_min_element.test | 10 | 0.000901s | 0.000910s | 0.000907s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000438s | 0.000424s | 0.000897s | byte equality observed |
| mp_min_element_q.test | 10 | 0.000929s | 0.000911s | 0.000935s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000434s | 0.000437s | 0.000882s | byte equality observed |
| mp_none_of.test | 10 | 0.000918s | 0.000910s | 0.000900s | byte equality observed |
| mp_none_of_q.test | 10 | 0.000908s | 0.000888s | 0.000928s | byte equality observed |
| mp_not_fn.test | 10 | 0.000910s | 0.000908s | 0.000910s | byte equality observed |
| mp_nth_element.test | 10 | 0.000901s | 0.000927s | 0.000921s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.000905s | 0.000922s | 0.000938s | byte equality observed |
| mp_or.test | 10 | 0.000922s | 0.000917s | 0.000932s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.000921s | 0.000919s | 0.000919s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.000887s | 0.000925s | 0.000920s | byte equality observed |
| mp_partial_sum.test | 10 | 0.000932s | 0.000924s | 0.000913s | byte equality observed |
| mp_partition.test | 10 | 0.000907s | 0.000920s | 0.000914s | byte equality observed |
| mp_partition_q.test | 10 | 0.000917s | 0.000920s | 0.000910s | byte equality observed |
| mp_plus.test | 10 | 0.000916s | 0.000918s | 0.000891s | byte equality observed |
| mp_pop_back.test | 10 | 0.000942s | 0.000943s | 0.000954s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000435s | 0.000434s | 0.000898s | byte equality observed |
| mp_pop_front.test | 10 | 0.000909s | 0.000946s | 0.000930s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000432s | 0.000428s | 0.000890s | byte equality observed |
| mp_power_set.test | 10 | 0.000907s | 0.000921s | 0.000918s | byte equality observed |
| mp_product.test | 10 | 0.000909s | 0.000909s | 0.000928s | byte equality observed |
| mp_push_back.test | 10 | 0.000922s | 0.000948s | 0.000921s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000435s | 0.000430s | 0.000900s | byte equality observed |
| mp_push_front.test | 10 | 0.000906s | 0.000925s | 0.000913s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000434s | 0.000432s | 0.000906s | byte equality observed |
| mp_quote.test | 10 | 0.000903s | 0.000934s | 0.000913s | byte equality observed |
| mp_quote_trait.test | 10 | 0.000912s | 0.000926s | 0.000911s | byte equality observed |
| mp_remove.test | 10 | 0.000904s | 0.000929s | 0.000907s | byte equality observed |
| mp_remove_if.test | 10 | 0.000925s | 0.000929s | 0.000911s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.000898s | 0.000909s | 0.000916s | byte equality observed |
| mp_rename.test | 10 | 0.000918s | 0.000943s | 0.000907s | byte equality observed |
| mp_rename_2.test | 10 | 0.000444s | 0.000434s | 0.000888s | byte equality observed |
| mp_rename_v.test | 10 | 0.000441s | 0.000436s | 0.000886s | byte equality observed |
| mp_repeat.test | 10 | 0.000951s | 0.000930s | 0.000907s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000428s | 0.000429s | 0.000893s | byte equality observed |
| mp_repeat_3.test | 10 | 0.000910s | 0.000917s | 0.000894s | byte equality observed |
| mp_replace.test | 10 | 0.000913s | 0.000925s | 0.000889s | byte equality observed |
| mp_replace_at.test | 10 | 0.000911s | 0.000902s | 0.000895s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.000909s | 0.000902s | 0.000909s | byte equality observed |
| mp_replace_front.test | 10 | 0.000922s | 0.000937s | 0.000895s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000427s | 0.000437s | 0.000911s | byte equality observed |
| mp_replace_if.test | 10 | 0.000899s | 0.000918s | 0.000904s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.000923s | 0.000893s | 0.000898s | byte equality observed |
| mp_replace_second.test | 10 | 0.000926s | 0.000910s | 0.000895s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000435s | 0.000417s | 0.000891s | byte equality observed |
| mp_replace_third.test | 10 | 0.000931s | 0.000899s | 0.000927s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000435s | 0.000426s | 0.000892s | byte equality observed |
| mp_reverse.test | 10 | 0.000935s | 0.000924s | 0.000917s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.000931s | 0.000914s | 0.000919s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.000899s | 0.000929s | 0.000949s | byte equality observed |
| mp_rotate_left.test | 10 | 0.000921s | 0.000919s | 0.000906s | byte equality observed |
| mp_rotate_right.test | 10 | 0.000925s | 0.000927s | 0.000920s | byte equality observed |
| mp_same.test | 10 | 0.000922s | 0.000904s | 0.000947s | byte equality observed |
| mp_second.test | 10 | 0.000920s | 0.000905s | 0.000901s | byte equality observed |
| mp_second_2.test | 10 | 0.000432s | 0.000430s | 0.000901s | byte equality observed |
| mp_set_contains.test | 10 | 0.000897s | 0.000910s | 0.000896s | byte equality observed |
| mp_set_difference.test | 10 | 0.000894s | 0.000931s | 0.000912s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.000916s | 0.000923s | 0.000932s | byte equality observed |
| mp_set_intersection.test | 10 | 0.000906s | 0.000918s | 0.000905s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.000904s | 0.000933s | 0.000907s | byte equality observed |
| mp_set_push_back.test | 10 | 0.000910s | 0.000951s | 0.000928s | byte equality observed |
| mp_set_push_front.test | 10 | 0.000928s | 0.000942s | 0.000928s | byte equality observed |
| mp_set_union.test | 10 | 0.000912s | 0.000951s | 0.000900s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.000895s | 0.000901s | 0.000902s | byte equality observed |
| mp_similar.test | 10 | 0.000907s | 0.000919s | 0.000915s | byte equality observed |
| mp_size.test | 10 | 0.000917s | 0.000916s | 0.000913s | byte equality observed |
| mp_size_2.test | 10 | 0.000431s | 0.000429s | 0.000898s | byte equality observed |
| mp_slice.test | 10 | 0.000933s | 0.000922s | 0.000901s | byte equality observed |
| mp_slice_2.test | 10 | 0.000428s | 0.000431s | 0.000886s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.000919s | 0.000915s | 0.000880s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.000931s | 0.000911s | 0.000887s | byte equality observed |
| mp_sort.test | 10 | 0.000897s | 0.000916s | 0.000899s | byte equality observed |
| mp_sort_q.test | 10 | 0.000900s | 0.000919s | 0.000903s | byte equality observed |
| mp_split.test | 10 | 0.000915s | 0.000902s | 0.000939s | byte equality observed |
| mp_starts_with.test | 10 | 0.000906s | 0.000902s | 0.000895s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.000910s | 0.000902s | 0.000905s | byte equality observed |
| mp_take.test | 10 | 0.000918s | 0.000916s | 0.000897s | byte equality observed |
| mp_take_2.test | 10 | 0.000432s | 0.000436s | 0.000900s | byte equality observed |
| mp_third.test | 10 | 0.000914s | 0.000929s | 0.000903s | byte equality observed |
| mp_third_2.test | 10 | 0.000435s | 0.000441s | 0.000895s | byte equality observed |
| mp_transform.test | 10 | 0.000931s | 0.000924s | 0.000920s | byte equality observed |
| mp_transform_2.test | 10 | 0.000889s | 0.000878s | 0.000893s | byte equality observed |
| mp_transform_front.test | 10 | 0.000924s | 0.000929s | 0.000906s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000438s | 0.000428s | 0.000896s | byte equality observed |
| mp_transform_if.test | 10 | 0.000911s | 0.000918s | 0.000913s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.000913s | 0.000899s | 0.000934s | byte equality observed |
| mp_transform_q.test | 10 | 0.000926s | 0.000906s | 0.000903s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.000915s | 0.000899s | 0.000918s | byte equality observed |
| mp_transform_second.test | 10 | 0.000923s | 0.000924s | 0.000924s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000424s | 0.000431s | 0.000905s | byte equality observed |
| mp_transform_sf.test | 10 | 0.000903s | 0.000915s | 0.000906s | byte equality observed |
| mp_transform_third.test | 10 | 0.000916s | 0.000932s | 0.000917s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000429s | 0.000426s | 0.000882s | byte equality observed |
| mp_unique.test | 10 | 0.000909s | 0.000916s | 0.000919s | byte equality observed |
| mp_unique_if.test | 10 | 0.000916s | 0.000918s | 0.000934s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.000932s | 0.000910s | 0.000927s | byte equality observed |
| mp_valid.test | 10 | 0.000899s | 0.000916s | 0.000922s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.000914s | 0.000909s | 0.000925s | byte equality observed |
| mp_value.test | 10 | 0.000435s | 0.000427s | 0.000901s | byte equality observed |
| mp_with_index.test | 10 | 0.001291s | 0.001303s | 0.001224s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000430s | 0.000437s | 0.000888s | byte equality observed |
| mpl.test | 10 | 0.000919s | 0.000915s | 0.000918s | byte equality observed |
| mpl_list.test | 10 | 0.000898s | 0.000910s | 0.000903s | byte equality observed |
| mpl_tuple.test | 10 | 0.000912s | 0.000903s | 0.000902s | byte equality observed |
| mpl_version.test | 10 | 0.000913s | 0.000897s | 0.000901s | byte equality observed |
| set_version.test | 10 | 0.000905s | 0.000890s | 0.000926s | byte equality observed |
| tuple_apply.test | 10 | 0.000925s | 0.000903s | 0.000920s | byte equality observed |
| tuple_for_each.test | 10 | 0.000930s | 0.000920s | 0.000932s | byte equality observed |
| tuple_transform.test | 10 | 0.000915s | 0.000903s | 0.000917s | byte equality observed |
| tuple_transform_2.test | 10 | 0.000905s | 0.000899s | 0.000903s | byte equality observed |
| tuple_version.test | 10 | 0.000921s | 0.000893s | 0.000945s | byte equality observed |
| utility_version.test | 10 | 0.000890s | 0.000892s | 0.000927s | byte equality observed |
| version.test | 10 | 0.000893s | 0.000885s | 0.000905s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52744780904).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
