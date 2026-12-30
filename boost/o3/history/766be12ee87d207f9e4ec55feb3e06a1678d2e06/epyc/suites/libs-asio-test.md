# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.576720 | 3.194846 | 2.870558 | 0.002472 | 0.002314 | 0.002656 |
| any_completion_executor_select.test | RUN | 0.626675 | 3.233973 | 3.066454 | 0.002126 | 0.002160 | 0.002421 |
| any_completion_handler.test | RUN | 0.649741 | 2.984406 | 2.683317 | 0.002020 | 0.001980 | 0.001920 |
| any_completion_handler_select.test | RUN | 0.695588 | 3.075379 | 2.866667 | 0.001734 | 0.002054 | 0.001608 |
| any_io_executor.test | RUN | 0.642993 | 3.530935 | 3.282458 | 0.002180 | 0.002418 | 0.002336 |
| any_io_executor_select.test | RUN | 0.673727 | 3.522643 | 3.411943 | 0.002708 | 0.002582 | 0.002624 |
| append.test | RUN | 0.563574 | 2.883634 | 2.443320 | 0.001856 | 0.002063 | 0.001998 |
| append_select.test | RUN | 0.596767 | 2.956423 | 2.441524 | 0.001801 | 0.002150 | 0.001818 |
| as_tuple.test | RUN | 0.761856 | 3.536584 | 3.501662 | 0.001748 | 0.002002 | 0.002030 |
| as_tuple_select.test | RUN | 0.753685 | 3.481390 | 3.461516 | 0.002187 | 0.001954 | 0.002030 |
| associated_allocator.test | LINK | 0.165592 | 0.310945 | 0.369206 | — | — | — |
| associated_allocator_select.test | LINK | 0.165878 | 0.297732 | 0.369423 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.179069 | 0.326707 | 0.399441 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.171727 | 0.325271 | 0.425205 | — | — | — |
| associated_executor.test | LINK | 0.263984 | 0.551620 | 0.650719 | — | — | — |
| associated_executor_select.test | LINK | 0.257433 | 0.573620 | 0.647037 | — | — | — |
| associated_immediate_executor.test | LINK | 0.235913 | 0.529329 | 0.609162 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.225180 | 0.537454 | 0.562444 | — | — | — |
| associator.test | LINK | 0.133318 | 0.269945 | 0.308640 | — | — | — |
| associator_select.test | LINK | 0.132365 | 0.247895 | 0.300718 | — | — | — |
| awaitable.test | LINK | 0.132513 | 0.247570 | 0.307450 | — | — | — |
| awaitable_select.test | LINK | 0.133062 | 0.237750 | 0.307110 | — | — | — |
| basic_datagram_socket.test | LINK | 0.379643 | 0.755061 | 1.098704 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.381713 | 0.778415 | 1.134963 | — | — | — |
| basic_deadline_timer.test | LINK | 0.445427 | 0.905366 | 1.273394 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.452458 | 0.921836 | 1.299547 | — | — | — |
| basic_file.test | LINK | 0.134488 | 0.246783 | 0.297493 | — | — | — |
| basic_file_select.test | LINK | 0.124793 | 0.238337 | 0.291655 | — | — | — |
| basic_random_access_file.test | LINK | 0.127451 | 0.249918 | 0.293562 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.125886 | 0.251876 | 0.298627 | — | — | — |
| basic_raw_socket.test | LINK | 0.390660 | 0.803303 | 1.108969 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.381526 | 0.819252 | 1.139752 | — | — | — |
| basic_readable_pipe.test | LINK | 0.366366 | 0.767946 | 0.979358 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.396788 | 0.819760 | 1.212583 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.376327 | 0.796731 | 1.122058 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.379820 | 0.816269 | 1.156730 | — | — | — |
| basic_signal_set.test | LINK | 0.350983 | 0.728409 | 0.893728 | — | — | — |
| basic_signal_set_select.test | LINK | 0.362208 | 0.801356 | 1.067041 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.383672 | 0.761731 | 1.095394 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.383949 | 0.776744 | 1.128517 | — | — | — |
| basic_stream_file.test | LINK | 0.128552 | 0.246205 | 0.287954 | — | — | — |
| basic_stream_file_select.test | LINK | 0.132568 | 0.242692 | 0.290174 | — | — | — |
| basic_stream_socket.test | LINK | 0.371371 | 0.765024 | 1.075024 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.379045 | 0.793545 | 1.104832 | — | — | — |
| basic_streambuf.test | LINK | 0.181185 | 0.346261 | 0.421304 | — | — | — |
| basic_streambuf_select.test | LINK | 0.184366 | 0.351636 | 0.414881 | — | — | — |
| basic_waitable_timer.test | LINK | 0.349067 | 0.687974 | 1.018022 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.364120 | 0.717298 | 1.039347 | — | — | — |
| basic_writable_pipe.test | LINK | 0.366423 | 0.707669 | 0.964828 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.375917 | 0.793402 | 1.163897 | — | — | — |
| bind_allocator.test | RUN | 0.603649 | 2.886280 | 2.562874 | 0.002429 | 0.002137 | 0.001797 |
| bind_allocator_select.test | RUN | 0.615382 | 2.919436 | 2.502760 | 0.002282 | 0.001814 | 0.002167 |
| bind_cancellation_slot.test | RUN | 0.614754 | 2.950176 | 2.576795 | 0.001554 | 0.001628 | 0.001585 |
| bind_cancellation_slot_select.test | RUN | 0.627794 | 2.940958 | 2.461208 | 0.001420 | 0.001541 | 0.001491 |
| bind_executor.test | RUN | 0.413332 | 2.067747 | 1.678759 | 0.002332 | 0.002251 | 0.002313 |
| bind_executor_select.test | RUN | 0.434477 | 2.079184 | 1.653223 | 0.001986 | 0.001946 | 0.002060 |
| bind_immediate_executor.test | RUN | 0.349586 | 1.648450 | 1.098993 | 0.001630 | 0.001464 | 0.001473 |
| bind_immediate_executor_select.test | RUN | 0.324026 | 1.634142 | 1.171727 | 0.001544 | 0.001546 | 0.001475 |
| buffer.test | RUN | 0.216469 | 0.750363 | 0.619195 | 0.001531 | 0.001846 | 0.001356 |
| buffer_select.test | RUN | 0.222403 | 0.757617 | 0.611008 | 0.001495 | 0.001516 | 0.001391 |
| buffer_registration.test | LINK | 0.164914 | 0.362392 | 0.366935 | — | — | — |
| buffer_registration_select.test | LINK | 0.158677 | 0.369840 | 0.371992 | — | — | — |
| buffered_read_stream.test | RUN | 0.711827 | 4.645416 | 3.973312 | 0.001995 | 0.002734 | 0.002189 |
| buffered_read_stream_select.test | RUN | 0.723010 | 4.797654 | 3.790115 | 0.001985 | 0.002361 | 0.003039 |
| buffered_stream.test | RUN | 1.069507 | 7.612171 | 6.956900 | 0.002312 | 0.002632 | 0.002514 |
| buffered_stream_select.test | RUN | 1.123207 | 7.658425 | 6.611105 | 0.003930 | 0.002564 | 0.002425 |
| buffered_write_stream.test | RUN | 1.167510 | 6.573329 | 5.851074 | 0.002148 | 0.002458 | 0.002358 |
| buffered_write_stream_select.test | RUN | 1.156159 | 6.674103 | 5.650900 | 0.002117 | 0.002430 | 0.002530 |
| buffers_iterator.test | RUN | 0.305207 | 0.628463 | 0.891742 | 0.001900 | 0.002115 | 0.001614 |
| buffers_iterator_select.test | RUN | 0.296224 | 0.590209 | 0.893497 | 0.001736 | 0.002007 | 0.001843 |
| cancel_after.test | RUN | 0.903923 | 4.862334 | 4.165917 | 0.004099 | 0.004608 | 0.004464 |
| cancel_after_select.test | RUN | 0.924064 | 4.890980 | 4.135769 | 0.003360 | 0.004626 | 0.004204 |
| cancel_at.test | RUN | 0.896679 | 4.402477 | 4.145182 | 0.004664 | 0.003881 | 0.003135 |
| cancel_at_select.test | RUN | 0.918343 | 4.349196 | 4.011137 | 0.003787 | 0.003480 | 0.003408 |
| cancellation_signal.test | LINK | 0.119808 | 0.201498 | 0.241610 | — | — | — |
| cancellation_signal_select.test | LINK | 0.165004 | 0.202389 | 0.271715 | — | — | — |
| cancellation_state.test | LINK | 0.164155 | 0.201625 | 0.376671 | — | — | — |
| cancellation_state_select.test | LINK | 0.162908 | 0.199273 | 0.353240 | — | — | — |
| cancellation_type.test | LINK | 0.129307 | 0.157430 | 0.299760 | — | — | — |
| cancellation_type_select.test | LINK | 0.131637 | 0.158945 | 0.281108 | — | — | — |
| co_composed.test | RUN | 0.129584 | 0.160804 | 0.281923 | 0.001616 | 0.001330 | 0.001523 |
| co_composed_select.test | RUN | 0.134847 | 0.220155 | 0.303389 | 0.001606 | 0.001426 | 0.001390 |
| co_spawn.test | LINK | 0.133905 | 0.219286 | 0.286607 | — | — | — |
| co_spawn_select.test | LINK | 0.138598 | 0.179142 | 0.286570 | — | — | — |
| completion_condition.test | LINK | 0.168275 | 0.349605 | 0.403276 | — | — | — |
| completion_condition_select.test | LINK | 0.169098 | 0.350956 | 0.404559 | — | — | — |
| compose.test | RUN | 0.752492 | 3.609881 | 3.396741 | 0.002641 | 0.002357 | 0.002518 |
| compose_select.test | RUN | 0.775380 | 3.558416 | 3.338179 | 0.002206 | 0.002103 | 0.002414 |
| composed.test | RUN | 0.730273 | 3.560570 | 3.220009 | 0.002146 | 0.002268 | 0.002070 |
| composed_select.test | RUN | 0.764422 | 3.500967 | 3.240404 | 0.002106 | 0.002086 | 0.002136 |
| config.test | RUN | 0.347898 | 2.280971 | 1.361634 | 0.002118 | 0.001954 | 0.001882 |
| config_select.test | RUN | 0.458390 | 2.382973 | 1.533328 | 0.001999 | 0.002089 | 0.002002 |
| connect.test | LINK | 1.281095 | 7.674825 | 6.809425 | — | — | — |
| connect_select.test | LINK | 1.278995 | 7.651199 | 6.799937 | — | — | — |
| connect_pipe.test | RUN | 0.650237 | 2.931756 | 2.489233 | 0.001993 | 0.001984 | 0.002012 |
| connect_pipe_select.test | RUN | 0.686331 | 3.020160 | 2.690173 | 0.002165 | 0.001912 | 0.001981 |
| consign.test | RUN | 0.578507 | 2.863856 | 2.366625 | 0.002032 | 0.001952 | 0.001928 |
| consign_select.test | RUN | 0.592234 | 2.923105 | 2.359975 | 0.001987 | 0.001936 | 0.001626 |
| coroutine.test | LINK | 0.138905 | 0.287612 | 0.317937 | — | — | — |
| coroutine_select.test | LINK | 0.138378 | 0.289553 | 0.327245 | — | — | — |
| deadline_timer.test | RUN | 0.820427 | 3.695936 | 3.365031 | 0.003751 | 0.003617 | 0.002998 |
| deadline_timer_select.test | RUN | 0.821528 | 3.670587 | 3.328987 | 0.003377 | 0.003724 | 0.003704 |
| deferred.test | RUN | 0.141157 | 0.254497 | 0.326933 | 0.001953 | 0.001783 | 0.001817 |
| deferred_select.test | RUN | 0.151335 | 0.251288 | 0.315608 | 0.001800 | 0.001806 | 0.001840 |
| detached.test | LINK | 0.176116 | 0.284027 | 0.352584 | — | — | — |
| detached_select.test | LINK | 0.161509 | 0.285498 | 0.331981 | — | — | — |
| disposition.test | RUN | 0.194989 | 0.691479 | 0.616867 | 0.001688 | 0.001876 | 0.001979 |
| disposition_select.test | RUN | 0.164154 | 0.679026 | 0.628546 | 0.001374 | 0.001941 | 0.001883 |
| error.test | RUN | 0.145885 | 0.670829 | 0.543234 | 0.001491 | 0.001918 | 0.001922 |
| error_select.test | RUN | 0.139805 | 0.670635 | 0.552482 | 0.001483 | 0.002040 | 0.003276 |
| file_base.test | LINK | 0.173086 | 0.595782 | 0.627376 | — | — | — |
| file_base_select.test | LINK | 0.179676 | 0.569875 | 0.472279 | — | — | — |
| fwd_first.test | LINK | 0.405229 | 0.855194 | 1.124158 | — | — | — |
| fwd_last.test | LINK | 0.396738 | 0.792988 | 1.139627 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.164500 | 0.321088 | 0.412842 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.164698 | 0.318797 | 0.397288 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.611864 | 2.986014 | 2.474133 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.597029 | 3.037278 | 2.436019 | — | — | — |
| generic_raw_protocol.test | LINK | 0.613536 | 3.032254 | 2.467857 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.608171 | 3.135399 | 2.436667 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.533322 | 2.479054 | 2.163139 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.520453 | 2.550832 | 2.112359 | — | — | — |
| generic_stream_protocol.test | LINK | 0.592275 | 2.743276 | 2.300102 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.573894 | 2.743905 | 2.245856 | — | — | — |
| high_resolution_timer.test | LINK | 0.265770 | 0.492330 | 0.653906 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.268403 | 0.501000 | 0.676654 | — | — | — |
| immediate.test | LINK | 0.170678 | 0.369067 | 0.413558 | — | — | — |
| immediate_select.test | LINK | 0.169589 | 0.362937 | 0.408045 | — | — | — |
| inline_executor.test | RUN | 0.219191 | 0.587078 | 0.603646 | 0.001618 | 0.001672 | 0.001331 |
| inline_executor_select.test | RUN | 0.231191 | 0.618142 | 0.603194 | 0.001588 | 0.001467 | 0.001494 |
| inline_or_executor.test | RUN | 0.356944 | 1.707902 | 1.211522 | 0.001564 | 0.001870 | 0.001458 |
| inline_or_executor_select.test | RUN | 0.365071 | 1.786229 | 1.319650 | 0.001638 | 0.001479 | 0.001485 |
| io_context.test | RUN | 0.523736 | 2.620990 | 2.095154 | 0.002599 | 0.002469 | 0.002844 |
| io_context_select.test | RUN | 0.526839 | 2.545567 | 2.071228 | 0.002519 | 0.002237 | 0.002274 |
| io_context_strand.test | RUN | 0.457936 | 2.270998 | 1.828363 | 0.002556 | 0.002395 | 0.002417 |
| io_context_strand_select.test | RUN | 0.487813 | 2.277606 | 1.804532 | 0.002359 | 0.002197 | 0.002131 |
| ip_address.test | LINK | 0.167901 | 0.525178 | 0.487702 | — | — | — |
| ip_address_select.test | LINK | 0.196185 | 0.529147 | 0.483197 | — | — | — |
| ip_address_v4.test | LINK | 0.191661 | 0.576136 | 0.533542 | — | — | — |
| ip_address_v4_select.test | LINK | 0.183323 | 0.544192 | 0.534322 | — | — | — |
| ip_address_v6.test | LINK | 0.215664 | 0.723579 | 0.970329 | — | — | — |
| ip_address_v6_select.test | LINK | 0.247789 | 0.723846 | 1.021110 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.192451 | 0.352876 | 0.663700 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.165387 | 0.354118 | 0.644431 | — | — | — |
| ip_basic_resolver.test | LINK | 0.262824 | 0.525452 | 0.979067 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.270103 | 0.548354 | 0.990916 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.090739 | 0.220796 | 0.295675 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.084221 | 0.217216 | 0.285788 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.158984 | 0.417324 | 0.642881 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.163641 | 0.462673 | 0.648905 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.163196 | 0.459711 | 0.609088 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.164142 | 0.460068 | 0.620367 | — | — | — |
| ip_host_name.test | RUN | 0.194526 | 0.616755 | 0.710243 | 0.001440 | 0.001724 | 0.001786 |
| ip_host_name_select.test | RUN | 0.166025 | 0.604078 | 0.710064 | 0.001477 | 0.001761 | 0.001780 |
| ip_icmp.test | RUN | 0.750071 | 5.874973 | 4.955212 | 0.001665 | 0.001805 | 0.001624 |
| ip_icmp_select.test | RUN | 0.762627 | 5.991694 | 4.838088 | 0.001611 | 0.001875 | 0.001874 |
| ip_multicast.test | RUN | 0.450264 | 2.945360 | 2.698733 | 0.001704 | 0.002092 | 0.002006 |
| ip_multicast_select.test | RUN | 0.456537 | 2.968246 | 2.688893 | 0.001704 | 0.002126 | 0.002004 |
| ip_resolver_query_base.test | LINK | 0.107801 | 0.284769 | 0.308111 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.113971 | 0.286645 | 0.302791 | — | — | — |
| ip_tcp.test | RUN | 1.113102 | 8.749441 | 7.608104 | 0.002925 | 0.002710 | 0.002734 |
| ip_tcp_select.test | RUN | 1.130059 | 9.046723 | 7.443211 | 0.002221 | 0.002637 | 0.002535 |
| ip_udp.test | RUN | 0.856014 | 6.287470 | 5.160038 | 0.001812 | 0.002946 | 0.002102 |
| ip_udp_select.test | RUN | 0.860043 | 6.425738 | 4.999233 | 0.001870 | 0.002098 | 0.001822 |
| ip_unicast.test | RUN | 0.434886 | 2.673819 | 2.370524 | 0.001702 | 0.003279 | 0.002024 |
| ip_unicast_select.test | RUN | 0.450917 | 2.705843 | 2.384694 | 0.001670 | 0.002158 | 0.001822 |
| ip_v6_only.test | RUN | 0.443922 | 2.819649 | 2.530142 | 0.001649 | 0.001949 | 0.001755 |
| ip_v6_only_select.test | RUN | 0.446367 | 2.895903 | 2.526422 | 0.001642 | 0.001574 | 0.002038 |
| is_read_buffered.test | RUN | 0.312733 | 0.828796 | 1.308513 | 0.001633 | 0.001658 | 0.001758 |
| is_read_buffered_select.test | RUN | 0.329402 | 0.848464 | 1.320709 | 0.001603 | 0.001740 | 0.001866 |
| is_write_buffered.test | RUN | 0.321712 | 0.843864 | 1.273790 | 0.001610 | 0.001768 | 0.001864 |
| is_write_buffered_select.test | RUN | 0.329149 | 0.913000 | 1.296880 | 0.001622 | 0.001731 | 0.001624 |
| local_basic_endpoint.test | LINK | 0.179862 | 0.488104 | 0.669338 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.165909 | 0.501027 | 0.660418 | — | — | — |
| local_connect_pair.test | LINK | 0.427424 | 2.711492 | 2.259545 | — | — | — |
| local_connect_pair_select.test | LINK | 0.418427 | 2.694715 | 2.227255 | — | — | — |
| local_datagram_protocol.test | LINK | 0.550021 | 3.567993 | 3.221046 | — | — | — |
| local_datagram_protocol_select.test | LINK | 0.637400 | 3.584339 | 3.176509 | — | — | — |
| local_seq_packet_protocol.test | LINK | 0.807564 | 3.495908 | 3.240351 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 0.798529 | 3.550946 | 3.179295 | — | — | — |
| local_stream_protocol.test | LINK | 0.749262 | 3.337128 | 3.007516 | — | — | — |
| local_stream_protocol_select.test | LINK | 0.750725 | 3.371423 | 3.000260 | — | — | — |
| placeholders.test | LINK | 0.144271 | 0.244593 | 0.319711 | — | — | — |
| placeholders_select.test | LINK | 0.147697 | 0.247692 | 0.321342 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.392518 | 0.701386 | 0.950322 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.404872 | 0.751561 | 1.149677 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.389274 | 0.695329 | 0.956453 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.403576 | 0.759138 | 1.117640 | — | — | — |
| posix_descriptor_base.test | LINK | 0.171582 | 0.253159 | 0.329809 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.167504 | 0.279037 | 0.318787 | — | — | — |
| posix_stream_descriptor.test | LINK | 0.749894 | 3.396286 | 3.046107 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 0.754448 | 3.427883 | 3.083992 | — | — | — |
| prepend.test | RUN | 0.601900 | 2.762420 | 2.385960 | 0.001939 | 0.001586 | 0.001952 |
| prepend_select.test | RUN | 0.606628 | 2.807199 | 2.341719 | 0.002030 | 0.001765 | 0.001725 |
| random_access_file.test | LINK | 0.350409 | 0.649129 | 0.752069 | — | — | — |
| random_access_file_select.test | LINK | 0.357906 | 0.706495 | 0.965924 | — | — | — |
| read.test | RUN | 2.724605 | 18.220084 | 13.371430 | 0.002772 | 0.002550 | 0.002274 |
| read_select.test | RUN | 2.736228 | 18.181994 | 13.438342 | 0.002638 | 0.003008 | 0.002008 |
| read_at.test | RUN | 2.654058 | 27.022040 | 18.783873 | 0.002850 | 0.002617 | 0.002544 |
| read_at_select.test | RUN | 2.677380 | 26.971651 | 18.722928 | 0.003417 | 0.002716 | 0.002601 |
| read_until.test | RUN | 1.150468 | 6.773598 | 4.823122 | 0.001824 | 0.002226 | 0.001827 |
| read_until_select.test | RUN | 1.156503 | 6.813915 | 5.044044 | 0.001860 | 0.002172 | 0.002010 |
| readable_pipe.test | LINK | 0.616824 | 2.731191 | 2.255350 | — | — | — |
| readable_pipe_select.test | LINK | 0.644837 | 2.832206 | 2.423584 | — | — | — |
| recycling_allocator.test | RUN | 0.196135 | 0.396317 | 0.454192 | 0.001607 | 0.001500 | 0.001784 |
| recycling_allocator_select.test | RUN | 0.190332 | 0.381339 | 0.442357 | 0.001826 | 0.001628 | 0.001743 |
| redirect_disposition.test | LINK | 0.775414 | 3.686280 | 3.437998 | — | — | — |
| redirect_disposition_select.test | LINK | 0.808281 | 3.656807 | 3.385505 | — | — | — |
| redirect_error.test | LINK | 0.716318 | 3.121702 | 2.992611 | — | — | — |
| redirect_error_select.test | LINK | 0.741174 | 3.137996 | 2.991977 | — | — | — |
| registered_buffer.test | LINK | 0.189727 | 0.320345 | 0.391070 | — | — | — |
| registered_buffer_select.test | LINK | 0.181913 | 0.320118 | 0.376759 | — | — | — |
| signal_set.test | RUN | 0.586978 | 2.708679 | 2.111946 | 0.001540 | 0.001832 | 0.001739 |
| signal_set_select.test | RUN | 0.603028 | 2.781360 | 2.302819 | 0.001600 | 0.001758 | 0.001898 |
| signal_set_base.test | LINK | 0.156386 | 0.250675 | 0.290252 | — | — | — |
| signal_set_base_select.test | LINK | 0.153449 | 0.270150 | 0.289619 | — | — | — |
| socket_base.test | RUN | 0.710900 | 4.228565 | 3.370659 | 0.002293 | 0.001953 | 0.002110 |
| socket_base_select.test | RUN | 0.752617 | 4.033050 | 3.401620 | 0.002162 | 0.001895 | 0.002028 |
| spawn.test | RUN | 1.246667 | 6.599062 | 5.972862 | 0.002225 | 0.001986 | 0.002299 |
| spawn_select.test | RUN | 1.268419 | 6.594576 | 5.993416 | 0.002154 | 0.001998 | 0.002192 |
| static_thread_pool.test | RUN | 0.359189 | 0.601685 | 0.729427 | 0.001917 | 0.001758 | 0.001805 |
| static_thread_pool_select.test | RUN | 0.371835 | 0.661369 | 0.992019 | 0.001566 | 0.001637 | 0.001791 |
| steady_timer.test | LINK | 0.380783 | 0.717458 | 1.018647 | — | — | — |
| steady_timer_select.test | LINK | 0.380266 | 0.752837 | 1.048108 | — | — | — |
| strand.test | RUN | 0.787179 | 3.772982 | 3.535487 | 0.002675 | 0.002481 | 0.002740 |
| strand_select.test | RUN | 0.779564 | 3.744055 | 3.507228 | 0.002703 | 0.002442 | 0.002640 |
| stream_file.test | LINK | 0.360036 | 0.661115 | 0.785036 | — | — | — |
| stream_file_select.test | LINK | 0.368598 | 0.711987 | 0.998555 | — | — | — |
| streambuf.test | RUN | 0.190958 | 0.387975 | 0.545776 | 0.001525 | 0.001324 | 0.001436 |
| streambuf_select.test | RUN | 0.160454 | 0.358481 | 0.576052 | 0.001491 | 0.001416 | 0.001804 |
| system_timer.test | LINK | 0.526547 | 2.536964 | 2.141278 | — | — | — |
| system_timer_select.test | LINK | 0.536995 | 2.510749 | 2.074007 | — | — | — |
| system_context.test | LINK | 0.242851 | 0.450031 | 0.466087 | — | — | — |
| system_context_select.test | LINK | 0.252564 | 0.482346 | 0.579894 | — | — | — |
| system_executor.test | LINK | 0.319404 | 1.446108 | 0.948752 | — | — | — |
| system_executor_select.test | LINK | 0.334674 | 1.430439 | 1.074891 | — | — | — |
| this_coro.test | LINK | 0.096567 | 0.169727 | 0.187351 | — | — | — |
| this_coro_select.test | LINK | 0.098295 | 0.171614 | 0.189010 | — | — | — |
| thread_pool.test | RUN | 0.379749 | 1.853520 | 1.285125 | 0.002757 | 0.002446 | 0.002668 |
| thread_pool_select.test | RUN | 0.386089 | 1.859714 | 1.371334 | 0.002713 | 0.002528 | 0.002594 |
| time_traits.test | LINK | 0.207423 | 0.364349 | 0.378391 | — | — | — |
| time_traits_select.test | LINK | 0.209118 | 0.391782 | 0.373039 | — | — | — |
| ts_buffer.test | LINK | 0.196182 | 0.572738 | 0.443246 | — | — | — |
| ts_buffer_select.test | LINK | 0.202088 | 0.593532 | 0.447857 | — | — | — |
| ts_executor.test | LINK | 0.326624 | 0.792488 | 0.652338 | — | — | — |
| ts_executor_select.test | LINK | 0.299522 | 0.814911 | 0.945278 | — | — | — |
| ts_internet.test | LINK | 0.299993 | 0.869756 | 1.166538 | — | — | — |
| ts_internet_select.test | LINK | 0.310842 | 0.892570 | 1.081561 | — | — | — |
| ts_io_context.test | LINK | 0.250570 | 0.663594 | 0.773729 | — | — | — |
| ts_io_context_select.test | LINK | 0.263100 | 0.712897 | 0.979068 | — | — | — |
| ts_net.test | LINK | 0.363024 | 1.010087 | 1.590535 | — | — | — |
| ts_net_select.test | LINK | 0.374099 | 1.035074 | 1.559855 | — | — | — |
| ts_netfwd.test | LINK | 0.354437 | 1.018351 | 1.597022 | — | — | — |
| ts_netfwd_select.test | LINK | 0.369496 | 1.066653 | 1.632088 | — | — | — |
| ts_socket.test | LINK | 0.289417 | 0.834015 | 1.180937 | — | — | — |
| ts_socket_select.test | LINK | 0.307846 | 0.840351 | 1.201983 | — | — | — |
| ts_timer.test | LINK | 0.264996 | 0.759649 | 1.016991 | — | — | — |
| ts_timer_select.test | LINK | 0.276419 | 0.773691 | 1.038796 | — | — | — |
| use_awaitable.test | LINK | 0.097856 | 0.242698 | 0.297086 | — | — | — |
| use_awaitable_select.test | LINK | 0.095000 | 0.240856 | 0.294333 | — | — | — |
| wait_traits.test | LINK | 0.093617 | 0.246709 | 0.276459 | — | — | — |
| wait_traits_select.test | LINK | 0.093500 | 0.243536 | 0.294273 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.095266 | 0.247623 | 0.289110 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.097491 | 0.245860 | 0.294336 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.096266 | 0.250887 | 0.300834 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.095127 | 0.242564 | 0.299675 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.095567 | 0.235683 | 0.295832 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.104997 | 0.238008 | 0.296471 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.103104 | 0.245307 | 0.279194 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.135600 | 0.253663 | 0.303328 | — | — | — |
| windows_object_handle.test | LINK | 0.361387 | 0.667350 | 0.786639 | — | — | — |
| windows_object_handle_select.test | LINK | 0.365411 | 0.688599 | 0.968576 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.366063 | 0.699251 | 0.851629 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.376368 | 0.732306 | 1.056263 | — | — | — |
| windows_random_access_handle.test | LINK | 0.354610 | 0.633868 | 0.775125 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.360487 | 0.688069 | 0.983394 | — | — | — |
| windows_stream_handle.test | LINK | 0.349678 | 0.627619 | 0.748880 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.363079 | 0.695530 | 0.983033 | — | — | — |
| writable_pipe.test | LINK | 0.609961 | 2.826048 | 2.510048 | — | — | — |
| writable_pipe_select.test | LINK | 0.610682 | 2.983301 | 2.610739 | — | — | — |
| write.test | RUN | 2.571938 | 14.887982 | 14.569730 | 0.002667 | 0.002268 | 0.002646 |
| write_select.test | RUN | 2.600335 | 14.845616 | 14.675074 | 0.002650 | 0.002284 | 0.002704 |
| write_at.test | RUN | 2.521224 | 21.581587 | 19.912534 | 0.002732 | 0.002353 | 0.002758 |
| write_at_select.test | RUN | 2.573166 | 21.354464 | 19.837035 | 0.002590 | 0.002457 | 0.002880 |
| any_executor.test | RUN | 0.842572 | 7.210352 | 6.414395 | 0.002812 | 0.002736 | 0.003165 |
| blocking.test | RUN | 1.540098 | 8.145480 | 11.273003 | 0.010351 | 0.006322 | 0.005944 |
| blocking_adaptation.test | RUN | 0.770136 | 3.458471 | 5.275474 | 0.003772 | 0.003735 | 0.003776 |
| context_as.test | RUN | 0.486045 | 2.491610 | 1.803405 | 0.001980 | 0.001931 | 0.002140 |
| executor.test | RUN | 0.139774 | 0.232593 | 0.323958 | 0.001844 | 0.001811 | 0.001948 |
| inline_exception_handling.test | RUN | 1.555423 | 7.163837 | 10.877202 | 0.006367 | 0.004765 | 0.006882 |
| invocable_archetype.test | RUN | 0.130355 | 0.245844 | 0.317975 | 0.001751 | 0.001845 | 0.001908 |
| mapping.test | RUN | 1.584111 | 7.347827 | 10.422935 | 0.004877 | 0.004965 | 0.004948 |
| outstanding_work.test | RUN | 0.747690 | 3.092121 | 4.845521 | 0.003907 | 0.003660 | 0.003934 |
| prefer_only.test | RUN | 0.281717 | 1.212967 | 1.122403 | 0.001886 | 0.001816 | 0.002004 |
| relationship.test | RUN | 0.542547 | 3.128749 | 4.909551 | 0.002892 | 0.003642 | 0.003962 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.994× | 1.003×, 0.984× | 0.978× |
| clang | 0.995×† | 1.020×, 0.971× | 1.004× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52757045225).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 3 | 0.001549s | 0.001610s | 0.001520s | byte equality observed |
| any_completion_executor_select.test | 4 | 0.001543s | 0.001564s | 0.001538s | byte equality observed |
| any_completion_handler.test | 9 | 0.001196s | 0.001234s | 0.001164s | byte equality observed |
| any_completion_handler_select.test | 8 | 0.001198s | 0.001193s | 0.001189s | byte equality observed |
| any_io_executor.test | 4 | 0.001537s | 0.001464s | 0.001547s | byte equality observed |
| any_io_executor_select.test | 6 | 0.001543s | 0.001509s | 0.001542s | byte equality observed |
| append.test | 10 | 0.001187s | 0.001114s | 0.001135s | byte equality observed |
| append_select.test | 10 | 0.001149s | 0.001146s | 0.001126s | byte equality observed |
| as_tuple.test | 10 | 0.001218s | 0.001246s | 0.001210s | byte equality observed |
| as_tuple_select.test | 9 | 0.001173s | 0.001158s | 0.001054s | byte equality observed |
| bind_allocator.test | 1 | 0.001696s | 0.001691s | 0.001602s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001425s | 0.001402s | 0.001306s | byte equality observed |
| bind_cancellation_slot.test | 7 | 0.001211s | 0.001363s | 0.001264s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.001017s | 0.001052s | 0.001019s | byte equality observed |
| bind_executor.test | 1 | 0.001763s | 0.001818s | 0.001708s | byte equality observed |
| bind_executor_select.test | 1 | 0.002095s | 0.002128s | 0.002031s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.001049s | 0.001038s | 0.001034s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.001044s | 0.001020s | 0.000993s | byte equality observed |
| buffer.test | 10 | 0.000986s | 0.000973s | 0.000950s | byte equality observed |
| buffer_select.test | 10 | 0.000988s | 0.000994s | 0.000950s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001289s | 0.001319s | 0.001274s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.001278s | 0.001236s | 0.001233s | byte equality observed |
| buffered_stream.test | 10 | 0.001242s | 0.001260s | 0.001233s | byte equality observed |
| buffered_stream_select.test | 10 | 0.001249s | 0.001241s | 0.001207s | byte equality observed |
| buffered_write_stream.test | 9 | 0.001267s | 0.001263s | 0.001276s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.001233s | 0.001230s | 0.001208s | byte equality observed |
| buffers_iterator.test | 10 | 0.000961s | 0.000948s | 0.000934s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.000899s | 0.000899s | 0.000904s | byte equality observed |
| cancel_after.test | 1 | 0.003645s | 0.003663s | 0.003548s | byte equality observed |
| cancel_after_select.test | 1 | 0.003225s | 0.003238s | 0.003048s | byte equality observed |
| cancel_at.test | 1 | 0.004047s | 0.004087s | 0.003931s | byte equality observed |
| cancel_at_select.test | 1 | 0.003877s | 0.003791s | 0.003681s | byte equality observed |
| co_composed.test | 10 | 0.000967s | 0.000961s | 0.000987s | byte equality observed |
| co_composed_select.test | 10 | 0.000921s | 0.000923s | 0.000905s | byte equality observed |
| compose.test | 1 | 0.001754s | 0.001832s | 0.001632s | byte equality observed |
| compose_select.test | 1 | 0.001441s | 0.001548s | 0.001357s | byte equality observed |
| composed.test | 1 | 0.002094s | 0.002251s | 0.002051s | byte equality observed |
| composed_select.test | 1 | 0.001727s | 0.001910s | 0.001707s | byte equality observed |
| config.test | 10 | 0.001043s | 0.001066s | 0.000978s | byte equality observed |
| config_select.test | 10 | 0.001013s | 0.001042s | 0.000980s | byte equality observed |
| connect_pipe.test | 8 | 0.001038s | 0.001082s | 0.001019s | byte equality observed |
| connect_pipe_select.test | 8 | 0.001012s | 0.001053s | 0.000986s | byte equality observed |
| consign.test | 10 | 0.001004s | 0.001051s | 0.000999s | byte equality observed |
| consign_select.test | 10 | 0.000967s | 0.000986s | 0.000917s | byte equality observed |
| deadline_timer.test | 1 | 0.002366s | 0.002598s | 0.002307s | byte equality observed |
| deadline_timer_select.test | 1 | 0.002239s | 0.002339s | 0.002110s | byte equality observed |
| deferred.test | 10 | 0.000929s | 0.000964s | 0.000935s | byte equality observed |
| deferred_select.test | 10 | 0.000862s | 0.000892s | 0.000878s | byte equality observed |
| disposition.test | 10 | 0.000920s | 0.000961s | 0.000925s | byte equality observed |
| disposition_select.test | 10 | 0.000922s | 0.000955s | 0.000924s | byte equality observed |
| error.test | 10 | 0.000920s | 0.000926s | 0.000896s | byte equality observed |
| error_select.test | 10 | 0.000907s | 0.000937s | 0.000889s | byte equality observed |
| inline_executor.test | 10 | 0.000937s | 0.000924s | 0.000895s | byte equality observed |
| inline_executor_select.test | 10 | 0.000919s | 0.000908s | 0.000913s | byte equality observed |
| inline_or_executor.test | 10 | 0.000957s | 0.000911s | 0.000915s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.000934s | 0.000910s | 0.000914s | byte equality observed |
| io_context.test | 1 | 0.001945s | 0.001948s | 0.001886s | byte equality observed |
| io_context_select.test | 1 | 0.002283s | 0.002318s | 0.002254s | byte equality observed |
| io_context_strand.test | 1 | 0.002318s | 0.002300s | 0.002296s | byte equality observed |
| io_context_strand_select.test | 1 | 0.002065s | 0.002016s | 0.002033s | byte equality observed |
| ip_host_name.test | 10 | 0.000962s | 0.000954s | 0.000917s | byte equality observed |
| ip_host_name_select.test | 10 | 0.000888s | 0.000895s | 0.000871s | byte equality observed |
| ip_icmp.test | 10 | 0.000923s | 0.000937s | 0.000900s | byte equality observed |
| ip_icmp_select.test | 10 | 0.000921s | 0.000951s | 0.000900s | byte equality observed |
| ip_multicast.test | 10 | 0.001031s | 0.001009s | 0.000987s | byte equality observed |
| ip_multicast_select.test | 10 | 0.000999s | 0.000990s | 0.000952s | byte equality observed |
| ip_tcp.test | 10 | 0.001411s | 0.001422s | 0.001375s | byte equality observed |
| ip_tcp_select.test | 10 | 0.001334s | 0.001382s | 0.001296s | byte equality observed |
| ip_udp.test | 10 | 0.001027s | 0.001048s | 0.001002s | byte equality observed |
| ip_udp_select.test | 10 | 0.001009s | 0.001025s | 0.000976s | byte equality observed |
| ip_unicast.test | 10 | 0.001010s | 0.000979s | 0.000965s | byte equality observed |
| ip_unicast_select.test | 10 | 0.000957s | 0.000972s | 0.000938s | byte equality observed |
| ip_v6_only.test | 10 | 0.000979s | 0.001016s | 0.000942s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.001011s | 0.001062s | 0.000933s | byte equality observed |
| is_read_buffered.test | 10 | 0.000980s | 0.000981s | 0.000851s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.000953s | 0.000965s | 0.000886s | byte equality observed |
| is_write_buffered.test | 10 | 0.000984s | 0.000945s | 0.000935s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.000973s | 0.000965s | 0.000936s | byte equality observed |
| prepend.test | 10 | 0.001034s | 0.001020s | 0.000992s | byte equality observed |
| prepend_select.test | 10 | 0.001023s | 0.000995s | 0.000977s | byte equality observed |
| read.test | 10 | 0.001398s | 0.001379s | 0.001360s | byte equality observed |
| read_at.test | 10 | 0.001606s | 0.001620s | 0.001457s | byte equality observed |
| read_at_select.test | 10 | 0.001601s | 0.001642s | 0.001495s | byte equality observed |
| read_select.test | 10 | 0.001405s | 0.001375s | 0.001346s | byte equality observed |
| read_until.test | 10 | 0.001145s | 0.001109s | 0.001103s | byte equality observed |
| read_until_select.test | 10 | 0.001182s | 0.001130s | 0.001127s | byte equality observed |
| recycling_allocator.test | 10 | 0.000965s | 0.000952s | 0.000944s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.000955s | 0.000941s | 0.000944s | byte equality observed |
| signal_set.test | 10 | 0.000992s | 0.000989s | 0.000953s | byte equality observed |
| signal_set_select.test | 10 | 0.000976s | 0.001006s | 0.000981s | byte equality observed |
| socket_base.test | 10 | 0.001086s | 0.001107s | 0.001045s | byte equality observed |
| socket_base_select.test | 10 | 0.001071s | 0.001082s | 0.001025s | byte equality observed |
| spawn.test | 10 | 0.001182s | 0.001205s | 0.001149s | byte equality observed |
| spawn_select.test | 10 | 0.001185s | 0.001184s | 0.001131s | byte equality observed |
| static_thread_pool.test | 10 | 0.000960s | 0.000961s | 0.000929s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.000954s | 0.000939s | 0.000900s | byte equality observed |
| strand.test | 1 | 0.001945s | 0.001989s | 0.001964s | byte equality observed |
| strand_select.test | 1 | 0.001609s | 0.001638s | 0.001594s | byte equality observed |
| streambuf.test | 10 | 0.001011s | 0.001063s | 0.000965s | byte equality observed |
| streambuf_select.test | 10 | 0.000987s | 0.000994s | 0.000966s | byte equality observed |
| thread_pool.test | 10 | 0.002033s | 0.002168s | 0.002010s | byte equality observed |
| thread_pool_select.test | 10 | 0.002034s | 0.002113s | 0.001987s | byte equality observed |
| write.test | 10 | 0.001459s | 0.001505s | 0.001356s | byte equality observed |
| write_at.test | 10 | 0.001523s | 0.001605s | 0.001449s | byte equality observed |
| write_at_select.test | 10 | 0.001503s | 0.001626s | 0.001434s | byte equality observed |
| write_select.test | 10 | 0.001411s | 0.001460s | 0.001372s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52757045225).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
