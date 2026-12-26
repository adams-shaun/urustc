# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.957911 | 5.068485 | 5.337495 | 0.002830 | 0.002715 | 0.003226 |
| any_completion_executor_select.test | RUN | 0.993567 | 5.109974 | 5.551262 | 0.002888 | 0.002470 | 0.002321 |
| any_completion_handler.test | RUN | 0.958114 | 4.527447 | 4.813471 | 0.002190 | 0.002083 | 0.001820 |
| any_completion_handler_select.test | RUN | 1.036039 | 4.598171 | 5.486606 | 0.002101 | 0.002302 | 0.002464 |
| any_io_executor.test | RUN | 1.013207 | 5.436089 | 5.859972 | 0.002431 | 0.002614 | 0.003056 |
| any_io_executor_select.test | RUN | 1.034758 | 5.347962 | 6.022092 | 0.002393 | 0.002840 | 0.002672 |
| append.test | RUN | 0.805986 | 4.203685 | 4.369005 | 0.002056 | 0.002122 | 0.002384 |
| append_select.test | RUN | 0.849445 | 4.389366 | 4.395869 | 0.001852 | 0.002157 | 0.002352 |
| as_tuple.test | RUN | 1.044283 | 5.133153 | 5.873971 | 0.002142 | 0.002370 | 0.002428 |
| as_tuple_select.test | RUN | 1.074375 | 5.075358 | 6.019191 | 0.001980 | 0.001944 | 0.002228 |
| associated_allocator.test | LINK | 0.233741 | 0.463072 | 0.750779 | — | — | — |
| associated_allocator_select.test | LINK | 0.251898 | 0.480653 | 0.753540 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.255807 | 0.535854 | 0.803150 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.254804 | 0.546516 | 0.780332 | — | — | — |
| associated_executor.test | LINK | 0.378680 | 0.881472 | 1.293359 | — | — | — |
| associated_executor_select.test | LINK | 0.372323 | 0.896193 | 1.228461 | — | — | — |
| associated_immediate_executor.test | LINK | 0.357578 | 0.817057 | 1.091164 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.366846 | 0.822871 | 1.086983 | — | — | — |
| associator.test | LINK | 0.194439 | 0.407747 | 0.568766 | — | — | — |
| associator_select.test | LINK | 0.198676 | 0.388608 | 0.554159 | — | — | — |
| awaitable.test | LINK | 0.195310 | 0.386133 | 0.550578 | — | — | — |
| awaitable_select.test | LINK | 0.197737 | 0.395845 | 0.568337 | — | — | — |
| basic_datagram_socket.test | LINK | 0.588477 | 1.208936 | 2.304156 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.579565 | 1.240905 | 2.375682 | — | — | — |
| basic_deadline_timer.test | LINK | 0.707619 | 1.447338 | 2.656530 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.713386 | 1.484561 | 2.707682 | — | — | — |
| basic_file.test | LINK | 0.189125 | 0.392572 | 0.594288 | — | — | — |
| basic_file_select.test | LINK | 0.197479 | 0.390282 | 0.582372 | — | — | — |
| basic_random_access_file.test | LINK | 0.193087 | 0.391376 | 0.586687 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.192171 | 0.373746 | 0.605396 | — | — | — |
| basic_raw_socket.test | LINK | 0.588178 | 1.218228 | 2.285781 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.587652 | 1.259613 | 2.387353 | — | — | — |
| basic_readable_pipe.test | LINK | 0.548306 | 1.182065 | 1.912620 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.571977 | 1.263260 | 2.462177 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.569636 | 1.217433 | 2.265741 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.590741 | 1.256357 | 2.401678 | — | — | — |
| basic_signal_set.test | LINK | 0.530470 | 1.137533 | 1.722618 | — | — | — |
| basic_signal_set_select.test | LINK | 0.563671 | 1.211911 | 2.164769 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.577626 | 1.226314 | 2.287605 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.579725 | 1.251122 | 2.382611 | — | — | — |
| basic_stream_file.test | LINK | 0.201075 | 0.408066 | 0.623639 | — | — | — |
| basic_stream_file_select.test | LINK | 0.206313 | 0.396305 | 0.619611 | — | — | — |
| basic_stream_socket.test | LINK | 0.556321 | 1.220330 | 2.395600 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.578348 | 1.267546 | 2.258007 | — | — | — |
| basic_streambuf.test | LINK | 0.281818 | 0.582717 | 0.932136 | — | — | — |
| basic_streambuf_select.test | LINK | 0.287687 | 0.586256 | 0.930780 | — | — | — |
| basic_waitable_timer.test | LINK | 0.529541 | 1.137266 | 2.197708 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.545421 | 1.189723 | 2.242010 | — | — | — |
| basic_writable_pipe.test | LINK | 0.552922 | 1.167551 | 1.954966 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.582579 | 1.240491 | 2.506575 | — | — | — |
| bind_allocator.test | RUN | 0.885638 | 4.289325 | 4.931383 | 0.002308 | 0.002678 | 0.002687 |
| bind_allocator_select.test | RUN | 0.923015 | 4.348689 | 4.830723 | 0.002280 | 0.002482 | 0.002629 |
| bind_cancellation_slot.test | RUN | 0.913148 | 4.371129 | 4.899553 | 0.001569 | 0.001750 | 0.001792 |
| bind_cancellation_slot_select.test | RUN | 0.900606 | 4.407664 | 4.688861 | 0.001608 | 0.001529 | 0.001517 |
| bind_executor.test | RUN | 0.560357 | 2.912622 | 2.870976 | 0.002329 | 0.002766 | 0.002852 |
| bind_executor_select.test | RUN | 0.572983 | 3.176471 | 3.071702 | 0.002032 | 0.002751 | 0.002245 |
| bind_immediate_executor.test | RUN | 0.427710 | 2.622312 | 1.995242 | 0.001497 | 0.001518 | 0.001584 |
| bind_immediate_executor_select.test | RUN | 0.447575 | 2.436676 | 2.286286 | 0.001566 | 0.001512 | 0.001505 |
| buffer.test | RUN | 0.286327 | 1.098571 | 1.123418 | 0.001536 | 0.001503 | 0.001435 |
| buffer_select.test | RUN | 0.284882 | 1.092521 | 1.148054 | 0.001446 | 0.001468 | 0.001532 |
| buffer_registration.test | LINK | 0.215547 | 0.535553 | 0.657060 | — | — | — |
| buffer_registration_select.test | LINK | 0.216830 | 0.538423 | 0.671470 | — | — | — |
| buffered_read_stream.test | RUN | 0.931491 | 7.152891 | 7.493583 | 0.002068 | 0.002583 | 0.002902 |
| buffered_read_stream_select.test | RUN | 0.945395 | 7.084801 | 7.380986 | 0.001929 | 0.002478 | 0.002818 |
| buffered_stream.test | RUN | 1.780916 | 10.418949 | 11.393190 | 0.002777 | 0.002739 | 0.002650 |
| buffered_stream_select.test | RUN | 1.902192 | 10.418307 | 10.981721 | 0.002332 | 0.002840 | 0.002575 |
| buffered_write_stream.test | RUN | 1.754325 | 8.851717 | 9.737555 | 0.002592 | 0.002788 | 0.002254 |
| buffered_write_stream_select.test | RUN | 1.738902 | 8.904210 | 9.318895 | 0.002626 | 0.002588 | 0.002410 |
| buffers_iterator.test | RUN | 0.472577 | 0.899115 | 1.676664 | 0.001886 | 0.002036 | 0.001816 |
| buffers_iterator_select.test | RUN | 0.450810 | 0.903166 | 1.688795 | 0.001970 | 0.001785 | 0.001970 |
| cancel_after.test | RUN | 1.358918 | 7.094942 | 7.177004 | 0.003930 | 0.004328 | 0.004303 |
| cancel_after_select.test | RUN | 1.385559 | 6.972827 | 7.222306 | 0.003452 | 0.003603 | 0.003880 |
| cancel_at.test | RUN | 1.317213 | 5.778131 | 6.211039 | 0.003492 | 0.003670 | 0.003349 |
| cancel_at_select.test | RUN | 1.248774 | 5.681163 | 6.160990 | 0.003245 | 0.003124 | 0.003786 |
| cancellation_signal.test | LINK | 0.158782 | 0.308282 | 0.438232 | — | — | — |
| cancellation_signal_select.test | LINK | 0.158810 | 0.316201 | 0.442500 | — | — | — |
| cancellation_state.test | LINK | 0.209603 | 0.319351 | 0.437380 | — | — | — |
| cancellation_state_select.test | LINK | 0.254618 | 0.320775 | 0.431962 | — | — | — |
| cancellation_type.test | LINK | 0.191963 | 0.251124 | 0.334449 | — | — | — |
| cancellation_type_select.test | LINK | 0.188476 | 0.248080 | 0.345975 | — | — | — |
| co_composed.test | RUN | 0.191804 | 0.249685 | 0.474783 | 0.001823 | 0.001562 | 0.002095 |
| co_composed_select.test | RUN | 0.189582 | 0.254121 | 0.540001 | 0.001886 | 0.001484 | 0.001471 |
| co_spawn.test | LINK | 0.192775 | 0.249152 | 0.573701 | — | — | — |
| co_spawn_select.test | LINK | 0.196428 | 0.252480 | 0.552632 | — | — | — |
| completion_condition.test | LINK | 0.248457 | 0.384799 | 0.810596 | — | — | — |
| completion_condition_select.test | LINK | 0.246734 | 0.554931 | 0.798512 | — | — | — |
| compose.test | RUN | 1.103062 | 5.409092 | 6.037681 | 0.002515 | 0.002612 | 0.002710 |
| compose_select.test | RUN | 1.119808 | 5.467184 | 5.951880 | 0.002562 | 0.001938 | 0.002626 |
| composed.test | RUN | 1.078329 | 5.445087 | 5.786672 | 0.002188 | 0.002093 | 0.002156 |
| composed_select.test | RUN | 1.038669 | 5.251281 | 5.772778 | 0.002054 | 0.002278 | 0.001972 |
| config.test | RUN | 0.516799 | 3.417275 | 2.509046 | 0.002044 | 0.002338 | 0.002078 |
| config_select.test | RUN | 0.595161 | 3.766106 | 3.029262 | 0.002158 | 0.002288 | 0.002186 |
| connect.test | LINK | 1.903025 | 11.344617 | 12.102285 | — | — | — |
| connect_select.test | LINK | 1.950833 | 11.287749 | 12.151909 | — | — | — |
| connect_pipe.test | RUN | 0.976558 | 4.340836 | 4.707342 | 0.002162 | 0.002236 | 0.002308 |
| connect_pipe_select.test | RUN | 0.977269 | 4.529666 | 5.221111 | 0.002294 | 0.002316 | 0.002386 |
| consign.test | RUN | 0.798664 | 4.165279 | 4.471047 | 0.002030 | 0.002392 | 0.002154 |
| consign_select.test | RUN | 0.824819 | 4.266887 | 4.490932 | 0.002022 | 0.002288 | 0.002112 |
| coroutine.test | LINK | 0.214776 | 0.461843 | 0.651895 | — | — | — |
| coroutine_select.test | LINK | 0.218991 | 0.456892 | 0.641765 | — | — | — |
| deadline_timer.test | RUN | 1.230537 | 5.543906 | 6.188132 | 0.003744 | 0.003879 | 0.004206 |
| deadline_timer_select.test | RUN | 1.222070 | 5.443950 | 6.129723 | 0.003197 | 0.003961 | 0.004078 |
| deferred.test | RUN | 0.217654 | 0.442410 | 0.676771 | 0.001865 | 0.001974 | 0.002318 |
| deferred_select.test | RUN | 0.215428 | 0.437804 | 0.669677 | 0.002090 | 0.002272 | 0.002119 |
| detached.test | LINK | 0.239466 | 0.486887 | 0.741127 | — | — | — |
| detached_select.test | LINK | 0.239540 | 0.484269 | 0.732558 | — | — | — |
| disposition.test | RUN | 0.300526 | 1.094696 | 1.295527 | 0.001467 | 0.002056 | 0.002268 |
| disposition_select.test | RUN | 0.247656 | 1.096439 | 1.296215 | 0.001522 | 0.002213 | 0.001618 |
| error.test | RUN | 0.184671 | 1.064386 | 1.147616 | 0.001460 | 0.002058 | 0.002055 |
| error_select.test | RUN | 0.192017 | 1.061687 | 1.163935 | 0.001460 | 0.002130 | 0.002198 |
| file_base.test | LINK | 0.232072 | 0.873431 | 1.082013 | — | — | — |
| file_base_select.test | LINK | 0.237071 | 0.777196 | 1.009187 | — | — | — |
| fwd_first.test | LINK | 0.542437 | 1.235442 | 2.133325 | — | — | — |
| fwd_last.test | LINK | 0.549284 | 1.199555 | 2.155757 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.200411 | 0.492254 | 0.785997 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.215904 | 0.487976 | 0.757267 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.804734 | 4.072400 | 3.924028 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.789478 | 4.217003 | 3.983972 | — | — | — |
| generic_raw_protocol.test | LINK | 0.798574 | 4.111884 | 3.988010 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.790312 | 4.280877 | 3.971219 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.690788 | 3.455938 | 3.486711 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.692397 | 3.532106 | 3.486523 | — | — | — |
| generic_stream_protocol.test | LINK | 0.740471 | 3.735890 | 3.664870 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.732674 | 3.866493 | 3.704326 | — | — | — |
| high_resolution_timer.test | LINK | 0.329020 | 0.729869 | 1.201114 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.343472 | 0.764316 | 1.214500 | — | — | — |
| immediate.test | LINK | 0.233617 | 0.566110 | 0.750442 | — | — | — |
| immediate_select.test | LINK | 0.235694 | 0.555880 | 0.725141 | — | — | — |
| inline_executor.test | RUN | 0.283525 | 0.855719 | 1.106552 | 0.001465 | 0.001540 | 0.001526 |
| inline_executor_select.test | RUN | 0.284026 | 0.855803 | 1.071762 | 0.001535 | 0.001542 | 0.001585 |
| inline_or_executor.test | RUN | 0.467045 | 2.454787 | 2.003131 | 0.001527 | 0.001619 | 0.001566 |
| inline_or_executor_select.test | RUN | 0.473287 | 2.517429 | 2.259020 | 0.001590 | 0.001562 | 0.001604 |
| io_context.test | RUN | 0.671195 | 3.719403 | 3.535371 | 0.002500 | 0.002711 | 0.002616 |
| io_context_select.test | RUN | 0.671077 | 3.637034 | 3.522328 | 0.002193 | 0.002320 | 0.003428 |
| io_context_strand.test | RUN | 0.602641 | 4.151110 | 3.250545 | 0.002880 | 0.002874 | 0.003178 |
| io_context_strand_select.test | RUN | 0.614306 | 4.489376 | 3.583679 | 0.002323 | 0.002894 | 0.002881 |
| ip_address.test | LINK | 0.243296 | 1.194210 | 1.540102 | — | — | — |
| ip_address_select.test | LINK | 0.238011 | 1.202529 | 1.197438 | — | — | — |
| ip_address_v4.test | LINK | 0.246425 | 1.303411 | 1.035056 | — | — | — |
| ip_address_v4_select.test | LINK | 0.246712 | 1.260119 | 1.040315 | — | — | — |
| ip_address_v6.test | LINK | 0.306413 | 1.450408 | 1.263320 | — | — | — |
| ip_address_v6_select.test | LINK | 0.307006 | 1.109858 | 1.278520 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.210011 | 0.511706 | 0.813453 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.214887 | 0.521586 | 0.810991 | — | — | — |
| ip_basic_resolver.test | LINK | 0.333131 | 0.745381 | 1.214253 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.347921 | 0.762537 | 1.261174 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.117940 | 0.255258 | 0.338057 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.121402 | 0.254288 | 0.339688 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.216728 | 0.505048 | 0.804014 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.213957 | 0.509792 | 0.778593 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.202968 | 0.480707 | 0.822173 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.206364 | 0.487768 | 0.868139 | — | — | — |
| ip_host_name.test | RUN | 0.215089 | 0.643161 | 1.526530 | 0.001580 | 0.001440 | 0.001975 |
| ip_host_name_select.test | RUN | 0.219550 | 0.635742 | 1.463050 | 0.001547 | 0.001510 | 0.002216 |
| ip_icmp.test | RUN | 0.975386 | 7.197782 | 8.617152 | 0.001631 | 0.002167 | 0.002152 |
| ip_icmp_select.test | RUN | 0.966890 | 7.830122 | 8.421002 | 0.001528 | 0.002074 | 0.002007 |
| ip_multicast.test | RUN | 0.584244 | 4.534570 | 5.147300 | 0.001654 | 0.002422 | 0.002116 |
| ip_multicast_select.test | RUN | 0.601140 | 4.465064 | 5.113408 | 0.001764 | 0.001952 | 0.002310 |
| ip_resolver_query_base.test | LINK | 0.140237 | 0.424010 | 0.626979 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.140461 | 0.428506 | 0.643081 | — | — | — |
| ip_tcp.test | RUN | 1.430440 | 12.991177 | 13.317468 | 0.002138 | 0.002980 | 0.003373 |
| ip_tcp_select.test | RUN | 1.410223 | 13.544268 | 12.910592 | 0.002229 | 0.003208 | 0.003184 |
| ip_udp.test | RUN | 1.049557 | 9.181992 | 9.205147 | 0.001634 | 0.002178 | 0.002272 |
| ip_udp_select.test | RUN | 1.027879 | 9.342928 | 8.995449 | 0.001688 | 0.002157 | 0.002441 |
| ip_unicast.test | RUN | 0.664239 | 4.147041 | 4.443794 | 0.002316 | 0.002208 | 0.001924 |
| ip_unicast_select.test | RUN | 0.780967 | 4.237097 | 4.361821 | 0.002134 | 0.002282 | 0.001828 |
| ip_v6_only.test | RUN | 0.881213 | 4.309384 | 4.663537 | 0.002217 | 0.002278 | 0.002102 |
| ip_v6_only_select.test | RUN | 0.904144 | 4.443072 | 4.692438 | 0.002172 | 0.002325 | 0.001859 |
| is_read_buffered.test | RUN | 0.636199 | 1.442966 | 2.748915 | 0.002006 | 0.002138 | 0.001780 |
| is_read_buffered_select.test | RUN | 0.651349 | 1.492075 | 2.739136 | 0.002119 | 0.002074 | 0.001661 |
| is_write_buffered.test | RUN | 0.637833 | 1.425639 | 2.712907 | 0.001995 | 0.001899 | 0.002114 |
| is_write_buffered_select.test | RUN | 0.659104 | 1.411079 | 2.762562 | 0.002018 | 0.001840 | 0.002064 |
| local_basic_endpoint.test | LINK | 0.340551 | 0.767087 | 1.464478 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.329931 | 0.790661 | 1.458627 | — | — | — |
| local_connect_pair.test | LINK | 0.820552 | 4.261277 | 4.452380 | — | — | — |
| local_connect_pair_select.test | LINK | 0.822392 | 4.282481 | 4.440854 | — | — | — |
| local_datagram_protocol.test | LINK | 1.092084 | 5.384469 | 6.048638 | — | — | — |
| local_datagram_protocol_select.test | LINK | 1.103752 | 5.424193 | 5.930497 | — | — | — |
| local_seq_packet_protocol.test | LINK | 1.128288 | 5.411933 | 5.883389 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 1.113031 | 5.521605 | 5.846619 | — | — | — |
| local_stream_protocol.test | LINK | 1.043656 | 5.064433 | 5.632623 | — | — | — |
| local_stream_protocol_select.test | LINK | 1.049373 | 5.134606 | 5.490955 | — | — | — |
| placeholders.test | LINK | 0.207883 | 0.420195 | 0.680218 | — | — | — |
| placeholders_select.test | LINK | 0.209255 | 0.412961 | 0.676423 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.553210 | 1.186989 | 1.860034 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.569459 | 1.269353 | 2.426108 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.553099 | 1.157088 | 1.982486 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.572864 | 1.274214 | 2.437811 | — | — | — |
| posix_descriptor_base.test | LINK | 0.229027 | 0.454093 | 0.665418 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.231223 | 0.468738 | 0.679740 | — | — | — |
| posix_stream_descriptor.test | LINK | 1.056773 | 5.147230 | 5.557275 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 1.077168 | 5.288861 | 5.703951 | — | — | — |
| prepend.test | RUN | 0.825955 | 4.187228 | 4.559703 | 0.002212 | 0.002300 | 0.002306 |
| prepend_select.test | RUN | 0.853755 | 4.266238 | 4.416635 | 0.002219 | 0.002073 | 0.001946 |
| random_access_file.test | LINK | 0.510910 | 1.054617 | 1.529008 | — | — | — |
| random_access_file_select.test | LINK | 0.515346 | 1.132899 | 2.137588 | — | — | — |
| read.test | RUN | 4.019081 | 25.942578 | 24.346111 | 0.003003 | 0.002943 | 0.002728 |
| read_select.test | RUN | 4.033666 | 25.847277 | 24.666928 | 0.002812 | 0.002728 | 0.002755 |
| read_at.test | RUN | 3.913225 | 35.707302 | 33.074761 | 0.003378 | 0.003252 | 0.003618 |
| read_at_select.test | RUN | 3.916082 | 35.450789 | 33.988293 | 0.003394 | 0.003697 | 0.003562 |
| read_until.test | RUN | 1.739865 | 10.418623 | 8.651868 | 0.002358 | 0.002560 | 0.002402 |
| read_until_select.test | RUN | 1.774244 | 10.488563 | 8.822512 | 0.002000 | 0.002530 | 0.002402 |
| readable_pipe.test | LINK | 0.861537 | 4.273577 | 4.193027 | — | — | — |
| readable_pipe_select.test | LINK | 0.908172 | 4.536573 | 4.446714 | — | — | — |
| recycling_allocator.test | RUN | 0.271485 | 0.674240 | 0.959387 | 0.001955 | 0.002158 | 0.002088 |
| recycling_allocator_select.test | RUN | 0.271449 | 0.678799 | 0.961497 | 0.001785 | 0.002208 | 0.002062 |
| redirect_disposition.test | LINK | 1.128369 | 6.056500 | 6.604839 | — | — | — |
| redirect_disposition_select.test | LINK | 1.121877 | 6.066412 | 6.507746 | — | — | — |
| redirect_error.test | LINK | 1.006896 | 4.963018 | 5.677234 | — | — | — |
| redirect_error_select.test | LINK | 1.046430 | 4.961951 | 5.703001 | — | — | — |
| registered_buffer.test | LINK | 0.271414 | 0.562869 | 0.846976 | — | — | — |
| registered_buffer_select.test | LINK | 0.270550 | 0.570018 | 0.834341 | — | — | — |
| signal_set.test | RUN | 0.831265 | 4.165743 | 3.918060 | 0.001830 | 0.002237 | 0.002114 |
| signal_set_select.test | RUN | 0.846757 | 4.387425 | 4.436380 | 0.001853 | 0.002264 | 0.002134 |
| signal_set_base.test | LINK | 0.241112 | 0.471112 | 0.649083 | — | — | — |
| signal_set_base_select.test | LINK | 0.239201 | 0.467607 | 0.646130 | — | — | — |
| socket_base.test | RUN | 1.113479 | 6.369458 | 6.269259 | 0.002288 | 0.002357 | 0.002403 |
| socket_base_select.test | RUN | 1.125205 | 6.169075 | 6.134625 | 0.002100 | 0.002118 | 0.002466 |
| spawn.test | RUN | 1.726811 | 10.025254 | 10.407084 | 0.002380 | 0.002421 | 0.002712 |
| spawn_select.test | RUN | 1.763533 | 10.036254 | 10.164683 | 0.002190 | 0.002486 | 0.002596 |
| static_thread_pool.test | RUN | 0.487223 | 1.014670 | 1.541159 | 0.001802 | 0.002074 | 0.002126 |
| static_thread_pool_select.test | RUN | 0.503804 | 1.102053 | 2.005777 | 0.001764 | 0.002190 | 0.002220 |
| steady_timer.test | LINK | 0.546659 | 1.139576 | 2.122395 | — | — | — |
| steady_timer_select.test | LINK | 0.549201 | 1.179098 | 2.270652 | — | — | — |
| strand.test | RUN | 1.136737 | 5.673346 | 6.338743 | 0.002802 | 0.002806 | 0.003187 |
| strand_select.test | RUN | 1.142887 | 5.516399 | 6.123512 | 0.002907 | 0.002526 | 0.003243 |
| stream_file.test | LINK | 0.499281 | 1.050756 | 1.588617 | — | — | — |
| stream_file_select.test | LINK | 0.523430 | 1.131559 | 2.065325 | — | — | — |
| streambuf.test | RUN | 0.199507 | 0.880993 | 1.176408 | 0.001505 | 0.002053 | 0.001895 |
| streambuf_select.test | RUN | 0.196869 | 0.809018 | 1.060645 | 0.001394 | 0.001560 | 0.002210 |
| system_timer.test | LINK | 0.651058 | 3.558017 | 3.846324 | — | — | — |
| system_timer_select.test | LINK | 0.654906 | 3.413409 | 3.564619 | — | — | — |
| system_context.test | LINK | 0.291897 | 0.644547 | 0.881065 | — | — | — |
| system_context_select.test | LINK | 0.313141 | 0.688400 | 1.122529 | — | — | — |
| system_executor.test | LINK | 0.393001 | 2.001955 | 1.625239 | — | — | — |
| system_executor_select.test | LINK | 0.405623 | 1.969014 | 1.838311 | — | — | — |
| this_coro.test | LINK | 0.118139 | 0.244732 | 0.344853 | — | — | — |
| this_coro_select.test | LINK | 0.120119 | 0.252695 | 0.343175 | — | — | — |
| thread_pool.test | RUN | 0.461213 | 3.401052 | 2.535990 | 0.003186 | 0.003843 | 0.004038 |
| thread_pool_select.test | RUN | 0.475794 | 3.740733 | 3.453091 | 0.003031 | 0.003406 | 0.003861 |
| time_traits.test | LINK | 0.265719 | 0.860516 | 1.317140 | — | — | — |
| time_traits_select.test | LINK | 0.308782 | 0.859187 | 1.249144 | — | — | — |
| ts_buffer.test | LINK | 0.249219 | 0.902649 | 1.290202 | — | — | — |
| ts_buffer_select.test | LINK | 0.257061 | 0.908363 | 1.302275 | — | — | — |
| ts_executor.test | LINK | 0.344693 | 1.233782 | 1.973383 | — | — | — |
| ts_executor_select.test | LINK | 0.367041 | 1.312671 | 2.556382 | — | — | — |
| ts_internet.test | LINK | 0.384963 | 1.375799 | 2.570001 | — | — | — |
| ts_internet_select.test | LINK | 0.393313 | 1.426758 | 2.643428 | — | — | — |
| ts_io_context.test | LINK | 0.315944 | 1.078583 | 1.570889 | — | — | — |
| ts_io_context_select.test | LINK | 0.319659 | 1.093434 | 2.049179 | — | — | — |
| ts_net.test | LINK | 0.455182 | 1.675253 | 3.179616 | — | — | — |
| ts_net_select.test | LINK | 0.480154 | 1.682378 | 3.317459 | — | — | — |
| ts_netfwd.test | LINK | 0.464007 | 1.611577 | 3.287330 | — | — | — |
| ts_netfwd_select.test | LINK | 0.468211 | 1.713115 | 3.260545 | — | — | — |
| ts_socket.test | LINK | 0.384207 | 1.313294 | 2.530335 | — | — | — |
| ts_socket_select.test | LINK | 0.384144 | 1.317964 | 2.543692 | — | — | — |
| ts_timer.test | LINK | 0.330917 | 1.164425 | 2.196661 | — | — | — |
| ts_timer_select.test | LINK | 0.336665 | 1.181857 | 2.179026 | — | — | — |
| use_awaitable.test | LINK | 0.126118 | 0.410896 | 0.581359 | — | — | — |
| use_awaitable_select.test | LINK | 0.187898 | 0.389190 | 0.587684 | — | — | — |
| wait_traits.test | LINK | 0.193513 | 0.385951 | 0.630361 | — | — | — |
| wait_traits_select.test | LINK | 0.198283 | 0.400931 | 0.588666 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.199861 | 0.384707 | 0.588389 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.182604 | 0.394460 | 0.590068 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.193251 | 0.404505 | 0.563612 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.191422 | 0.392462 | 0.609431 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.194634 | 0.389231 | 0.616297 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.197287 | 0.397353 | 0.578163 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.189685 | 0.395397 | 0.612230 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.198012 | 0.401723 | 0.565775 | — | — | — |
| windows_object_handle.test | LINK | 0.520960 | 1.042422 | 1.551950 | — | — | — |
| windows_object_handle_select.test | LINK | 0.541693 | 1.115924 | 2.111766 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.529879 | 1.121067 | 1.735331 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.548432 | 1.194441 | 2.177062 | — | — | — |
| windows_random_access_handle.test | LINK | 0.505004 | 1.058829 | 1.578998 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.527934 | 1.122018 | 2.085572 | — | — | — |
| windows_stream_handle.test | LINK | 0.509847 | 1.074494 | 1.481130 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.531076 | 1.141357 | 2.148851 | — | — | — |
| writable_pipe.test | LINK | 0.871778 | 4.255121 | 4.535131 | — | — | — |
| writable_pipe_select.test | LINK | 0.911979 | 4.416277 | 4.902447 | — | — | — |
| write.test | RUN | 3.931540 | 21.505109 | 23.638517 | 0.003238 | 0.003254 | 0.002733 |
| write_select.test | RUN | 3.953267 | 21.613661 | 24.109075 | 0.003049 | 0.002953 | 0.002974 |
| write_at.test | RUN | 3.805673 | 30.223676 | 31.156564 | 0.003462 | 0.003290 | 0.003190 |
| write_at_select.test | RUN | 3.827952 | 30.003029 | 31.993610 | 0.003256 | 0.002974 | 0.003295 |
| any_executor.test | RUN | 1.325823 | 9.973456 | 9.293982 | 0.002986 | 0.002804 | 0.002867 |
| blocking.test | RUN | 2.885140 | 12.360962 | 20.057550 | 0.009117 | 0.008657 | 0.008438 |
| blocking_adaptation.test | RUN | 1.472415 | 5.417764 | 9.338982 | 0.004962 | 0.005046 | 0.005077 |
| context_as.test | RUN | 0.716098 | 3.847090 | 3.000699 | 0.002338 | 0.002476 | 0.002162 |
| executor.test | RUN | 0.218002 | 0.414010 | 0.624590 | 0.002134 | 0.002186 | 0.002062 |
| inline_exception_handling.test | RUN | 2.944046 | 11.041652 | 19.222685 | 0.005802 | 0.007873 | 0.005754 |
| invocable_archetype.test | RUN | 0.205259 | 0.415929 | 0.592056 | 0.002032 | 0.002203 | 0.002182 |
| mapping.test | RUN | 2.525767 | 12.084000 | 19.854069 | 0.006096 | 0.006060 | 0.005971 |
| outstanding_work.test | RUN | 1.378531 | 5.069449 | 9.051081 | 0.004307 | 0.004778 | 0.004828 |
| prefer_only.test | RUN | 0.461479 | 2.066635 | 2.063124 | 0.002206 | 0.002206 | 0.002169 |
| relationship.test | RUN | 1.269404 | 5.123106 | 7.478293 | 0.003437 | 0.003282 | 0.003227 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.981× | 0.979×, 0.983× | 1.004× |
| clang | 0.993× | 0.986×, 0.999× | 1.015× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52006526969).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 3 | 0.002046s | 0.001924s | 0.002009s | byte equality observed |
| any_completion_executor_select.test | 3 | 0.002017s | 0.001927s | 0.001969s | byte equality observed |
| any_completion_handler.test | 8 | 0.001570s | 0.001523s | 0.001543s | byte equality observed |
| any_completion_handler_select.test | 8 | 0.001551s | 0.001512s | 0.001548s | byte equality observed |
| any_io_executor.test | 3 | 0.002028s | 0.001943s | 0.001954s | byte equality observed |
| any_io_executor_select.test | 4 | 0.001999s | 0.001937s | 0.001981s | byte equality observed |
| append.test | 7 | 0.001476s | 0.001441s | 0.001453s | byte equality observed |
| append_select.test | 7 | 0.001439s | 0.001422s | 0.001437s | byte equality observed |
| as_tuple.test | 4 | 0.001580s | 0.001556s | 0.001588s | byte equality observed |
| as_tuple_select.test | 9 | 0.001473s | 0.001456s | 0.001459s | byte equality observed |
| bind_allocator.test | 1 | 0.001940s | 0.001844s | 0.001920s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001720s | 0.001618s | 0.001682s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.001381s | 0.001361s | 0.001341s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.001255s | 0.001256s | 0.001234s | byte equality observed |
| bind_executor.test | 1 | 0.001912s | 0.001880s | 0.001805s | byte equality observed |
| bind_executor_select.test | 1 | 0.002131s | 0.002107s | 0.002181s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.001236s | 0.001213s | 0.001212s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.001320s | 0.001286s | 0.001297s | byte equality observed |
| buffer.test | 10 | 0.001272s | 0.001270s | 0.001270s | byte equality observed |
| buffer_select.test | 10 | 0.001245s | 0.001280s | 0.001237s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001683s | 0.001643s | 0.001638s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.001600s | 0.001548s | 0.001599s | byte equality observed |
| buffered_stream.test | 10 | 0.001621s | 0.001623s | 0.001685s | byte equality observed |
| buffered_stream_select.test | 10 | 0.001640s | 0.001630s | 0.001595s | byte equality observed |
| buffered_write_stream.test | 8 | 0.001655s | 0.001574s | 0.001638s | byte equality observed |
| buffered_write_stream_select.test | 8 | 0.001608s | 0.001571s | 0.001626s | byte equality observed |
| buffers_iterator.test | 10 | 0.001243s | 0.001186s | 0.001246s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.001136s | 0.001112s | 0.001143s | byte equality observed |
| cancel_after.test | 1 | 0.003652s | 0.003306s | 0.003712s | byte equality observed |
| cancel_after_select.test | 1 | 0.003240s | 0.002908s | 0.003162s | byte equality observed |
| cancel_at.test | 1 | 0.003811s | 0.003655s | 0.003772s | byte equality observed |
| cancel_at_select.test | 1 | 0.003742s | 0.003527s | 0.003667s | byte equality observed |
| co_composed.test | 10 | 0.001155s | 0.001152s | 0.001175s | byte equality observed |
| co_composed_select.test | 10 | 0.001124s | 0.001118s | 0.001158s | byte equality observed |
| compose.test | 1 | 0.001987s | 0.001849s | 0.001932s | byte equality observed |
| compose_select.test | 1 | 0.001627s | 0.001545s | 0.001694s | byte equality observed |
| composed.test | 1 | 0.002253s | 0.002148s | 0.002232s | byte equality observed |
| composed_select.test | 1 | 0.001765s | 0.001636s | 0.001772s | byte equality observed |
| config.test | 7 | 0.001244s | 0.001243s | 0.001239s | byte equality observed |
| config_select.test | 10 | 0.001309s | 0.001286s | 0.001283s | byte equality observed |
| connect_pipe.test | 10 | 0.001376s | 0.001298s | 0.001378s | byte equality observed |
| connect_pipe_select.test | 10 | 0.001391s | 0.001311s | 0.001332s | byte equality observed |
| consign.test | 10 | 0.001344s | 0.001379s | 0.001314s | byte equality observed |
| consign_select.test | 10 | 0.001204s | 0.001206s | 0.001190s | byte equality observed |
| deadline_timer.test | 1 | 0.002657s | 0.002678s | 0.002629s | byte equality observed |
| deadline_timer_select.test | 1 | 0.002495s | 0.002364s | 0.002470s | byte equality observed |
| deferred.test | 10 | 0.001155s | 0.001147s | 0.001149s | byte equality observed |
| deferred_select.test | 10 | 0.001102s | 0.001114s | 0.001111s | byte equality observed |
| disposition.test | 10 | 0.001156s | 0.001173s | 0.001155s | byte equality observed |
| disposition_select.test | 10 | 0.001168s | 0.001171s | 0.001146s | byte equality observed |
| error.test | 10 | 0.001146s | 0.001148s | 0.001127s | byte equality observed |
| error_select.test | 10 | 0.001154s | 0.001147s | 0.001150s | byte equality observed |
| inline_executor.test | 10 | 0.001163s | 0.001154s | 0.001158s | byte equality observed |
| inline_executor_select.test | 10 | 0.001164s | 0.001157s | 0.001158s | byte equality observed |
| inline_or_executor.test | 10 | 0.001159s | 0.001177s | 0.001164s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.001175s | 0.001166s | 0.001161s | byte equality observed |
| io_context.test | 1 | 0.002122s | 0.002129s | 0.002194s | byte equality observed |
| io_context_select.test | 1 | 0.002572s | 0.002397s | 0.002544s | byte equality observed |
| io_context_strand.test | 1 | 0.002456s | 0.002468s | 0.002560s | byte equality observed |
| io_context_strand_select.test | 1 | 0.002233s | 0.002238s | 0.002218s | byte equality observed |
| ip_host_name.test | 10 | 0.001166s | 0.001160s | 0.001156s | byte equality observed |
| ip_host_name_select.test | 10 | 0.001123s | 0.001129s | 0.001107s | byte equality observed |
| ip_icmp.test | 10 | 0.001166s | 0.001169s | 0.001131s | byte equality observed |
| ip_icmp_select.test | 10 | 0.001167s | 0.001170s | 0.001120s | byte equality observed |
| ip_multicast.test | 10 | 0.001253s | 0.001243s | 0.001240s | byte equality observed |
| ip_multicast_select.test | 10 | 0.001229s | 0.001226s | 0.001219s | byte equality observed |
| ip_tcp.test | 10 | 0.001757s | 0.001744s | 0.001763s | byte equality observed |
| ip_tcp_select.test | 10 | 0.001659s | 0.001669s | 0.001675s | byte equality observed |
| ip_udp.test | 10 | 0.001265s | 0.001267s | 0.001263s | byte equality observed |
| ip_udp_select.test | 10 | 0.001254s | 0.001263s | 0.001246s | byte equality observed |
| ip_unicast.test | 10 | 0.001208s | 0.001334s | 0.001207s | byte equality observed |
| ip_unicast_select.test | 10 | 0.001180s | 0.001362s | 0.001170s | byte equality observed |
| ip_v6_only.test | 10 | 0.001304s | 0.001362s | 0.001200s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.001341s | 0.001346s | 0.001188s | byte equality observed |
| is_read_buffered.test | 10 | 0.001294s | 0.001244s | 0.001123s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.001271s | 0.001264s | 0.001127s | byte equality observed |
| is_write_buffered.test | 10 | 0.001284s | 0.001266s | 0.001198s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.001259s | 0.001229s | 0.001370s | byte equality observed |
| prepend.test | 10 | 0.001325s | 0.001306s | 0.001312s | byte equality observed |
| prepend_select.test | 10 | 0.001295s | 0.001253s | 0.001289s | byte equality observed |
| read.test | 10 | 0.001789s | 0.001769s | 0.001732s | byte equality observed |
| read_at.test | 9 | 0.002124s | 0.002248s | 0.002092s | byte equality observed |
| read_at_select.test | 9 | 0.002123s | 0.002249s | 0.002139s | byte equality observed |
| read_select.test | 10 | 0.001773s | 0.001693s | 0.001743s | byte equality observed |
| read_until.test | 10 | 0.001521s | 0.001437s | 0.001449s | byte equality observed |
| read_until_select.test | 10 | 0.001473s | 0.001436s | 0.001397s | byte equality observed |
| recycling_allocator.test | 10 | 0.001236s | 0.001224s | 0.001323s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.001259s | 0.001276s | 0.001221s | byte equality observed |
| signal_set.test | 10 | 0.001292s | 0.001241s | 0.001282s | byte equality observed |
| signal_set_select.test | 10 | 0.001281s | 0.001267s | 0.001278s | byte equality observed |
| socket_base.test | 10 | 0.001397s | 0.001392s | 0.001345s | byte equality observed |
| socket_base_select.test | 10 | 0.001392s | 0.001367s | 0.001310s | byte equality observed |
| spawn.test | 10 | 0.001514s | 0.001531s | 0.001484s | byte equality observed |
| spawn_select.test | 10 | 0.001465s | 0.001481s | 0.001484s | byte equality observed |
| static_thread_pool.test | 10 | 0.001248s | 0.001239s | 0.001227s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.001223s | 0.001139s | 0.001170s | byte equality observed |
| strand.test | 1 | 0.002317s | 0.002296s | 0.002406s | byte equality observed |
| strand_select.test | 1 | 0.001935s | 0.001835s | 0.001837s | byte equality observed |
| streambuf.test | 10 | 0.001253s | 0.001204s | 0.001266s | byte equality observed |
| streambuf_select.test | 10 | 0.001237s | 0.001274s | 0.001243s | byte equality observed |
| thread_pool.test | 8 | 0.002924s | 0.002912s | 0.003038s | byte equality observed |
| thread_pool_select.test | 8 | 0.002881s | 0.002871s | 0.003028s | byte equality observed |
| write.test | 10 | 0.001900s | 0.001807s | 0.001848s | byte equality observed |
| write_at.test | 10 | 0.001986s | 0.001992s | 0.001887s | byte equality observed |
| write_at_select.test | 10 | 0.002017s | 0.001992s | 0.001937s | byte equality observed |
| write_select.test | 10 | 0.001868s | 0.001781s | 0.001772s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52006526969).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
