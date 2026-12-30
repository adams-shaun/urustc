# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.834583 | 4.729279 | 4.172847 | 0.002166 | 0.002303 | 0.002050 |
| any_completion_executor_select.test | RUN | 0.841021 | 4.798273 | 4.475568 | 0.002248 | 0.001883 | 0.002157 |
| any_completion_handler.test | RUN | 0.892377 | 4.312404 | 3.802224 | 0.001854 | 0.001596 | 0.001668 |
| any_completion_handler_select.test | RUN | 0.916888 | 4.381451 | 4.132665 | 0.001786 | 0.002002 | 0.001770 |
| any_io_executor.test | RUN | 0.879179 | 5.103513 | 4.521399 | 0.002358 | 0.002078 | 0.002144 |
| any_io_executor_select.test | RUN | 0.913741 | 5.071239 | 4.842457 | 0.002214 | 0.002268 | 0.001869 |
| append.test | RUN | 0.737801 | 4.075128 | 3.417121 | 0.001226 | 0.001710 | 0.001544 |
| append_select.test | RUN | 0.740208 | 4.149342 | 3.405089 | 0.001597 | 0.001776 | 0.001451 |
| as_tuple.test | RUN | 0.950627 | 4.814011 | 4.699591 | 0.001748 | 0.001849 | 0.001494 |
| as_tuple_select.test | RUN | 0.976292 | 4.809012 | 4.722662 | 0.001674 | 0.001702 | 0.001501 |
| associated_allocator.test | LINK | 0.199366 | 0.436364 | 0.531204 | — | — | — |
| associated_allocator_select.test | LINK | 0.201050 | 0.427525 | 0.538619 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.214528 | 0.471850 | 0.586805 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.212220 | 0.473914 | 0.581810 | — | — | — |
| associated_executor.test | LINK | 0.319191 | 0.806664 | 0.967298 | — | — | — |
| associated_executor_select.test | LINK | 0.318015 | 0.810844 | 0.969102 | — | — | — |
| associated_immediate_executor.test | LINK | 0.291059 | 0.746035 | 0.850810 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.292516 | 0.750516 | 0.870460 | — | — | — |
| associator.test | LINK | 0.161356 | 0.352748 | 0.439008 | — | — | — |
| associator_select.test | LINK | 0.161152 | 0.351279 | 0.440822 | — | — | — |
| awaitable.test | LINK | 0.162356 | 0.361159 | 0.431778 | — | — | — |
| awaitable_select.test | LINK | 0.161574 | 0.347838 | 0.442011 | — | — | — |
| basic_datagram_socket.test | LINK | 0.498616 | 1.108131 | 1.719898 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.510951 | 1.141235 | 1.724587 | — | — | — |
| basic_deadline_timer.test | LINK | 0.595632 | 1.316171 | 1.942979 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.604134 | 1.340122 | 1.968089 | — | — | — |
| basic_file.test | LINK | 0.157282 | 0.359222 | 0.440149 | — | — | — |
| basic_file_select.test | LINK | 0.160767 | 0.347258 | 0.441527 | — | — | — |
| basic_random_access_file.test | LINK | 0.160319 | 0.353271 | 0.436818 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.161273 | 0.354745 | 0.441900 | — | — | — |
| basic_raw_socket.test | LINK | 0.495012 | 1.115099 | 1.706035 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.510513 | 1.139935 | 1.738288 | — | — | — |
| basic_readable_pipe.test | LINK | 0.479725 | 1.065265 | 1.443378 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.497598 | 1.133400 | 1.793462 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.496441 | 1.107159 | 1.687873 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.506876 | 1.149008 | 1.730255 | — | — | — |
| basic_signal_set.test | LINK | 0.459953 | 1.017247 | 1.297214 | — | — | — |
| basic_signal_set_select.test | LINK | 0.484201 | 1.092630 | 1.656000 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.500282 | 1.115695 | 1.714398 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.510500 | 1.159507 | 1.740238 | — | — | — |
| basic_stream_file.test | LINK | 0.162860 | 0.351958 | 0.445746 | — | — | — |
| basic_stream_file_select.test | LINK | 0.164190 | 0.351846 | 0.446538 | — | — | — |
| basic_stream_socket.test | LINK | 0.490612 | 1.109968 | 1.678858 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.509997 | 1.148322 | 1.724230 | — | — | — |
| basic_streambuf.test | LINK | 0.249043 | 0.505406 | 0.660179 | — | — | — |
| basic_streambuf_select.test | LINK | 0.244032 | 0.517223 | 0.645865 | — | — | — |
| basic_waitable_timer.test | LINK | 0.467536 | 1.043673 | 1.594917 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.478070 | 1.065947 | 1.608260 | — | — | — |
| basic_writable_pipe.test | LINK | 0.475562 | 1.077268 | 1.438499 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.497657 | 1.133961 | 1.777645 | — | — | — |
| bind_allocator.test | RUN | 0.805425 | 4.108268 | 3.721417 | 0.002115 | 0.002098 | 0.001762 |
| bind_allocator_select.test | RUN | 0.818325 | 4.168684 | 3.784352 | 0.001884 | 0.001742 | 0.001395 |
| bind_cancellation_slot.test | RUN | 0.823923 | 4.160230 | 3.757555 | 0.001340 | 0.001177 | 0.001598 |
| bind_cancellation_slot_select.test | RUN | 0.839379 | 4.113545 | 3.620602 | 0.001350 | 0.001128 | 0.001113 |
| bind_executor.test | RUN | 0.523069 | 2.660527 | 2.235962 | 0.001932 | 0.001722 | 0.001625 |
| bind_executor_select.test | RUN | 0.530508 | 2.654261 | 2.243158 | 0.001778 | 0.001624 | 0.001528 |
| bind_immediate_executor.test | RUN | 0.392914 | 2.203445 | 1.408167 | 0.001241 | 0.001168 | 0.001057 |
| bind_immediate_executor_select.test | RUN | 0.400390 | 2.160799 | 1.596836 | 0.001272 | 0.001121 | 0.001043 |
| buffer.test | RUN | 0.255477 | 0.928237 | 0.892990 | 0.001209 | 0.001085 | 0.001043 |
| buffer_select.test | RUN | 0.251978 | 0.914802 | 0.903052 | 0.001189 | 0.001076 | 0.001032 |
| buffer_registration.test | LINK | 0.184053 | 0.463394 | 0.519906 | — | — | — |
| buffer_registration_select.test | LINK | 0.181558 | 0.455599 | 0.521042 | — | — | — |
| buffered_read_stream.test | RUN | 0.895579 | 6.426487 | 5.441536 | 0.001508 | 0.002068 | 0.001986 |
| buffered_read_stream_select.test | RUN | 0.913912 | 6.477969 | 5.661380 | 0.001576 | 0.001843 | 0.001840 |
| buffered_stream.test | RUN | 1.609309 | 9.801802 | 9.022962 | 0.002153 | 0.001931 | 0.001873 |
| buffered_stream_select.test | RUN | 1.721032 | 9.883141 | 8.722759 | 0.002116 | 0.001982 | 0.001838 |
| buffered_write_stream.test | RUN | 1.583817 | 8.327582 | 7.798104 | 0.002184 | 0.001913 | 0.001870 |
| buffered_write_stream_select.test | RUN | 1.602965 | 8.441486 | 7.498620 | 0.002124 | 0.001895 | 0.001869 |
| buffers_iterator.test | RUN | 0.400775 | 0.810522 | 1.296813 | 0.001607 | 0.001482 | 0.001467 |
| buffers_iterator_select.test | RUN | 0.399564 | 0.810681 | 1.299379 | 0.001624 | 0.001482 | 0.001476 |
| cancel_after.test | RUN | 1.270384 | 6.597229 | 5.703236 | 0.004000 | 0.003193 | 0.004330 |
| cancel_after_select.test | RUN | 1.280037 | 6.557481 | 5.675580 | 0.003412 | 0.003423 | 0.003686 |
| cancel_at.test | RUN | 1.266271 | 5.569531 | 5.200277 | 0.003476 | 0.003048 | 0.003382 |
| cancel_at_select.test | RUN | 1.212327 | 5.512468 | 5.107402 | 0.003541 | 0.002894 | 0.003174 |
| cancellation_signal.test | LINK | 0.127172 | 0.271171 | 0.343732 | — | — | — |
| cancellation_signal_select.test | LINK | 0.144331 | 0.272854 | 0.339765 | — | — | — |
| cancellation_state.test | LINK | 0.172768 | 0.273265 | 0.339401 | — | — | — |
| cancellation_state_select.test | LINK | 0.214344 | 0.271526 | 0.334137 | — | — | — |
| cancellation_type.test | LINK | 0.162197 | 0.215016 | 0.345206 | — | — | — |
| cancellation_type_select.test | LINK | 0.161793 | 0.212182 | 0.429222 | — | — | — |
| co_composed.test | RUN | 0.162845 | 0.214093 | 0.445068 | 0.001648 | 0.001043 | 0.001345 |
| co_composed_select.test | RUN | 0.162818 | 0.215228 | 0.428845 | 0.001469 | 0.001006 | 0.001369 |
| co_spawn.test | LINK | 0.162802 | 0.217322 | 0.443423 | — | — | — |
| co_spawn_select.test | LINK | 0.159044 | 0.215444 | 0.431336 | — | — | — |
| completion_condition.test | LINK | 0.214449 | 0.533871 | 0.595843 | — | — | — |
| completion_condition_select.test | LINK | 0.209743 | 0.506526 | 0.596940 | — | — | — |
| compose.test | RUN | 1.012120 | 5.174700 | 4.683419 | 0.002292 | 0.002380 | 0.001962 |
| compose_select.test | RUN | 1.013973 | 5.128889 | 4.667070 | 0.001933 | 0.001849 | 0.001495 |
| composed.test | RUN | 0.982698 | 5.012525 | 4.645528 | 0.001866 | 0.001590 | 0.001590 |
| composed_select.test | RUN | 0.947467 | 4.941194 | 4.594233 | 0.001805 | 0.001640 | 0.001430 |
| config.test | RUN | 0.479182 | 3.196761 | 2.000634 | 0.001784 | 0.001649 | 0.001479 |
| config_select.test | RUN | 0.493681 | 3.340350 | 2.399148 | 0.001686 | 0.001699 | 0.001457 |
| connect.test | LINK | 1.822227 | 10.756633 | 9.771178 | — | — | — |
| connect_select.test | LINK | 1.801021 | 10.830661 | 9.839413 | — | — | — |
| connect_pipe.test | RUN | 0.860897 | 4.145166 | 3.620753 | 0.001778 | 0.001793 | 0.001538 |
| connect_pipe_select.test | RUN | 0.886194 | 4.286731 | 3.948978 | 0.001735 | 0.001659 | 0.001673 |
| consign.test | RUN | 0.740747 | 4.037045 | 3.444648 | 0.001724 | 0.001504 | 0.001624 |
| consign_select.test | RUN | 0.753544 | 4.085637 | 3.447908 | 0.001598 | 0.001716 | 0.001548 |
| coroutine.test | LINK | 0.171449 | 0.424665 | 0.505941 | — | — | — |
| coroutine_select.test | LINK | 0.172965 | 0.420284 | 0.486056 | — | — | — |
| deadline_timer.test | RUN | 1.096239 | 5.248760 | 4.820864 | 0.003124 | 0.003120 | 0.002836 |
| deadline_timer_select.test | RUN | 1.098777 | 5.230908 | 4.819843 | 0.003074 | 0.003390 | 0.002662 |
| deferred.test | RUN | 0.181965 | 0.382553 | 0.485085 | 0.001650 | 0.001620 | 0.001464 |
| deferred_select.test | RUN | 0.182518 | 0.388967 | 0.487742 | 0.001460 | 0.001654 | 0.001512 |
| detached.test | LINK | 0.209140 | 0.427108 | 0.542429 | — | — | — |
| detached_select.test | LINK | 0.212321 | 0.426863 | 0.534394 | — | — | — |
| disposition.test | RUN | 0.247239 | 1.003981 | 0.980413 | 0.001346 | 0.001575 | 0.001631 |
| disposition_select.test | RUN | 0.226822 | 0.998698 | 0.976937 | 0.001145 | 0.001558 | 0.001574 |
| error.test | RUN | 0.161421 | 0.993046 | 0.897755 | 0.001202 | 0.001654 | 0.001563 |
| error_select.test | RUN | 0.160701 | 0.981751 | 0.886605 | 0.001169 | 0.001563 | 0.001451 |
| file_base.test | LINK | 0.202209 | 0.815959 | 0.948893 | — | — | — |
| file_base_select.test | LINK | 0.200805 | 0.808374 | 0.843497 | — | — | — |
| fwd_first.test | LINK | 0.470408 | 1.291389 | 1.628664 | — | — | — |
| fwd_last.test | LINK | 0.465209 | 1.104947 | 1.652499 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.168308 | 0.436076 | 0.602242 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.169734 | 0.426045 | 0.615763 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.775912 | 3.851730 | 3.165966 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.754111 | 3.910347 | 3.183752 | — | — | — |
| generic_raw_protocol.test | LINK | 0.752964 | 3.843283 | 3.182167 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.755983 | 3.905225 | 3.217254 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.664951 | 3.252692 | 2.718040 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.649974 | 3.252543 | 2.747713 | — | — | — |
| generic_stream_protocol.test | LINK | 0.709418 | 3.537437 | 2.921006 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.695658 | 3.560699 | 2.957741 | — | — | — |
| high_resolution_timer.test | LINK | 0.293279 | 0.651365 | 0.933669 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.296049 | 0.656754 | 0.965438 | — | — | — |
| immediate.test | LINK | 0.202565 | 0.496789 | 0.565853 | — | — | — |
| immediate_select.test | LINK | 0.201058 | 0.488737 | 0.570027 | — | — | — |
| inline_executor.test | RUN | 0.268117 | 0.769215 | 0.838791 | 0.001141 | 0.001145 | 0.001055 |
| inline_executor_select.test | RUN | 0.248444 | 0.754108 | 0.855719 | 0.001225 | 0.001113 | 0.001058 |
| inline_or_executor.test | RUN | 0.432244 | 2.280367 | 1.616980 | 0.001285 | 0.001151 | 0.001030 |
| inline_or_executor_select.test | RUN | 0.440130 | 2.306093 | 1.805532 | 0.001586 | 0.001128 | 0.001050 |
| io_context.test | RUN | 0.619239 | 3.477103 | 2.811356 | 0.002122 | 0.002062 | 0.002611 |
| io_context_select.test | RUN | 0.639748 | 3.378776 | 2.840202 | 0.002065 | 0.001956 | 0.001962 |
| io_context_strand.test | RUN | 0.567740 | 3.651719 | 2.445509 | 0.002123 | 0.002458 | 0.001835 |
| io_context_strand_select.test | RUN | 0.582548 | 3.683996 | 2.478376 | 0.001936 | 0.002408 | 0.001898 |
| ip_address.test | LINK | 0.216772 | 1.106512 | 0.725036 | — | — | — |
| ip_address_select.test | LINK | 0.211985 | 1.114118 | 0.735495 | — | — | — |
| ip_address_v4.test | LINK | 0.207591 | 1.068832 | 0.800079 | — | — | — |
| ip_address_v4_select.test | LINK | 0.213544 | 1.024620 | 0.809853 | — | — | — |
| ip_address_v6.test | LINK | 0.264037 | 0.942554 | 0.985808 | — | — | — |
| ip_address_v6_select.test | LINK | 0.262397 | 0.947708 | 0.995860 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.183368 | 0.459079 | 0.641198 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.177757 | 0.460680 | 0.644983 | — | — | — |
| ip_basic_resolver.test | LINK | 0.301969 | 0.648712 | 0.934558 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.298584 | 0.677606 | 0.977044 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.100795 | 0.218435 | 0.264652 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.098651 | 0.222541 | 0.270665 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.174655 | 0.452505 | 0.625481 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.178219 | 0.458506 | 0.628509 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.171329 | 0.430829 | 0.606058 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.176457 | 0.433354 | 0.653447 | — | — | — |
| ip_host_name.test | RUN | 0.187403 | 0.578839 | 1.048229 | 0.001194 | 0.001150 | 0.001474 |
| ip_host_name_select.test | RUN | 0.187074 | 0.582207 | 0.797996 | 0.001068 | 0.001104 | 0.001442 |
| ip_icmp.test | RUN | 0.945340 | 6.874639 | 6.997733 | 0.001247 | 0.001659 | 0.001462 |
| ip_icmp_select.test | RUN | 0.926606 | 7.356396 | 6.710969 | 0.001164 | 0.001523 | 0.001462 |
| ip_multicast.test | RUN | 0.534655 | 4.385546 | 4.034786 | 0.001345 | 0.001628 | 0.001574 |
| ip_multicast_select.test | RUN | 0.556729 | 4.390706 | 3.945002 | 0.001226 | 0.001691 | 0.001616 |
| ip_resolver_query_base.test | LINK | 0.117288 | 0.386366 | 0.469080 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.113617 | 0.381211 | 0.468156 | — | — | — |
| ip_tcp.test | RUN | 1.403537 | 12.580584 | 10.563303 | 0.001625 | 0.002330 | 0.002185 |
| ip_tcp_select.test | RUN | 1.405312 | 13.099086 | 10.268520 | 0.001548 | 0.002196 | 0.001995 |
| ip_udp.test | RUN | 1.006991 | 8.995458 | 7.329631 | 0.001319 | 0.001759 | 0.001664 |
| ip_udp_select.test | RUN | 1.004555 | 9.228125 | 7.107587 | 0.001320 | 0.001791 | 0.001696 |
| ip_unicast.test | RUN | 0.487708 | 3.935330 | 3.476838 | 0.001341 | 0.001690 | 0.001599 |
| ip_unicast_select.test | RUN | 0.488232 | 4.038488 | 3.445862 | 0.001211 | 0.001782 | 0.001494 |
| ip_v6_only.test | RUN | 0.498956 | 4.096373 | 3.600960 | 0.001246 | 0.001718 | 0.001504 |
| ip_v6_only_select.test | RUN | 0.505245 | 4.195979 | 3.625296 | 0.001164 | 0.001730 | 0.001556 |
| is_read_buffered.test | RUN | 0.369633 | 1.295961 | 1.992462 | 0.001504 | 0.001572 | 0.001401 |
| is_read_buffered_select.test | RUN | 0.392161 | 1.315822 | 2.006037 | 0.001450 | 0.001608 | 0.001435 |
| is_write_buffered.test | RUN | 0.555809 | 1.298696 | 1.972442 | 0.001600 | 0.001686 | 0.001456 |
| is_write_buffered_select.test | RUN | 0.564377 | 1.317752 | 1.990113 | 0.001434 | 0.001534 | 0.001381 |
| local_basic_endpoint.test | LINK | 0.284825 | 0.707850 | 1.073187 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.283181 | 0.703066 | 1.074307 | — | — | — |
| local_connect_pair.test | LINK | 0.741836 | 4.004135 | 3.356710 | — | — | — |
| local_connect_pair_select.test | LINK | 0.746976 | 4.024997 | 3.329954 | — | — | — |
| local_datagram_protocol.test | LINK | 0.990207 | 5.231259 | 4.645471 | — | — | — |
| local_datagram_protocol_select.test | LINK | 1.004800 | 5.301724 | 4.574279 | — | — | — |
| local_seq_packet_protocol.test | LINK | 1.013998 | 5.099497 | 4.571833 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 1.013633 | 5.227259 | 4.608857 | — | — | — |
| local_stream_protocol.test | LINK | 0.932593 | 4.899462 | 4.396856 | — | — | — |
| local_stream_protocol_select.test | LINK | 0.946081 | 4.975838 | 4.377481 | — | — | — |
| placeholders.test | LINK | 0.171577 | 0.394396 | 0.494183 | — | — | — |
| placeholders_select.test | LINK | 0.175409 | 0.393282 | 0.493784 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.473359 | 1.061068 | 1.448684 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.494775 | 1.136190 | 1.819318 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.479389 | 1.063255 | 1.439977 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.507934 | 1.143292 | 1.795648 | — | — | — |
| posix_descriptor_base.test | LINK | 0.192940 | 0.395989 | 0.481744 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.191512 | 0.397028 | 0.465545 | — | — | — |
| posix_stream_descriptor.test | LINK | 0.961300 | 4.941923 | 4.293232 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 0.975286 | 5.043981 | 4.376590 | — | — | — |
| prepend.test | RUN | 0.736081 | 4.017954 | 3.405855 | 0.001686 | 0.001664 | 0.001550 |
| prepend_select.test | RUN | 0.754738 | 4.115467 | 3.459974 | 0.001590 | 0.001652 | 0.001471 |
| random_access_file.test | LINK | 0.440805 | 0.953970 | 1.136444 | — | — | — |
| random_access_file_select.test | LINK | 0.458610 | 1.024765 | 1.516075 | — | — | — |
| read.test | RUN | 3.934238 | 25.170808 | 20.041703 | 0.002671 | 0.002370 | 0.002360 |
| read_select.test | RUN | 3.995757 | 25.135962 | 20.069738 | 0.002611 | 0.002363 | 0.002134 |
| read_at.test | RUN | 3.931516 | 32.887571 | 27.043088 | 0.002989 | 0.002955 | 0.002724 |
| read_at_select.test | RUN | 3.971375 | 32.898535 | 27.658564 | 0.002848 | 0.003152 | 0.002624 |
| read_until.test | RUN | 1.584881 | 9.789017 | 7.351848 | 0.001832 | 0.002064 | 0.001831 |
| read_until_select.test | RUN | 1.619187 | 9.852808 | 7.719782 | 0.002026 | 0.001828 | 0.001651 |
| readable_pipe.test | LINK | 0.777294 | 4.051998 | 3.341091 | — | — | — |
| readable_pipe_select.test | LINK | 0.812147 | 4.325600 | 3.651174 | — | — | — |
| recycling_allocator.test | RUN | 0.232955 | 0.604321 | 0.697260 | 0.001601 | 0.001671 | 0.001443 |
| recycling_allocator_select.test | RUN | 0.241936 | 0.609472 | 0.720269 | 0.001884 | 0.001622 | 0.001430 |
| redirect_disposition.test | LINK | 1.023393 | 5.718166 | 5.272472 | — | — | — |
| redirect_disposition_select.test | LINK | 1.037688 | 5.622109 | 5.122694 | — | — | — |
| redirect_error.test | LINK | 0.932598 | 4.707982 | 4.482103 | — | — | — |
| redirect_error_select.test | LINK | 0.949189 | 4.722961 | 4.584820 | — | — | — |
| registered_buffer.test | LINK | 0.228923 | 0.509594 | 0.681872 | — | — | — |
| registered_buffer_select.test | LINK | 0.229916 | 0.496086 | 0.628199 | — | — | — |
| signal_set.test | RUN | 0.754812 | 3.941135 | 3.166758 | 0.001770 | 0.001548 | 0.001381 |
| signal_set_select.test | RUN | 0.790613 | 4.130320 | 3.472125 | 0.001838 | 0.001652 | 0.001394 |
| signal_set_base.test | LINK | 0.183260 | 0.393307 | 0.468261 | — | — | — |
| signal_set_base_select.test | LINK | 0.181459 | 0.399065 | 0.474943 | — | — | — |
| socket_base.test | RUN | 1.054426 | 5.837237 | 4.842956 | 0.001740 | 0.001738 | 0.001596 |
| socket_base_select.test | RUN | 1.081191 | 5.727507 | 4.828627 | 0.001822 | 0.001680 | 0.001507 |
| spawn.test | RUN | 1.635583 | 9.479404 | 8.172766 | 0.001916 | 0.001788 | 0.001717 |
| spawn_select.test | RUN | 1.648342 | 9.532083 | 8.222032 | 0.002042 | 0.001975 | 0.001698 |
| static_thread_pool.test | RUN | 0.416364 | 0.927279 | 1.125583 | 0.001662 | 0.001543 | 0.001422 |
| static_thread_pool_select.test | RUN | 0.445038 | 1.001000 | 1.500704 | 0.001702 | 0.001615 | 0.001388 |
| steady_timer.test | LINK | 0.464292 | 1.066903 | 1.632451 | — | — | — |
| steady_timer_select.test | LINK | 0.484209 | 1.095714 | 1.656933 | — | — | — |
| strand.test | RUN | 1.015876 | 5.382487 | 4.977291 | 0.002325 | 0.002470 | 0.002220 |
| strand_select.test | RUN | 1.042481 | 5.357710 | 4.914453 | 0.002049 | 0.002522 | 0.002275 |
| stream_file.test | LINK | 0.449163 | 0.967644 | 1.180971 | — | — | — |
| stream_file_select.test | LINK | 0.469863 | 1.001862 | 1.546024 | — | — | — |
| streambuf.test | RUN | 0.248461 | 0.640802 | 0.820957 | 0.001255 | 0.001117 | 0.001503 |
| streambuf_select.test | RUN | 0.191046 | 0.503154 | 0.829206 | 0.001224 | 0.001246 | 0.001523 |
| system_timer.test | LINK | 0.616530 | 3.228395 | 3.055507 | — | — | — |
| system_timer_select.test | LINK | 0.629158 | 3.206169 | 2.887761 | — | — | — |
| system_context.test | LINK | 0.265335 | 0.566678 | 0.668604 | — | — | — |
| system_context_select.test | LINK | 0.276917 | 0.616058 | 0.865230 | — | — | — |
| system_executor.test | LINK | 0.353923 | 1.852141 | 1.274532 | — | — | — |
| system_executor_select.test | LINK | 0.381513 | 1.834632 | 1.474137 | — | — | — |
| this_coro.test | LINK | 0.103291 | 0.213148 | 0.265791 | — | — | — |
| this_coro_select.test | LINK | 0.100220 | 0.213890 | 0.267550 | — | — | — |
| thread_pool.test | RUN | 0.432173 | 3.146827 | 1.683208 | 0.002538 | 0.002951 | 0.002218 |
| thread_pool_select.test | RUN | 0.437408 | 3.286277 | 1.828593 | 0.002533 | 0.002884 | 0.002218 |
| time_traits.test | LINK | 0.222915 | 0.755863 | 0.625596 | — | — | — |
| time_traits_select.test | LINK | 0.217755 | 0.745544 | 0.638877 | — | — | — |
| ts_buffer.test | LINK | 0.215687 | 0.810937 | 0.855678 | — | — | — |
| ts_buffer_select.test | LINK | 0.216183 | 0.818418 | 0.982648 | — | — | — |
| ts_executor.test | LINK | 0.307619 | 1.119008 | 1.468468 | — | — | — |
| ts_executor_select.test | LINK | 0.322094 | 1.201785 | 1.860601 | — | — | — |
| ts_internet.test | LINK | 0.339911 | 1.231169 | 1.930731 | — | — | — |
| ts_internet_select.test | LINK | 0.347379 | 1.281292 | 1.928260 | — | — | — |
| ts_io_context.test | LINK | 0.270537 | 0.928741 | 1.120660 | — | — | — |
| ts_io_context_select.test | LINK | 0.279067 | 1.014291 | 1.497481 | — | — | — |
| ts_net.test | LINK | 0.409914 | 1.483342 | 2.346966 | — | — | — |
| ts_net_select.test | LINK | 0.414445 | 1.508634 | 2.387429 | — | — | — |
| ts_netfwd.test | LINK | 0.411839 | 1.478328 | 2.342130 | — | — | — |
| ts_netfwd_select.test | LINK | 0.412483 | 1.527474 | 2.396189 | — | — | — |
| ts_socket.test | LINK | 0.333589 | 1.170438 | 1.815418 | — | — | — |
| ts_socket_select.test | LINK | 0.336097 | 1.207345 | 1.867189 | — | — | — |
| ts_timer.test | LINK | 0.296355 | 1.041484 | 1.598731 | — | — | — |
| ts_timer_select.test | LINK | 0.298044 | 1.086107 | 1.615580 | — | — | — |
| use_awaitable.test | LINK | 0.101200 | 0.360685 | 0.446191 | — | — | — |
| use_awaitable_select.test | LINK | 0.099110 | 0.354004 | 0.425122 | — | — | — |
| wait_traits.test | LINK | 0.101533 | 0.355270 | 0.444349 | — | — | — |
| wait_traits_select.test | LINK | 0.098714 | 0.353911 | 0.431788 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.099137 | 0.356612 | 0.442190 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.105028 | 0.355599 | 0.435429 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.102487 | 0.356196 | 0.443799 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.162026 | 0.354027 | 0.447897 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.162643 | 0.353194 | 0.423539 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.131772 | 0.360168 | 0.443767 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.159304 | 0.351700 | 0.445108 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.160135 | 0.356447 | 0.431237 | — | — | — |
| windows_object_handle.test | LINK | 0.440545 | 0.949000 | 1.142911 | — | — | — |
| windows_object_handle_select.test | LINK | 0.462440 | 1.005402 | 1.506379 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.457797 | 0.999628 | 1.270615 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.492206 | 1.070716 | 1.610980 | — | — | — |
| windows_random_access_handle.test | LINK | 0.436433 | 0.950114 | 1.150735 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.472539 | 1.010910 | 1.507839 | — | — | — |
| windows_stream_handle.test | LINK | 0.447805 | 0.955899 | 1.162317 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.465506 | 1.023010 | 1.508035 | — | — | — |
| writable_pipe.test | LINK | 0.789455 | 4.018697 | 3.475358 | — | — | — |
| writable_pipe_select.test | LINK | 0.824290 | 4.211591 | 3.735481 | — | — | — |
| write.test | RUN | 3.813281 | 21.043942 | 19.756595 | 0.002572 | 0.002331 | 0.002400 |
| write_select.test | RUN | 3.839572 | 20.964804 | 19.778547 | 0.002584 | 0.002285 | 0.002130 |
| write_at.test | RUN | 4.028727 | 28.657349 | 25.333723 | 0.001817 | 0.002758 | 0.002594 |
| write_at_select.test | RUN | 4.054879 | 28.931394 | 25.832562 | 0.002854 | 0.002673 | 0.002680 |
| any_executor.test | RUN | 1.268983 | 9.752445 | 7.946224 | 0.002250 | 0.002205 | 0.002260 |
| blocking.test | RUN | 2.542161 | 12.416459 | 16.559912 | 0.005243 | 0.004973 | 0.005011 |
| blocking_adaptation.test | RUN | 1.238781 | 5.522881 | 7.493386 | 0.002872 | 0.003247 | 0.003012 |
| context_as.test | RUN | 0.650304 | 3.749568 | 2.413693 | 0.001782 | 0.001767 | 0.001722 |
| executor.test | RUN | 0.180833 | 0.358686 | 0.459786 | 0.001744 | 0.001370 | 0.001407 |
| inline_exception_handling.test | RUN | 2.522742 | 11.477104 | 15.929186 | 0.005091 | 0.003264 | 0.003145 |
| invocable_archetype.test | RUN | 0.166839 | 0.371817 | 0.458505 | 0.001477 | 0.001678 | 0.001408 |
| mapping.test | RUN | 2.113975 | 11.840805 | 16.332250 | 0.003343 | 0.003452 | 0.004027 |
| outstanding_work.test | RUN | 1.138532 | 5.196867 | 7.214939 | 0.003174 | 0.003123 | 0.002482 |
| prefer_only.test | RUN | 0.381539 | 2.169551 | 1.600256 | 0.001798 | 0.001594 | 0.001414 |
| relationship.test | RUN | 1.028219 | 4.366942 | 6.133953 | 0.002045 | 0.002094 | 0.001929 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.990× | 0.994×, 0.986× | 0.992× |
| clang | 0.980× | 0.975×, 0.985× | 1.008× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1359 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52742335248).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 4 | 0.001622s | 0.001587s | 0.001599s | byte equality observed |
| any_completion_executor_select.test | 8 | 0.001591s | 0.001565s | 0.001612s | byte equality observed |
| any_completion_handler.test | 10 | 0.001314s | 0.001314s | 0.001276s | byte equality observed |
| any_completion_handler_select.test | 6 | 0.001330s | 0.001297s | 0.001246s | byte equality observed |
| any_io_executor.test | 4 | 0.001584s | 0.001576s | 0.001471s | byte equality observed |
| any_io_executor_select.test | 3 | 0.001591s | 0.001609s | 0.001623s | byte equality observed |
| append.test | 9 | 0.001245s | 0.001243s | 0.001194s | byte equality observed |
| append_select.test | 10 | 0.001228s | 0.001221s | 0.001214s | byte equality observed |
| as_tuple.test | 9 | 0.001317s | 0.001306s | 0.001288s | byte equality observed |
| as_tuple_select.test | 8 | 0.001260s | 0.001268s | 0.001248s | byte equality observed |
| bind_allocator.test | 1 | 0.001987s | 0.001742s | 0.001627s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001506s | 0.001530s | 0.001387s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.001037s | 0.001025s | 0.001034s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.000988s | 0.000983s | 0.000966s | byte equality observed |
| bind_executor.test | 1 | 0.001549s | 0.001812s | 0.001661s | byte equality observed |
| bind_executor_select.test | 1 | 0.002064s | 0.001959s | 0.001703s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.001132s | 0.001154s | 0.001170s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.001087s | 0.001092s | 0.001093s | byte equality observed |
| buffer.test | 10 | 0.001002s | 0.000975s | 0.001007s | byte equality observed |
| buffer_select.test | 10 | 0.000994s | 0.001009s | 0.001001s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001230s | 0.001264s | 0.001267s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.001251s | 0.001206s | 0.001216s | byte equality observed |
| buffered_stream.test | 10 | 0.001215s | 0.001234s | 0.001282s | byte equality observed |
| buffered_stream_select.test | 10 | 0.001228s | 0.001261s | 0.001182s | byte equality observed |
| buffered_write_stream.test | 10 | 0.001236s | 0.001199s | 0.001257s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.001212s | 0.001217s | 0.001194s | byte equality observed |
| buffers_iterator.test | 10 | 0.000989s | 0.000976s | 0.000991s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.000955s | 0.000972s | 0.000932s | byte equality observed |
| cancel_after.test | 1 | 0.003805s | 0.003690s | 0.003402s | byte equality observed |
| cancel_after_select.test | 1 | 0.003285s | 0.002982s | 0.002930s | byte equality observed |
| cancel_at.test | 1 | 0.004082s | 0.003793s | 0.003595s | byte equality observed |
| cancel_at_select.test | 1 | 0.004013s | 0.003803s | 0.003570s | byte equality observed |
| co_composed.test | 10 | 0.001116s | 0.001105s | 0.001108s | byte equality observed |
| co_composed_select.test | 10 | 0.001038s | 0.000985s | 0.001048s | byte equality observed |
| compose.test | 1 | 0.001638s | 0.001723s | 0.001567s | byte equality observed |
| compose_select.test | 1 | 0.001591s | 0.001366s | 0.001366s | byte equality observed |
| composed.test | 1 | 0.002028s | 0.002133s | 0.001992s | byte equality observed |
| composed_select.test | 1 | 0.001710s | 0.001698s | 0.001707s | byte equality observed |
| config.test | 10 | 0.001178s | 0.001205s | 0.001167s | byte equality observed |
| config_select.test | 10 | 0.001127s | 0.001110s | 0.001122s | byte equality observed |
| connect_pipe.test | 10 | 0.001043s | 0.001057s | 0.001048s | byte equality observed |
| connect_pipe_select.test | 10 | 0.001107s | 0.001030s | 0.001068s | byte equality observed |
| consign.test | 10 | 0.001057s | 0.001062s | 0.001027s | byte equality observed |
| consign_select.test | 10 | 0.001009s | 0.001033s | 0.001010s | byte equality observed |
| deadline_timer.test | 1 | 0.002300s | 0.002309s | 0.002289s | byte equality observed |
| deadline_timer_select.test | 1 | 0.002199s | 0.002100s | 0.002038s | byte equality observed |
| deferred.test | 10 | 0.001007s | 0.001047s | 0.001019s | byte equality observed |
| deferred_select.test | 10 | 0.000880s | 0.000899s | 0.000892s | byte equality observed |
| disposition.test | 10 | 0.000926s | 0.000933s | 0.000933s | byte equality observed |
| disposition_select.test | 10 | 0.000920s | 0.000929s | 0.000939s | byte equality observed |
| error.test | 10 | 0.000909s | 0.000917s | 0.000910s | byte equality observed |
| error_select.test | 10 | 0.000903s | 0.000912s | 0.000906s | byte equality observed |
| inline_executor.test | 10 | 0.000915s | 0.000903s | 0.000911s | byte equality observed |
| inline_executor_select.test | 10 | 0.000910s | 0.000899s | 0.000907s | byte equality observed |
| inline_or_executor.test | 10 | 0.000921s | 0.000912s | 0.000900s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.000924s | 0.000910s | 0.000900s | byte equality observed |
| io_context.test | 1 | 0.002292s | 0.001998s | 0.001949s | byte equality observed |
| io_context_select.test | 1 | 0.002194s | 0.002170s | 0.002201s | byte equality observed |
| io_context_strand.test | 1 | 0.002292s | 0.002368s | 0.002620s | byte equality observed |
| io_context_strand_select.test | 1 | 0.001999s | 0.001985s | 0.002066s | byte equality observed |
| ip_host_name.test | 10 | 0.001028s | 0.001028s | 0.001028s | byte equality observed |
| ip_host_name_select.test | 10 | 0.000898s | 0.000895s | 0.000881s | byte equality observed |
| ip_icmp.test | 10 | 0.000926s | 0.000937s | 0.000906s | byte equality observed |
| ip_icmp_select.test | 10 | 0.000925s | 0.000928s | 0.000908s | byte equality observed |
| ip_multicast.test | 10 | 0.000986s | 0.000986s | 0.000979s | byte equality observed |
| ip_multicast_select.test | 10 | 0.000972s | 0.000970s | 0.000962s | byte equality observed |
| ip_tcp.test | 10 | 0.001267s | 0.001260s | 0.001262s | byte equality observed |
| ip_tcp_select.test | 10 | 0.001218s | 0.001223s | 0.001186s | byte equality observed |
| ip_udp.test | 10 | 0.000997s | 0.000994s | 0.000990s | byte equality observed |
| ip_udp_select.test | 10 | 0.000977s | 0.000991s | 0.000990s | byte equality observed |
| ip_unicast.test | 10 | 0.000947s | 0.000964s | 0.000955s | byte equality observed |
| ip_unicast_select.test | 10 | 0.000943s | 0.000949s | 0.000947s | byte equality observed |
| ip_v6_only.test | 10 | 0.000963s | 0.000970s | 0.000955s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.000946s | 0.000948s | 0.000927s | byte equality observed |
| is_read_buffered.test | 10 | 0.000894s | 0.000870s | 0.000872s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.000891s | 0.000879s | 0.000873s | byte equality observed |
| is_write_buffered.test | 10 | 0.000889s | 0.000870s | 0.000869s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.000888s | 0.000872s | 0.000869s | byte equality observed |
| prepend.test | 10 | 0.000942s | 0.000966s | 0.000933s | byte equality observed |
| prepend_select.test | 10 | 0.000930s | 0.000987s | 0.000908s | byte equality observed |
| read.test | 10 | 0.001340s | 0.001379s | 0.001284s | byte equality observed |
| read_at.test | 10 | 0.001754s | 0.001863s | 0.001616s | byte equality observed |
| read_at_select.test | 10 | 0.001770s | 0.001863s | 0.001607s | byte equality observed |
| read_select.test | 10 | 0.001443s | 0.001421s | 0.001283s | byte equality observed |
| read_until.test | 10 | 0.001158s | 0.001168s | 0.001125s | byte equality observed |
| read_until_select.test | 10 | 0.001180s | 0.001162s | 0.001161s | byte equality observed |
| recycling_allocator.test | 10 | 0.000991s | 0.000975s | 0.001036s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.000974s | 0.000998s | 0.000969s | byte equality observed |
| signal_set.test | 10 | 0.000979s | 0.001017s | 0.001024s | byte equality observed |
| signal_set_select.test | 10 | 0.000996s | 0.001009s | 0.000991s | byte equality observed |
| socket_base.test | 10 | 0.001059s | 0.001085s | 0.001085s | byte equality observed |
| socket_base_select.test | 10 | 0.001084s | 0.001060s | 0.001070s | byte equality observed |
| spawn.test | 10 | 0.001176s | 0.001158s | 0.001173s | byte equality observed |
| spawn_select.test | 10 | 0.001212s | 0.001202s | 0.001201s | byte equality observed |
| static_thread_pool.test | 10 | 0.000974s | 0.000938s | 0.000981s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.000958s | 0.000922s | 0.000939s | byte equality observed |
| strand.test | 1 | 0.001927s | 0.002194s | 0.001909s | byte equality observed |
| strand_select.test | 1 | 0.001599s | 0.001657s | 0.001628s | byte equality observed |
| streambuf.test | 10 | 0.001110s | 0.001115s | 0.001105s | byte equality observed |
| streambuf_select.test | 10 | 0.001037s | 0.001039s | 0.001037s | byte equality observed |
| thread_pool.test | 8 | 0.002205s | 0.002177s | 0.002231s | byte equality observed |
| thread_pool_select.test | 9 | 0.002180s | 0.002168s | 0.002213s | byte equality observed |
| write.test | 10 | 0.001484s | 0.001457s | 0.001464s | byte equality observed |
| write_at.test | 10 | 0.001618s | 0.001565s | 0.001574s | byte equality observed |
| write_at_select.test | 10 | 0.001594s | 0.001603s | 0.001597s | byte equality observed |
| write_select.test | 10 | 0.001456s | 0.001446s | 0.001429s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52742335248).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
