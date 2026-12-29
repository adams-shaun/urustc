# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.795266 | 4.701700 | 3.930380 | 0.002421 | 0.002304 | 0.002245 |
| any_completion_executor_select.test | RUN | 0.796587 | 4.712885 | 4.086364 | 0.002198 | 0.002701 | 0.002153 |
| any_completion_handler.test | RUN | 0.806615 | 4.297695 | 3.603318 | 0.001596 | 0.001922 | 0.001785 |
| any_completion_handler_select.test | RUN | 0.842590 | 4.359990 | 3.769234 | 0.001818 | 0.001922 | 0.001427 |
| any_io_executor.test | RUN | 0.821287 | 4.998522 | 4.344780 | 0.002458 | 0.002510 | 0.002182 |
| any_io_executor_select.test | RUN | 0.831431 | 4.978234 | 4.464072 | 0.002033 | 0.002585 | 0.001988 |
| append.test | RUN | 0.678104 | 4.060675 | 3.175222 | 0.001611 | 0.001803 | 0.001670 |
| append_select.test | RUN | 0.698395 | 4.119367 | 3.157798 | 0.001572 | 0.001818 | 0.001419 |
| as_tuple.test | RUN | 0.907374 | 4.863685 | 4.463643 | 0.001748 | 0.001880 | 0.001602 |
| as_tuple_select.test | RUN | 0.910575 | 4.803831 | 4.411679 | 0.001566 | 0.001863 | 0.001496 |
| associated_allocator.test | LINK | 0.181068 | 0.412838 | 0.482276 | — | — | — |
| associated_allocator_select.test | LINK | 0.177058 | 0.391482 | 0.475499 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.193268 | 0.433697 | 0.527889 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.191096 | 0.442877 | 0.519440 | — | — | — |
| associated_executor.test | LINK | 0.294681 | 0.764484 | 0.887907 | — | — | — |
| associated_executor_select.test | LINK | 0.294410 | 0.756190 | 0.868026 | — | — | — |
| associated_immediate_executor.test | LINK | 0.268836 | 0.709708 | 0.779268 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.269019 | 0.720670 | 0.769672 | — | — | — |
| associator.test | LINK | 0.146964 | 0.323326 | 0.414222 | — | — | — |
| associator_select.test | LINK | 0.146640 | 0.331422 | 0.405300 | — | — | — |
| awaitable.test | LINK | 0.146174 | 0.336817 | 0.390287 | — | — | — |
| awaitable_select.test | LINK | 0.146801 | 0.332190 | 0.415144 | — | — | — |
| basic_datagram_socket.test | LINK | 0.444191 | 1.057330 | 1.519858 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.454405 | 1.074301 | 1.522652 | — | — | — |
| basic_deadline_timer.test | LINK | 0.534244 | 1.255154 | 1.708933 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.540215 | 1.283576 | 1.760267 | — | — | — |
| basic_file.test | LINK | 0.147522 | 0.341327 | 0.387661 | — | — | — |
| basic_file_select.test | LINK | 0.146532 | 0.347081 | 0.398907 | — | — | — |
| basic_random_access_file.test | LINK | 0.150695 | 0.328307 | 0.391471 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.150333 | 0.326659 | 0.389425 | — | — | — |
| basic_raw_socket.test | LINK | 0.449058 | 1.065346 | 1.539360 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.459018 | 1.101759 | 1.547733 | — | — | — |
| basic_readable_pipe.test | LINK | 0.430418 | 1.035132 | 1.276956 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.445078 | 1.106081 | 1.566438 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.467276 | 1.068312 | 1.484040 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.475394 | 1.089171 | 1.523188 | — | — | — |
| basic_signal_set.test | LINK | 0.424567 | 0.981579 | 1.158963 | — | — | — |
| basic_signal_set_select.test | LINK | 0.440241 | 1.047176 | 1.463683 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.453608 | 1.077915 | 1.478379 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.455604 | 1.100728 | 1.508448 | — | — | — |
| basic_stream_file.test | LINK | 0.144095 | 0.334436 | 0.401374 | — | — | — |
| basic_stream_file_select.test | LINK | 0.143097 | 0.341687 | 0.395337 | — | — | — |
| basic_stream_socket.test | LINK | 0.451347 | 1.086875 | 1.481461 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.475280 | 1.089682 | 1.501315 | — | — | — |
| basic_streambuf.test | LINK | 0.228657 | 0.494184 | 0.573460 | — | — | — |
| basic_streambuf_select.test | LINK | 0.226715 | 0.482886 | 0.580613 | — | — | — |
| basic_waitable_timer.test | LINK | 0.434444 | 1.019322 | 1.379384 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.430420 | 1.037880 | 1.428009 | — | — | — |
| basic_writable_pipe.test | LINK | 0.434283 | 1.039693 | 1.274746 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.458696 | 1.088973 | 1.549004 | — | — | — |
| bind_allocator.test | RUN | 0.755769 | 4.108593 | 3.524180 | 0.002119 | 0.002096 | 0.001906 |
| bind_allocator_select.test | RUN | 0.771123 | 4.178327 | 3.451603 | 0.001966 | 0.001729 | 0.001852 |
| bind_cancellation_slot.test | RUN | 0.772153 | 4.199202 | 3.548759 | 0.001334 | 0.001333 | 0.001269 |
| bind_cancellation_slot_select.test | RUN | 0.796802 | 4.148755 | 3.344597 | 0.001274 | 0.001448 | 0.001222 |
| bind_executor.test | RUN | 0.484029 | 2.757028 | 2.189044 | 0.001939 | 0.002259 | 0.001817 |
| bind_executor_select.test | RUN | 0.507344 | 2.820385 | 2.114736 | 0.001717 | 0.002352 | 0.001708 |
| bind_immediate_executor.test | RUN | 0.371642 | 2.353441 | 1.381922 | 0.001412 | 0.001286 | 0.001171 |
| bind_immediate_executor_select.test | RUN | 0.388366 | 2.282492 | 1.479800 | 0.001174 | 0.001190 | 0.001208 |
| buffer.test | RUN | 0.244034 | 0.906895 | 0.806689 | 0.001160 | 0.001181 | 0.001133 |
| buffer_select.test | RUN | 0.247083 | 0.921044 | 0.818847 | 0.001181 | 0.001186 | 0.001142 |
| buffer_registration.test | LINK | 0.166967 | 0.445002 | 0.468798 | — | — | — |
| buffer_registration_select.test | LINK | 0.169366 | 0.449209 | 0.478177 | — | — | — |
| buffered_read_stream.test | RUN | 0.860425 | 6.406323 | 5.292584 | 0.001511 | 0.002154 | 0.002053 |
| buffered_read_stream_select.test | RUN | 0.885493 | 6.695955 | 5.268168 | 0.001602 | 0.002198 | 0.001926 |
| buffered_stream.test | RUN | 1.568126 | 9.914568 | 8.773957 | 0.002295 | 0.002112 | 0.001960 |
| buffered_stream_select.test | RUN | 1.649272 | 9.856329 | 8.577813 | 0.001954 | 0.002202 | 0.002150 |
| buffered_write_stream.test | RUN | 1.535559 | 8.498344 | 7.507635 | 0.001970 | 0.002193 | 0.002014 |
| buffered_write_stream_select.test | RUN | 1.568640 | 8.661973 | 7.236741 | 0.001986 | 0.002334 | 0.002042 |
| buffers_iterator.test | RUN | 0.372017 | 0.776035 | 1.200053 | 0.001651 | 0.001679 | 0.001623 |
| buffers_iterator_select.test | RUN | 0.379356 | 0.769524 | 1.191165 | 0.001677 | 0.001564 | 0.001444 |
| cancel_after.test | RUN | 1.192573 | 6.701629 | 5.645770 | 0.003702 | 0.003925 | 0.003784 |
| cancel_after_select.test | RUN | 1.205605 | 6.617205 | 5.544073 | 0.003445 | 0.003633 | 0.003530 |
| cancel_at.test | RUN | 1.183874 | 5.725696 | 5.204909 | 0.003266 | 0.003448 | 0.002924 |
| cancel_at_select.test | RUN | 1.137625 | 5.561283 | 5.218482 | 0.003226 | 0.003280 | 0.002680 |
| cancellation_signal.test | LINK | 0.129493 | 0.267628 | 0.313098 | — | — | — |
| cancellation_signal_select.test | LINK | 0.149335 | 0.269586 | 0.302366 | — | — | — |
| cancellation_state.test | LINK | 0.180917 | 0.267837 | 0.309653 | — | — | — |
| cancellation_state_select.test | LINK | 0.194872 | 0.260935 | 0.302277 | — | — | — |
| cancellation_type.test | LINK | 0.144415 | 0.211267 | 0.384234 | — | — | — |
| cancellation_type_select.test | LINK | 0.147276 | 0.208121 | 0.396188 | — | — | — |
| co_composed.test | RUN | 0.144600 | 0.216714 | 0.387204 | 0.001518 | 0.001170 | 0.001413 |
| co_composed_select.test | RUN | 0.146118 | 0.214064 | 0.392454 | 0.001506 | 0.001210 | 0.001359 |
| co_spawn.test | LINK | 0.141898 | 0.210960 | 0.405646 | — | — | — |
| co_spawn_select.test | LINK | 0.144942 | 0.210660 | 0.403720 | — | — | — |
| completion_condition.test | LINK | 0.188562 | 0.329076 | 0.531644 | — | — | — |
| completion_condition_select.test | LINK | 0.193191 | 0.369866 | 0.528859 | — | — | — |
| compose.test | RUN | 0.969346 | 5.117303 | 4.425560 | 0.002128 | 0.002142 | 0.001986 |
| compose_select.test | RUN | 0.966261 | 5.066687 | 4.421364 | 0.001998 | 0.001726 | 0.001869 |
| composed.test | RUN | 0.951675 | 5.087476 | 4.378511 | 0.001753 | 0.001822 | 0.001460 |
| composed_select.test | RUN | 0.888453 | 5.018880 | 4.349399 | 0.001673 | 0.001735 | 0.001680 |
| config.test | RUN | 0.453729 | 3.296609 | 2.081095 | 0.001702 | 0.001756 | 0.001567 |
| config_select.test | RUN | 0.516714 | 3.493101 | 2.338694 | 0.001642 | 0.001676 | 0.001578 |
| connect.test | LINK | 1.699258 | 10.696423 | 9.292683 | — | — | — |
| connect_select.test | LINK | 1.693737 | 10.791337 | 9.419074 | — | — | — |
| connect_pipe.test | RUN | 0.804129 | 4.119430 | 3.490020 | 0.001892 | 0.001894 | 0.001779 |
| connect_pipe_select.test | RUN | 0.818060 | 4.279382 | 3.668020 | 0.001656 | 0.001641 | 0.001746 |
| consign.test | RUN | 0.689285 | 4.032985 | 3.146284 | 0.001698 | 0.001833 | 0.001658 |
| consign_select.test | RUN | 0.695862 | 4.108386 | 3.103334 | 0.001594 | 0.001663 | 0.001619 |
| coroutine.test | LINK | 0.160276 | 0.405435 | 0.437336 | — | — | — |
| coroutine_select.test | LINK | 0.153044 | 0.409033 | 0.437086 | — | — | — |
| deadline_timer.test | RUN | 1.026077 | 5.262067 | 4.528097 | 0.003225 | 0.003517 | 0.003483 |
| deadline_timer_select.test | RUN | 1.023025 | 5.221262 | 4.472902 | 0.002865 | 0.003017 | 0.003205 |
| deferred.test | RUN | 0.171094 | 0.371139 | 0.434131 | 0.001532 | 0.001731 | 0.001509 |
| deferred_select.test | RUN | 0.171874 | 0.361672 | 0.437646 | 0.001665 | 0.001846 | 0.001522 |
| detached.test | LINK | 0.182339 | 0.402345 | 0.478769 | — | — | — |
| detached_select.test | LINK | 0.185956 | 0.407972 | 0.474419 | — | — | — |
| disposition.test | RUN | 0.235616 | 0.969455 | 0.895709 | 0.001235 | 0.001798 | 0.001630 |
| disposition_select.test | RUN | 0.206792 | 0.966603 | 0.885630 | 0.001182 | 0.001690 | 0.001506 |
| error.test | RUN | 0.153613 | 0.941063 | 0.787189 | 0.001186 | 0.001666 | 0.001619 |
| error_select.test | RUN | 0.155753 | 0.933414 | 0.781281 | 0.001326 | 0.001754 | 0.001537 |
| file_base.test | LINK | 0.190022 | 0.793938 | 0.810043 | — | — | — |
| file_base_select.test | LINK | 0.184315 | 0.759884 | 0.781807 | — | — | — |
| fwd_first.test | LINK | 0.429600 | 1.185556 | 1.486159 | — | — | — |
| fwd_last.test | LINK | 0.424745 | 1.023209 | 1.516669 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.159551 | 0.425180 | 0.534421 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.160537 | 0.424236 | 0.543035 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.743466 | 4.002053 | 3.153220 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.731121 | 4.049180 | 3.178240 | — | — | — |
| generic_raw_protocol.test | LINK | 0.732226 | 3.964399 | 3.171939 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.718429 | 4.037608 | 3.186629 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.612858 | 3.341859 | 2.671160 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.615470 | 3.351094 | 2.706956 | — | — | — |
| generic_stream_protocol.test | LINK | 0.675249 | 3.607315 | 2.864340 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.669024 | 3.650596 | 2.907578 | — | — | — |
| high_resolution_timer.test | LINK | 0.277440 | 0.646972 | 0.827820 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.279807 | 0.640954 | 0.863134 | — | — | — |
| immediate.test | LINK | 0.186619 | 0.485606 | 0.521442 | — | — | — |
| immediate_select.test | LINK | 0.184150 | 0.492202 | 0.525011 | — | — | — |
| inline_executor.test | RUN | 0.238789 | 0.775488 | 0.782731 | 0.001236 | 0.001251 | 0.001170 |
| inline_executor_select.test | RUN | 0.233659 | 0.746867 | 0.792851 | 0.001164 | 0.001261 | 0.001177 |
| inline_or_executor.test | RUN | 0.400358 | 2.322841 | 1.563513 | 0.001195 | 0.001274 | 0.001175 |
| inline_or_executor_select.test | RUN | 0.408799 | 2.341565 | 1.734464 | 0.001171 | 0.001260 | 0.001182 |
| io_context.test | RUN | 0.598243 | 3.560838 | 2.708433 | 0.002146 | 0.002184 | 0.002153 |
| io_context_select.test | RUN | 0.615120 | 3.451637 | 2.744562 | 0.001905 | 0.002128 | 0.001990 |
| io_context_strand.test | RUN | 0.540280 | 4.028061 | 2.367458 | 0.002208 | 0.002760 | 0.002232 |
| io_context_strand_select.test | RUN | 0.558756 | 4.103511 | 2.371796 | 0.001877 | 0.002064 | 0.001973 |
| ip_address.test | LINK | 0.196186 | 1.064101 | 0.670592 | — | — | — |
| ip_address_select.test | LINK | 0.192443 | 1.072630 | 0.667774 | — | — | — |
| ip_address_v4.test | LINK | 0.202186 | 1.145654 | 0.731889 | — | — | — |
| ip_address_v4_select.test | LINK | 0.197524 | 1.139920 | 0.733393 | — | — | — |
| ip_address_v6.test | LINK | 0.245814 | 1.313610 | 0.890396 | — | — | — |
| ip_address_v6_select.test | LINK | 0.242638 | 1.295318 | 0.896274 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.166286 | 0.445908 | 0.596447 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.162843 | 0.453743 | 0.579858 | — | — | — |
| ip_basic_resolver.test | LINK | 0.281076 | 0.629252 | 0.836652 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.291267 | 0.658437 | 0.877118 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.092886 | 0.210171 | 0.247015 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.093131 | 0.205965 | 0.243178 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.165192 | 0.439210 | 0.565900 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.164161 | 0.431620 | 0.581357 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.155707 | 0.416432 | 0.574764 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.154387 | 0.410210 | 0.614164 | — | — | — |
| ip_host_name.test | RUN | 0.176541 | 0.586078 | 0.947483 | 0.001336 | 0.001437 | 0.001459 |
| ip_host_name_select.test | RUN | 0.175732 | 0.576648 | 0.911056 | 0.001207 | 0.001139 | 0.001573 |
| ip_icmp.test | RUN | 0.893425 | 6.783116 | 6.634675 | 0.001269 | 0.001668 | 0.001524 |
| ip_icmp_select.test | RUN | 0.901717 | 6.812623 | 6.456859 | 0.001164 | 0.001672 | 0.001662 |
| ip_multicast.test | RUN | 0.503572 | 4.323249 | 3.721138 | 0.001357 | 0.001824 | 0.001704 |
| ip_multicast_select.test | RUN | 0.521573 | 4.253843 | 3.701950 | 0.001279 | 0.001893 | 0.001663 |
| ip_resolver_query_base.test | LINK | 0.105260 | 0.382173 | 0.420379 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.107580 | 0.377771 | 0.413782 | — | — | — |
| ip_tcp.test | RUN | 1.362840 | 12.670858 | 10.296476 | 0.001657 | 0.002338 | 0.002216 |
| ip_tcp_select.test | RUN | 1.371611 | 13.162155 | 10.007602 | 0.001577 | 0.002678 | 0.002115 |
| ip_udp.test | RUN | 1.004989 | 9.025952 | 7.009796 | 0.001350 | 0.001956 | 0.001680 |
| ip_udp_select.test | RUN | 0.966289 | 9.249491 | 6.847115 | 0.001360 | 0.002055 | 0.001869 |
| ip_unicast.test | RUN | 0.474243 | 3.905330 | 3.261421 | 0.001327 | 0.001864 | 0.001432 |
| ip_unicast_select.test | RUN | 0.473668 | 4.018041 | 3.211484 | 0.001280 | 0.001834 | 0.001408 |
| ip_v6_only.test | RUN | 0.471035 | 4.086241 | 3.350016 | 0.001241 | 0.001880 | 0.001520 |
| ip_v6_only_select.test | RUN | 0.491112 | 4.128813 | 3.309729 | 0.001329 | 0.001814 | 0.001353 |
| is_read_buffered.test | RUN | 0.331224 | 1.207858 | 1.688806 | 0.001276 | 0.001696 | 0.001439 |
| is_read_buffered_select.test | RUN | 0.333079 | 1.236951 | 1.725695 | 0.001327 | 0.001640 | 0.001314 |
| is_write_buffered.test | RUN | 0.323910 | 1.205106 | 1.702193 | 0.001438 | 0.001690 | 0.001566 |
| is_write_buffered_select.test | RUN | 0.324872 | 1.226229 | 1.709410 | 0.001501 | 0.001732 | 0.001372 |
| local_basic_endpoint.test | LINK | 0.245851 | 0.665746 | 0.891744 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.246822 | 0.670180 | 0.895279 | — | — | — |
| local_connect_pair.test | LINK | 0.681862 | 3.948508 | 3.150680 | — | — | — |
| local_connect_pair_select.test | LINK | 0.699458 | 3.944999 | 3.114261 | — | — | — |
| local_datagram_protocol.test | LINK | 0.944122 | 5.152051 | 4.361259 | — | — | — |
| local_datagram_protocol_select.test | LINK | 0.960429 | 5.248891 | 4.265476 | — | — | — |
| local_seq_packet_protocol.test | LINK | 0.955661 | 5.115349 | 4.339802 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 0.964473 | 5.137029 | 4.314519 | — | — | — |
| local_stream_protocol.test | LINK | 0.888848 | 4.856046 | 4.089968 | — | — | — |
| local_stream_protocol_select.test | LINK | 0.909878 | 4.878203 | 4.030750 | — | — | — |
| placeholders.test | LINK | 0.161493 | 0.367691 | 0.431615 | — | — | — |
| placeholders_select.test | LINK | 0.160553 | 0.368488 | 0.429865 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.441123 | 1.010245 | 1.306258 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.461646 | 1.060711 | 1.573632 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.450246 | 1.014271 | 1.310799 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.480261 | 1.080405 | 1.593639 | — | — | — |
| posix_descriptor_base.test | LINK | 0.182553 | 0.367430 | 0.425752 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.177122 | 0.370664 | 0.424883 | — | — | — |
| posix_stream_descriptor.test | LINK | 0.930475 | 4.917170 | 4.150384 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 0.963072 | 5.011799 | 4.231490 | — | — | — |
| prepend.test | RUN | 0.700532 | 3.992695 | 3.230216 | 0.001710 | 0.001790 | 0.001596 |
| prepend_select.test | RUN | 0.717781 | 4.112649 | 3.224310 | 0.001508 | 0.001781 | 0.001669 |
| random_access_file.test | LINK | 0.410951 | 0.915652 | 1.019263 | — | — | — |
| random_access_file_select.test | LINK | 0.423486 | 0.959329 | 1.317664 | — | — | — |
| read.test | RUN | 3.432365 | 24.312346 | 18.722464 | 0.002410 | 0.002394 | 0.002115 |
| read_select.test | RUN | 3.433712 | 24.260051 | 18.680737 | 0.002417 | 0.002418 | 0.002158 |
| read_at.test | RUN | 3.320875 | 32.419754 | 24.835866 | 0.003385 | 0.002739 | 0.002782 |
| read_at_select.test | RUN | 3.315480 | 32.000924 | 25.218155 | 0.002852 | 0.003088 | 0.002743 |
| read_until.test | RUN | 1.511771 | 9.574642 | 6.961852 | 0.001776 | 0.002038 | 0.001846 |
| read_until_select.test | RUN | 1.526897 | 9.677751 | 7.161073 | 0.001872 | 0.002161 | 0.001826 |
| readable_pipe.test | LINK | 0.724563 | 4.009432 | 3.235587 | — | — | — |
| readable_pipe_select.test | LINK | 0.751769 | 4.157376 | 3.436713 | — | — | — |
| recycling_allocator.test | RUN | 0.222309 | 0.580738 | 0.647894 | 0.001566 | 0.001658 | 0.001552 |
| recycling_allocator_select.test | RUN | 0.222569 | 0.571141 | 0.638958 | 0.001674 | 0.001674 | 0.001625 |
| redirect_disposition.test | LINK | 0.949010 | 5.615346 | 4.945252 | — | — | — |
| redirect_disposition_select.test | LINK | 0.950691 | 5.538057 | 4.930847 | — | — | — |
| redirect_error.test | LINK | 0.852803 | 4.584570 | 4.270692 | — | — | — |
| redirect_error_select.test | LINK | 0.871713 | 4.612141 | 4.266761 | — | — | — |
| registered_buffer.test | LINK | 0.212374 | 0.463403 | 0.576093 | — | — | — |
| registered_buffer_select.test | LINK | 0.208579 | 0.470522 | 0.572005 | — | — | — |
| signal_set.test | RUN | 0.698520 | 3.924420 | 2.979018 | 0.001594 | 0.001784 | 0.001663 |
| signal_set_select.test | RUN | 0.728524 | 4.083122 | 3.277919 | 0.001528 | 0.001648 | 0.001661 |
| signal_set_base.test | LINK | 0.167181 | 0.377424 | 0.413434 | — | — | — |
| signal_set_base_select.test | LINK | 0.166888 | 0.379144 | 0.411682 | — | — | — |
| socket_base.test | RUN | 0.910950 | 5.788622 | 4.566686 | 0.001736 | 0.001789 | 0.001761 |
| socket_base_select.test | RUN | 0.928738 | 5.583329 | 4.546582 | 0.001592 | 0.001812 | 0.001778 |
| spawn.test | RUN | 1.511464 | 9.504564 | 7.734693 | 0.002029 | 0.001971 | 0.001934 |
| spawn_select.test | RUN | 1.527289 | 9.418028 | 7.730111 | 0.001959 | 0.002221 | 0.001882 |
| static_thread_pool.test | RUN | 0.379342 | 0.896369 | 1.030017 | 0.001664 | 0.001633 | 0.001600 |
| static_thread_pool_select.test | RUN | 0.399970 | 0.966817 | 1.313654 | 0.001588 | 0.001650 | 0.001609 |
| steady_timer.test | LINK | 0.428326 | 1.002489 | 1.408482 | — | — | — |
| steady_timer_select.test | LINK | 0.429602 | 1.035648 | 1.439999 | — | — | — |
| strand.test | RUN | 0.944971 | 5.359824 | 4.712996 | 0.002494 | 0.002634 | 0.002464 |
| strand_select.test | RUN | 0.978223 | 5.345581 | 4.681494 | 0.002360 | 0.002671 | 0.002017 |
| stream_file.test | LINK | 0.402225 | 0.914696 | 1.028963 | — | — | — |
| stream_file_select.test | LINK | 0.414203 | 0.921078 | 1.332353 | — | — | — |
| streambuf.test | RUN | 0.225373 | 0.500973 | 0.741726 | 0.001155 | 0.001292 | 0.001636 |
| streambuf_select.test | RUN | 0.178984 | 0.498308 | 0.697930 | 0.001171 | 0.001204 | 0.001706 |
| system_timer.test | LINK | 0.585435 | 3.349593 | 2.768927 | — | — | — |
| system_timer_select.test | LINK | 0.583678 | 3.244400 | 2.672792 | — | — | — |
| system_context.test | LINK | 0.252348 | 0.560867 | 0.612794 | — | — | — |
| system_context_select.test | LINK | 0.257639 | 0.600821 | 0.780886 | — | — | — |
| system_executor.test | LINK | 0.336623 | 1.914835 | 1.252354 | — | — | — |
| system_executor_select.test | LINK | 0.352545 | 1.843738 | 1.404110 | — | — | — |
| this_coro.test | LINK | 0.096245 | 0.211277 | 0.249336 | — | — | — |
| this_coro_select.test | LINK | 0.096363 | 0.210298 | 0.240261 | — | — | — |
| thread_pool.test | RUN | 0.414394 | 3.326602 | 1.637034 | 0.002364 | 0.003248 | 0.002455 |
| thread_pool_select.test | RUN | 0.434904 | 3.437595 | 1.780149 | 0.002385 | 0.002718 | 0.002387 |
| time_traits.test | LINK | 0.207567 | 0.703583 | 0.543270 | — | — | — |
| time_traits_select.test | LINK | 0.208915 | 0.699080 | 0.799594 | — | — | — |
| ts_buffer.test | LINK | 0.197136 | 0.792573 | 0.873478 | — | — | — |
| ts_buffer_select.test | LINK | 0.199346 | 0.786570 | 0.758067 | — | — | — |
| ts_executor.test | LINK | 0.286374 | 1.084047 | 1.376526 | — | — | — |
| ts_executor_select.test | LINK | 0.301982 | 1.137881 | 1.649942 | — | — | — |
| ts_internet.test | LINK | 0.317493 | 1.189613 | 1.694504 | — | — | — |
| ts_internet_select.test | LINK | 0.327984 | 1.197549 | 1.745710 | — | — | — |
| ts_io_context.test | LINK | 0.253292 | 0.914735 | 1.064717 | — | — | — |
| ts_io_context_select.test | LINK | 0.261088 | 0.964543 | 1.305728 | — | — | — |
| ts_net.test | LINK | 0.383959 | 1.415003 | 2.098799 | — | — | — |
| ts_net_select.test | LINK | 0.384202 | 1.475213 | 2.110832 | — | — | — |
| ts_netfwd.test | LINK | 0.388597 | 1.407409 | 2.072583 | — | — | — |
| ts_netfwd_select.test | LINK | 0.381105 | 1.430215 | 2.142400 | — | — | — |
| ts_socket.test | LINK | 0.304429 | 1.119288 | 1.594424 | — | — | — |
| ts_socket_select.test | LINK | 0.314079 | 1.154910 | 1.599590 | — | — | — |
| ts_timer.test | LINK | 0.284366 | 0.995991 | 1.387010 | — | — | — |
| ts_timer_select.test | LINK | 0.291159 | 1.014895 | 1.411685 | — | — | — |
| use_awaitable.test | LINK | 0.096442 | 0.328013 | 0.401593 | — | — | — |
| use_awaitable_select.test | LINK | 0.092054 | 0.330657 | 0.401025 | — | — | — |
| wait_traits.test | LINK | 0.091218 | 0.334550 | 0.400968 | — | — | — |
| wait_traits_select.test | LINK | 0.091265 | 0.329372 | 0.397799 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.091142 | 0.333837 | 0.399211 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.090751 | 0.343235 | 0.399697 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.094260 | 0.348122 | 0.400288 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.094415 | 0.331682 | 0.398960 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.100420 | 0.338971 | 0.402574 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.093692 | 0.336645 | 0.398405 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.140143 | 0.331916 | 0.398295 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.148148 | 0.325305 | 0.398977 | — | — | — |
| windows_object_handle.test | LINK | 0.402549 | 0.913373 | 1.062594 | — | — | — |
| windows_object_handle_select.test | LINK | 0.413956 | 0.963832 | 1.326862 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.425992 | 0.961895 | 1.150668 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.428742 | 1.036539 | 1.422959 | — | — | — |
| windows_random_access_handle.test | LINK | 0.407309 | 0.914848 | 1.031118 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.428326 | 0.986419 | 1.308576 | — | — | — |
| windows_stream_handle.test | LINK | 0.415828 | 0.913160 | 1.034953 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.420396 | 0.981706 | 1.307348 | — | — | — |
| writable_pipe.test | LINK | 0.746097 | 4.025185 | 3.296080 | — | — | — |
| writable_pipe_select.test | LINK | 0.755120 | 4.189566 | 3.479715 | — | — | — |
| write.test | RUN | 3.374847 | 20.430265 | 18.517282 | 0.002525 | 0.002772 | 0.002453 |
| write_select.test | RUN | 3.416546 | 20.424417 | 18.753977 | 0.002614 | 0.002561 | 0.002351 |
| write_at.test | RUN | 3.333407 | 27.283406 | 23.191610 | 0.002701 | 0.002719 | 0.002391 |
| write_at_select.test | RUN | 3.315994 | 27.012574 | 23.468292 | 0.002563 | 0.002688 | 0.002346 |
| any_executor.test | RUN | 1.088476 | 9.059444 | 7.859291 | 0.002228 | 0.002698 | 0.002444 |
| blocking.test | RUN | 2.104417 | 12.067932 | 15.688762 | 0.005553 | 0.004856 | 0.004993 |
| blocking_adaptation.test | RUN | 1.082875 | 5.189672 | 6.940196 | 0.002910 | 0.003576 | 0.003195 |
| context_as.test | RUN | 0.586801 | 3.622029 | 2.335068 | 0.001924 | 0.002330 | 0.001808 |
| executor.test | RUN | 0.155460 | 0.346595 | 0.412905 | 0.001606 | 0.001685 | 0.001633 |
| inline_exception_handling.test | RUN | 2.082478 | 11.207747 | 14.593677 | 0.004969 | 0.003487 | 0.003241 |
| invocable_archetype.test | RUN | 0.150002 | 0.335955 | 0.420152 | 0.001689 | 0.001606 | 0.001611 |
| mapping.test | RUN | 2.133093 | 11.279484 | 15.500948 | 0.003370 | 0.003520 | 0.003506 |
| outstanding_work.test | RUN | 0.998066 | 4.983086 | 6.709796 | 0.003031 | 0.003151 | 0.003100 |
| prefer_only.test | RUN | 0.341617 | 1.946927 | 1.489170 | 0.002067 | 0.001800 | 0.001554 |
| relationship.test | RUN | 0.895445 | 4.275484 | 6.451180 | 0.002046 | 0.002113 | 0.002112 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.004× | 1.004×, 1.005× | 0.997× |
| clang | 0.984× | 0.984×, 0.983× | 0.995× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52452491253).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 3 | 0.001683s | 0.001639s | 0.001702s | byte equality observed |
| any_completion_executor_select.test | 10 | 0.001653s | 0.001651s | 0.001633s | byte equality observed |
| any_completion_handler.test | 10 | 0.001331s | 0.001319s | 0.001280s | byte equality observed |
| any_completion_handler_select.test | 10 | 0.001342s | 0.001321s | 0.001279s | byte equality observed |
| any_io_executor.test | 8 | 0.001634s | 0.001645s | 0.001588s | byte equality observed |
| any_io_executor_select.test | 4 | 0.001671s | 0.001623s | 0.001588s | byte equality observed |
| append.test | 10 | 0.001256s | 0.001276s | 0.001186s | byte equality observed |
| append_select.test | 10 | 0.001228s | 0.001237s | 0.001198s | byte equality observed |
| as_tuple.test | 8 | 0.001337s | 0.001360s | 0.001327s | byte equality observed |
| as_tuple_select.test | 10 | 0.001212s | 0.001251s | 0.001200s | byte equality observed |
| bind_allocator.test | 1 | 0.001721s | 0.001736s | 0.001780s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001363s | 0.001320s | 0.001344s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.001156s | 0.001110s | 0.001150s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.001045s | 0.001013s | 0.001048s | byte equality observed |
| bind_executor.test | 1 | 0.001662s | 0.001646s | 0.001705s | byte equality observed |
| bind_executor_select.test | 1 | 0.001808s | 0.001827s | 0.001801s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.001128s | 0.001131s | 0.001100s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.001125s | 0.001154s | 0.001113s | byte equality observed |
| buffer.test | 10 | 0.001078s | 0.001095s | 0.001095s | byte equality observed |
| buffer_select.test | 10 | 0.001069s | 0.001071s | 0.001057s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001366s | 0.001348s | 0.001334s | byte equality observed |
| buffered_read_stream_select.test | 8 | 0.001331s | 0.001320s | 0.001371s | byte equality observed |
| buffered_stream.test | 9 | 0.001345s | 0.001356s | 0.001331s | byte equality observed |
| buffered_stream_select.test | 9 | 0.001307s | 0.001363s | 0.001299s | byte equality observed |
| buffered_write_stream.test | 10 | 0.001318s | 0.001342s | 0.001343s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.001307s | 0.001335s | 0.001335s | byte equality observed |
| buffers_iterator.test | 10 | 0.001049s | 0.001016s | 0.001018s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.001036s | 0.001008s | 0.001000s | byte equality observed |
| cancel_after.test | 1 | 0.003280s | 0.003466s | 0.003203s | byte equality observed |
| cancel_after_select.test | 1 | 0.002913s | 0.002945s | 0.002708s | byte equality observed |
| cancel_at.test | 1 | 0.003341s | 0.003491s | 0.003488s | byte equality observed |
| cancel_at_select.test | 1 | 0.003352s | 0.003371s | 0.003174s | byte equality observed |
| co_composed.test | 10 | 0.001074s | 0.001079s | 0.001057s | byte equality observed |
| co_composed_select.test | 10 | 0.001032s | 0.001038s | 0.001042s | byte equality observed |
| compose.test | 1 | 0.001677s | 0.001700s | 0.001626s | byte equality observed |
| compose_select.test | 1 | 0.001389s | 0.001464s | 0.001393s | byte equality observed |
| composed.test | 1 | 0.001887s | 0.001864s | 0.001857s | byte equality observed |
| composed_select.test | 1 | 0.001545s | 0.001563s | 0.001440s | byte equality observed |
| config.test | 10 | 0.001152s | 0.001134s | 0.001111s | byte equality observed |
| config_select.test | 10 | 0.001146s | 0.001149s | 0.001111s | byte equality observed |
| connect_pipe.test | 10 | 0.001151s | 0.001143s | 0.001141s | byte equality observed |
| connect_pipe_select.test | 10 | 0.001160s | 0.001130s | 0.001109s | byte equality observed |
| consign.test | 10 | 0.001159s | 0.001137s | 0.001126s | byte equality observed |
| consign_select.test | 10 | 0.001121s | 0.001105s | 0.001083s | byte equality observed |
| deadline_timer.test | 1 | 0.002368s | 0.002418s | 0.002317s | byte equality observed |
| deadline_timer_select.test | 1 | 0.002135s | 0.002163s | 0.002113s | byte equality observed |
| deferred.test | 10 | 0.001004s | 0.001005s | 0.001020s | byte equality observed |
| deferred_select.test | 10 | 0.000961s | 0.000947s | 0.000956s | byte equality observed |
| disposition.test | 10 | 0.001006s | 0.000996s | 0.001004s | byte equality observed |
| disposition_select.test | 10 | 0.001000s | 0.000994s | 0.001002s | byte equality observed |
| error.test | 10 | 0.000980s | 0.000978s | 0.000971s | byte equality observed |
| error_select.test | 10 | 0.000988s | 0.000971s | 0.000939s | byte equality observed |
| inline_executor.test | 10 | 0.000992s | 0.000997s | 0.000938s | byte equality observed |
| inline_executor_select.test | 10 | 0.000979s | 0.000997s | 0.000931s | byte equality observed |
| inline_or_executor.test | 10 | 0.001001s | 0.001013s | 0.000949s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.000983s | 0.001020s | 0.000946s | byte equality observed |
| io_context.test | 1 | 0.001932s | 0.001962s | 0.001915s | byte equality observed |
| io_context_select.test | 1 | 0.002201s | 0.002242s | 0.002186s | byte equality observed |
| io_context_strand.test | 1 | 0.002158s | 0.002199s | 0.002161s | byte equality observed |
| io_context_strand_select.test | 1 | 0.001923s | 0.001986s | 0.001986s | byte equality observed |
| ip_host_name.test | 10 | 0.001022s | 0.001050s | 0.001003s | byte equality observed |
| ip_host_name_select.test | 10 | 0.000971s | 0.000986s | 0.000935s | byte equality observed |
| ip_icmp.test | 10 | 0.001006s | 0.001023s | 0.000945s | byte equality observed |
| ip_icmp_select.test | 10 | 0.001005s | 0.001032s | 0.000976s | byte equality observed |
| ip_multicast.test | 10 | 0.001077s | 0.001097s | 0.001068s | byte equality observed |
| ip_multicast_select.test | 10 | 0.001055s | 0.001074s | 0.001034s | byte equality observed |
| ip_tcp.test | 10 | 0.001368s | 0.001375s | 0.001334s | byte equality observed |
| ip_tcp_select.test | 10 | 0.001303s | 0.001330s | 0.001298s | byte equality observed |
| ip_udp.test | 10 | 0.001091s | 0.001105s | 0.001070s | byte equality observed |
| ip_udp_select.test | 10 | 0.001093s | 0.001091s | 0.001057s | byte equality observed |
| ip_unicast.test | 10 | 0.001065s | 0.001053s | 0.001017s | byte equality observed |
| ip_unicast_select.test | 10 | 0.001039s | 0.001046s | 0.001013s | byte equality observed |
| ip_v6_only.test | 10 | 0.001053s | 0.001041s | 0.001019s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.001032s | 0.001042s | 0.000997s | byte equality observed |
| is_read_buffered.test | 10 | 0.000979s | 0.000962s | 0.000933s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.000968s | 0.000995s | 0.000933s | byte equality observed |
| is_write_buffered.test | 10 | 0.000962s | 0.001012s | 0.000933s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.000968s | 0.001046s | 0.000919s | byte equality observed |
| prepend.test | 10 | 0.001082s | 0.001096s | 0.000996s | byte equality observed |
| prepend_select.test | 10 | 0.001096s | 0.001127s | 0.000993s | byte equality observed |
| read.test | 10 | 0.001564s | 0.001541s | 0.001365s | byte equality observed |
| read_at.test | 10 | 0.001874s | 0.001993s | 0.001739s | byte equality observed |
| read_at_select.test | 10 | 0.001906s | 0.002058s | 0.001785s | byte equality observed |
| read_select.test | 10 | 0.001529s | 0.001498s | 0.001494s | byte equality observed |
| read_until.test | 10 | 0.001237s | 0.001237s | 0.001166s | byte equality observed |
| read_until_select.test | 10 | 0.001269s | 0.001275s | 0.001195s | byte equality observed |
| recycling_allocator.test | 10 | 0.001029s | 0.001019s | 0.001012s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.001064s | 0.001020s | 0.001009s | byte equality observed |
| signal_set.test | 10 | 0.001074s | 0.001078s | 0.001041s | byte equality observed |
| signal_set_select.test | 10 | 0.001054s | 0.001077s | 0.001044s | byte equality observed |
| socket_base.test | 10 | 0.001182s | 0.001182s | 0.001176s | byte equality observed |
| socket_base_select.test | 10 | 0.001138s | 0.001165s | 0.001117s | byte equality observed |
| spawn.test | 10 | 0.001263s | 0.001223s | 0.001234s | byte equality observed |
| spawn_select.test | 10 | 0.001244s | 0.001258s | 0.001290s | byte equality observed |
| static_thread_pool.test | 10 | 0.001031s | 0.001065s | 0.001018s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.000991s | 0.000990s | 0.000988s | byte equality observed |
| strand.test | 1 | 0.001990s | 0.001983s | 0.002033s | byte equality observed |
| strand_select.test | 1 | 0.001638s | 0.001666s | 0.001726s | byte equality observed |
| streambuf.test | 10 | 0.001087s | 0.001124s | 0.001079s | byte equality observed |
| streambuf_select.test | 10 | 0.001116s | 0.001103s | 0.001096s | byte equality observed |
| thread_pool.test | 9 | 0.002387s | 0.002365s | 0.002447s | byte equality observed |
| thread_pool_select.test | 9 | 0.002374s | 0.002383s | 0.002370s | byte equality observed |
| write.test | 10 | 0.001598s | 0.001517s | 0.001552s | byte equality observed |
| write_at.test | 10 | 0.001739s | 0.001757s | 0.001641s | byte equality observed |
| write_at_select.test | 10 | 0.001709s | 0.001712s | 0.001637s | byte equality observed |
| write_select.test | 10 | 0.001576s | 0.001484s | 0.001521s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52452491253).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
