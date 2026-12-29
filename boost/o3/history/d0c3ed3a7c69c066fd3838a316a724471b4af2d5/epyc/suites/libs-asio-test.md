# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.604006 | 3.311190 | 2.448253 | 0.003208 | 0.002289 | 0.001954 |
| any_completion_executor_select.test | RUN | 0.630022 | 3.214035 | 2.543131 | 0.002946 | 0.002052 | 0.002194 |
| any_completion_handler.test | RUN | 0.617321 | 2.986613 | 2.250329 | 0.001746 | 0.002042 | 0.001636 |
| any_completion_handler_select.test | RUN | 0.629776 | 3.046008 | 2.371046 | 0.002027 | 0.002162 | 0.001712 |
| any_io_executor.test | RUN | 0.612057 | 3.702407 | 2.658272 | 0.002457 | 0.002294 | 0.002016 |
| any_io_executor_select.test | RUN | 0.628908 | 3.566216 | 2.746720 | 0.002502 | 0.002958 | 0.002098 |
| append.test | RUN | 0.560066 | 2.834774 | 2.015409 | 0.001715 | 0.001955 | 0.001743 |
| append_select.test | RUN | 0.548156 | 2.946035 | 2.022904 | 0.001895 | 0.002040 | 0.001574 |
| as_tuple.test | RUN | 0.692794 | 3.443135 | 2.849356 | 0.002004 | 0.001890 | 0.001542 |
| as_tuple_select.test | RUN | 0.693114 | 3.358089 | 2.776297 | 0.001744 | 0.001616 | 0.001618 |
| associated_allocator.test | LINK | 0.148807 | 0.293745 | 0.310123 | — | — | — |
| associated_allocator_select.test | LINK | 0.158845 | 0.295982 | 0.305129 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.157551 | 0.321905 | 0.325139 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.160494 | 0.301550 | 0.344652 | — | — | — |
| associated_executor.test | LINK | 0.232954 | 0.559113 | 0.527551 | — | — | — |
| associated_executor_select.test | LINK | 0.229216 | 0.552756 | 0.553421 | — | — | — |
| associated_immediate_executor.test | LINK | 0.213061 | 0.506588 | 0.502971 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.218249 | 0.497047 | 0.472189 | — | — | — |
| associator.test | LINK | 0.122759 | 0.230878 | 0.254062 | — | — | — |
| associator_select.test | LINK | 0.125321 | 0.249089 | 0.259105 | — | — | — |
| awaitable.test | LINK | 0.120023 | 0.240525 | 0.248990 | — | — | — |
| awaitable_select.test | LINK | 0.120810 | 0.242151 | 0.251621 | — | — | — |
| basic_datagram_socket.test | LINK | 0.353334 | 0.817207 | 0.917858 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.356929 | 0.850898 | 0.935508 | — | — | — |
| basic_deadline_timer.test | LINK | 0.453030 | 0.937041 | 1.051637 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.491188 | 0.974785 | 1.062361 | — | — | — |
| basic_file.test | LINK | 0.128445 | 0.242585 | 0.248760 | — | — | — |
| basic_file_select.test | LINK | 0.129195 | 0.232997 | 0.251627 | — | — | — |
| basic_random_access_file.test | LINK | 0.124738 | 0.241979 | 0.248357 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.177440 | 0.244276 | 0.252398 | — | — | — |
| basic_raw_socket.test | LINK | 0.406691 | 0.771809 | 0.923215 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.353801 | 0.788882 | 0.948762 | — | — | — |
| basic_readable_pipe.test | LINK | 0.339274 | 0.751916 | 0.800288 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.365002 | 0.774481 | 0.943835 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.342556 | 0.750585 | 0.926567 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.342119 | 0.771714 | 0.947253 | — | — | — |
| basic_signal_set.test | LINK | 0.322614 | 0.698631 | 0.737658 | — | — | — |
| basic_signal_set_select.test | LINK | 0.341828 | 0.764007 | 0.900868 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.357894 | 0.784803 | 0.916063 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.371560 | 0.823120 | 0.937315 | — | — | — |
| basic_stream_file.test | LINK | 0.119206 | 0.237840 | 0.251057 | — | — | — |
| basic_stream_file_select.test | LINK | 0.118810 | 0.244946 | 0.247882 | — | — | — |
| basic_stream_socket.test | LINK | 0.421516 | 0.795033 | 0.916714 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.417152 | 0.794791 | 0.943741 | — | — | — |
| basic_streambuf.test | LINK | 0.224334 | 0.361872 | 0.361509 | — | — | — |
| basic_streambuf_select.test | LINK | 0.183654 | 0.362032 | 0.368917 | — | — | — |
| basic_waitable_timer.test | LINK | 0.349174 | 0.719967 | 0.872343 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.356985 | 0.739480 | 0.908476 | — | — | — |
| basic_writable_pipe.test | LINK | 0.363924 | 0.749622 | 0.790930 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.385888 | 0.794645 | 0.982832 | — | — | — |
| bind_allocator.test | RUN | 0.596062 | 3.032249 | 2.180464 | 0.002466 | 0.002372 | 0.001455 |
| bind_allocator_select.test | RUN | 0.618157 | 3.052158 | 2.155696 | 0.001832 | 0.002238 | 0.001756 |
| bind_cancellation_slot.test | RUN | 0.605873 | 3.058470 | 2.223761 | 0.001628 | 0.001615 | 0.001185 |
| bind_cancellation_slot_select.test | RUN | 0.595495 | 3.081745 | 2.135379 | 0.001634 | 0.001636 | 0.001192 |
| bind_executor.test | RUN | 0.401305 | 2.134796 | 1.341157 | 0.002300 | 0.002312 | 0.001912 |
| bind_executor_select.test | RUN | 0.418612 | 2.140314 | 1.355794 | 0.002067 | 0.002078 | 0.001718 |
| bind_immediate_executor.test | RUN | 0.316340 | 1.723015 | 1.676232 | 0.001436 | 0.001667 | 0.001251 |
| bind_immediate_executor_select.test | RUN | 0.312421 | 1.702975 | 1.755631 | 0.001437 | 0.001566 | 0.001190 |
| buffer.test | RUN | 0.198007 | 0.730899 | 0.541530 | 0.001307 | 0.001430 | 0.001355 |
| buffer_select.test | RUN | 0.197034 | 0.718258 | 0.533689 | 0.001466 | 0.001232 | 0.001143 |
| buffer_registration.test | LINK | 0.157865 | 0.371492 | 0.327857 | — | — | — |
| buffer_registration_select.test | LINK | 0.153255 | 0.375849 | 0.318471 | — | — | — |
| buffered_read_stream.test | RUN | 0.668321 | 4.371368 | 3.766597 | 0.001888 | 0.002742 | 0.002262 |
| buffered_read_stream_select.test | RUN | 0.685925 | 4.555303 | 3.693854 | 0.001939 | 0.002392 | 0.001932 |
| buffered_stream.test | RUN | 0.871472 | 7.171633 | 6.125205 | 0.002350 | 0.002354 | 0.002267 |
| buffered_stream_select.test | RUN | 0.951051 | 7.273934 | 5.966998 | 0.002308 | 0.002389 | 0.002103 |
| buffered_write_stream.test | RUN | 1.087721 | 6.299041 | 5.268845 | 0.002272 | 0.002682 | 0.002385 |
| buffered_write_stream_select.test | RUN | 1.113346 | 6.417894 | 5.076584 | 0.002655 | 0.002398 | 0.001885 |
| buffers_iterator.test | RUN | 0.283249 | 0.545312 | 0.846297 | 0.001910 | 0.001822 | 0.001629 |
| buffers_iterator_select.test | RUN | 0.292908 | 0.588870 | 0.828454 | 0.001753 | 0.001800 | 0.001397 |
| cancel_after.test | RUN | 0.895351 | 4.828277 | 3.843561 | 0.004585 | 0.004253 | 0.003338 |
| cancel_after_select.test | RUN | 0.894324 | 4.753896 | 3.728371 | 0.004306 | 0.004229 | 0.003738 |
| cancel_at.test | RUN | 0.846158 | 4.322943 | 3.455210 | 0.004414 | 0.004210 | 0.003148 |
| cancel_at_select.test | RUN | 0.768634 | 4.259992 | 3.362041 | 0.004265 | 0.003799 | 0.003015 |
| cancellation_signal.test | LINK | 0.142876 | 0.198458 | 0.213094 | — | — | — |
| cancellation_signal_select.test | LINK | 0.121989 | 0.203835 | 0.211653 | — | — | — |
| cancellation_state.test | LINK | 0.138417 | 0.201864 | 0.222048 | — | — | — |
| cancellation_state_select.test | LINK | 0.157911 | 0.257220 | 0.229265 | — | — | — |
| cancellation_type.test | LINK | 0.121081 | 0.215436 | 0.265262 | — | — | — |
| cancellation_type_select.test | LINK | 0.127612 | 0.172896 | 0.280213 | — | — | — |
| co_composed.test | RUN | 0.122895 | 0.176382 | 0.278260 | 0.001705 | 0.001900 | 0.001403 |
| co_composed_select.test | RUN | 0.128456 | 0.205829 | 0.265173 | 0.001428 | 0.001644 | 0.001470 |
| co_spawn.test | LINK | 0.129603 | 0.240784 | 0.279202 | — | — | — |
| co_spawn_select.test | LINK | 0.133332 | 0.256354 | 0.280369 | — | — | — |
| completion_condition.test | LINK | 0.162764 | 0.387578 | 0.357419 | — | — | — |
| completion_condition_select.test | LINK | 0.151445 | 0.379740 | 0.354625 | — | — | — |
| compose.test | RUN | 0.716009 | 3.721057 | 2.884201 | 0.002448 | 0.002096 | 0.001840 |
| compose_select.test | RUN | 0.729893 | 3.614409 | 2.873902 | 0.002274 | 0.002496 | 0.001398 |
| composed.test | RUN | 0.715785 | 3.703934 | 2.870274 | 0.002187 | 0.002156 | 0.001620 |
| composed_select.test | RUN | 0.697701 | 3.613533 | 2.844135 | 0.002154 | 0.002135 | 0.001468 |
| config.test | RUN | 0.347088 | 2.318000 | 1.301184 | 0.001934 | 0.001875 | 0.001504 |
| config_select.test | RUN | 0.425168 | 2.365037 | 1.442679 | 0.001964 | 0.001922 | 0.001535 |
| connect.test | LINK | 1.200851 | 7.804371 | 6.140982 | — | — | — |
| connect_select.test | LINK | 1.216708 | 7.879925 | 6.154312 | — | — | — |
| connect_pipe.test | RUN | 0.636252 | 2.904798 | 2.275807 | 0.002106 | 0.002042 | 0.001749 |
| connect_pipe_select.test | RUN | 0.664879 | 3.034411 | 2.409304 | 0.001870 | 0.001981 | 0.001653 |
| consign.test | RUN | 0.514672 | 2.867512 | 2.068554 | 0.002452 | 0.001955 | 0.001761 |
| consign_select.test | RUN | 0.526641 | 2.909372 | 2.089206 | 0.002026 | 0.001941 | 0.001523 |
| coroutine.test | LINK | 0.131416 | 0.303117 | 0.290390 | — | — | — |
| coroutine_select.test | LINK | 0.126064 | 0.290870 | 0.302516 | — | — | — |
| deadline_timer.test | RUN | 0.830416 | 3.805200 | 2.986787 | 0.003326 | 0.004488 | 0.003492 |
| deadline_timer_select.test | RUN | 0.826501 | 3.782149 | 2.957071 | 0.003016 | 0.003054 | 0.003064 |
| deferred.test | RUN | 0.142634 | 0.259431 | 0.294609 | 0.001854 | 0.001884 | 0.001651 |
| deferred_select.test | RUN | 0.148474 | 0.269906 | 0.284353 | 0.002050 | 0.001803 | 0.001648 |
| detached.test | LINK | 0.160001 | 0.287236 | 0.315942 | — | — | — |
| detached_select.test | LINK | 0.157396 | 0.288445 | 0.328762 | — | — | — |
| disposition.test | RUN | 0.148387 | 0.686650 | 0.573662 | 0.001488 | 0.001676 | 0.001816 |
| disposition_select.test | RUN | 0.152810 | 0.701676 | 0.600249 | 0.001666 | 0.001895 | 0.001770 |
| error.test | RUN | 0.138482 | 0.685010 | 0.533885 | 0.001392 | 0.001876 | 0.001622 |
| error_select.test | RUN | 0.133969 | 0.697694 | 0.511207 | 0.001479 | 0.001823 | 0.001704 |
| file_base.test | LINK | 0.164862 | 0.540908 | 0.527025 | — | — | — |
| file_base_select.test | LINK | 0.169709 | 0.555937 | 0.439117 | — | — | — |
| fwd_first.test | LINK | 0.369408 | 0.839475 | 1.049970 | — | — | — |
| fwd_last.test | LINK | 0.374227 | 0.780040 | 1.046879 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.146841 | 0.338190 | 0.372497 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.145236 | 0.349968 | 0.364668 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.569481 | 2.937811 | 2.040407 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.563729 | 3.022346 | 2.001460 | — | — | — |
| generic_raw_protocol.test | LINK | 0.568342 | 3.024948 | 2.037019 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.567598 | 3.076439 | 1.983093 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.498410 | 2.486520 | 1.858197 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.496911 | 2.539326 | 1.817543 | — | — | — |
| generic_stream_protocol.test | LINK | 0.554765 | 2.771096 | 1.981368 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.550492 | 2.823452 | 1.992317 | — | — | — |
| high_resolution_timer.test | LINK | 0.253182 | 0.506958 | 0.566913 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.248914 | 0.535236 | 0.573514 | — | — | — |
| immediate.test | LINK | 0.168098 | 0.388474 | 0.361874 | — | — | — |
| immediate_select.test | LINK | 0.172573 | 0.410343 | 0.354667 | — | — | — |
| inline_executor.test | RUN | 0.199692 | 0.614373 | 0.523785 | 0.001447 | 0.001603 | 0.001304 |
| inline_executor_select.test | RUN | 0.203633 | 0.599357 | 0.523297 | 0.001485 | 0.001447 | 0.001148 |
| inline_or_executor.test | RUN | 0.334737 | 1.775510 | 1.013372 | 0.001379 | 0.001501 | 0.001218 |
| inline_or_executor_select.test | RUN | 0.336276 | 1.822112 | 1.105406 | 0.001452 | 0.001604 | 0.001198 |
| io_context.test | RUN | 0.466043 | 2.690945 | 1.709529 | 0.002673 | 0.002382 | 0.002259 |
| io_context_select.test | RUN | 0.475437 | 2.679255 | 1.686722 | 0.002248 | 0.002194 | 0.002038 |
| io_context_strand.test | RUN | 0.465162 | 2.224388 | 1.641261 | 0.002416 | 0.002257 | 0.002028 |
| io_context_strand_select.test | RUN | 0.469618 | 2.170410 | 1.629440 | 0.002382 | 0.002390 | 0.001840 |
| ip_address.test | LINK | 0.180025 | 0.515877 | 0.480684 | — | — | — |
| ip_address_select.test | LINK | 0.183990 | 0.520635 | 0.489251 | — | — | — |
| ip_address_v4.test | LINK | 0.182483 | 0.522081 | 0.496643 | — | — | — |
| ip_address_v4_select.test | LINK | 0.180951 | 0.528927 | 0.498896 | — | — | — |
| ip_address_v6.test | LINK | 0.211711 | 0.690831 | 0.745021 | — | — | — |
| ip_address_v6_select.test | LINK | 0.208654 | 0.695024 | 0.829673 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.155296 | 0.336192 | 0.636315 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.152277 | 0.333404 | 0.635968 | — | — | — |
| ip_basic_resolver.test | LINK | 0.240730 | 0.530160 | 0.908231 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.244525 | 0.549751 | 0.959681 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.085788 | 0.163334 | 0.263908 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.088966 | 0.164695 | 0.258470 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.158101 | 0.397780 | 0.601657 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.156414 | 0.487197 | 0.597621 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.147917 | 0.482678 | 0.586198 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.151069 | 0.469587 | 0.586033 | — | — | — |
| ip_host_name.test | RUN | 0.160566 | 0.633591 | 0.670361 | 0.001418 | 0.001689 | 0.001659 |
| ip_host_name_select.test | RUN | 0.157716 | 0.627032 | 0.681635 | 0.001518 | 0.001950 | 0.001286 |
| ip_icmp.test | RUN | 0.737598 | 6.193217 | 4.562457 | 0.001530 | 0.002078 | 0.001755 |
| ip_icmp_select.test | RUN | 0.723400 | 6.314084 | 4.475465 | 0.001371 | 0.002056 | 0.001622 |
| ip_multicast.test | RUN | 0.407036 | 3.069064 | 2.435299 | 0.001673 | 0.001822 | 0.001583 |
| ip_multicast_select.test | RUN | 0.421061 | 3.059668 | 2.421109 | 0.001671 | 0.001996 | 0.001887 |
| ip_resolver_query_base.test | LINK | 0.107257 | 0.278671 | 0.293425 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.108541 | 0.273640 | 0.291270 | — | — | — |
| ip_tcp.test | RUN | 0.984124 | 9.037042 | 7.398475 | 0.002166 | 0.002425 | 0.002666 |
| ip_tcp_select.test | RUN | 0.988042 | 9.345798 | 7.236332 | 0.001944 | 0.002530 | 0.002212 |
| ip_udp.test | RUN | 0.715515 | 6.526578 | 4.976080 | 0.001656 | 0.002160 | 0.002104 |
| ip_udp_select.test | RUN | 0.722909 | 6.592734 | 4.877903 | 0.001470 | 0.002096 | 0.001698 |
| ip_unicast.test | RUN | 0.352667 | 2.685523 | 2.239550 | 0.001748 | 0.001951 | 0.001841 |
| ip_unicast_select.test | RUN | 0.369264 | 2.661157 | 2.228831 | 0.001450 | 0.001923 | 0.001526 |
| ip_v6_only.test | RUN | 0.383374 | 2.718836 | 2.305944 | 0.001513 | 0.001909 | 0.001815 |
| ip_v6_only_select.test | RUN | 0.387115 | 2.899765 | 2.258496 | 0.001499 | 0.001714 | 0.001380 |
| is_read_buffered.test | RUN | 0.268796 | 0.873877 | 1.187444 | 0.001428 | 0.001777 | 0.001640 |
| is_read_buffered_select.test | RUN | 0.274198 | 0.847673 | 1.197848 | 0.001363 | 0.001583 | 0.001416 |
| is_write_buffered.test | RUN | 0.264834 | 0.835096 | 1.168534 | 0.001328 | 0.001322 | 0.001444 |
| is_write_buffered_select.test | RUN | 0.277218 | 0.843648 | 1.184360 | 0.001348 | 0.001793 | 0.001671 |
| local_basic_endpoint.test | LINK | 0.134974 | 0.461474 | 0.607613 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.128210 | 0.466263 | 0.611186 | — | — | — |
| local_connect_pair.test | LINK | 0.339244 | 2.703129 | 2.153961 | — | — | — |
| local_connect_pair_select.test | LINK | 0.351861 | 2.676874 | 2.115879 | — | — | — |
| local_datagram_protocol.test | LINK | 0.453448 | 3.592001 | 3.070662 | — | — | — |
| local_datagram_protocol_select.test | LINK | 0.468360 | 3.609762 | 3.011267 | — | — | — |
| local_seq_packet_protocol.test | LINK | 0.455515 | 3.436636 | 3.170169 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 0.455136 | 3.493019 | 3.174665 | — | — | — |
| local_stream_protocol.test | LINK | 0.461588 | 3.281946 | 3.068312 | — | — | — |
| local_stream_protocol_select.test | LINK | 0.477559 | 3.264193 | 3.001456 | — | — | — |
| placeholders.test | LINK | 0.098790 | 0.272577 | 0.316425 | — | — | — |
| placeholders_select.test | LINK | 0.097160 | 0.262231 | 0.316749 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.359660 | 0.713978 | 0.936439 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.363054 | 0.755953 | 1.132654 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.350830 | 0.693453 | 0.895138 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.373038 | 0.716927 | 1.091405 | — | — | — |
| posix_descriptor_base.test | LINK | 0.145113 | 0.271479 | 0.308958 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.143973 | 0.270521 | 0.308604 | — | — | — |
| posix_stream_descriptor.test | LINK | 0.667055 | 3.410307 | 2.895883 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 0.683693 | 3.441949 | 2.974158 | — | — | — |
| prepend.test | RUN | 0.541398 | 2.736154 | 2.288912 | 0.002019 | 0.002050 | 0.001633 |
| prepend_select.test | RUN | 0.550533 | 2.821959 | 2.293924 | 0.001918 | 0.001750 | 0.001825 |
| random_access_file.test | LINK | 0.338707 | 0.627656 | 0.724704 | — | — | — |
| random_access_file_select.test | LINK | 0.366320 | 0.655477 | 0.919278 | — | — | — |
| read.test | RUN | 2.404396 | 17.339966 | 13.104390 | 0.002509 | 0.002267 | 0.002426 |
| read_select.test | RUN | 2.416648 | 17.174665 | 13.233151 | 0.002236 | 0.002430 | 0.002555 |
| read_at.test | RUN | 2.222598 | 25.590156 | 18.321701 | 0.002780 | 0.002681 | 0.002600 |
| read_at_select.test | RUN | 2.192216 | 25.117021 | 18.378693 | 0.002962 | 0.002814 | 0.002618 |
| read_until.test | RUN | 1.083865 | 6.248800 | 5.215556 | 0.001905 | 0.002111 | 0.002030 |
| read_until_select.test | RUN | 1.085184 | 6.290781 | 5.344190 | 0.002022 | 0.001910 | 0.001598 |
| readable_pipe.test | LINK | 0.595161 | 2.644058 | 2.299855 | — | — | — |
| readable_pipe_select.test | LINK | 0.607901 | 2.755396 | 2.396838 | — | — | — |
| recycling_allocator.test | RUN | 0.176149 | 0.393739 | 0.434158 | 0.001776 | 0.001539 | 0.001621 |
| recycling_allocator_select.test | RUN | 0.176981 | 0.384124 | 0.439140 | 0.001760 | 0.001706 | 0.001212 |
| redirect_disposition.test | LINK | 0.751907 | 3.742779 | 3.495294 | — | — | — |
| redirect_disposition_select.test | LINK | 0.758963 | 3.761455 | 3.448951 | — | — | — |
| redirect_error.test | LINK | 0.702371 | 3.139624 | 3.062025 | — | — | — |
| redirect_error_select.test | LINK | 0.713241 | 3.181179 | 3.022502 | — | — | — |
| registered_buffer.test | LINK | 0.175875 | 0.315243 | 0.411658 | — | — | — |
| registered_buffer_select.test | LINK | 0.177589 | 0.312567 | 0.408970 | — | — | — |
| signal_set.test | RUN | 0.547707 | 2.645584 | 2.162095 | 0.001876 | 0.001713 | 0.001654 |
| signal_set_select.test | RUN | 0.575490 | 2.745954 | 2.370489 | 0.001922 | 0.001691 | 0.001734 |
| signal_set_base.test | LINK | 0.148361 | 0.254962 | 0.302798 | — | — | — |
| signal_set_base_select.test | LINK | 0.151321 | 0.242974 | 0.291397 | — | — | — |
| socket_base.test | RUN | 0.710751 | 4.070714 | 3.322008 | 0.002038 | 0.001533 | 0.002038 |
| socket_base_select.test | RUN | 0.698058 | 3.865906 | 3.366742 | 0.002088 | 0.001941 | 0.001998 |
| spawn.test | RUN | 1.168486 | 6.513688 | 5.802384 | 0.002198 | 0.002339 | 0.002156 |
| spawn_select.test | RUN | 1.184213 | 6.597288 | 5.801541 | 0.002136 | 0.002076 | 0.002174 |
| static_thread_pool.test | RUN | 0.313045 | 0.563238 | 0.727332 | 0.001876 | 0.001636 | 0.001785 |
| static_thread_pool_select.test | RUN | 0.333950 | 0.617904 | 0.944494 | 0.001756 | 0.001715 | 0.001798 |
| steady_timer.test | LINK | 0.357098 | 0.703318 | 1.076811 | — | — | — |
| steady_timer_select.test | LINK | 0.358940 | 0.741886 | 1.074450 | — | — | — |
| strand.test | RUN | 0.719888 | 3.792796 | 3.382942 | 0.002733 | 0.002660 | 0.002383 |
| strand_select.test | RUN | 0.746493 | 3.776017 | 3.338557 | 0.002750 | 0.002672 | 0.002161 |
| stream_file.test | LINK | 0.343851 | 0.659689 | 0.759131 | — | — | — |
| stream_file_select.test | LINK | 0.358675 | 0.696488 | 0.978201 | — | — | — |
| streambuf.test | RUN | 0.151216 | 0.414596 | 0.544599 | 0.001444 | 0.001442 | 0.001414 |
| streambuf_select.test | RUN | 0.149496 | 0.362406 | 0.517888 | 0.001516 | 0.001420 | 0.001896 |
| system_timer.test | LINK | 0.496440 | 2.525119 | 1.970373 | — | — | — |
| system_timer_select.test | LINK | 0.502807 | 2.468143 | 1.976847 | — | — | — |
| system_context.test | LINK | 0.224917 | 0.421311 | 0.461297 | — | — | — |
| system_context_select.test | LINK | 0.236057 | 0.458977 | 0.544057 | — | — | — |
| system_executor.test | LINK | 0.294485 | 1.397496 | 0.889077 | — | — | — |
| system_executor_select.test | LINK | 0.307592 | 1.365011 | 0.999632 | — | — | — |
| this_coro.test | LINK | 0.093118 | 0.163515 | 0.172727 | — | — | — |
| this_coro_select.test | LINK | 0.097572 | 0.163569 | 0.180112 | — | — | — |
| thread_pool.test | RUN | 0.350794 | 1.772142 | 1.173203 | 0.002679 | 0.002602 | 0.002386 |
| thread_pool_select.test | RUN | 0.361958 | 1.807550 | 1.233384 | 0.002604 | 0.003906 | 0.002320 |
| time_traits.test | LINK | 0.194704 | 0.425988 | 0.360890 | — | — | — |
| time_traits_select.test | LINK | 0.194685 | 0.376414 | 0.354152 | — | — | — |
| ts_buffer.test | LINK | 0.194576 | 0.610547 | 0.398873 | — | — | — |
| ts_buffer_select.test | LINK | 0.199909 | 0.640678 | 0.408857 | — | — | — |
| ts_executor.test | LINK | 0.284660 | 0.864713 | 0.691953 | — | — | — |
| ts_executor_select.test | LINK | 0.293361 | 0.911698 | 0.807341 | — | — | — |
| ts_internet.test | LINK | 0.291752 | 0.849177 | 0.824899 | — | — | — |
| ts_internet_select.test | LINK | 0.293732 | 0.875452 | 1.139221 | — | — | — |
| ts_io_context.test | LINK | 0.234562 | 0.651931 | 0.749005 | — | — | — |
| ts_io_context_select.test | LINK | 0.240208 | 0.712516 | 0.968243 | — | — | — |
| ts_net.test | LINK | 0.343293 | 1.005304 | 1.546386 | — | — | — |
| ts_net_select.test | LINK | 0.354058 | 1.037490 | 1.641179 | — | — | — |
| ts_netfwd.test | LINK | 0.351462 | 1.002782 | 1.621905 | — | — | — |
| ts_netfwd_select.test | LINK | 0.350913 | 1.092820 | 1.636678 | — | — | — |
| ts_socket.test | LINK | 0.290565 | 0.883447 | 1.131554 | — | — | — |
| ts_socket_select.test | LINK | 0.298631 | 0.851379 | 1.150617 | — | — | — |
| ts_timer.test | LINK | 0.260308 | 0.756567 | 1.000334 | — | — | — |
| ts_timer_select.test | LINK | 0.270301 | 0.742596 | 1.049446 | — | — | — |
| use_awaitable.test | LINK | 0.094372 | 0.241118 | 0.296344 | — | — | — |
| use_awaitable_select.test | LINK | 0.097279 | 0.247669 | 0.290322 | — | — | — |
| wait_traits.test | LINK | 0.096743 | 0.233863 | 0.302461 | — | — | — |
| wait_traits_select.test | LINK | 0.092046 | 0.232972 | 0.288761 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.096334 | 0.231257 | 0.295774 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.092449 | 0.229154 | 0.290243 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.095733 | 0.235681 | 0.287512 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.091239 | 0.229783 | 0.281385 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.091132 | 0.224664 | 0.288079 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.087981 | 0.231428 | 0.284816 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.092411 | 0.225479 | 0.284696 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.094425 | 0.233032 | 0.288721 | — | — | — |
| windows_object_handle.test | LINK | 0.251927 | 0.646118 | 0.766796 | — | — | — |
| windows_object_handle_select.test | LINK | 0.349250 | 0.664697 | 0.952248 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.345304 | 0.677336 | 0.847199 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.371920 | 0.723060 | 1.037943 | — | — | — |
| windows_random_access_handle.test | LINK | 0.343151 | 0.654113 | 0.748572 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.342549 | 0.699873 | 0.926541 | — | — | — |
| windows_stream_handle.test | LINK | 0.320981 | 0.668498 | 0.740346 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.338543 | 0.728020 | 0.914960 | — | — | — |
| writable_pipe.test | LINK | 0.585781 | 2.798262 | 2.512425 | — | — | — |
| writable_pipe_select.test | LINK | 0.591560 | 2.871339 | 2.658133 | — | — | — |
| write.test | RUN | 2.313154 | 14.933570 | 13.680301 | 0.002935 | 0.002591 | 0.002447 |
| write_select.test | RUN | 2.407082 | 15.195117 | 13.760140 | 0.002589 | 0.002509 | 0.002365 |
| write_at.test | RUN | 2.361312 | 22.560852 | 18.050647 | 0.002754 | 0.002703 | 0.002471 |
| write_at_select.test | RUN | 2.387763 | 22.807476 | 18.359427 | 0.002789 | 0.002580 | 0.002670 |
| any_executor.test | RUN | 0.797309 | 7.490068 | 6.178101 | 0.002368 | 0.002674 | 0.002364 |
| blocking.test | RUN | 1.474618 | 8.524091 | 10.729247 | 0.006296 | 0.006292 | 0.005528 |
| blocking_adaptation.test | RUN | 0.765301 | 3.537035 | 4.936477 | 0.003689 | 0.003753 | 0.003204 |
| context_as.test | RUN | 0.457351 | 2.481633 | 1.707787 | 0.001789 | 0.002014 | 0.001990 |
| executor.test | RUN | 0.133429 | 0.257902 | 0.311953 | 0.001490 | 0.001736 | 0.001908 |
| inline_exception_handling.test | RUN | 1.513975 | 7.445781 | 10.321528 | 0.005686 | 0.004943 | 0.004592 |
| invocable_archetype.test | RUN | 0.129036 | 0.247424 | 0.295549 | 0.001866 | 0.004340 | 0.001953 |
| mapping.test | RUN | 1.560361 | 7.496592 | 10.449787 | 0.004793 | 0.004753 | 0.004941 |
| outstanding_work.test | RUN | 0.702523 | 3.372265 | 4.654280 | 0.004045 | 0.003703 | 0.004008 |
| prefer_only.test | RUN | 0.269408 | 1.401943 | 1.053611 | 0.001899 | 0.001840 | 0.001766 |
| relationship.test | RUN | 0.610099 | 2.858086 | 4.264132 | 0.002887 | 0.002839 | 0.003000 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.006×† | 1.034×, 0.978× | 1.053× |
| clang | 1.019× | 1.029×, 1.009× | 1.009× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52429661755).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 3 | 0.001429s | 0.001385s | 0.001402s | byte equality observed |
| any_completion_executor_select.test | 4 | 0.001371s | 0.001391s | 0.001401s | byte equality observed |
| any_completion_handler.test | 10 | 0.001104s | 0.001110s | 0.001126s | byte equality observed |
| any_completion_handler_select.test | 10 | 0.001118s | 0.001104s | 0.001112s | byte equality observed |
| any_io_executor.test | 3 | 0.001394s | 0.001386s | 0.001387s | byte equality observed |
| any_io_executor_select.test | 4 | 0.001363s | 0.001377s | 0.001376s | byte equality observed |
| append.test | 8 | 0.001070s | 0.001069s | 0.001074s | byte equality observed |
| append_select.test | 8 | 0.001059s | 0.001059s | 0.001053s | byte equality observed |
| as_tuple.test | 7 | 0.001128s | 0.001152s | 0.001147s | byte equality observed |
| as_tuple_select.test | 10 | 0.001074s | 0.001085s | 0.001082s | byte equality observed |
| bind_allocator.test | 1 | 0.001540s | 0.001511s | 0.001587s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001246s | 0.001253s | 0.001302s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.001029s | 0.001034s | 0.001016s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.000927s | 0.000936s | 0.000920s | byte equality observed |
| bind_executor.test | 1 | 0.001575s | 0.001543s | 0.001647s | byte equality observed |
| bind_executor_select.test | 1 | 0.001875s | 0.001804s | 0.001899s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.000952s | 0.000963s | 0.000952s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.000929s | 0.000940s | 0.000931s | byte equality observed |
| buffer.test | 10 | 0.000914s | 0.000896s | 0.000924s | byte equality observed |
| buffer_select.test | 10 | 0.000896s | 0.000891s | 0.000918s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001193s | 0.001203s | 0.001204s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.001138s | 0.001128s | 0.001154s | byte equality observed |
| buffered_stream.test | 10 | 0.001186s | 0.001167s | 0.001198s | byte equality observed |
| buffered_stream_select.test | 10 | 0.001139s | 0.001145s | 0.001180s | byte equality observed |
| buffered_write_stream.test | 10 | 0.001163s | 0.001154s | 0.001202s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.001147s | 0.001148s | 0.001195s | byte equality observed |
| buffers_iterator.test | 10 | 0.000891s | 0.000878s | 0.000900s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.000844s | 0.000843s | 0.000854s | byte equality observed |
| cancel_after.test | 1 | 0.002769s | 0.002974s | 0.003416s | byte equality observed |
| cancel_after_select.test | 1 | 0.002260s | 0.002372s | 0.002672s | byte equality observed |
| cancel_at.test | 1 | 0.003207s | 0.003128s | 0.003498s | byte equality observed |
| cancel_at_select.test | 1 | 0.003025s | 0.003152s | 0.003867s | byte equality observed |
| co_composed.test | 10 | 0.000919s | 0.000881s | 0.000914s | byte equality observed |
| co_composed_select.test | 10 | 0.000851s | 0.000832s | 0.000878s | byte equality observed |
| compose.test | 1 | 0.001491s | 0.001510s | 0.001560s | byte equality observed |
| compose_select.test | 1 | 0.001280s | 0.001222s | 0.001314s | byte equality observed |
| composed.test | 1 | 0.001888s | 0.001892s | 0.001886s | byte equality observed |
| composed_select.test | 1 | 0.001406s | 0.001361s | 0.001475s | byte equality observed |
| config.test | 9 | 0.000974s | 0.000933s | 0.000946s | byte equality observed |
| config_select.test | 10 | 0.000951s | 0.000914s | 0.000937s | byte equality observed |
| connect_pipe.test | 10 | 0.000967s | 0.000924s | 0.000950s | byte equality observed |
| connect_pipe_select.test | 10 | 0.000960s | 0.000923s | 0.000940s | byte equality observed |
| consign.test | 10 | 0.000961s | 0.000922s | 0.000920s | byte equality observed |
| consign_select.test | 10 | 0.000898s | 0.000873s | 0.000874s | byte equality observed |
| deadline_timer.test | 1 | 0.002131s | 0.002203s | 0.002195s | byte equality observed |
| deadline_timer_select.test | 1 | 0.001954s | 0.001929s | 0.001963s | byte equality observed |
| deferred.test | 10 | 0.000873s | 0.000861s | 0.000877s | byte equality observed |
| deferred_select.test | 10 | 0.000826s | 0.000803s | 0.000826s | byte equality observed |
| disposition.test | 10 | 0.000876s | 0.000871s | 0.000876s | byte equality observed |
| disposition_select.test | 10 | 0.000877s | 0.000866s | 0.000861s | byte equality observed |
| error.test | 10 | 0.000851s | 0.000849s | 0.000830s | byte equality observed |
| error_select.test | 10 | 0.000851s | 0.000838s | 0.000841s | byte equality observed |
| inline_executor.test | 10 | 0.000859s | 0.000841s | 0.000831s | byte equality observed |
| inline_executor_select.test | 10 | 0.000863s | 0.000827s | 0.000831s | byte equality observed |
| inline_or_executor.test | 10 | 0.000879s | 0.000835s | 0.000826s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.000866s | 0.000831s | 0.000828s | byte equality observed |
| io_context.test | 1 | 0.001711s | 0.001752s | 0.001741s | byte equality observed |
| io_context_select.test | 1 | 0.002074s | 0.002104s | 0.002153s | byte equality observed |
| io_context_strand.test | 1 | 0.002129s | 0.002161s | 0.002140s | byte equality observed |
| io_context_strand_select.test | 1 | 0.001893s | 0.001905s | 0.001912s | byte equality observed |
| ip_host_name.test | 10 | 0.000881s | 0.000868s | 0.000891s | byte equality observed |
| ip_host_name_select.test | 10 | 0.000825s | 0.000826s | 0.000838s | byte equality observed |
| ip_icmp.test | 10 | 0.000852s | 0.000876s | 0.000845s | byte equality observed |
| ip_icmp_select.test | 10 | 0.000855s | 0.000867s | 0.000847s | byte equality observed |
| ip_multicast.test | 10 | 0.000928s | 0.000930s | 0.000916s | byte equality observed |
| ip_multicast_select.test | 10 | 0.000904s | 0.000936s | 0.000897s | byte equality observed |
| ip_tcp.test | 10 | 0.001289s | 0.001326s | 0.001287s | byte equality observed |
| ip_tcp_select.test | 10 | 0.001237s | 0.001234s | 0.001224s | byte equality observed |
| ip_udp.test | 10 | 0.000942s | 0.000949s | 0.000937s | byte equality observed |
| ip_udp_select.test | 10 | 0.000929s | 0.000943s | 0.000938s | byte equality observed |
| ip_unicast.test | 10 | 0.000899s | 0.000902s | 0.000914s | byte equality observed |
| ip_unicast_select.test | 10 | 0.000881s | 0.000892s | 0.000883s | byte equality observed |
| ip_v6_only.test | 10 | 0.000906s | 0.000943s | 0.000892s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.000893s | 0.000930s | 0.000882s | byte equality observed |
| is_read_buffered.test | 10 | 0.000840s | 0.000849s | 0.000822s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.000849s | 0.000893s | 0.000845s | byte equality observed |
| is_write_buffered.test | 10 | 0.000859s | 0.000904s | 0.000823s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.000874s | 0.000898s | 0.000844s | byte equality observed |
| prepend.test | 10 | 0.000928s | 0.000994s | 0.000915s | byte equality observed |
| prepend_select.test | 10 | 0.000919s | 0.000941s | 0.000947s | byte equality observed |
| read.test | 10 | 0.001305s | 0.001269s | 0.001298s | byte equality observed |
| read_at.test | 10 | 0.001460s | 0.001558s | 0.001433s | byte equality observed |
| read_at_select.test | 10 | 0.001476s | 0.001554s | 0.001403s | byte equality observed |
| read_select.test | 10 | 0.001301s | 0.001273s | 0.001300s | byte equality observed |
| read_until.test | 10 | 0.001068s | 0.001054s | 0.001080s | byte equality observed |
| read_until_select.test | 10 | 0.001061s | 0.001051s | 0.001072s | byte equality observed |
| recycling_allocator.test | 10 | 0.000871s | 0.000894s | 0.000903s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.000904s | 0.000906s | 0.000883s | byte equality observed |
| signal_set.test | 10 | 0.000898s | 0.000918s | 0.000917s | byte equality observed |
| signal_set_select.test | 10 | 0.000908s | 0.000929s | 0.000900s | byte equality observed |
| socket_base.test | 10 | 0.000995s | 0.001018s | 0.001019s | byte equality observed |
| socket_base_select.test | 10 | 0.000971s | 0.000982s | 0.000974s | byte equality observed |
| spawn.test | 10 | 0.001065s | 0.001087s | 0.001079s | byte equality observed |
| spawn_select.test | 10 | 0.001077s | 0.001074s | 0.001082s | byte equality observed |
| static_thread_pool.test | 10 | 0.000873s | 0.000864s | 0.000882s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.000863s | 0.000870s | 0.000845s | byte equality observed |
| strand.test | 1 | 0.001759s | 0.001784s | 0.001708s | byte equality observed |
| strand_select.test | 1 | 0.001463s | 0.001416s | 0.001509s | byte equality observed |
| streambuf.test | 10 | 0.000914s | 0.000937s | 0.000922s | byte equality observed |
| streambuf_select.test | 10 | 0.000899s | 0.000887s | 0.000912s | byte equality observed |
| thread_pool.test | 10 | 0.001878s | 0.001861s | 0.001889s | byte equality observed |
| thread_pool_select.test | 10 | 0.001867s | 0.001870s | 0.001885s | byte equality observed |
| write.test | 10 | 0.001366s | 0.001263s | 0.001302s | byte equality observed |
| write_at.test | 10 | 0.001414s | 0.001397s | 0.001410s | byte equality observed |
| write_at_select.test | 10 | 0.001418s | 0.001376s | 0.001395s | byte equality observed |
| write_select.test | 10 | 0.001315s | 0.001288s | 0.001322s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52429661755).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
