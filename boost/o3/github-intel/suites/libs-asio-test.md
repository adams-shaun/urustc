# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.609588 | 3.483052 | 2.952457 | 0.002111 | 0.002029 | 0.001560 |
| any_completion_executor_select.test | RUN | 0.626732 | 3.468340 | 3.065742 | 0.001570 | 0.001901 | 0.001738 |
| any_completion_handler.test | RUN | 0.607072 | 3.188617 | 2.672994 | 0.001049 | 0.001441 | 0.001432 |
| any_completion_handler_select.test | RUN | 0.624478 | 3.238462 | 2.918956 | 0.001418 | 0.001417 | 0.001392 |
| any_io_executor.test | RUN | 0.637662 | 3.697509 | 3.265495 | 0.001718 | 0.001890 | 0.002225 |
| any_io_executor_select.test | RUN | 0.649627 | 3.627884 | 3.331516 | 0.001535 | 0.001976 | 0.001483 |
| append.test | RUN | 0.529084 | 2.967355 | 2.411628 | 0.001498 | 0.001650 | 0.001474 |
| append_select.test | RUN | 0.531929 | 3.049584 | 2.443459 | 0.001252 | 0.001509 | 0.001322 |
| as_tuple.test | RUN | 0.679673 | 3.624209 | 3.442365 | 0.001480 | 0.001602 | 0.001396 |
| as_tuple_select.test | RUN | 0.684457 | 3.570447 | 3.393733 | 0.001250 | 0.001421 | 0.001331 |
| associated_allocator.test | LINK | 0.131408 | 0.295159 | 0.359702 | — | — | — |
| associated_allocator_select.test | LINK | 0.133064 | 0.290814 | 0.359904 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.148104 | 0.314437 | 0.389294 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.147684 | 0.317907 | 0.390374 | — | — | — |
| associated_executor.test | LINK | 0.215775 | 0.547338 | 0.677580 | — | — | — |
| associated_executor_select.test | LINK | 0.213902 | 0.549196 | 0.674097 | — | — | — |
| associated_immediate_executor.test | LINK | 0.201254 | 0.509104 | 0.582753 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.200749 | 0.514419 | 0.589935 | — | — | — |
| associator.test | LINK | 0.109174 | 0.236636 | 0.287337 | — | — | — |
| associator_select.test | LINK | 0.108984 | 0.242105 | 0.293731 | — | — | — |
| awaitable.test | LINK | 0.105705 | 0.239605 | 0.291257 | — | — | — |
| awaitable_select.test | LINK | 0.108037 | 0.239120 | 0.287605 | — | — | — |
| basic_datagram_socket.test | LINK | 0.339854 | 0.766558 | 1.119444 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.344054 | 0.791394 | 1.133863 | — | — | — |
| basic_deadline_timer.test | LINK | 0.395585 | 0.905684 | 1.265300 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.402834 | 0.919995 | 1.300253 | — | — | — |
| basic_file.test | LINK | 0.106391 | 0.243654 | 0.294130 | — | — | — |
| basic_file_select.test | LINK | 0.107568 | 0.239563 | 0.291181 | — | — | — |
| basic_random_access_file.test | LINK | 0.110766 | 0.242960 | 0.293984 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.109897 | 0.240465 | 0.298837 | — | — | — |
| basic_raw_socket.test | LINK | 0.341998 | 0.764139 | 1.106493 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.345836 | 0.789723 | 1.140185 | — | — | — |
| basic_readable_pipe.test | LINK | 0.327269 | 0.735372 | 0.966946 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.337103 | 0.779610 | 1.165579 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.337654 | 0.764783 | 1.108676 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.343883 | 0.785688 | 1.136892 | — | — | — |
| basic_signal_set.test | LINK | 0.313802 | 0.710140 | 0.874769 | — | — | — |
| basic_signal_set_select.test | LINK | 0.331818 | 0.763705 | 1.075334 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.340029 | 0.774611 | 1.105671 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.353732 | 0.784292 | 1.124738 | — | — | — |
| basic_stream_file.test | LINK | 0.107537 | 0.239078 | 0.290470 | — | — | — |
| basic_stream_file_select.test | LINK | 0.110665 | 0.240227 | 0.292837 | — | — | — |
| basic_stream_socket.test | LINK | 0.336627 | 0.770480 | 1.104327 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.355336 | 0.795579 | 1.141571 | — | — | — |
| basic_streambuf.test | LINK | 0.162719 | 0.347212 | 0.435859 | — | — | — |
| basic_streambuf_select.test | LINK | 0.162601 | 0.346815 | 0.428777 | — | — | — |
| basic_waitable_timer.test | LINK | 0.320619 | 0.716600 | 1.037605 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.322804 | 0.723385 | 1.066743 | — | — | — |
| basic_writable_pipe.test | LINK | 0.327958 | 0.723945 | 0.974545 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.345658 | 0.792707 | 1.173794 | — | — | — |
| bind_allocator.test | RUN | 0.567442 | 2.992877 | 2.635642 | 0.002019 | 0.001818 | 0.001597 |
| bind_allocator_select.test | RUN | 0.579618 | 3.023767 | 2.647984 | 0.001260 | 0.001245 | 0.001473 |
| bind_cancellation_slot.test | RUN | 0.578517 | 2.991225 | 2.668910 | 0.001125 | 0.001348 | 0.001009 |
| bind_cancellation_slot_select.test | RUN | 0.583088 | 3.042888 | 2.576590 | 0.001017 | 0.001010 | 0.000961 |
| bind_executor.test | RUN | 0.393285 | 2.066097 | 1.698037 | 0.001786 | 0.001646 | 0.001691 |
| bind_executor_select.test | RUN | 0.400092 | 2.098167 | 1.678896 | 0.001563 | 0.001584 | 0.001531 |
| bind_immediate_executor.test | RUN | 0.291774 | 1.690735 | 1.079852 | 0.000961 | 0.000934 | 0.000937 |
| bind_immediate_executor_select.test | RUN | 0.302636 | 1.666312 | 1.175088 | 0.000931 | 0.000960 | 0.000907 |
| buffer.test | RUN | 0.194224 | 0.695955 | 0.628024 | 0.000949 | 0.000897 | 0.000964 |
| buffer_select.test | RUN | 0.193467 | 0.695976 | 0.638345 | 0.000886 | 0.000930 | 0.000935 |
| buffer_registration.test | LINK | 0.137529 | 0.344017 | 0.374038 | — | — | — |
| buffer_registration_select.test | LINK | 0.136916 | 0.347961 | 0.376752 | — | — | — |
| buffered_read_stream.test | RUN | 0.678936 | 4.530592 | 3.885774 | 0.001232 | 0.001890 | 0.001460 |
| buffered_read_stream_select.test | RUN | 0.687884 | 4.676900 | 3.728530 | 0.001212 | 0.001659 | 0.001639 |
| buffered_stream.test | RUN | 0.971438 | 7.265991 | 6.810077 | 0.001742 | 0.001710 | 0.001834 |
| buffered_stream_select.test | RUN | 1.011061 | 7.306834 | 6.591947 | 0.001797 | 0.001785 | 0.001664 |
| buffered_write_stream.test | RUN | 1.168652 | 6.384121 | 5.842934 | 0.001876 | 0.001810 | 0.001599 |
| buffered_write_stream_select.test | RUN | 1.180727 | 6.432384 | 5.571531 | 0.001795 | 0.001688 | 0.001759 |
| buffers_iterator.test | RUN | 0.294986 | 0.561105 | 0.888309 | 0.001270 | 0.001324 | 0.001393 |
| buffers_iterator_select.test | RUN | 0.290899 | 0.563568 | 0.889241 | 0.001229 | 0.001264 | 0.001155 |
| cancel_after.test | RUN | 0.893977 | 4.959068 | 4.183985 | 0.003700 | 0.003714 | 0.003805 |
| cancel_after_select.test | RUN | 0.918817 | 4.929296 | 4.095596 | 0.003720 | 0.003794 | 0.003460 |
| cancel_at.test | RUN | 0.831929 | 4.418715 | 4.104412 | 0.003291 | 0.003191 | 0.003348 |
| cancel_at_select.test | RUN | 0.762448 | 4.323100 | 4.042717 | 0.003328 | 0.003192 | 0.002996 |
| cancellation_signal.test | LINK | 0.097551 | 0.201617 | 0.244476 | — | — | — |
| cancellation_signal_select.test | LINK | 0.099167 | 0.202869 | 0.329548 | — | — | — |
| cancellation_state.test | LINK | 0.103345 | 0.204857 | 0.371950 | — | — | — |
| cancellation_state_select.test | LINK | 0.132446 | 0.202602 | 0.376306 | — | — | — |
| cancellation_type.test | LINK | 0.110382 | 0.159853 | 0.297034 | — | — | — |
| cancellation_type_select.test | LINK | 0.106902 | 0.159133 | 0.287163 | — | — | — |
| co_composed.test | RUN | 0.108996 | 0.159726 | 0.296452 | 0.001164 | 0.000925 | 0.001332 |
| co_composed_select.test | RUN | 0.109302 | 0.161294 | 0.295371 | 0.001159 | 0.001196 | 0.001323 |
| co_spawn.test | LINK | 0.109335 | 0.166360 | 0.290158 | — | — | — |
| co_spawn_select.test | LINK | 0.109350 | 0.237966 | 0.291891 | — | — | — |
| completion_condition.test | LINK | 0.142362 | 0.374819 | 0.392426 | — | — | — |
| completion_condition_select.test | LINK | 0.141074 | 0.368311 | 0.398446 | — | — | — |
| compose.test | RUN | 0.712555 | 3.801942 | 3.374582 | 0.002009 | 0.001897 | 0.001861 |
| compose_select.test | RUN | 0.722530 | 3.743932 | 3.315132 | 0.002072 | 0.001502 | 0.001672 |
| composed.test | RUN | 0.708243 | 3.710011 | 3.266620 | 0.001447 | 0.001531 | 0.001545 |
| composed_select.test | RUN | 0.699405 | 3.653123 | 3.240477 | 0.001638 | 0.001505 | 0.001537 |
| config.test | RUN | 0.355100 | 2.383738 | 1.413998 | 0.001276 | 0.001485 | 0.001244 |
| config_select.test | RUN | 0.393662 | 2.522231 | 1.592334 | 0.001390 | 0.001549 | 0.001248 |
| connect.test | LINK | 1.278971 | 8.036542 | 6.838776 | — | — | — |
| connect_select.test | LINK | 1.307560 | 8.013390 | 6.911998 | — | — | — |
| connect_pipe.test | RUN | 0.607178 | 3.027978 | 2.597091 | 0.001572 | 0.001778 | 0.001412 |
| connect_pipe_select.test | RUN | 0.626960 | 3.173921 | 2.785443 | 0.001378 | 0.001394 | 0.001522 |
| consign.test | RUN | 0.522353 | 2.960877 | 2.404694 | 0.001374 | 0.001299 | 0.001403 |
| consign_select.test | RUN | 0.528471 | 3.038134 | 2.402190 | 0.001421 | 0.001242 | 0.001267 |
| coroutine.test | LINK | 0.113793 | 0.282547 | 0.326879 | — | — | — |
| coroutine_select.test | LINK | 0.116346 | 0.283579 | 0.316528 | — | — | — |
| deadline_timer.test | RUN | 0.766211 | 3.816268 | 3.443240 | 0.002759 | 0.002888 | 0.003303 |
| deadline_timer_select.test | RUN | 0.775813 | 3.793588 | 3.451923 | 0.002280 | 0.002739 | 0.002976 |
| deferred.test | RUN | 0.123011 | 0.262857 | 0.319771 | 0.001430 | 0.001440 | 0.001275 |
| deferred_select.test | RUN | 0.120207 | 0.264223 | 0.316633 | 0.001392 | 0.001204 | 0.001134 |
| detached.test | LINK | 0.139866 | 0.289819 | 0.354647 | — | — | — |
| detached_select.test | LINK | 0.134743 | 0.289931 | 0.352580 | — | — | — |
| disposition.test | RUN | 0.160775 | 0.707419 | 0.665081 | 0.001007 | 0.001423 | 0.001391 |
| disposition_select.test | RUN | 0.155508 | 0.704479 | 0.657110 | 0.000987 | 0.001302 | 0.001392 |
| error.test | RUN | 0.119921 | 0.680515 | 0.624184 | 0.001008 | 0.001302 | 0.001548 |
| error_select.test | RUN | 0.120973 | 0.678642 | 0.604134 | 0.000973 | 0.001335 | 0.001377 |
| file_base.test | LINK | 0.149157 | 0.554776 | 0.671829 | — | — | — |
| file_base_select.test | LINK | 0.147148 | 0.547843 | 0.618032 | — | — | — |
| fwd_first.test | LINK | 0.344822 | 0.944912 | 1.185305 | — | — | — |
| fwd_last.test | LINK | 0.341056 | 0.803701 | 1.183860 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.129017 | 0.321130 | 0.419185 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.130039 | 0.321419 | 0.415447 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.572311 | 3.017234 | 2.487917 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.567568 | 3.108359 | 2.435118 | — | — | — |
| generic_raw_protocol.test | LINK | 0.574256 | 3.028428 | 2.507453 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.568490 | 3.115487 | 2.449104 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.496446 | 2.557381 | 2.143093 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.490967 | 2.576254 | 2.125394 | — | — | — |
| generic_stream_protocol.test | LINK | 0.527367 | 2.757727 | 2.288977 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.527260 | 2.799450 | 2.300982 | — | — | — |
| high_resolution_timer.test | LINK | 0.219325 | 0.479392 | 0.662911 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.219866 | 0.491733 | 0.680154 | — | — | — |
| immediate.test | LINK | 0.149114 | 0.368272 | 0.408614 | — | — | — |
| immediate_select.test | LINK | 0.150260 | 0.374474 | 0.408199 | — | — | — |
| inline_executor.test | RUN | 0.183968 | 0.580090 | 0.624517 | 0.001007 | 0.000982 | 0.000970 |
| inline_executor_select.test | RUN | 0.185765 | 0.587748 | 0.625982 | 0.001016 | 0.000971 | 0.000930 |
| inline_or_executor.test | RUN | 0.318863 | 1.762872 | 1.244286 | 0.000980 | 0.000998 | 0.001015 |
| inline_or_executor_select.test | RUN | 0.327002 | 1.808556 | 1.344145 | 0.000996 | 0.001020 | 0.001035 |
| io_context.test | RUN | 0.468617 | 2.707061 | 2.198440 | 0.002017 | 0.002093 | 0.002199 |
| io_context_select.test | RUN | 0.478703 | 2.671818 | 2.187168 | 0.001854 | 0.001953 | 0.002014 |
| io_context_strand.test | RUN | 0.427764 | 2.297205 | 1.903619 | 0.001942 | 0.001696 | 0.001958 |
| io_context_strand_select.test | RUN | 0.436309 | 2.267765 | 1.904549 | 0.001701 | 0.001694 | 0.001866 |
| ip_address.test | LINK | 0.156125 | 0.520954 | 0.513399 | — | — | — |
| ip_address_select.test | LINK | 0.157437 | 0.518126 | 0.509728 | — | — | — |
| ip_address_v4.test | LINK | 0.159106 | 0.544774 | 0.589153 | — | — | — |
| ip_address_v4_select.test | LINK | 0.159820 | 0.540779 | 0.641421 | — | — | — |
| ip_address_v6.test | LINK | 0.199515 | 0.714364 | 1.113805 | — | — | — |
| ip_address_v6_select.test | LINK | 0.201137 | 0.715346 | 1.096802 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.135660 | 0.340529 | 0.703820 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.136625 | 0.340536 | 0.708208 | — | — | — |
| ip_basic_resolver.test | LINK | 0.220210 | 0.487583 | 1.067084 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.224489 | 0.499986 | 1.088330 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.073591 | 0.160950 | 0.298033 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.074758 | 0.239070 | 0.299814 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.134249 | 0.488666 | 0.686318 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.131571 | 0.505539 | 0.695429 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.127000 | 0.446462 | 0.672048 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.125783 | 0.476860 | 0.662958 | — | — | — |
| ip_host_name.test | RUN | 0.137258 | 0.647587 | 0.748869 | 0.000945 | 0.001274 | 0.001248 |
| ip_host_name_select.test | RUN | 0.137182 | 0.660835 | 0.758819 | 0.000936 | 0.001267 | 0.001497 |
| ip_icmp.test | RUN | 0.707347 | 6.283322 | 5.089533 | 0.000944 | 0.001323 | 0.001229 |
| ip_icmp_select.test | RUN | 0.704227 | 6.443915 | 4.946505 | 0.000951 | 0.001513 | 0.001215 |
| ip_multicast.test | RUN | 0.401038 | 3.177774 | 2.822523 | 0.001094 | 0.001440 | 0.001439 |
| ip_multicast_select.test | RUN | 0.412654 | 3.133301 | 2.798096 | 0.001076 | 0.001599 | 0.001404 |
| ip_resolver_query_base.test | LINK | 0.086392 | 0.258298 | 0.312750 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.086843 | 0.254227 | 0.309763 | — | — | — |
| ip_tcp.test | RUN | 1.066552 | 9.453369 | 7.872355 | 0.001375 | 0.001881 | 0.001998 |
| ip_tcp_select.test | RUN | 1.060315 | 9.789157 | 7.600852 | 0.001312 | 0.001967 | 0.001748 |
| ip_udp.test | RUN | 0.754511 | 6.698307 | 5.341037 | 0.001071 | 0.001538 | 0.001544 |
| ip_udp_select.test | RUN | 0.746880 | 6.830546 | 5.258771 | 0.001081 | 0.001614 | 0.001327 |
| ip_unicast.test | RUN | 0.364302 | 2.869302 | 2.482557 | 0.001035 | 0.001524 | 0.001402 |
| ip_unicast_select.test | RUN | 0.371320 | 2.922833 | 2.434016 | 0.001030 | 0.001413 | 0.001302 |
| ip_v6_only.test | RUN | 0.375805 | 2.963394 | 2.583624 | 0.001069 | 0.001583 | 0.001221 |
| ip_v6_only_select.test | RUN | 0.381321 | 3.033171 | 2.552453 | 0.001054 | 0.001564 | 0.001264 |
| is_read_buffered.test | RUN | 0.257604 | 0.868132 | 1.322125 | 0.000971 | 0.001259 | 0.001278 |
| is_read_buffered_select.test | RUN | 0.262297 | 0.894776 | 1.343825 | 0.000981 | 0.001283 | 0.001358 |
| is_write_buffered.test | RUN | 0.256753 | 0.876439 | 1.276879 | 0.000951 | 0.001354 | 0.001301 |
| is_write_buffered_select.test | RUN | 0.260355 | 0.892587 | 1.301935 | 0.000960 | 0.001462 | 0.001344 |
| local_basic_endpoint.test | LINK | 0.129220 | 0.482880 | 0.665780 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.127788 | 0.488155 | 0.657036 | — | — | — |
| local_connect_pair.test | LINK | 0.347189 | 2.898123 | 2.311439 | — | — | — |
| local_connect_pair_select.test | LINK | 0.351802 | 2.871654 | 2.280866 | — | — | — |
| local_datagram_protocol.test | LINK | 0.481975 | 3.746034 | 3.252482 | — | — | — |
| local_datagram_protocol_select.test | LINK | 0.485928 | 3.788119 | 3.156782 | — | — | — |
| local_seq_packet_protocol.test | LINK | 0.494660 | 3.688312 | 3.265192 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 0.495852 | 3.777587 | 3.252665 | — | — | — |
| local_stream_protocol.test | LINK | 0.454128 | 3.555931 | 3.271365 | — | — | — |
| local_stream_protocol_select.test | LINK | 0.464733 | 3.543213 | 3.147497 | — | — | — |
| placeholders.test | LINK | 0.082562 | 0.255036 | 0.321220 | — | — | — |
| placeholders_select.test | LINK | 0.081526 | 0.258458 | 0.320204 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.222141 | 0.727660 | 0.982421 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.231608 | 0.786305 | 1.184397 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.222513 | 0.739972 | 0.973799 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.230326 | 0.784368 | 1.185983 | — | — | — |
| posix_descriptor_base.test | LINK | 0.088738 | 0.268185 | 0.329500 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.088374 | 0.265755 | 0.327835 | — | — | — |
| posix_stream_descriptor.test | LINK | 0.518140 | 3.611916 | 3.165644 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 0.579916 | 3.734889 | 3.194237 | — | — | — |
| prepend.test | RUN | 0.525503 | 2.941006 | 2.463448 | 0.001244 | 0.001299 | 0.001274 |
| prepend_select.test | RUN | 0.532385 | 2.971713 | 2.434640 | 0.001440 | 0.001310 | 0.001397 |
| random_access_file.test | LINK | 0.299372 | 0.663014 | 0.828164 | — | — | — |
| random_access_file_select.test | LINK | 0.317412 | 0.700244 | 0.992391 | — | — | — |
| read.test | RUN | 2.808081 | 18.449747 | 14.138055 | 0.002040 | 0.002022 | 0.001864 |
| read_select.test | RUN | 2.812703 | 18.424084 | 14.227542 | 0.001972 | 0.001944 | 0.001916 |
| read_at.test | RUN | 2.696599 | 24.581987 | 19.161526 | 0.002108 | 0.002566 | 0.002087 |
| read_at_select.test | RUN | 2.720292 | 24.482983 | 19.273623 | 0.002406 | 0.002424 | 0.002168 |
| read_until.test | RUN | 1.172512 | 7.252775 | 5.222546 | 0.001730 | 0.001650 | 0.001498 |
| read_until_select.test | RUN | 1.190299 | 7.328628 | 5.390549 | 0.001637 | 0.001610 | 0.001396 |
| readable_pipe.test | LINK | 0.544414 | 2.951360 | 2.423212 | — | — | — |
| readable_pipe_select.test | LINK | 0.574228 | 3.110386 | 2.592830 | — | — | — |
| recycling_allocator.test | RUN | 0.161214 | 0.407987 | 0.477998 | 0.001332 | 0.001334 | 0.001226 |
| recycling_allocator_select.test | RUN | 0.162058 | 0.419270 | 0.477053 | 0.001220 | 0.001440 | 0.001173 |
| redirect_disposition.test | LINK | 0.729451 | 4.200346 | 3.753839 | — | — | — |
| redirect_disposition_select.test | LINK | 0.739066 | 4.150217 | 3.732189 | — | — | — |
| redirect_error.test | LINK | 0.653062 | 3.445371 | 3.276102 | — | — | — |
| redirect_error_select.test | LINK | 0.657636 | 3.458793 | 3.266651 | — | — | — |
| registered_buffer.test | LINK | 0.158986 | 0.338115 | 0.456680 | — | — | — |
| registered_buffer_select.test | LINK | 0.156205 | 0.337341 | 0.436347 | — | — | — |
| signal_set.test | RUN | 0.536146 | 2.925246 | 2.303056 | 0.001303 | 0.001394 | 0.001327 |
| signal_set_select.test | RUN | 0.547399 | 3.042192 | 2.477815 | 0.001268 | 0.001382 | 0.001164 |
| signal_set_base.test | LINK | 0.124093 | 0.268300 | 0.315728 | — | — | — |
| signal_set_base_select.test | LINK | 0.127876 | 0.273372 | 0.308533 | — | — | — |
| socket_base.test | RUN | 0.697891 | 4.300610 | 3.462038 | 0.001598 | 0.001561 | 0.001533 |
| socket_base_select.test | RUN | 0.699763 | 4.199263 | 3.440915 | 0.001586 | 0.001426 | 0.001374 |
| spawn.test | RUN | 1.151295 | 7.133526 | 6.020667 | 0.001790 | 0.001458 | 0.001534 |
| spawn_select.test | RUN | 1.157847 | 7.157007 | 6.016169 | 0.001588 | 0.001859 | 0.001669 |
| static_thread_pool.test | RUN | 0.286135 | 0.642665 | 0.770672 | 0.001428 | 0.001347 | 0.001249 |
| static_thread_pool_select.test | RUN | 0.303187 | 0.701749 | 0.985100 | 0.001377 | 0.001476 | 0.001242 |
| steady_timer.test | LINK | 0.325499 | 0.729405 | 1.088691 | — | — | — |
| steady_timer_select.test | LINK | 0.329446 | 0.735939 | 1.117966 | — | — | — |
| strand.test | RUN | 0.719228 | 4.000864 | 3.561801 | 0.002146 | 0.002158 | 0.002113 |
| strand_select.test | RUN | 0.740540 | 3.976666 | 3.543023 | 0.001856 | 0.001728 | 0.001670 |
| stream_file.test | LINK | 0.295439 | 0.681658 | 0.832273 | — | — | — |
| stream_file_select.test | LINK | 0.313264 | 0.591679 | 1.020964 | — | — | — |
| streambuf.test | RUN | 0.187551 | 0.394602 | 0.553018 | 0.000903 | 0.000933 | 0.001128 |
| streambuf_select.test | RUN | 0.158059 | 0.372827 | 0.559326 | 0.001017 | 0.000951 | 0.001152 |
| system_timer.test | LINK | 0.462237 | 2.574283 | 2.141985 | — | — | — |
| system_timer_select.test | LINK | 0.467077 | 2.537247 | 2.050910 | — | — | — |
| system_context.test | LINK | 0.198142 | 0.434951 | 0.477251 | — | — | — |
| system_context_select.test | LINK | 0.206685 | 0.464940 | 0.594677 | — | — | — |
| system_executor.test | LINK | 0.266782 | 1.446687 | 0.972293 | — | — | — |
| system_executor_select.test | LINK | 0.278374 | 1.407367 | 1.074081 | — | — | — |
| this_coro.test | LINK | 0.073801 | 0.160052 | 0.185942 | — | — | — |
| this_coro_select.test | LINK | 0.076728 | 0.161985 | 0.187417 | — | — | — |
| thread_pool.test | RUN | 0.320518 | 1.861031 | 1.270817 | 0.001708 | 0.001701 | 0.001637 |
| thread_pool_select.test | RUN | 0.331595 | 1.889145 | 1.365759 | 0.001761 | 0.001755 | 0.001597 |
| time_traits.test | LINK | 0.166877 | 0.365518 | 0.388329 | — | — | — |
| time_traits_select.test | LINK | 0.167889 | 0.458159 | 0.381592 | — | — | — |
| ts_buffer.test | LINK | 0.161242 | 0.567885 | 0.408155 | — | — | — |
| ts_buffer_select.test | LINK | 0.160657 | 0.565539 | 0.405730 | — | — | — |
| ts_executor.test | LINK | 0.229649 | 0.797815 | 0.645776 | — | — | — |
| ts_executor_select.test | LINK | 0.239603 | 0.847903 | 0.781491 | — | — | — |
| ts_internet.test | LINK | 0.252973 | 0.871264 | 0.844398 | — | — | — |
| ts_internet_select.test | LINK | 0.255356 | 0.904640 | 1.255625 | — | — | — |
| ts_io_context.test | LINK | 0.204087 | 0.657483 | 0.778607 | — | — | — |
| ts_io_context_select.test | LINK | 0.213483 | 0.701525 | 0.973305 | — | — | — |
| ts_net.test | LINK | 0.300397 | 1.040765 | 1.562546 | — | — | — |
| ts_net_select.test | LINK | 0.308115 | 1.073882 | 1.593379 | — | — | — |
| ts_netfwd.test | LINK | 0.301603 | 1.032434 | 1.566554 | — | — | — |
| ts_netfwd_select.test | LINK | 0.310232 | 1.074504 | 1.601802 | — | — | — |
| ts_socket.test | LINK | 0.250172 | 0.817199 | 1.191991 | — | — | — |
| ts_socket_select.test | LINK | 0.254740 | 0.833157 | 1.214301 | — | — | — |
| ts_timer.test | LINK | 0.216885 | 0.737469 | 1.041830 | — | — | — |
| ts_timer_select.test | LINK | 0.224977 | 0.752212 | 1.062333 | — | — | — |
| use_awaitable.test | LINK | 0.074346 | 0.245548 | 0.296735 | — | — | — |
| use_awaitable_select.test | LINK | 0.074784 | 0.241641 | 0.287097 | — | — | — |
| wait_traits.test | LINK | 0.074734 | 0.245308 | 0.292832 | — | — | — |
| wait_traits_select.test | LINK | 0.076511 | 0.240398 | 0.288578 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.074119 | 0.244033 | 0.291037 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.074452 | 0.245291 | 0.291981 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.074381 | 0.241414 | 0.289582 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.075468 | 0.244784 | 0.289373 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.074833 | 0.244808 | 0.292403 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.075501 | 0.242605 | 0.291832 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.073793 | 0.244150 | 0.291751 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.075147 | 0.237674 | 0.289324 | — | — | — |
| windows_object_handle.test | LINK | 0.205305 | 0.667336 | 0.773379 | — | — | — |
| windows_object_handle_select.test | LINK | 0.212255 | 0.711155 | 0.972409 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.214046 | 0.713414 | 0.851469 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.221157 | 0.751482 | 1.062265 | — | — | — |
| windows_random_access_handle.test | LINK | 0.206502 | 0.671015 | 0.785296 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.213778 | 0.710002 | 0.978471 | — | — | — |
| windows_stream_handle.test | LINK | 0.208138 | 0.666190 | 0.788610 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.216190 | 0.713949 | 0.996430 | — | — | — |
| writable_pipe.test | LINK | 0.426881 | 2.937745 | 2.538450 | — | — | — |
| writable_pipe_select.test | LINK | 0.517086 | 3.083752 | 2.652193 | — | — | — |
| write.test | RUN | 2.709066 | 15.556954 | 13.910538 | 0.002159 | 0.001895 | 0.001593 |
| write_select.test | RUN | 2.715797 | 15.554609 | 13.986751 | 0.002091 | 0.002000 | 0.001666 |
| write_at.test | RUN | 2.653121 | 21.032959 | 17.556247 | 0.002218 | 0.002054 | 0.002125 |
| write_at_select.test | RUN | 2.636792 | 21.034657 | 17.745029 | 0.002199 | 0.002298 | 0.002098 |
| any_executor.test | RUN | 0.857779 | 6.788436 | 5.674875 | 0.001670 | 0.002289 | 0.001745 |
| blocking.test | RUN | 1.527072 | 9.061530 | 11.349056 | 0.003400 | 0.003487 | 0.003226 |
| blocking_adaptation.test | RUN | 0.772087 | 3.852266 | 5.166048 | 0.002134 | 0.002364 | 0.002056 |
| context_as.test | RUN | 0.455007 | 2.691178 | 1.757765 | 0.001032 | 0.001628 | 0.001298 |
| executor.test | RUN | 0.111392 | 0.253886 | 0.320666 | 0.001366 | 0.001339 | 0.001298 |
| inline_exception_handling.test | RUN | 1.520424 | 8.038701 | 11.440390 | 0.002965 | 0.002420 | 0.002406 |
| invocable_archetype.test | RUN | 0.109866 | 0.247372 | 0.290619 | 0.001300 | 0.001337 | 0.001202 |
| mapping.test | RUN | 1.505658 | 8.725822 | 11.029123 | 0.002385 | 0.002377 | 0.002350 |
| outstanding_work.test | RUN | 0.705818 | 3.501304 | 4.939475 | 0.002098 | 0.002114 | 0.002136 |
| prefer_only.test | RUN | 0.252414 | 1.432890 | 1.094354 | 0.001419 | 0.001483 | 0.001207 |
| relationship.test | RUN | 0.489235 | 3.570535 | 4.972605 | 0.001487 | 0.002188 | 0.002160 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.988× | 0.982×, 0.994× | 0.999× |
| clang | 0.993× | 0.992×, 0.995× | 1.009× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52015012447).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 3 | 0.001229s | 0.001202s | 0.001226s | byte equality observed |
| any_completion_executor_select.test | 3 | 0.001206s | 0.001178s | 0.001183s | byte equality observed |
| any_completion_handler.test | 10 | 0.001005s | 0.001001s | 0.000992s | byte equality observed |
| any_completion_handler_select.test | 10 | 0.001017s | 0.000993s | 0.000985s | byte equality observed |
| any_io_executor.test | 10 | 0.001221s | 0.001185s | 0.001181s | byte equality observed |
| any_io_executor_select.test | 10 | 0.001182s | 0.001193s | 0.001167s | byte equality observed |
| append.test | 10 | 0.000966s | 0.000966s | 0.000955s | byte equality observed |
| append_select.test | 10 | 0.000953s | 0.000944s | 0.000953s | byte equality observed |
| as_tuple.test | 10 | 0.001010s | 0.001019s | 0.001014s | byte equality observed |
| as_tuple_select.test | 10 | 0.000951s | 0.000944s | 0.000952s | byte equality observed |
| bind_allocator.test | 1 | 0.001459s | 0.001445s | 0.001467s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001157s | 0.001133s | 0.001130s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.000879s | 0.000855s | 0.000880s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.000793s | 0.000784s | 0.000794s | byte equality observed |
| bind_executor.test | 1 | 0.001454s | 0.001409s | 0.001479s | byte equality observed |
| bind_executor_select.test | 1 | 0.001745s | 0.001649s | 0.001770s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.000888s | 0.000883s | 0.000902s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.000835s | 0.000884s | 0.000859s | byte equality observed |
| buffer.test | 10 | 0.000846s | 0.000820s | 0.000828s | byte equality observed |
| buffer_select.test | 10 | 0.000820s | 0.000808s | 0.000837s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001011s | 0.000999s | 0.001016s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.000973s | 0.001013s | 0.001009s | byte equality observed |
| buffered_stream.test | 10 | 0.000994s | 0.000980s | 0.001014s | byte equality observed |
| buffered_stream_select.test | 10 | 0.000974s | 0.000987s | 0.000985s | byte equality observed |
| buffered_write_stream.test | 10 | 0.000992s | 0.000970s | 0.000995s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.000972s | 0.000972s | 0.000988s | byte equality observed |
| buffers_iterator.test | 10 | 0.000833s | 0.000776s | 0.000804s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.000763s | 0.000757s | 0.000761s | byte equality observed |
| cancel_after.test | 1 | 0.003255s | 0.002757s | 0.003386s | byte equality observed |
| cancel_after_select.test | 1 | 0.002746s | 0.002352s | 0.002836s | byte equality observed |
| cancel_at.test | 1 | 0.003411s | 0.003014s | 0.003554s | byte equality observed |
| cancel_at_select.test | 1 | 0.003386s | 0.002922s | 0.003444s | byte equality observed |
| co_composed.test | 10 | 0.000837s | 0.000833s | 0.000845s | byte equality observed |
| co_composed_select.test | 10 | 0.000780s | 0.000761s | 0.000777s | byte equality observed |
| compose.test | 1 | 0.001526s | 0.001391s | 0.001576s | byte equality observed |
| compose_select.test | 1 | 0.001213s | 0.001193s | 0.001212s | byte equality observed |
| composed.test | 1 | 0.001784s | 0.001666s | 0.001913s | byte equality observed |
| composed_select.test | 1 | 0.001453s | 0.001355s | 0.001386s | byte equality observed |
| config.test | 10 | 0.000909s | 0.000915s | 0.000891s | byte equality observed |
| config_select.test | 10 | 0.000873s | 0.000869s | 0.000874s | byte equality observed |
| connect_pipe.test | 10 | 0.000868s | 0.000872s | 0.000863s | byte equality observed |
| connect_pipe_select.test | 10 | 0.000844s | 0.000881s | 0.000857s | byte equality observed |
| consign.test | 10 | 0.000832s | 0.000856s | 0.000871s | byte equality observed |
| consign_select.test | 10 | 0.000811s | 0.000811s | 0.000827s | byte equality observed |
| deadline_timer.test | 1 | 0.002254s | 0.002098s | 0.002302s | byte equality observed |
| deadline_timer_select.test | 1 | 0.001945s | 0.001832s | 0.002048s | byte equality observed |
| deferred.test | 10 | 0.000810s | 0.000804s | 0.000812s | byte equality observed |
| deferred_select.test | 10 | 0.000727s | 0.000719s | 0.000733s | byte equality observed |
| disposition.test | 10 | 0.000764s | 0.000767s | 0.000768s | byte equality observed |
| disposition_select.test | 10 | 0.000766s | 0.000752s | 0.000773s | byte equality observed |
| error.test | 10 | 0.000750s | 0.000746s | 0.000765s | byte equality observed |
| error_select.test | 10 | 0.000739s | 0.000747s | 0.000751s | byte equality observed |
| inline_executor.test | 10 | 0.000753s | 0.000757s | 0.000755s | byte equality observed |
| inline_executor_select.test | 10 | 0.000750s | 0.000741s | 0.000755s | byte equality observed |
| inline_or_executor.test | 10 | 0.000754s | 0.000765s | 0.000762s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.000752s | 0.000787s | 0.000766s | byte equality observed |
| io_context.test | 1 | 0.001768s | 0.001703s | 0.001818s | byte equality observed |
| io_context_select.test | 1 | 0.002112s | 0.001827s | 0.002161s | byte equality observed |
| io_context_strand.test | 1 | 0.002030s | 0.001969s | 0.002152s | byte equality observed |
| io_context_strand_select.test | 1 | 0.001764s | 0.001702s | 0.001775s | byte equality observed |
| ip_host_name.test | 10 | 0.000834s | 0.000815s | 0.000833s | byte equality observed |
| ip_host_name_select.test | 10 | 0.000747s | 0.000732s | 0.000760s | byte equality observed |
| ip_icmp.test | 10 | 0.000762s | 0.000764s | 0.000760s | byte equality observed |
| ip_icmp_select.test | 10 | 0.000760s | 0.000749s | 0.000747s | byte equality observed |
| ip_multicast.test | 10 | 0.000835s | 0.000831s | 0.000826s | byte equality observed |
| ip_multicast_select.test | 10 | 0.000817s | 0.000806s | 0.000812s | byte equality observed |
| ip_tcp.test | 10 | 0.001028s | 0.001028s | 0.001036s | byte equality observed |
| ip_tcp_select.test | 10 | 0.001002s | 0.000984s | 0.000985s | byte equality observed |
| ip_udp.test | 10 | 0.000846s | 0.000833s | 0.000835s | byte equality observed |
| ip_udp_select.test | 10 | 0.000834s | 0.000824s | 0.000830s | byte equality observed |
| ip_unicast.test | 10 | 0.000804s | 0.000796s | 0.000799s | byte equality observed |
| ip_unicast_select.test | 10 | 0.000787s | 0.000793s | 0.000786s | byte equality observed |
| ip_v6_only.test | 10 | 0.000798s | 0.000803s | 0.000800s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.000794s | 0.000788s | 0.000791s | byte equality observed |
| is_read_buffered.test | 10 | 0.000745s | 0.000732s | 0.000733s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.000745s | 0.000734s | 0.000735s | byte equality observed |
| is_write_buffered.test | 10 | 0.000747s | 0.000737s | 0.000734s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.000737s | 0.000735s | 0.000733s | byte equality observed |
| prepend.test | 10 | 0.000794s | 0.000789s | 0.000780s | byte equality observed |
| prepend_select.test | 10 | 0.000769s | 0.000785s | 0.000772s | byte equality observed |
| read.test | 10 | 0.001117s | 0.001100s | 0.001059s | byte equality observed |
| read_at.test | 10 | 0.001334s | 0.001419s | 0.001295s | byte equality observed |
| read_at_select.test | 10 | 0.001329s | 0.001421s | 0.001306s | byte equality observed |
| read_select.test | 10 | 0.001118s | 0.001128s | 0.001054s | byte equality observed |
| read_until.test | 10 | 0.000916s | 0.000957s | 0.000869s | byte equality observed |
| read_until_select.test | 10 | 0.000922s | 0.000929s | 0.000873s | byte equality observed |
| recycling_allocator.test | 10 | 0.000794s | 0.000792s | 0.000754s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.000793s | 0.000808s | 0.000738s | byte equality observed |
| signal_set.test | 10 | 0.000830s | 0.000826s | 0.000800s | byte equality observed |
| signal_set_select.test | 10 | 0.000817s | 0.000830s | 0.000813s | byte equality observed |
| socket_base.test | 10 | 0.000882s | 0.000909s | 0.000893s | byte equality observed |
| socket_base_select.test | 10 | 0.000870s | 0.000869s | 0.000858s | byte equality observed |
| spawn.test | 10 | 0.000977s | 0.000942s | 0.000957s | byte equality observed |
| spawn_select.test | 10 | 0.000968s | 0.000939s | 0.000955s | byte equality observed |
| static_thread_pool.test | 10 | 0.000812s | 0.000785s | 0.000812s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.000809s | 0.000764s | 0.000785s | byte equality observed |
| strand.test | 1 | 0.001681s | 0.001643s | 0.001687s | byte equality observed |
| strand_select.test | 1 | 0.001422s | 0.001373s | 0.001427s | byte equality observed |
| streambuf.test | 10 | 0.000865s | 0.000851s | 0.000851s | byte equality observed |
| streambuf_select.test | 10 | 0.000829s | 0.000813s | 0.000813s | byte equality observed |
| thread_pool.test | 10 | 0.001518s | 0.001557s | 0.001536s | byte equality observed |
| thread_pool_select.test | 10 | 0.001500s | 0.001508s | 0.001570s | byte equality observed |
| write.test | 10 | 0.001210s | 0.001174s | 0.001154s | byte equality observed |
| write_at.test | 10 | 0.001323s | 0.001292s | 0.001285s | byte equality observed |
| write_at_select.test | 10 | 0.001321s | 0.001291s | 0.001255s | byte equality observed |
| write_select.test | 10 | 0.001201s | 0.001135s | 0.001147s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52015012447).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
