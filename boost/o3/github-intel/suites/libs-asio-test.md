# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.581679 | 3.462040 | 2.941277 | 0.001994 | 0.002015 | 0.001471 |
| any_completion_executor_select.test | RUN | 0.581041 | 3.475550 | 3.064850 | 0.001855 | 0.001774 | 0.001746 |
| any_completion_handler.test | RUN | 0.606313 | 3.168945 | 2.646326 | 0.001423 | 0.001381 | 0.001285 |
| any_completion_handler_select.test | RUN | 0.609945 | 3.225986 | 2.887758 | 0.001444 | 0.001337 | 0.001358 |
| any_io_executor.test | RUN | 0.600202 | 3.690156 | 3.253675 | 0.001876 | 0.001756 | 0.001870 |
| any_io_executor_select.test | RUN | 0.613670 | 3.629025 | 3.295206 | 0.001446 | 0.001748 | 0.001447 |
| append.test | RUN | 0.512769 | 2.967069 | 2.383332 | 0.001223 | 0.001545 | 0.001250 |
| append_select.test | RUN | 0.519611 | 3.053980 | 2.401554 | 0.001264 | 0.001554 | 0.001210 |
| as_tuple.test | RUN | 0.673967 | 3.596430 | 3.335319 | 0.001349 | 0.001439 | 0.001299 |
| as_tuple_select.test | RUN | 0.676698 | 3.535955 | 3.316568 | 0.001474 | 0.001527 | 0.001104 |
| associated_allocator.test | LINK | 0.131483 | 0.283918 | 0.346379 | — | — | — |
| associated_allocator_select.test | LINK | 0.127024 | 0.285331 | 0.352003 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.137453 | 0.307812 | 0.372165 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.141076 | 0.310188 | 0.380568 | — | — | — |
| associated_executor.test | LINK | 0.209559 | 0.551189 | 0.623729 | — | — | — |
| associated_executor_select.test | LINK | 0.207604 | 0.544577 | 0.621887 | — | — | — |
| associated_immediate_executor.test | LINK | 0.187721 | 0.509439 | 0.562005 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.191824 | 0.510659 | 0.564119 | — | — | — |
| associator.test | LINK | 0.105089 | 0.239637 | 0.293609 | — | — | — |
| associator_select.test | LINK | 0.104009 | 0.238127 | 0.291076 | — | — | — |
| awaitable.test | LINK | 0.104335 | 0.244575 | 0.289073 | — | — | — |
| awaitable_select.test | LINK | 0.104660 | 0.236709 | 0.290060 | — | — | — |
| basic_datagram_socket.test | LINK | 0.324923 | 0.769116 | 1.096944 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.330491 | 0.780324 | 1.121519 | — | — | — |
| basic_deadline_timer.test | LINK | 0.384247 | 0.909374 | 1.256121 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.395742 | 0.922428 | 1.276134 | — | — | — |
| basic_file.test | LINK | 0.101855 | 0.237589 | 0.286802 | — | — | — |
| basic_file_select.test | LINK | 0.105729 | 0.244024 | 0.289316 | — | — | — |
| basic_random_access_file.test | LINK | 0.105827 | 0.239715 | 0.289204 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.104780 | 0.240142 | 0.290832 | — | — | — |
| basic_raw_socket.test | LINK | 0.332071 | 0.773244 | 1.102402 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.334841 | 0.788812 | 1.116662 | — | — | — |
| basic_readable_pipe.test | LINK | 0.318050 | 0.736057 | 0.943106 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.329819 | 0.784656 | 1.145106 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.328618 | 0.768076 | 1.082446 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.329455 | 0.787404 | 1.116144 | — | — | — |
| basic_signal_set.test | LINK | 0.300839 | 0.710879 | 0.852768 | — | — | — |
| basic_signal_set_select.test | LINK | 0.315875 | 0.764947 | 1.059400 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.336661 | 0.772170 | 1.105938 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.345305 | 0.781482 | 1.129204 | — | — | — |
| basic_stream_file.test | LINK | 0.105187 | 0.244481 | 0.288580 | — | — | — |
| basic_stream_file_select.test | LINK | 0.104432 | 0.247292 | 0.291328 | — | — | — |
| basic_stream_socket.test | LINK | 0.331719 | 0.772302 | 1.092725 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.336847 | 0.787118 | 1.120593 | — | — | — |
| basic_streambuf.test | LINK | 0.159052 | 0.351558 | 0.426221 | — | — | — |
| basic_streambuf_select.test | LINK | 0.160702 | 0.355526 | 0.425584 | — | — | — |
| basic_waitable_timer.test | LINK | 0.311212 | 0.732635 | 1.013856 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.315906 | 0.748870 | 1.038228 | — | — | — |
| basic_writable_pipe.test | LINK | 0.311714 | 0.743102 | 0.944311 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.324826 | 0.775661 | 1.160797 | — | — | — |
| bind_allocator.test | RUN | 0.551998 | 2.995151 | 2.581546 | 0.001990 | 0.001856 | 0.001157 |
| bind_allocator_select.test | RUN | 0.560046 | 3.060351 | 2.549791 | 0.001580 | 0.001786 | 0.001538 |
| bind_cancellation_slot.test | RUN | 0.564408 | 3.033471 | 2.677290 | 0.000937 | 0.001055 | 0.000899 |
| bind_cancellation_slot_select.test | RUN | 0.576842 | 3.055070 | 2.527745 | 0.000906 | 0.000967 | 0.000900 |
| bind_executor.test | RUN | 0.383726 | 2.069457 | 1.648688 | 0.001620 | 0.001662 | 0.001538 |
| bind_executor_select.test | RUN | 0.390258 | 2.097271 | 1.617613 | 0.001409 | 0.001569 | 0.001361 |
| bind_immediate_executor.test | RUN | 0.284710 | 1.713232 | 1.056177 | 0.000970 | 0.000981 | 0.000875 |
| bind_immediate_executor_select.test | RUN | 0.291834 | 1.671059 | 1.154554 | 0.000970 | 0.000939 | 0.000831 |
| buffer.test | RUN | 0.184677 | 0.706380 | 0.609830 | 0.000906 | 0.000961 | 0.000788 |
| buffer_select.test | RUN | 0.183515 | 0.701084 | 0.606356 | 0.000895 | 0.000915 | 0.000804 |
| buffer_registration.test | LINK | 0.130843 | 0.346012 | 0.354325 | — | — | — |
| buffer_registration_select.test | LINK | 0.130460 | 0.345176 | 0.353162 | — | — | — |
| buffered_read_stream.test | RUN | 0.654032 | 4.694857 | 3.584964 | 0.001176 | 0.001693 | 0.001521 |
| buffered_read_stream_select.test | RUN | 0.667001 | 4.735447 | 3.691095 | 0.001183 | 0.001660 | 0.001467 |
| buffered_stream.test | RUN | 0.941171 | 7.367070 | 6.643559 | 0.001785 | 0.002010 | 0.001599 |
| buffered_stream_select.test | RUN | 0.972225 | 7.493518 | 6.413827 | 0.001678 | 0.001752 | 0.001542 |
| buffered_write_stream.test | RUN | 1.143835 | 6.401956 | 5.700041 | 0.001632 | 0.001816 | 0.001643 |
| buffered_write_stream_select.test | RUN | 1.160418 | 6.488919 | 5.471988 | 0.001520 | 0.001595 | 0.001573 |
| buffers_iterator.test | RUN | 0.280665 | 0.564804 | 0.882640 | 0.001312 | 0.001315 | 0.001239 |
| buffers_iterator_select.test | RUN | 0.274825 | 0.558850 | 0.877938 | 0.001180 | 0.001321 | 0.001137 |
| cancel_after.test | RUN | 0.898133 | 4.967845 | 4.027844 | 0.003577 | 0.003628 | 0.003072 |
| cancel_after_select.test | RUN | 0.905279 | 4.981736 | 4.007825 | 0.003466 | 0.003777 | 0.002733 |
| cancel_at.test | RUN | 0.798601 | 4.371518 | 4.001528 | 0.003126 | 0.003190 | 0.002606 |
| cancel_at_select.test | RUN | 0.775155 | 4.370618 | 3.974278 | 0.002686 | 0.002993 | 0.002345 |
| cancellation_signal.test | LINK | 0.092291 | 0.203447 | 0.301432 | — | — | — |
| cancellation_signal_select.test | LINK | 0.094337 | 0.201869 | 0.309271 | — | — | — |
| cancellation_state.test | LINK | 0.095013 | 0.202800 | 0.371789 | — | — | — |
| cancellation_state_select.test | LINK | 0.112386 | 0.206458 | 0.371836 | — | — | — |
| cancellation_type.test | LINK | 0.108877 | 0.160561 | 0.297460 | — | — | — |
| cancellation_type_select.test | LINK | 0.102563 | 0.160661 | 0.290951 | — | — | — |
| co_composed.test | RUN | 0.105565 | 0.160439 | 0.295489 | 0.001325 | 0.000924 | 0.001187 |
| co_composed_select.test | RUN | 0.107532 | 0.162363 | 0.291291 | 0.001073 | 0.000909 | 0.001183 |
| co_spawn.test | LINK | 0.108552 | 0.162259 | 0.290949 | — | — | — |
| co_spawn_select.test | LINK | 0.107373 | 0.239232 | 0.291871 | — | — | — |
| completion_condition.test | LINK | 0.134440 | 0.371122 | 0.399587 | — | — | — |
| completion_condition_select.test | LINK | 0.136461 | 0.374335 | 0.396167 | — | — | — |
| compose.test | RUN | 0.702369 | 3.827059 | 3.362455 | 0.001850 | 0.001788 | 0.001477 |
| compose_select.test | RUN | 0.707445 | 3.738365 | 3.313867 | 0.001617 | 0.001528 | 0.001491 |
| composed.test | RUN | 0.693605 | 3.746355 | 3.257167 | 0.001466 | 0.001615 | 0.001099 |
| composed_select.test | RUN | 0.680853 | 3.726008 | 3.245478 | 0.001341 | 0.001469 | 0.001211 |
| config.test | RUN | 0.359251 | 2.415694 | 1.442351 | 0.001251 | 0.001484 | 0.001190 |
| config_select.test | RUN | 0.371978 | 2.528382 | 1.609203 | 0.001350 | 0.001362 | 0.001166 |
| connect.test | LINK | 1.250844 | 8.106444 | 6.831348 | — | — | — |
| connect_select.test | LINK | 1.250481 | 8.069859 | 6.895664 | — | — | — |
| connect_pipe.test | RUN | 0.589457 | 3.032976 | 2.565578 | 0.001534 | 0.001566 | 0.001275 |
| connect_pipe_select.test | RUN | 0.613810 | 3.141395 | 2.705796 | 0.001216 | 0.001532 | 0.001130 |
| consign.test | RUN | 0.500000 | 2.954467 | 2.325799 | 0.001457 | 0.001344 | 0.001209 |
| consign_select.test | RUN | 0.517346 | 3.006718 | 2.306606 | 0.001159 | 0.001356 | 0.001192 |
| coroutine.test | LINK | 0.112691 | 0.285084 | 0.316863 | — | — | — |
| coroutine_select.test | LINK | 0.112526 | 0.284274 | 0.321881 | — | — | — |
| deadline_timer.test | RUN | 0.758332 | 3.910350 | 3.369332 | 0.002728 | 0.003401 | 0.002458 |
| deadline_timer_select.test | RUN | 0.766675 | 3.879631 | 3.362811 | 0.002872 | 0.002898 | 0.002187 |
| deferred.test | RUN | 0.116061 | 0.261917 | 0.313792 | 0.001370 | 0.001294 | 0.001033 |
| deferred_select.test | RUN | 0.121772 | 0.265012 | 0.314840 | 0.001145 | 0.001252 | 0.001066 |
| detached.test | LINK | 0.131367 | 0.291934 | 0.344223 | — | — | — |
| detached_select.test | LINK | 0.131233 | 0.297237 | 0.343384 | — | — | — |
| disposition.test | RUN | 0.177842 | 0.708404 | 0.658303 | 0.000994 | 0.001281 | 0.001148 |
| disposition_select.test | RUN | 0.138473 | 0.703292 | 0.650050 | 0.001049 | 0.001522 | 0.001120 |
| error.test | RUN | 0.118669 | 0.678208 | 0.600757 | 0.000949 | 0.001259 | 0.001091 |
| error_select.test | RUN | 0.117989 | 0.676407 | 0.588440 | 0.000949 | 0.001229 | 0.001092 |
| file_base.test | LINK | 0.145078 | 0.555651 | 0.628886 | — | — | — |
| file_base_select.test | LINK | 0.145469 | 0.556435 | 0.581061 | — | — | — |
| fwd_first.test | LINK | 0.330198 | 0.968430 | 1.107652 | — | — | — |
| fwd_last.test | LINK | 0.330439 | 0.849124 | 1.110378 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.122883 | 0.323116 | 0.403176 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.121696 | 0.321328 | 0.398376 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.561192 | 3.016859 | 2.365830 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.556012 | 3.121365 | 2.346152 | — | — | — |
| generic_raw_protocol.test | LINK | 0.558171 | 3.019255 | 2.358066 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.549631 | 3.113124 | 2.337005 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.486626 | 2.554226 | 2.017834 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.481144 | 2.586142 | 2.003180 | — | — | — |
| generic_stream_protocol.test | LINK | 0.515651 | 2.750278 | 2.161973 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.516194 | 2.817898 | 2.159779 | — | — | — |
| high_resolution_timer.test | LINK | 0.211492 | 0.477703 | 0.631081 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.215123 | 0.494543 | 0.648804 | — | — | — |
| immediate.test | LINK | 0.145066 | 0.369316 | 0.388161 | — | — | — |
| immediate_select.test | LINK | 0.144236 | 0.371067 | 0.386879 | — | — | — |
| inline_executor.test | RUN | 0.179127 | 0.583869 | 0.586068 | 0.000950 | 0.000991 | 0.000853 |
| inline_executor_select.test | RUN | 0.179176 | 0.581599 | 0.584453 | 0.000975 | 0.000986 | 0.000854 |
| inline_or_executor.test | RUN | 0.309119 | 1.771843 | 1.178645 | 0.000944 | 0.000990 | 0.000905 |
| inline_or_executor_select.test | RUN | 0.314651 | 1.826331 | 1.278152 | 0.000944 | 0.001041 | 0.000831 |
| io_context.test | RUN | 0.455903 | 2.722393 | 2.057560 | 0.001951 | 0.002098 | 0.001740 |
| io_context_select.test | RUN | 0.458975 | 2.684553 | 2.038995 | 0.001600 | 0.001866 | 0.001545 |
| io_context_strand.test | RUN | 0.422328 | 2.330576 | 1.797644 | 0.001852 | 0.001682 | 0.001732 |
| io_context_strand_select.test | RUN | 0.426163 | 2.297953 | 1.802143 | 0.001544 | 0.001730 | 0.001472 |
| ip_address.test | LINK | 0.153436 | 0.518313 | 0.764554 | — | — | — |
| ip_address_select.test | LINK | 0.151813 | 0.519392 | 0.754106 | — | — | — |
| ip_address_v4.test | LINK | 0.155949 | 0.552885 | 0.896272 | — | — | — |
| ip_address_v4_select.test | LINK | 0.155838 | 0.555270 | 0.889709 | — | — | — |
| ip_address_v6.test | LINK | 0.191337 | 0.720263 | 1.104644 | — | — | — |
| ip_address_v6_select.test | LINK | 0.191094 | 0.717547 | 1.094464 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.128868 | 0.342391 | 0.708757 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.128965 | 0.341050 | 0.695871 | — | — | — |
| ip_basic_resolver.test | LINK | 0.216212 | 0.488930 | 1.056695 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.219956 | 0.502858 | 1.075089 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.074079 | 0.236173 | 0.292446 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.073611 | 0.162543 | 0.290535 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.129980 | 0.480815 | 0.681628 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.130743 | 0.487585 | 0.677597 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.123499 | 0.489457 | 0.655815 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.123510 | 0.477680 | 0.643154 | — | — | — |
| ip_host_name.test | RUN | 0.135131 | 0.659660 | 0.739297 | 0.000963 | 0.001357 | 0.001084 |
| ip_host_name_select.test | RUN | 0.135084 | 0.665381 | 0.732866 | 0.000900 | 0.001275 | 0.001155 |
| ip_icmp.test | RUN | 0.700200 | 6.383154 | 5.025620 | 0.000990 | 0.001652 | 0.001191 |
| ip_icmp_select.test | RUN | 0.698957 | 6.559423 | 4.896119 | 0.000924 | 0.001422 | 0.001247 |
| ip_multicast.test | RUN | 0.392247 | 3.181306 | 2.790965 | 0.001112 | 0.001469 | 0.001224 |
| ip_multicast_select.test | RUN | 0.402239 | 3.162247 | 2.739712 | 0.001048 | 0.001441 | 0.001352 |
| ip_resolver_query_base.test | LINK | 0.085812 | 0.266256 | 0.316633 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.083784 | 0.264103 | 0.314065 | — | — | — |
| ip_tcp.test | RUN | 1.075141 | 9.555115 | 7.730988 | 0.001194 | 0.002016 | 0.001673 |
| ip_tcp_select.test | RUN | 1.065142 | 9.963319 | 7.529957 | 0.001292 | 0.002062 | 0.001758 |
| ip_udp.test | RUN | 0.763399 | 6.752693 | 5.297880 | 0.001095 | 0.001592 | 0.001214 |
| ip_udp_select.test | RUN | 0.751135 | 6.947602 | 5.178007 | 0.001102 | 0.001310 | 0.001396 |
| ip_unicast.test | RUN | 0.361131 | 2.919865 | 2.463566 | 0.001066 | 0.001458 | 0.001145 |
| ip_unicast_select.test | RUN | 0.363262 | 2.944818 | 2.427655 | 0.001008 | 0.001399 | 0.001267 |
| ip_v6_only.test | RUN | 0.369305 | 2.999391 | 2.542924 | 0.001107 | 0.001604 | 0.001287 |
| ip_v6_only_select.test | RUN | 0.378152 | 3.080862 | 2.530942 | 0.000983 | 0.001298 | 0.001113 |
| is_read_buffered.test | RUN | 0.250204 | 0.870375 | 1.297203 | 0.000921 | 0.001353 | 0.001219 |
| is_read_buffered_select.test | RUN | 0.252410 | 0.909597 | 1.334915 | 0.000894 | 0.001228 | 0.001064 |
| is_write_buffered.test | RUN | 0.250200 | 0.881502 | 1.262963 | 0.000963 | 0.001324 | 0.001043 |
| is_write_buffered_select.test | RUN | 0.258196 | 0.899197 | 1.288854 | 0.000915 | 0.001348 | 0.001062 |
| local_basic_endpoint.test | LINK | 0.125303 | 0.497703 | 0.658729 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.124160 | 0.493690 | 0.654751 | — | — | — |
| local_connect_pair.test | LINK | 0.341965 | 2.942834 | 2.338342 | — | — | — |
| local_connect_pair_select.test | LINK | 0.348877 | 2.919668 | 2.276584 | — | — | — |
| local_datagram_protocol.test | LINK | 0.474035 | 3.850878 | 3.275515 | — | — | — |
| local_datagram_protocol_select.test | LINK | 0.484967 | 3.874139 | 3.230419 | — | — | — |
| local_seq_packet_protocol.test | LINK | 0.492228 | 3.800159 | 3.245486 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 0.494268 | 3.860118 | 3.250205 | — | — | — |
| local_stream_protocol.test | LINK | 0.446460 | 3.611544 | 3.072702 | — | — | — |
| local_stream_protocol_select.test | LINK | 0.458613 | 3.640341 | 3.038479 | — | — | — |
| placeholders.test | LINK | 0.080901 | 0.260389 | 0.317495 | — | — | — |
| placeholders_select.test | LINK | 0.080426 | 0.259262 | 0.308049 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.222508 | 0.738241 | 0.954122 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.228161 | 0.782494 | 1.153713 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.221299 | 0.753828 | 0.960019 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.233740 | 0.778881 | 1.149990 | — | — | — |
| posix_descriptor_base.test | LINK | 0.086904 | 0.279967 | 0.316333 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.084233 | 0.271136 | 0.315046 | — | — | — |
| posix_stream_descriptor.test | LINK | 0.459280 | 3.674185 | 3.032376 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 0.466773 | 3.719219 | 3.084922 | — | — | — |
| prepend.test | RUN | 0.520545 | 2.933907 | 2.375756 | 0.001332 | 0.001529 | 0.001201 |
| prepend_select.test | RUN | 0.526889 | 2.981303 | 2.351056 | 0.001440 | 0.001278 | 0.001220 |
| random_access_file.test | LINK | 0.298068 | 0.657490 | 0.767739 | — | — | — |
| random_access_file_select.test | LINK | 0.312791 | 0.711988 | 0.962269 | — | — | — |
| read.test | RUN | 2.613580 | 18.920918 | 13.639721 | 0.001875 | 0.001886 | 0.001732 |
| read_select.test | RUN | 2.636178 | 18.752405 | 13.793857 | 0.001751 | 0.001779 | 0.001650 |
| read_at.test | RUN | 2.555110 | 24.809738 | 18.272127 | 0.002070 | 0.002558 | 0.002084 |
| read_at_select.test | RUN | 2.549134 | 24.645661 | 18.421111 | 0.002321 | 0.002388 | 0.002010 |
| read_until.test | RUN | 1.134780 | 7.320334 | 5.278570 | 0.001457 | 0.001651 | 0.001376 |
| read_until_select.test | RUN | 1.149455 | 7.437420 | 5.465354 | 0.001472 | 0.001324 | 0.001522 |
| readable_pipe.test | LINK | 0.551311 | 2.999861 | 2.441658 | — | — | — |
| readable_pipe_select.test | LINK | 0.565863 | 3.107986 | 2.561667 | — | — | — |
| recycling_allocator.test | RUN | 0.159751 | 0.426645 | 0.475308 | 0.001299 | 0.001535 | 0.001131 |
| recycling_allocator_select.test | RUN | 0.160213 | 0.420218 | 0.473038 | 0.001395 | 0.001499 | 0.001201 |
| redirect_disposition.test | LINK | 0.709797 | 4.235783 | 3.709458 | — | — | — |
| redirect_disposition_select.test | LINK | 0.720899 | 4.171585 | 3.691228 | — | — | — |
| redirect_error.test | LINK | 0.650313 | 3.459679 | 3.225681 | — | — | — |
| redirect_error_select.test | LINK | 0.659294 | 3.469852 | 3.196203 | — | — | — |
| registered_buffer.test | LINK | 0.154494 | 0.343337 | 0.431339 | — | — | — |
| registered_buffer_select.test | LINK | 0.158104 | 0.342093 | 0.427595 | — | — | — |
| signal_set.test | RUN | 0.529742 | 2.954957 | 2.275346 | 0.001422 | 0.001318 | 0.001237 |
| signal_set_select.test | RUN | 0.551804 | 3.079233 | 2.501881 | 0.001378 | 0.001465 | 0.001313 |
| signal_set_base.test | LINK | 0.123247 | 0.274137 | 0.302485 | — | — | — |
| signal_set_base_select.test | LINK | 0.125501 | 0.267401 | 0.309980 | — | — | — |
| socket_base.test | RUN | 0.678930 | 4.365730 | 3.391235 | 0.001514 | 0.001543 | 0.001330 |
| socket_base_select.test | RUN | 0.685958 | 4.248952 | 3.378298 | 0.001569 | 0.001511 | 0.001437 |
| spawn.test | RUN | 1.151843 | 7.258623 | 5.875327 | 0.001516 | 0.002000 | 0.001514 |
| spawn_select.test | RUN | 1.161534 | 7.242102 | 5.875698 | 0.001806 | 0.001834 | 0.001458 |
| static_thread_pool.test | RUN | 0.290558 | 0.669018 | 0.759289 | 0.001212 | 0.001326 | 0.001153 |
| static_thread_pool_select.test | RUN | 0.299672 | 0.708880 | 0.974815 | 0.001239 | 0.001439 | 0.001253 |
| steady_timer.test | LINK | 0.321094 | 0.718984 | 1.051024 | — | — | — |
| steady_timer_select.test | LINK | 0.329857 | 0.741636 | 1.072689 | — | — | — |
| strand.test | RUN | 0.721004 | 4.048250 | 3.552338 | 0.002150 | 0.002298 | 0.001873 |
| strand_select.test | RUN | 0.733938 | 4.037854 | 3.394254 | 0.001812 | 0.002286 | 0.001997 |
| stream_file.test | LINK | 0.296914 | 0.595636 | 0.777950 | — | — | — |
| stream_file_select.test | LINK | 0.311430 | 0.579784 | 0.973141 | — | — | — |
| streambuf.test | RUN | 0.186932 | 0.372547 | 0.549093 | 0.000982 | 0.000938 | 0.001201 |
| streambuf_select.test | RUN | 0.149020 | 0.374426 | 0.551825 | 0.001001 | 0.000930 | 0.001255 |
| system_timer.test | LINK | 0.455890 | 2.580424 | 2.203063 | — | — | — |
| system_timer_select.test | LINK | 0.462886 | 2.538092 | 2.031818 | — | — | — |
| system_context.test | LINK | 0.194762 | 0.434955 | 0.475957 | — | — | — |
| system_context_select.test | LINK | 0.200299 | 0.468004 | 0.595906 | — | — | — |
| system_executor.test | LINK | 0.267081 | 1.462744 | 0.959837 | — | — | — |
| system_executor_select.test | LINK | 0.278208 | 1.423430 | 1.069943 | — | — | — |
| this_coro.test | LINK | 0.074865 | 0.162503 | 0.184128 | — | — | — |
| this_coro_select.test | LINK | 0.073592 | 0.161499 | 0.190563 | — | — | — |
| thread_pool.test | RUN | 0.316430 | 1.890237 | 1.263410 | 0.001685 | 0.001688 | 0.001611 |
| thread_pool_select.test | RUN | 0.323681 | 1.904675 | 1.366339 | 0.001642 | 0.002029 | 0.001489 |
| time_traits.test | LINK | 0.160662 | 0.508048 | 0.374932 | — | — | — |
| time_traits_select.test | LINK | 0.160408 | 0.470252 | 0.373451 | — | — | — |
| ts_buffer.test | LINK | 0.156320 | 0.578228 | 0.399056 | — | — | — |
| ts_buffer_select.test | LINK | 0.155715 | 0.586136 | 0.399417 | — | — | — |
| ts_executor.test | LINK | 0.225309 | 0.808799 | 0.633827 | — | — | — |
| ts_executor_select.test | LINK | 0.235451 | 0.855969 | 0.750910 | — | — | — |
| ts_internet.test | LINK | 0.244351 | 0.897269 | 0.875527 | — | — | — |
| ts_internet_select.test | LINK | 0.248002 | 0.912635 | 1.268426 | — | — | — |
| ts_io_context.test | LINK | 0.195708 | 0.673980 | 0.765766 | — | — | — |
| ts_io_context_select.test | LINK | 0.207795 | 0.715493 | 0.968810 | — | — | — |
| ts_net.test | LINK | 0.292668 | 1.067799 | 1.552416 | — | — | — |
| ts_net_select.test | LINK | 0.300057 | 1.082999 | 1.580663 | — | — | — |
| ts_netfwd.test | LINK | 0.291317 | 1.060965 | 1.549745 | — | — | — |
| ts_netfwd_select.test | LINK | 0.297322 | 1.089337 | 1.581888 | — | — | — |
| ts_socket.test | LINK | 0.240435 | 0.839715 | 1.184351 | — | — | — |
| ts_socket_select.test | LINK | 0.244528 | 0.852971 | 1.220219 | — | — | — |
| ts_timer.test | LINK | 0.212157 | 0.742240 | 1.013982 | — | — | — |
| ts_timer_select.test | LINK | 0.213788 | 0.752085 | 1.063775 | — | — | — |
| use_awaitable.test | LINK | 0.070547 | 0.251164 | 0.289379 | — | — | — |
| use_awaitable_select.test | LINK | 0.071708 | 0.242858 | 0.284846 | — | — | — |
| wait_traits.test | LINK | 0.071421 | 0.247237 | 0.296005 | — | — | — |
| wait_traits_select.test | LINK | 0.073239 | 0.246909 | 0.291554 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.071881 | 0.248652 | 0.287414 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.072465 | 0.244187 | 0.285956 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.071303 | 0.240557 | 0.292231 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.071568 | 0.243073 | 0.292896 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.069194 | 0.241150 | 0.288703 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.071044 | 0.247124 | 0.286240 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.070044 | 0.245613 | 0.287357 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.071850 | 0.239043 | 0.285616 | — | — | — |
| windows_object_handle.test | LINK | 0.201009 | 0.684950 | 0.784524 | — | — | — |
| windows_object_handle_select.test | LINK | 0.210447 | 0.712854 | 0.984270 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.210643 | 0.710505 | 0.859679 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.218223 | 0.766096 | 1.076098 | — | — | — |
| windows_random_access_handle.test | LINK | 0.202023 | 0.683248 | 0.787270 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.207303 | 0.729114 | 0.981048 | — | — | — |
| windows_stream_handle.test | LINK | 0.199974 | 0.678585 | 0.780713 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.206111 | 0.719558 | 0.986961 | — | — | — |
| writable_pipe.test | LINK | 0.387301 | 3.031506 | 2.515566 | — | — | — |
| writable_pipe_select.test | LINK | 0.449918 | 3.148446 | 2.635937 | — | — | — |
| write.test | RUN | 2.565329 | 15.935551 | 13.795549 | 0.001890 | 0.001863 | 0.001829 |
| write_select.test | RUN | 2.588715 | 15.893903 | 13.932775 | 0.001776 | 0.001779 | 0.001694 |
| write_at.test | RUN | 2.525734 | 21.325011 | 17.582034 | 0.001873 | 0.002056 | 0.001865 |
| write_at_select.test | RUN | 2.537980 | 21.422101 | 17.631682 | 0.002185 | 0.002200 | 0.001941 |
| any_executor.test | RUN | 0.816000 | 7.139862 | 5.655711 | 0.001731 | 0.002416 | 0.001613 |
| blocking.test | RUN | 1.515916 | 9.130023 | 11.472926 | 0.003274 | 0.003499 | 0.003288 |
| blocking_adaptation.test | RUN | 0.769295 | 3.942701 | 5.261234 | 0.002100 | 0.002355 | 0.002116 |
| context_as.test | RUN | 0.441364 | 2.719933 | 1.754690 | 0.001440 | 0.001702 | 0.001394 |
| executor.test | RUN | 0.112225 | 0.254026 | 0.312579 | 0.001242 | 0.001404 | 0.001254 |
| inline_exception_handling.test | RUN | 1.500744 | 8.389512 | 11.414424 | 0.003330 | 0.002340 | 0.002344 |
| invocable_archetype.test | RUN | 0.109411 | 0.248606 | 0.293758 | 0.001201 | 0.001318 | 0.001129 |
| mapping.test | RUN | 1.491415 | 8.806392 | 11.244095 | 0.002252 | 0.002484 | 0.002440 |
| outstanding_work.test | RUN | 0.687300 | 3.598113 | 4.891620 | 0.002040 | 0.002292 | 0.002199 |
| prefer_only.test | RUN | 0.241617 | 1.463875 | 1.090868 | 0.001212 | 0.001360 | 0.001241 |
| relationship.test | RUN | 0.464174 | 3.503300 | 4.728412 | 0.001520 | 0.002142 | 0.002162 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.987× | 0.988×, 0.986× | 1.005× |
| clang | 0.999×† | 0.970×, 1.029× | 0.976× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52540867917).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 10 | 0.001214s | 0.001209s | 0.001229s | byte equality observed |
| any_completion_executor_select.test | 4 | 0.001202s | 0.001215s | 0.001240s | byte equality observed |
| any_completion_handler.test | 6 | 0.001018s | 0.001029s | 0.001008s | byte equality observed |
| any_completion_handler_select.test | 10 | 0.001016s | 0.001010s | 0.001004s | byte equality observed |
| any_io_executor.test | 8 | 0.001216s | 0.001226s | 0.001232s | byte equality observed |
| any_io_executor_select.test | 10 | 0.001200s | 0.001212s | 0.001216s | byte equality observed |
| append.test | 10 | 0.000966s | 0.000976s | 0.000958s | byte equality observed |
| append_select.test | 10 | 0.000953s | 0.000963s | 0.000929s | byte equality observed |
| as_tuple.test | 10 | 0.001033s | 0.001036s | 0.001037s | byte equality observed |
| as_tuple_select.test | 10 | 0.000959s | 0.000978s | 0.000967s | byte equality observed |
| bind_allocator.test | 1 | 0.001390s | 0.001374s | 0.001461s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001160s | 0.001154s | 0.001159s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.000863s | 0.000879s | 0.000817s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.000797s | 0.000813s | 0.000777s | byte equality observed |
| bind_executor.test | 1 | 0.001413s | 0.001347s | 0.001427s | byte equality observed |
| bind_executor_select.test | 1 | 0.001536s | 0.001475s | 0.001486s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.000885s | 0.000907s | 0.000884s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.000863s | 0.000879s | 0.000844s | byte equality observed |
| buffer.test | 10 | 0.000830s | 0.000812s | 0.000806s | byte equality observed |
| buffer_select.test | 10 | 0.000809s | 0.000819s | 0.000814s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001031s | 0.001043s | 0.001042s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.001011s | 0.001033s | 0.001026s | byte equality observed |
| buffered_stream.test | 10 | 0.001030s | 0.001032s | 0.000991s | byte equality observed |
| buffered_stream_select.test | 10 | 0.001006s | 0.001007s | 0.000998s | byte equality observed |
| buffered_write_stream.test | 10 | 0.001011s | 0.001015s | 0.001023s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.000997s | 0.000998s | 0.001026s | byte equality observed |
| buffers_iterator.test | 10 | 0.000815s | 0.000804s | 0.000806s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.000789s | 0.000765s | 0.000792s | byte equality observed |
| cancel_after.test | 1 | 0.002957s | 0.002515s | 0.003108s | byte equality observed |
| cancel_after_select.test | 1 | 0.002525s | 0.002294s | 0.002628s | byte equality observed |
| cancel_at.test | 1 | 0.003004s | 0.002621s | 0.003249s | byte equality observed |
| cancel_at_select.test | 1 | 0.002815s | 0.002579s | 0.003041s | byte equality observed |
| co_composed.test | 10 | 0.000844s | 0.000842s | 0.000859s | byte equality observed |
| co_composed_select.test | 10 | 0.000766s | 0.000787s | 0.000823s | byte equality observed |
| compose.test | 1 | 0.001509s | 0.001362s | 0.001556s | byte equality observed |
| compose_select.test | 1 | 0.001187s | 0.001089s | 0.001178s | byte equality observed |
| composed.test | 1 | 0.001649s | 0.001569s | 0.001760s | byte equality observed |
| composed_select.test | 1 | 0.001403s | 0.001277s | 0.001342s | byte equality observed |
| config.test | 10 | 0.000875s | 0.000894s | 0.000902s | byte equality observed |
| config_select.test | 10 | 0.000865s | 0.000869s | 0.000875s | byte equality observed |
| connect_pipe.test | 9 | 0.000909s | 0.000906s | 0.000883s | byte equality observed |
| connect_pipe_select.test | 10 | 0.000880s | 0.000876s | 0.000861s | byte equality observed |
| consign.test | 10 | 0.000879s | 0.000895s | 0.000862s | byte equality observed |
| consign_select.test | 10 | 0.000813s | 0.000831s | 0.000806s | byte equality observed |
| deadline_timer.test | 1 | 0.002179s | 0.002034s | 0.002280s | byte equality observed |
| deadline_timer_select.test | 1 | 0.001875s | 0.001805s | 0.001973s | byte equality observed |
| deferred.test | 10 | 0.000804s | 0.000773s | 0.000823s | byte equality observed |
| deferred_select.test | 10 | 0.000745s | 0.000741s | 0.000745s | byte equality observed |
| disposition.test | 10 | 0.000784s | 0.000790s | 0.000789s | byte equality observed |
| disposition_select.test | 10 | 0.000780s | 0.000789s | 0.000776s | byte equality observed |
| error.test | 10 | 0.000763s | 0.000766s | 0.000752s | byte equality observed |
| error_select.test | 10 | 0.000763s | 0.000764s | 0.000753s | byte equality observed |
| inline_executor.test | 10 | 0.000766s | 0.000757s | 0.000766s | byte equality observed |
| inline_executor_select.test | 10 | 0.000754s | 0.000765s | 0.000768s | byte equality observed |
| inline_or_executor.test | 10 | 0.000768s | 0.000779s | 0.000761s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.000760s | 0.000777s | 0.000772s | byte equality observed |
| io_context.test | 1 | 0.001793s | 0.001690s | 0.001827s | byte equality observed |
| io_context_select.test | 1 | 0.001819s | 0.001662s | 0.002074s | byte equality observed |
| io_context_strand.test | 1 | 0.001998s | 0.002021s | 0.002078s | byte equality observed |
| io_context_strand_select.test | 1 | 0.001651s | 0.001671s | 0.001772s | byte equality observed |
| ip_host_name.test | 10 | 0.000846s | 0.000836s | 0.000833s | byte equality observed |
| ip_host_name_select.test | 10 | 0.000764s | 0.000749s | 0.000761s | byte equality observed |
| ip_icmp.test | 10 | 0.000787s | 0.000782s | 0.000768s | byte equality observed |
| ip_icmp_select.test | 10 | 0.000777s | 0.000770s | 0.000766s | byte equality observed |
| ip_multicast.test | 10 | 0.000847s | 0.000839s | 0.000847s | byte equality observed |
| ip_multicast_select.test | 10 | 0.000826s | 0.000823s | 0.000819s | byte equality observed |
| ip_tcp.test | 10 | 0.001043s | 0.001039s | 0.001035s | byte equality observed |
| ip_tcp_select.test | 10 | 0.001008s | 0.001019s | 0.001002s | byte equality observed |
| ip_udp.test | 10 | 0.000851s | 0.000853s | 0.000838s | byte equality observed |
| ip_udp_select.test | 10 | 0.000844s | 0.000850s | 0.000848s | byte equality observed |
| ip_unicast.test | 10 | 0.000807s | 0.000811s | 0.000806s | byte equality observed |
| ip_unicast_select.test | 10 | 0.000802s | 0.000806s | 0.000796s | byte equality observed |
| ip_v6_only.test | 10 | 0.000813s | 0.000805s | 0.000804s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.000801s | 0.000795s | 0.000797s | byte equality observed |
| is_read_buffered.test | 10 | 0.000753s | 0.000734s | 0.000733s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.000750s | 0.000735s | 0.000730s | byte equality observed |
| is_write_buffered.test | 10 | 0.000751s | 0.000730s | 0.000751s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.000747s | 0.000739s | 0.000747s | byte equality observed |
| prepend.test | 10 | 0.000805s | 0.000817s | 0.000798s | byte equality observed |
| prepend_select.test | 10 | 0.000785s | 0.000819s | 0.000781s | byte equality observed |
| read.test | 10 | 0.001101s | 0.001136s | 0.001070s | byte equality observed |
| read_at.test | 10 | 0.001324s | 0.001431s | 0.001302s | byte equality observed |
| read_at_select.test | 10 | 0.001341s | 0.001471s | 0.001301s | byte equality observed |
| read_select.test | 10 | 0.001143s | 0.001158s | 0.001060s | byte equality observed |
| read_until.test | 10 | 0.000974s | 0.000950s | 0.000880s | byte equality observed |
| read_until_select.test | 10 | 0.000971s | 0.000937s | 0.000893s | byte equality observed |
| recycling_allocator.test | 10 | 0.000836s | 0.000803s | 0.000841s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.000801s | 0.000824s | 0.000823s | byte equality observed |
| signal_set.test | 10 | 0.000849s | 0.000854s | 0.000826s | byte equality observed |
| signal_set_select.test | 10 | 0.000832s | 0.000834s | 0.000781s | byte equality observed |
| socket_base.test | 10 | 0.000909s | 0.000892s | 0.000881s | byte equality observed |
| socket_base_select.test | 10 | 0.000899s | 0.000885s | 0.000859s | byte equality observed |
| spawn.test | 10 | 0.000979s | 0.000976s | 0.000967s | byte equality observed |
| spawn_select.test | 10 | 0.000976s | 0.000972s | 0.000962s | byte equality observed |
| static_thread_pool.test | 10 | 0.000813s | 0.000802s | 0.000825s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.000800s | 0.000794s | 0.000843s | byte equality observed |
| strand.test | 1 | 0.001685s | 0.001672s | 0.001753s | byte equality observed |
| strand_select.test | 1 | 0.001451s | 0.001435s | 0.001556s | byte equality observed |
| streambuf.test | 10 | 0.000860s | 0.000871s | 0.000857s | byte equality observed |
| streambuf_select.test | 10 | 0.000843s | 0.000845s | 0.000838s | byte equality observed |
| thread_pool.test | 10 | 0.001594s | 0.001536s | 0.001523s | byte equality observed |
| thread_pool_select.test | 10 | 0.001537s | 0.001565s | 0.001540s | byte equality observed |
| write.test | 10 | 0.001190s | 0.001185s | 0.001186s | byte equality observed |
| write_at.test | 10 | 0.001286s | 0.001320s | 0.001277s | byte equality observed |
| write_at_select.test | 10 | 0.001315s | 0.001297s | 0.001255s | byte equality observed |
| write_select.test | 10 | 0.001179s | 0.001126s | 0.001178s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52540867917).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
