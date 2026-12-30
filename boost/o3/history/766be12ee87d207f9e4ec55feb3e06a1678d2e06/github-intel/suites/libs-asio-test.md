# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.836624 | 4.696079 | 3.962794 | 0.002548 | 0.002644 | 0.002251 |
| any_completion_executor_select.test | RUN | 0.841282 | 4.721323 | 4.282221 | 0.002332 | 0.002505 | 0.002366 |
| any_completion_handler.test | RUN | 0.820233 | 4.298701 | 3.707727 | 0.001658 | 0.001818 | 0.001935 |
| any_completion_handler_select.test | RUN | 0.883804 | 4.468376 | 3.910653 | 0.001761 | 0.002074 | 0.001975 |
| any_io_executor.test | RUN | 0.812991 | 5.085071 | 4.416155 | 0.002158 | 0.002711 | 0.002570 |
| any_io_executor_select.test | RUN | 0.900372 | 5.054683 | 4.618169 | 0.002670 | 0.002516 | 0.002491 |
| append.test | RUN | 0.730618 | 4.061424 | 3.307035 | 0.001790 | 0.001811 | 0.001718 |
| append_select.test | RUN | 0.718109 | 4.151760 | 3.299788 | 0.002000 | 0.001835 | 0.001738 |
| as_tuple.test | RUN | 0.961764 | 4.897200 | 4.600296 | 0.001912 | 0.002070 | 0.001828 |
| as_tuple_select.test | RUN | 0.955450 | 4.650749 | 4.568361 | 0.001630 | 0.001769 | 0.001727 |
| associated_allocator.test | LINK | 0.195162 | 0.417158 | 0.493850 | — | — | — |
| associated_allocator_select.test | LINK | 0.185096 | 0.409130 | 0.497739 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.202699 | 0.448927 | 0.534859 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.208963 | 0.442947 | 0.546419 | — | — | — |
| associated_executor.test | LINK | 0.303661 | 0.768183 | 0.899555 | — | — | — |
| associated_executor_select.test | LINK | 0.295165 | 0.767208 | 0.910466 | — | — | — |
| associated_immediate_executor.test | LINK | 0.281461 | 0.715356 | 0.785292 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.287107 | 0.707389 | 0.790550 | — | — | — |
| associator.test | LINK | 0.152957 | 0.343301 | 0.403752 | — | — | — |
| associator_select.test | LINK | 0.154014 | 0.340445 | 0.403152 | — | — | — |
| awaitable.test | LINK | 0.151204 | 0.336572 | 0.403003 | — | — | — |
| awaitable_select.test | LINK | 0.149722 | 0.336265 | 0.395655 | — | — | — |
| basic_datagram_socket.test | LINK | 0.479722 | 1.077798 | 1.518418 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.486074 | 1.078904 | 1.567467 | — | — | — |
| basic_deadline_timer.test | LINK | 0.561625 | 1.264129 | 1.756208 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.566838 | 1.244626 | 1.775434 | — | — | — |
| basic_file.test | LINK | 0.152543 | 0.342680 | 0.410841 | — | — | — |
| basic_file_select.test | LINK | 0.152688 | 0.341130 | 0.410150 | — | — | — |
| basic_random_access_file.test | LINK | 0.152126 | 0.344511 | 0.408144 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.152152 | 0.342645 | 0.410241 | — | — | — |
| basic_raw_socket.test | LINK | 0.471600 | 1.071854 | 1.523828 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.480681 | 1.102121 | 1.563343 | — | — | — |
| basic_readable_pipe.test | LINK | 0.452428 | 1.027930 | 1.314865 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.483439 | 1.088630 | 1.601745 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.469825 | 1.080766 | 1.524808 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.485100 | 1.112076 | 1.544788 | — | — | — |
| basic_signal_set.test | LINK | 0.432479 | 1.002632 | 1.196955 | — | — | — |
| basic_signal_set_select.test | LINK | 0.456898 | 1.072073 | 1.480484 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.477109 | 1.086318 | 1.526415 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.482505 | 1.110216 | 1.558767 | — | — | — |
| basic_stream_file.test | LINK | 0.150007 | 0.340816 | 0.412270 | — | — | — |
| basic_stream_file_select.test | LINK | 0.149350 | 0.341529 | 0.409134 | — | — | — |
| basic_stream_socket.test | LINK | 0.460797 | 1.079273 | 1.523457 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.478263 | 1.115955 | 1.550675 | — | — | — |
| basic_streambuf.test | LINK | 0.231151 | 0.492114 | 0.597789 | — | — | — |
| basic_streambuf_select.test | LINK | 0.235687 | 0.500054 | 0.600994 | — | — | — |
| basic_waitable_timer.test | LINK | 0.442773 | 1.016595 | 1.414743 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.451375 | 1.039836 | 1.472197 | — | — | — |
| basic_writable_pipe.test | LINK | 0.462981 | 1.034770 | 1.316787 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.481000 | 1.102033 | 1.614732 | — | — | — |
| bind_allocator.test | RUN | 0.794851 | 4.090151 | 3.600247 | 0.002210 | 0.002154 | 0.002310 |
| bind_allocator_select.test | RUN | 0.801331 | 4.177776 | 3.575270 | 0.002036 | 0.002087 | 0.001637 |
| bind_cancellation_slot.test | RUN | 0.806036 | 4.202888 | 3.686740 | 0.001352 | 0.001374 | 0.001337 |
| bind_cancellation_slot_select.test | RUN | 0.810098 | 4.198587 | 3.490766 | 0.001416 | 0.001355 | 0.001324 |
| bind_executor.test | RUN | 0.519654 | 2.729147 | 2.282787 | 0.002007 | 0.002283 | 0.002009 |
| bind_executor_select.test | RUN | 0.535809 | 2.834464 | 2.234967 | 0.001834 | 0.002486 | 0.001801 |
| bind_immediate_executor.test | RUN | 0.383474 | 2.318059 | 1.445576 | 0.001288 | 0.001286 | 0.001292 |
| bind_immediate_executor_select.test | RUN | 0.399676 | 2.266439 | 1.600416 | 0.001217 | 0.001354 | 0.001260 |
| buffer.test | RUN | 0.249164 | 0.921566 | 0.842753 | 0.001355 | 0.001248 | 0.001325 |
| buffer_select.test | RUN | 0.249524 | 0.925063 | 0.852473 | 0.001192 | 0.001249 | 0.001237 |
| buffer_registration.test | LINK | 0.176506 | 0.460372 | 0.489088 | — | — | — |
| buffer_registration_select.test | LINK | 0.175978 | 0.460274 | 0.494371 | — | — | — |
| buffered_read_stream.test | RUN | 0.893843 | 6.592937 | 5.555308 | 0.001733 | 0.002260 | 0.002364 |
| buffered_read_stream_select.test | RUN | 0.917688 | 6.643451 | 5.422252 | 0.001542 | 0.002076 | 0.002268 |
| buffered_stream.test | RUN | 1.662984 | 9.895466 | 9.236472 | 0.002292 | 0.002493 | 0.002114 |
| buffered_stream_select.test | RUN | 1.689773 | 9.942062 | 8.880737 | 0.002031 | 0.002147 | 0.002072 |
| buffered_write_stream.test | RUN | 1.618433 | 8.550713 | 7.939103 | 0.002086 | 0.001998 | 0.002300 |
| buffered_write_stream_select.test | RUN | 1.629034 | 8.634523 | 7.592418 | 0.002230 | 0.002115 | 0.002256 |
| buffers_iterator.test | RUN | 0.397708 | 0.781266 | 1.240057 | 0.001712 | 0.001714 | 0.001541 |
| buffers_iterator_select.test | RUN | 0.387730 | 0.777484 | 1.237872 | 0.001637 | 0.001747 | 0.001499 |
| cancel_after.test | RUN | 1.275337 | 6.698121 | 5.755416 | 0.004153 | 0.004245 | 0.004281 |
| cancel_after_select.test | RUN | 1.267191 | 6.712370 | 5.757374 | 0.003694 | 0.004218 | 0.003741 |
| cancel_at.test | RUN | 1.266932 | 5.575768 | 5.394061 | 0.004094 | 0.003618 | 0.003682 |
| cancel_at_select.test | RUN | 1.250216 | 5.496545 | 5.299018 | 0.003501 | 0.003398 | 0.003594 |
| cancellation_signal.test | LINK | 0.125924 | 0.266835 | 0.317981 | — | — | — |
| cancellation_signal_select.test | LINK | 0.133888 | 0.271940 | 0.318289 | — | — | — |
| cancellation_state.test | LINK | 0.196752 | 0.271520 | 0.318720 | — | — | — |
| cancellation_state_select.test | LINK | 0.197531 | 0.270998 | 0.316335 | — | — | — |
| cancellation_type.test | LINK | 0.150014 | 0.214018 | 0.403058 | — | — | — |
| cancellation_type_select.test | LINK | 0.154006 | 0.211995 | 0.409750 | — | — | — |
| co_composed.test | RUN | 0.150935 | 0.213849 | 0.406293 | 0.001605 | 0.001281 | 0.001715 |
| co_composed_select.test | RUN | 0.149526 | 0.213456 | 0.407092 | 0.001476 | 0.001250 | 0.001598 |
| co_spawn.test | LINK | 0.149995 | 0.212891 | 0.407059 | — | — | — |
| co_spawn_select.test | LINK | 0.151299 | 0.211592 | 0.410569 | — | — | — |
| completion_condition.test | LINK | 0.197004 | 0.333281 | 0.533677 | — | — | — |
| completion_condition_select.test | LINK | 0.197070 | 0.375696 | 0.531431 | — | — | — |
| compose.test | RUN | 0.988792 | 5.145999 | 4.612801 | 0.002412 | 0.002470 | 0.002367 |
| compose_select.test | RUN | 1.002160 | 5.119500 | 4.595350 | 0.001877 | 0.002128 | 0.001927 |
| composed.test | RUN | 0.952621 | 5.179112 | 4.590668 | 0.001951 | 0.001860 | 0.001693 |
| composed_select.test | RUN | 0.948654 | 5.051737 | 4.562254 | 0.001863 | 0.001809 | 0.001891 |
| config.test | RUN | 0.433399 | 3.332783 | 2.106508 | 0.001861 | 0.001852 | 0.001774 |
| config_select.test | RUN | 0.480467 | 3.483252 | 2.328836 | 0.001848 | 0.001887 | 0.001743 |
| connect.test | LINK | 1.801010 | 10.739112 | 9.634255 | — | — | — |
| connect_select.test | LINK | 1.803171 | 10.831903 | 9.713966 | — | — | — |
| connect_pipe.test | RUN | 0.847866 | 4.150859 | 3.531120 | 0.001930 | 0.001884 | 0.001864 |
| connect_pipe_select.test | RUN | 0.869654 | 4.321643 | 3.772446 | 0.001816 | 0.001854 | 0.001825 |
| consign.test | RUN | 0.720163 | 4.030912 | 3.239768 | 0.001668 | 0.001947 | 0.001861 |
| consign_select.test | RUN | 0.727387 | 4.146401 | 3.205143 | 0.001761 | 0.001940 | 0.001466 |
| coroutine.test | LINK | 0.161119 | 0.400052 | 0.438108 | — | — | — |
| coroutine_select.test | LINK | 0.160353 | 0.398878 | 0.459889 | — | — | — |
| deadline_timer.test | RUN | 1.074736 | 5.273227 | 4.686143 | 0.003462 | 0.003289 | 0.003657 |
| deadline_timer_select.test | RUN | 1.083740 | 5.176392 | 4.661423 | 0.002931 | 0.003072 | 0.002994 |
| deferred.test | RUN | 0.167467 | 0.364787 | 0.447432 | 0.001541 | 0.001801 | 0.001696 |
| deferred_select.test | RUN | 0.168934 | 0.363336 | 0.445920 | 0.001728 | 0.001820 | 0.001699 |
| detached.test | LINK | 0.193486 | 0.398152 | 0.490962 | — | — | — |
| detached_select.test | LINK | 0.195721 | 0.401647 | 0.497583 | — | — | — |
| disposition.test | RUN | 0.270270 | 0.969461 | 0.920008 | 0.001345 | 0.001915 | 0.001736 |
| disposition_select.test | RUN | 0.267242 | 0.976819 | 0.929099 | 0.001389 | 0.001881 | 0.001798 |
| error.test | RUN | 0.160372 | 0.937804 | 0.845674 | 0.001302 | 0.001913 | 0.001928 |
| error_select.test | RUN | 0.159960 | 0.951588 | 0.808034 | 0.001312 | 0.001808 | 0.001654 |
| file_base.test | LINK | 0.193325 | 0.768818 | 0.883746 | — | — | — |
| file_base_select.test | LINK | 0.194515 | 0.780108 | 0.763436 | — | — | — |
| fwd_first.test | LINK | 0.449980 | 1.094820 | 1.557172 | — | — | — |
| fwd_last.test | LINK | 0.450858 | 1.035325 | 1.543103 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.168212 | 0.425786 | 0.561100 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.165922 | 0.424398 | 0.554483 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.770902 | 3.968830 | 3.276299 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.753442 | 4.100844 | 3.222387 | — | — | — |
| generic_raw_protocol.test | LINK | 0.770804 | 3.982480 | 3.292647 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.749934 | 4.132366 | 3.213456 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.669553 | 3.367551 | 2.808756 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.657732 | 3.424094 | 2.766677 | — | — | — |
| generic_stream_protocol.test | LINK | 0.716256 | 3.618813 | 3.015047 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.697287 | 3.736906 | 2.984778 | — | — | — |
| high_resolution_timer.test | LINK | 0.281008 | 0.639820 | 0.857336 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.289228 | 0.662326 | 0.885099 | — | — | — |
| immediate.test | LINK | 0.194321 | 0.492477 | 0.534642 | — | — | — |
| immediate_select.test | LINK | 0.193956 | 0.492093 | 0.535814 | — | — | — |
| inline_executor.test | RUN | 0.239729 | 0.768176 | 0.804863 | 0.001277 | 0.001329 | 0.001252 |
| inline_executor_select.test | RUN | 0.241042 | 0.777958 | 0.809835 | 0.001265 | 0.001351 | 0.001231 |
| inline_or_executor.test | RUN | 0.418709 | 2.397615 | 1.612576 | 0.001413 | 0.001329 | 0.001306 |
| inline_or_executor_select.test | RUN | 0.439055 | 2.440375 | 1.751803 | 0.001265 | 0.001284 | 0.001288 |
| io_context.test | RUN | 0.631847 | 3.553578 | 2.825209 | 0.002374 | 0.002420 | 0.002414 |
| io_context_select.test | RUN | 0.641101 | 3.517065 | 2.827568 | 0.002112 | 0.002328 | 0.002345 |
| io_context_strand.test | RUN | 0.577246 | 4.248882 | 2.468616 | 0.002264 | 0.002704 | 0.002281 |
| io_context_strand_select.test | RUN | 0.584980 | 4.530519 | 2.467355 | 0.002143 | 0.002849 | 0.002162 |
| ip_address.test | LINK | 0.200230 | 1.080304 | 0.692662 | — | — | — |
| ip_address_select.test | LINK | 0.200265 | 1.086189 | 0.683418 | — | — | — |
| ip_address_v4.test | LINK | 0.206079 | 1.139384 | 0.753755 | — | — | — |
| ip_address_v4_select.test | LINK | 0.205375 | 1.140027 | 0.746896 | — | — | — |
| ip_address_v6.test | LINK | 0.253701 | 1.386982 | 0.924293 | — | — | — |
| ip_address_v6_select.test | LINK | 0.259285 | 1.411741 | 0.909784 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.172264 | 0.502811 | 0.587873 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.174025 | 0.521120 | 0.590920 | — | — | — |
| ip_basic_resolver.test | LINK | 0.288747 | 0.644048 | 0.875691 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.294139 | 0.656839 | 0.907741 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.094761 | 0.216365 | 0.247015 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.095201 | 0.213923 | 0.246290 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.170670 | 0.443743 | 0.568462 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.171290 | 0.438649 | 0.571887 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.166121 | 0.422685 | 0.555745 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.165852 | 0.426758 | 0.555919 | — | — | — |
| ip_host_name.test | RUN | 0.179821 | 0.577372 | 0.663761 | 0.001306 | 0.001187 | 0.001685 |
| ip_host_name_select.test | RUN | 0.181172 | 0.575680 | 0.674579 | 0.001196 | 0.001314 | 0.001481 |
| ip_icmp.test | RUN | 0.969273 | 6.640153 | 6.860989 | 0.001295 | 0.001779 | 0.001726 |
| ip_icmp_select.test | RUN | 0.953682 | 6.544969 | 6.693822 | 0.001229 | 0.001794 | 0.001596 |
| ip_multicast.test | RUN | 0.550283 | 4.309878 | 3.818847 | 0.001399 | 0.002035 | 0.001814 |
| ip_multicast_select.test | RUN | 0.555330 | 4.322275 | 3.779980 | 0.001341 | 0.001978 | 0.001576 |
| ip_resolver_query_base.test | LINK | 0.110209 | 0.372134 | 0.433698 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.110555 | 0.377076 | 0.432185 | — | — | — |
| ip_tcp.test | RUN | 1.485829 | 12.824492 | 10.652580 | 0.001764 | 0.002488 | 0.002408 |
| ip_tcp_select.test | RUN | 1.445961 | 13.234801 | 10.274017 | 0.001646 | 0.002546 | 0.002288 |
| ip_udp.test | RUN | 1.043821 | 9.084016 | 7.290449 | 0.001510 | 0.002006 | 0.001771 |
| ip_udp_select.test | RUN | 1.020906 | 9.381760 | 7.095913 | 0.001475 | 0.001964 | 0.001975 |
| ip_unicast.test | RUN | 0.485328 | 3.951278 | 3.342628 | 0.001383 | 0.001874 | 0.002088 |
| ip_unicast_select.test | RUN | 0.495221 | 4.037848 | 3.304810 | 0.001204 | 0.002132 | 0.001757 |
| ip_v6_only.test | RUN | 0.496370 | 4.078046 | 3.447795 | 0.001344 | 0.001755 | 0.001887 |
| ip_v6_only_select.test | RUN | 0.510284 | 4.208291 | 3.441690 | 0.001260 | 0.001744 | 0.001904 |
| is_read_buffered.test | RUN | 0.356542 | 1.215423 | 1.774990 | 0.001789 | 0.001696 | 0.001507 |
| is_read_buffered_select.test | RUN | 0.359800 | 1.231919 | 1.805173 | 0.001484 | 0.001802 | 0.001447 |
| is_write_buffered.test | RUN | 0.520854 | 1.221732 | 1.743102 | 0.001486 | 0.001736 | 0.001706 |
| is_write_buffered_select.test | RUN | 0.545702 | 1.239623 | 1.798984 | 0.001547 | 0.001865 | 0.001742 |
| local_basic_endpoint.test | LINK | 0.265897 | 0.675434 | 0.915810 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.260127 | 0.668915 | 0.913450 | — | — | — |
| local_connect_pair.test | LINK | 0.715775 | 3.990079 | 3.199663 | — | — | — |
| local_connect_pair_select.test | LINK | 0.719590 | 3.975887 | 3.146423 | — | — | — |
| local_datagram_protocol.test | LINK | 0.981285 | 5.255120 | 4.537303 | — | — | — |
| local_datagram_protocol_select.test | LINK | 0.991021 | 5.331145 | 4.481678 | — | — | — |
| local_seq_packet_protocol.test | LINK | 1.013594 | 5.132755 | 4.520688 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 1.006815 | 5.175305 | 4.510004 | — | — | — |
| local_stream_protocol.test | LINK | 0.929553 | 4.910123 | 4.290112 | — | — | — |
| local_stream_protocol_select.test | LINK | 0.941672 | 4.932152 | 4.253982 | — | — | — |
| placeholders.test | LINK | 0.166576 | 0.361406 | 0.444059 | — | — | — |
| placeholders_select.test | LINK | 0.164013 | 0.362993 | 0.440305 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.458255 | 1.021045 | 1.342074 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.473168 | 1.105508 | 1.594267 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.455862 | 1.025729 | 1.328513 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.472760 | 1.083228 | 1.604900 | — | — | — |
| posix_descriptor_base.test | LINK | 0.184828 | 0.389955 | 0.442647 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.180907 | 0.392962 | 0.443220 | — | — | — |
| posix_stream_descriptor.test | LINK | 0.952645 | 4.987733 | 4.239850 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 0.977367 | 5.042750 | 4.313709 | — | — | — |
| prepend.test | RUN | 0.734744 | 4.007396 | 3.350773 | 0.001692 | 0.002016 | 0.001616 |
| prepend_select.test | RUN | 0.737748 | 4.130131 | 3.320445 | 0.001795 | 0.001818 | 0.001573 |
| random_access_file.test | LINK | 0.428099 | 0.925256 | 1.077378 | — | — | — |
| random_access_file_select.test | LINK | 0.442714 | 0.992652 | 1.345640 | — | — | — |
| read.test | RUN | 3.788312 | 24.839443 | 19.531960 | 0.002525 | 0.002672 | 0.002482 |
| read_select.test | RUN | 3.823550 | 24.819429 | 19.708653 | 0.002574 | 0.002379 | 0.002527 |
| read_at.test | RUN | 3.708074 | 33.103428 | 25.797937 | 0.003262 | 0.003203 | 0.002878 |
| read_at_select.test | RUN | 3.746987 | 33.036901 | 25.945148 | 0.002767 | 0.003190 | 0.002826 |
| read_until.test | RUN | 1.586887 | 9.600416 | 7.426538 | 0.001986 | 0.002088 | 0.002030 |
| read_until_select.test | RUN | 1.611502 | 9.812779 | 7.656151 | 0.001702 | 0.002150 | 0.002066 |
| readable_pipe.test | LINK | 0.762061 | 4.090394 | 3.303836 | — | — | — |
| readable_pipe_select.test | LINK | 0.780716 | 4.315232 | 3.529741 | — | — | — |
| recycling_allocator.test | RUN | 0.225660 | 0.569018 | 0.631745 | 0.001639 | 0.001796 | 0.001672 |
| recycling_allocator_select.test | RUN | 0.226404 | 0.578422 | 0.646256 | 0.001526 | 0.001817 | 0.001656 |
| redirect_disposition.test | LINK | 1.014571 | 5.683505 | 5.002968 | — | — | — |
| redirect_disposition_select.test | LINK | 1.025561 | 5.654798 | 5.004668 | — | — | — |
| redirect_error.test | LINK | 0.918296 | 4.750963 | 4.385767 | — | — | — |
| redirect_error_select.test | LINK | 0.929636 | 4.600056 | 4.364613 | — | — | — |
| registered_buffer.test | LINK | 0.219847 | 0.480461 | 0.578895 | — | — | — |
| registered_buffer_select.test | LINK | 0.217776 | 0.479939 | 0.583327 | — | — | — |
| signal_set.test | RUN | 0.736773 | 3.981281 | 3.112041 | 0.001713 | 0.001812 | 0.001781 |
| signal_set_select.test | RUN | 0.779552 | 4.092356 | 3.396388 | 0.001782 | 0.001826 | 0.001738 |
| signal_set_base.test | LINK | 0.179295 | 0.376888 | 0.437397 | — | — | — |
| signal_set_base_select.test | LINK | 0.174494 | 0.362855 | 0.434468 | — | — | — |
| socket_base.test | RUN | 0.992810 | 5.867157 | 4.718480 | 0.002157 | 0.001956 | 0.001912 |
| socket_base_select.test | RUN | 1.018435 | 5.702727 | 4.725937 | 0.001904 | 0.002036 | 0.001882 |
| spawn.test | RUN | 1.647989 | 9.647747 | 8.162233 | 0.001878 | 0.002137 | 0.001996 |
| spawn_select.test | RUN | 1.638633 | 9.520363 | 8.073784 | 0.001838 | 0.002058 | 0.002046 |
| static_thread_pool.test | RUN | 0.399348 | 0.894204 | 1.067122 | 0.001748 | 0.001777 | 0.001642 |
| static_thread_pool_select.test | RUN | 0.418589 | 0.965359 | 1.360553 | 0.001661 | 0.001732 | 0.001663 |
| steady_timer.test | LINK | 0.447265 | 1.000387 | 1.445507 | — | — | — |
| steady_timer_select.test | LINK | 0.452732 | 0.968160 | 1.489925 | — | — | — |
| strand.test | RUN | 1.007299 | 5.412849 | 4.828607 | 0.002501 | 0.002804 | 0.002498 |
| strand_select.test | RUN | 1.020029 | 5.431162 | 4.831095 | 0.002098 | 0.002886 | 0.002654 |
| stream_file.test | LINK | 0.418294 | 0.936689 | 1.093050 | — | — | — |
| stream_file_select.test | LINK | 0.437632 | 0.990964 | 1.339709 | — | — | — |
| streambuf.test | RUN | 0.262819 | 0.638428 | 0.785048 | 0.001308 | 0.001198 | 0.001602 |
| streambuf_select.test | RUN | 0.226832 | 0.549970 | 0.527698 | 0.001293 | 0.001317 | 0.001227 |
| system_timer.test | LINK | 0.628059 | 3.400809 | 3.078769 | — | — | — |
| system_timer_select.test | LINK | 0.637019 | 3.357519 | 2.781269 | — | — | — |
| system_context.test | LINK | 0.260643 | 0.575073 | 0.635077 | — | — | — |
| system_context_select.test | LINK | 0.269342 | 0.614774 | 0.808884 | — | — | — |
| system_executor.test | LINK | 0.352428 | 1.911019 | 1.300327 | — | — | — |
| system_executor_select.test | LINK | 0.361274 | 1.880907 | 1.451958 | — | — | — |
| this_coro.test | LINK | 0.098356 | 0.211738 | 0.249079 | — | — | — |
| this_coro_select.test | LINK | 0.096745 | 0.215629 | 0.251024 | — | — | — |
| thread_pool.test | RUN | 0.420508 | 3.077625 | 1.691868 | 0.002403 | 0.003390 | 0.002566 |
| thread_pool_select.test | RUN | 0.431698 | 3.400283 | 1.844552 | 0.002541 | 0.003266 | 0.002372 |
| time_traits.test | LINK | 0.213871 | 0.718503 | 0.813587 | — | — | — |
| time_traits_select.test | LINK | 0.215239 | 0.713110 | 0.814901 | — | — | — |
| ts_buffer.test | LINK | 0.206171 | 0.794937 | 0.613365 | — | — | — |
| ts_buffer_select.test | LINK | 0.206927 | 0.792911 | 0.905424 | — | — | — |
| ts_executor.test | LINK | 0.298878 | 1.090175 | 1.412336 | — | — | — |
| ts_executor_select.test | LINK | 0.314079 | 1.153382 | 1.698554 | — | — | — |
| ts_internet.test | LINK | 0.327578 | 1.209551 | 1.748646 | — | — | — |
| ts_internet_select.test | LINK | 0.333210 | 1.222005 | 1.753734 | — | — | — |
| ts_io_context.test | LINK | 0.263824 | 0.922012 | 1.049618 | — | — | — |
| ts_io_context_select.test | LINK | 0.281431 | 0.989403 | 1.344226 | — | — | — |
| ts_net.test | LINK | 0.402861 | 1.426863 | 2.135590 | — | — | — |
| ts_net_select.test | LINK | 0.402905 | 1.462459 | 2.182687 | — | — | — |
| ts_netfwd.test | LINK | 0.391872 | 1.434201 | 2.112943 | — | — | — |
| ts_netfwd_select.test | LINK | 0.402731 | 1.483554 | 2.172429 | — | — | — |
| ts_socket.test | LINK | 0.322348 | 1.130713 | 1.639042 | — | — | — |
| ts_socket_select.test | LINK | 0.326787 | 1.152040 | 1.651704 | — | — | — |
| ts_timer.test | LINK | 0.285728 | 1.004934 | 1.415414 | — | — | — |
| ts_timer_select.test | LINK | 0.290516 | 1.047483 | 1.450138 | — | — | — |
| use_awaitable.test | LINK | 0.096859 | 0.344285 | 0.408114 | — | — | — |
| use_awaitable_select.test | LINK | 0.098836 | 0.341595 | 0.408472 | — | — | — |
| wait_traits.test | LINK | 0.095316 | 0.337362 | 0.392805 | — | — | — |
| wait_traits_select.test | LINK | 0.097951 | 0.343266 | 0.400997 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.095311 | 0.333833 | 0.408975 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.097275 | 0.341294 | 0.407770 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.095418 | 0.341069 | 0.396404 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.101412 | 0.336826 | 0.402581 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.096716 | 0.340104 | 0.407140 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.152794 | 0.338120 | 0.405345 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.151827 | 0.343038 | 0.395275 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.151718 | 0.343407 | 0.401937 | — | — | — |
| windows_object_handle.test | LINK | 0.426084 | 0.922693 | 1.084668 | — | — | — |
| windows_object_handle_select.test | LINK | 0.435056 | 1.002476 | 1.341508 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.433119 | 0.965124 | 1.178862 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.462706 | 1.039486 | 1.468836 | — | — | — |
| windows_random_access_handle.test | LINK | 0.426403 | 0.936926 | 1.072644 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.433129 | 0.982082 | 1.357563 | — | — | — |
| windows_stream_handle.test | LINK | 0.416892 | 0.934308 | 1.072639 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.432420 | 0.984888 | 1.359083 | — | — | — |
| writable_pipe.test | LINK | 0.764793 | 4.099141 | 3.393248 | — | — | — |
| writable_pipe_select.test | LINK | 0.801254 | 4.295070 | 3.553668 | — | — | — |
| write.test | RUN | 3.698149 | 20.702666 | 19.033510 | 0.002672 | 0.002430 | 0.002535 |
| write_select.test | RUN | 3.727677 | 20.712834 | 19.225817 | 0.002412 | 0.002398 | 0.002554 |
| write_at.test | RUN | 3.679914 | 27.619525 | 24.312824 | 0.002882 | 0.002784 | 0.002719 |
| write_at_select.test | RUN | 3.683912 | 27.719865 | 24.755081 | 0.002850 | 0.002697 | 0.002680 |
| any_executor.test | RUN | 1.176982 | 9.091135 | 7.684884 | 0.002695 | 0.002437 | 0.002336 |
| blocking.test | RUN | 2.198202 | 12.146622 | 15.837502 | 0.005228 | 0.005311 | 0.005248 |
| blocking_adaptation.test | RUN | 1.124380 | 5.238474 | 7.188403 | 0.003228 | 0.003240 | 0.003187 |
| context_as.test | RUN | 0.620251 | 3.598343 | 2.409644 | 0.001690 | 0.001704 | 0.001907 |
| executor.test | RUN | 0.155414 | 0.356104 | 0.444156 | 0.001536 | 0.001635 | 0.001709 |
| inline_exception_handling.test | RUN | 2.196260 | 11.134372 | 15.944893 | 0.004037 | 0.003401 | 0.003447 |
| invocable_archetype.test | RUN | 0.152799 | 0.352757 | 0.412832 | 0.001816 | 0.001890 | 0.001656 |
| mapping.test | RUN | 1.983430 | 10.931095 | 15.296855 | 0.003224 | 0.003584 | 0.003492 |
| outstanding_work.test | RUN | 1.030570 | 5.019109 | 6.891976 | 0.003099 | 0.003134 | 0.003235 |
| prefer_only.test | RUN | 0.345479 | 1.970158 | 1.551810 | 0.001743 | 0.001726 | 0.001610 |
| relationship.test | RUN | 0.945435 | 4.820318 | 6.739456 | 0.002082 | 0.003229 | 0.003189 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.003× | 1.009×, 0.997× | 1.001× |
| clang | 0.996× | 0.998×, 0.994× | 1.016× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52760970501).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 3 | 0.001719s | 0.001744s | 0.001680s | byte equality observed |
| any_completion_executor_select.test | 4 | 0.001619s | 0.001694s | 0.001686s | byte equality observed |
| any_completion_handler.test | 6 | 0.001346s | 0.001360s | 0.001360s | byte equality observed |
| any_completion_handler_select.test | 10 | 0.001359s | 0.001354s | 0.001369s | byte equality observed |
| any_io_executor.test | 5 | 0.001700s | 0.001740s | 0.001707s | byte equality observed |
| any_io_executor_select.test | 7 | 0.001705s | 0.001692s | 0.001689s | byte equality observed |
| append.test | 9 | 0.001300s | 0.001289s | 0.001293s | byte equality observed |
| append_select.test | 8 | 0.001283s | 0.001264s | 0.001264s | byte equality observed |
| as_tuple.test | 10 | 0.001380s | 0.001391s | 0.001382s | byte equality observed |
| as_tuple_select.test | 10 | 0.001305s | 0.001220s | 0.001298s | byte equality observed |
| bind_allocator.test | 1 | 0.001746s | 0.001798s | 0.001762s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001492s | 0.001390s | 0.001501s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.001181s | 0.001180s | 0.001142s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.001075s | 0.001050s | 0.001034s | byte equality observed |
| bind_executor.test | 1 | 0.001774s | 0.001770s | 0.001729s | byte equality observed |
| bind_executor_select.test | 1 | 0.001907s | 0.001963s | 0.001859s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.001114s | 0.001144s | 0.001099s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.001122s | 0.001178s | 0.001145s | byte equality observed |
| buffer.test | 10 | 0.001107s | 0.001095s | 0.001070s | byte equality observed |
| buffer_select.test | 10 | 0.001090s | 0.001066s | 0.001059s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001365s | 0.001373s | 0.001363s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.001334s | 0.001313s | 0.001379s | byte equality observed |
| buffered_stream.test | 10 | 0.001358s | 0.001372s | 0.001355s | byte equality observed |
| buffered_stream_select.test | 10 | 0.001345s | 0.001295s | 0.001356s | byte equality observed |
| buffered_write_stream.test | 10 | 0.001336s | 0.001320s | 0.001372s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.001317s | 0.001316s | 0.001347s | byte equality observed |
| buffers_iterator.test | 10 | 0.001063s | 0.001041s | 0.001034s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.001007s | 0.001008s | 0.000992s | byte equality observed |
| cancel_after.test | 1 | 0.003623s | 0.003554s | 0.003526s | byte equality observed |
| cancel_after_select.test | 1 | 0.003084s | 0.003089s | 0.003057s | byte equality observed |
| cancel_at.test | 1 | 0.003498s | 0.003771s | 0.003733s | byte equality observed |
| cancel_at_select.test | 1 | 0.003559s | 0.003660s | 0.003380s | byte equality observed |
| co_composed.test | 10 | 0.001065s | 0.001068s | 0.001056s | byte equality observed |
| co_composed_select.test | 10 | 0.001002s | 0.001005s | 0.000991s | byte equality observed |
| compose.test | 1 | 0.001873s | 0.001899s | 0.001677s | byte equality observed |
| compose_select.test | 1 | 0.001539s | 0.001505s | 0.001504s | byte equality observed |
| composed.test | 1 | 0.001970s | 0.001962s | 0.001998s | byte equality observed |
| composed_select.test | 1 | 0.001680s | 0.001704s | 0.001671s | byte equality observed |
| config.test | 10 | 0.001138s | 0.001149s | 0.001144s | byte equality observed |
| config_select.test | 10 | 0.001165s | 0.001122s | 0.001178s | byte equality observed |
| connect_pipe.test | 10 | 0.001168s | 0.001191s | 0.001127s | byte equality observed |
| connect_pipe_select.test | 10 | 0.001146s | 0.001155s | 0.001132s | byte equality observed |
| consign.test | 10 | 0.001147s | 0.001107s | 0.001144s | byte equality observed |
| consign_select.test | 10 | 0.001063s | 0.001072s | 0.001051s | byte equality observed |
| deadline_timer.test | 1 | 0.002387s | 0.002461s | 0.002451s | byte equality observed |
| deadline_timer_select.test | 1 | 0.002263s | 0.002194s | 0.002221s | byte equality observed |
| deferred.test | 10 | 0.001030s | 0.001043s | 0.001051s | byte equality observed |
| deferred_select.test | 10 | 0.000942s | 0.000959s | 0.000968s | byte equality observed |
| disposition.test | 10 | 0.001002s | 0.001012s | 0.001008s | byte equality observed |
| disposition_select.test | 10 | 0.001001s | 0.001012s | 0.001004s | byte equality observed |
| error.test | 10 | 0.000992s | 0.001017s | 0.000976s | byte equality observed |
| error_select.test | 10 | 0.000994s | 0.001008s | 0.000987s | byte equality observed |
| inline_executor.test | 10 | 0.000984s | 0.001013s | 0.000981s | byte equality observed |
| inline_executor_select.test | 10 | 0.000998s | 0.001000s | 0.000978s | byte equality observed |
| inline_or_executor.test | 10 | 0.001013s | 0.001029s | 0.000980s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.001009s | 0.001029s | 0.000983s | byte equality observed |
| io_context.test | 1 | 0.002041s | 0.002029s | 0.002033s | byte equality observed |
| io_context_select.test | 1 | 0.002260s | 0.002241s | 0.002276s | byte equality observed |
| io_context_strand.test | 1 | 0.002211s | 0.002354s | 0.002243s | byte equality observed |
| io_context_strand_select.test | 1 | 0.002057s | 0.001966s | 0.002042s | byte equality observed |
| ip_host_name.test | 10 | 0.001041s | 0.001037s | 0.001036s | byte equality observed |
| ip_host_name_select.test | 10 | 0.000982s | 0.000965s | 0.000956s | byte equality observed |
| ip_icmp.test | 10 | 0.001021s | 0.000998s | 0.000968s | byte equality observed |
| ip_icmp_select.test | 10 | 0.001011s | 0.001010s | 0.000995s | byte equality observed |
| ip_multicast.test | 10 | 0.001102s | 0.001085s | 0.001089s | byte equality observed |
| ip_multicast_select.test | 10 | 0.001087s | 0.001058s | 0.001070s | byte equality observed |
| ip_tcp.test | 10 | 0.001390s | 0.001368s | 0.001401s | byte equality observed |
| ip_tcp_select.test | 10 | 0.001336s | 0.001342s | 0.001330s | byte equality observed |
| ip_udp.test | 10 | 0.001097s | 0.001107s | 0.001097s | byte equality observed |
| ip_udp_select.test | 10 | 0.001101s | 0.001090s | 0.001083s | byte equality observed |
| ip_unicast.test | 10 | 0.001071s | 0.001073s | 0.001056s | byte equality observed |
| ip_unicast_select.test | 10 | 0.001049s | 0.001057s | 0.001021s | byte equality observed |
| ip_v6_only.test | 10 | 0.001078s | 0.001067s | 0.001039s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.001055s | 0.001055s | 0.001039s | byte equality observed |
| is_read_buffered.test | 10 | 0.000985s | 0.000972s | 0.000966s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.000987s | 0.000999s | 0.000965s | byte equality observed |
| is_write_buffered.test | 10 | 0.000983s | 0.001018s | 0.000970s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.001000s | 0.001030s | 0.000971s | byte equality observed |
| prepend.test | 10 | 0.001059s | 0.001146s | 0.001036s | byte equality observed |
| prepend_select.test | 10 | 0.001089s | 0.001102s | 0.001016s | byte equality observed |
| read.test | 10 | 0.001558s | 0.001551s | 0.001392s | byte equality observed |
| read_at.test | 10 | 0.001889s | 0.002035s | 0.001793s | byte equality observed |
| read_at_select.test | 10 | 0.001925s | 0.002017s | 0.001887s | byte equality observed |
| read_select.test | 10 | 0.001581s | 0.001558s | 0.001510s | byte equality observed |
| read_until.test | 10 | 0.001292s | 0.001277s | 0.001236s | byte equality observed |
| read_until_select.test | 10 | 0.001273s | 0.001247s | 0.001235s | byte equality observed |
| recycling_allocator.test | 10 | 0.001054s | 0.001043s | 0.001091s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.001051s | 0.001053s | 0.001068s | byte equality observed |
| signal_set.test | 10 | 0.001080s | 0.001076s | 0.001103s | byte equality observed |
| signal_set_select.test | 10 | 0.001103s | 0.001108s | 0.001098s | byte equality observed |
| socket_base.test | 10 | 0.001218s | 0.001180s | 0.001193s | byte equality observed |
| socket_base_select.test | 10 | 0.001160s | 0.001167s | 0.001166s | byte equality observed |
| spawn.test | 10 | 0.001280s | 0.001289s | 0.001276s | byte equality observed |
| spawn_select.test | 10 | 0.001320s | 0.001270s | 0.001295s | byte equality observed |
| static_thread_pool.test | 10 | 0.001037s | 0.001069s | 0.001033s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.001005s | 0.001034s | 0.001035s | byte equality observed |
| strand.test | 1 | 0.002019s | 0.002030s | 0.002060s | byte equality observed |
| strand_select.test | 1 | 0.001769s | 0.001705s | 0.001809s | byte equality observed |
| streambuf.test | 10 | 0.001077s | 0.001131s | 0.001117s | byte equality observed |
| streambuf_select.test | 10 | 0.001097s | 0.001135s | 0.001099s | byte equality observed |
| thread_pool.test | 9 | 0.002416s | 0.002382s | 0.002383s | byte equality observed |
| thread_pool_select.test | 9 | 0.002366s | 0.002351s | 0.002423s | byte equality observed |
| write.test | 10 | 0.001602s | 0.001556s | 0.001636s | byte equality observed |
| write_at.test | 10 | 0.001728s | 0.001759s | 0.001711s | byte equality observed |
| write_at_select.test | 10 | 0.001701s | 0.001753s | 0.001712s | byte equality observed |
| write_select.test | 10 | 0.001565s | 0.001528s | 0.001507s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52760970501).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
