# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.667961 | 3.751560 | 3.544087 | 0.002345 | 0.002574 | 0.002261 |
| any_completion_executor_select.test | RUN | 0.684351 | 3.749866 | 3.693327 | 0.002425 | 0.002428 | 0.002375 |
| any_completion_handler.test | RUN | 0.729276 | 3.382490 | 3.318894 | 0.001968 | 0.001787 | 0.002011 |
| any_completion_handler_select.test | RUN | 0.724957 | 3.485800 | 3.592187 | 0.001820 | 0.002032 | 0.001922 |
| any_io_executor.test | RUN | 0.716809 | 4.009416 | 3.778417 | 0.002323 | 0.002465 | 0.002307 |
| any_io_executor_select.test | RUN | 0.720678 | 4.035046 | 4.049252 | 0.001987 | 0.002379 | 0.002092 |
| append.test | RUN | 0.606372 | 3.182477 | 2.847422 | 0.001496 | 0.002032 | 0.001932 |
| append_select.test | RUN | 0.621132 | 3.320109 | 2.926218 | 0.001894 | 0.001778 | 0.001812 |
| as_tuple.test | RUN | 0.774351 | 3.852344 | 4.107733 | 0.001858 | 0.001970 | 0.001834 |
| as_tuple_select.test | RUN | 0.773610 | 3.827415 | 4.116765 | 0.001542 | 0.001708 | 0.001705 |
| associated_allocator.test | LINK | 0.168603 | 0.357090 | 0.439518 | — | — | — |
| associated_allocator_select.test | LINK | 0.177372 | 0.346631 | 0.461881 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.183553 | 0.382936 | 0.494348 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.181953 | 0.389035 | 0.497173 | — | — | — |
| associated_executor.test | LINK | 0.265657 | 0.650461 | 0.841675 | — | — | — |
| associated_executor_select.test | LINK | 0.265864 | 0.642070 | 0.807540 | — | — | — |
| associated_immediate_executor.test | LINK | 0.247955 | 0.588945 | 0.729283 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.252677 | 0.596337 | 0.724335 | — | — | — |
| associator.test | LINK | 0.135927 | 0.279966 | 0.381897 | — | — | — |
| associator_select.test | LINK | 0.138379 | 0.289161 | 0.393091 | — | — | — |
| awaitable.test | LINK | 0.140377 | 0.286828 | 0.377239 | — | — | — |
| awaitable_select.test | LINK | 0.138791 | 0.276318 | 0.395086 | — | — | — |
| basic_datagram_socket.test | LINK | 0.407418 | 0.886034 | 1.451405 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.414433 | 0.904450 | 1.439229 | — | — | — |
| basic_deadline_timer.test | LINK | 0.487475 | 1.047974 | 1.638781 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.494135 | 1.068913 | 1.640969 | — | — | — |
| basic_file.test | LINK | 0.142197 | 0.292409 | 0.379385 | — | — | — |
| basic_file_select.test | LINK | 0.140374 | 0.283185 | 0.379271 | — | — | — |
| basic_random_access_file.test | LINK | 0.140351 | 0.279962 | 0.385869 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.141228 | 0.273835 | 0.383551 | — | — | — |
| basic_raw_socket.test | LINK | 0.411163 | 0.901229 | 1.440145 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.427963 | 0.922667 | 1.508073 | — | — | — |
| basic_readable_pipe.test | LINK | 0.405793 | 0.860382 | 1.226619 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.416903 | 0.917796 | 1.502271 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.413500 | 0.880973 | 1.429286 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.429239 | 0.911075 | 1.462843 | — | — | — |
| basic_signal_set.test | LINK | 0.393963 | 0.836276 | 1.137722 | — | — | — |
| basic_signal_set_select.test | LINK | 0.409565 | 0.866774 | 1.383343 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.408063 | 0.911002 | 1.469924 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.424525 | 0.938781 | 1.494877 | — | — | — |
| basic_stream_file.test | LINK | 0.137979 | 0.308205 | 0.352993 | — | — | — |
| basic_stream_file_select.test | LINK | 0.138722 | 0.294226 | 0.354530 | — | — | — |
| basic_stream_socket.test | LINK | 0.408925 | 0.888058 | 1.441688 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.423871 | 0.897307 | 1.471238 | — | — | — |
| basic_streambuf.test | LINK | 0.208968 | 0.424173 | 0.572689 | — | — | — |
| basic_streambuf_select.test | LINK | 0.217569 | 0.413274 | 0.577489 | — | — | — |
| basic_waitable_timer.test | LINK | 0.396613 | 0.827231 | 1.371722 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.402365 | 0.853113 | 1.405247 | — | — | — |
| basic_writable_pipe.test | LINK | 0.402444 | 0.844487 | 1.227566 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.418953 | 0.895167 | 1.508684 | — | — | — |
| bind_allocator.test | RUN | 0.654557 | 3.204021 | 3.196263 | 0.002104 | 0.002188 | 0.001983 |
| bind_allocator_select.test | RUN | 0.679712 | 3.211151 | 3.153668 | 0.001701 | 0.002232 | 0.001472 |
| bind_cancellation_slot.test | RUN | 0.672189 | 3.194364 | 3.224270 | 0.001505 | 0.001460 | 0.001442 |
| bind_cancellation_slot_select.test | RUN | 0.685435 | 3.265310 | 3.088461 | 0.001345 | 0.001440 | 0.001379 |
| bind_executor.test | RUN | 0.466646 | 2.248268 | 1.961868 | 0.002044 | 0.002036 | 0.002034 |
| bind_executor_select.test | RUN | 0.484850 | 2.273538 | 1.933958 | 0.001855 | 0.001882 | 0.001892 |
| bind_immediate_executor.test | RUN | 0.339757 | 1.859206 | 1.213881 | 0.001397 | 0.001357 | 0.001570 |
| bind_immediate_executor_select.test | RUN | 0.349837 | 1.809120 | 1.362708 | 0.001364 | 0.001415 | 0.001404 |
| buffer.test | RUN | 0.222650 | 0.788751 | 0.761891 | 0.001308 | 0.001258 | 0.001279 |
| buffer_select.test | RUN | 0.222998 | 0.779410 | 0.751215 | 0.001322 | 0.001322 | 0.001282 |
| buffer_registration.test | LINK | 0.171053 | 0.398235 | 0.449436 | — | — | — |
| buffer_registration_select.test | LINK | 0.170617 | 0.398325 | 0.451347 | — | — | — |
| buffered_read_stream.test | RUN | 0.746220 | 4.999036 | 4.641800 | 0.001762 | 0.002064 | 0.002174 |
| buffered_read_stream_select.test | RUN | 0.753690 | 5.028233 | 4.657907 | 0.001781 | 0.002282 | 0.002174 |
| buffered_stream.test | RUN | 1.158842 | 7.648922 | 7.338581 | 0.001925 | 0.002322 | 0.002270 |
| buffered_stream_select.test | RUN | 1.218414 | 7.708730 | 7.331084 | 0.002272 | 0.002324 | 0.002320 |
| buffered_write_stream.test | RUN | 1.255027 | 6.631973 | 6.633296 | 0.002074 | 0.002282 | 0.002232 |
| buffered_write_stream_select.test | RUN | 1.262112 | 6.674883 | 6.366430 | 0.002219 | 0.002103 | 0.002310 |
| buffers_iterator.test | RUN | 0.345135 | 0.635034 | 1.080207 | 0.001594 | 0.001699 | 0.001726 |
| buffers_iterator_select.test | RUN | 0.331826 | 0.642061 | 1.080415 | 0.001716 | 0.001865 | 0.001688 |
| cancel_after.test | RUN | 1.013488 | 5.126820 | 4.851210 | 0.003664 | 0.003924 | 0.003580 |
| cancel_after_select.test | RUN | 1.018978 | 5.034882 | 4.835120 | 0.003400 | 0.003746 | 0.003546 |
| cancel_at.test | RUN | 1.015497 | 4.504651 | 4.422548 | 0.003231 | 0.003461 | 0.003440 |
| cancel_at_select.test | RUN | 1.016431 | 4.458517 | 4.429082 | 0.003286 | 0.003240 | 0.003336 |
| cancellation_signal.test | LINK | 0.140876 | 0.241070 | 0.283421 | — | — | — |
| cancellation_signal_select.test | LINK | 0.178721 | 0.239548 | 0.285883 | — | — | — |
| cancellation_state.test | LINK | 0.181568 | 0.241112 | 0.287144 | — | — | — |
| cancellation_state_select.test | LINK | 0.187601 | 0.235060 | 0.363697 | — | — | — |
| cancellation_type.test | LINK | 0.131641 | 0.189264 | 0.292850 | — | — | — |
| cancellation_type_select.test | LINK | 0.139464 | 0.186733 | 0.368453 | — | — | — |
| co_composed.test | RUN | 0.138768 | 0.188062 | 0.346347 | 0.001502 | 0.001334 | 0.001665 |
| co_composed_select.test | RUN | 0.140339 | 0.185227 | 0.372300 | 0.001571 | 0.001353 | 0.001529 |
| co_spawn.test | LINK | 0.141000 | 0.237441 | 0.342819 | — | — | — |
| co_spawn_select.test | LINK | 0.139103 | 0.209134 | 0.364380 | — | — | — |
| completion_condition.test | LINK | 0.181431 | 0.416630 | 0.485328 | — | — | — |
| completion_condition_select.test | LINK | 0.179237 | 0.415166 | 0.486870 | — | — | — |
| compose.test | RUN | 0.805288 | 4.031313 | 3.943737 | 0.002357 | 0.002168 | 0.001967 |
| compose_select.test | RUN | 0.810563 | 3.974427 | 3.940664 | 0.002184 | 0.002228 | 0.001818 |
| composed.test | RUN | 0.809003 | 3.946071 | 3.902336 | 0.002082 | 0.001927 | 0.001952 |
| composed_select.test | RUN | 0.791268 | 3.909668 | 3.835182 | 0.001782 | 0.001828 | 0.001862 |
| config.test | RUN | 0.364119 | 2.561210 | 1.638954 | 0.001759 | 0.001818 | 0.001819 |
| config_select.test | RUN | 0.487914 | 2.615055 | 2.010210 | 0.001978 | 0.001398 | 0.001705 |
| connect.test | LINK | 1.427383 | 8.351141 | 8.290809 | — | — | — |
| connect_select.test | LINK | 1.403481 | 8.337134 | 8.297940 | — | — | — |
| connect_pipe.test | RUN | 0.704054 | 3.187722 | 3.109260 | 0.001948 | 0.002034 | 0.002230 |
| connect_pipe_select.test | RUN | 0.723480 | 3.309671 | 3.287278 | 0.001866 | 0.001886 | 0.001837 |
| consign.test | RUN | 0.605577 | 3.114715 | 2.764355 | 0.001841 | 0.001854 | 0.001891 |
| consign_select.test | RUN | 0.621187 | 3.174535 | 2.701988 | 0.001896 | 0.001931 | 0.001533 |
| coroutine.test | LINK | 0.154765 | 0.327239 | 0.421274 | — | — | — |
| coroutine_select.test | LINK | 0.147491 | 0.328474 | 0.395032 | — | — | — |
| deadline_timer.test | RUN | 0.886489 | 4.074451 | 4.041406 | 0.002968 | 0.002707 | 0.002731 |
| deadline_timer_select.test | RUN | 0.896410 | 4.041697 | 4.008616 | 0.003050 | 0.003152 | 0.002884 |
| deferred.test | RUN | 0.156446 | 0.313514 | 0.395663 | 0.001511 | 0.001779 | 0.001635 |
| deferred_select.test | RUN | 0.162575 | 0.313214 | 0.383224 | 0.001707 | 0.001888 | 0.001647 |
| detached.test | LINK | 0.181494 | 0.341990 | 0.431489 | — | — | — |
| detached_select.test | LINK | 0.171639 | 0.345203 | 0.430929 | — | — | — |
| disposition.test | RUN | 0.228227 | 0.787848 | 0.809409 | 0.001518 | 0.001798 | 0.001827 |
| disposition_select.test | RUN | 0.164270 | 0.786664 | 0.797956 | 0.001438 | 0.001856 | 0.001772 |
| error.test | RUN | 0.152629 | 0.760446 | 0.705465 | 0.001436 | 0.001744 | 0.001787 |
| error_select.test | RUN | 0.150506 | 0.752020 | 0.709793 | 0.001478 | 0.001816 | 0.001772 |
| file_base.test | LINK | 0.191723 | 0.624752 | 0.771131 | — | — | — |
| file_base_select.test | LINK | 0.189367 | 0.621601 | 0.652219 | — | — | — |
| fwd_first.test | LINK | 0.453865 | 0.891552 | 1.400097 | — | — | — |
| fwd_last.test | LINK | 0.450388 | 0.938250 | 1.392579 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.164443 | 0.373213 | 0.508268 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.159800 | 0.377012 | 0.500093 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.638357 | 3.206474 | 2.727000 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.621685 | 3.367497 | 2.682327 | — | — | — |
| generic_raw_protocol.test | LINK | 0.640908 | 3.207597 | 2.741129 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.625192 | 3.327118 | 2.726788 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.555337 | 2.731838 | 2.332802 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.546282 | 2.788090 | 2.312148 | — | — | — |
| generic_stream_protocol.test | LINK | 0.594565 | 2.937342 | 2.501975 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.582633 | 3.023112 | 2.482779 | — | — | — |
| high_resolution_timer.test | LINK | 0.268160 | 0.558304 | 0.776999 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.267661 | 0.571606 | 0.808220 | — | — | — |
| immediate.test | LINK | 0.187277 | 0.427144 | 0.488128 | — | — | — |
| immediate_select.test | LINK | 0.185591 | 0.426663 | 0.488332 | — | — | — |
| inline_executor.test | RUN | 0.225721 | 0.656611 | 0.721709 | 0.001431 | 0.001354 | 0.001302 |
| inline_executor_select.test | RUN | 0.224802 | 0.651489 | 0.726975 | 0.001375 | 0.001371 | 0.001261 |
| inline_or_executor.test | RUN | 0.371955 | 1.921932 | 1.381904 | 0.001424 | 0.001332 | 0.001347 |
| inline_or_executor_select.test | RUN | 0.374859 | 1.967738 | 1.515100 | 0.001370 | 0.001383 | 0.001359 |
| io_context.test | RUN | 0.529831 | 2.928649 | 2.390194 | 0.002260 | 0.002176 | 0.002208 |
| io_context_select.test | RUN | 0.532398 | 2.853216 | 2.399780 | 0.002067 | 0.002033 | 0.002009 |
| io_context_strand.test | RUN | 0.484187 | 2.468186 | 2.084133 | 0.002197 | 0.002178 | 0.002284 |
| io_context_strand_select.test | RUN | 0.491397 | 2.453848 | 2.086700 | 0.002090 | 0.002056 | 0.002030 |
| ip_address.test | LINK | 0.189348 | 0.578755 | 0.601320 | — | — | — |
| ip_address_select.test | LINK | 0.194527 | 0.586676 | 0.602733 | — | — | — |
| ip_address_v4.test | LINK | 0.195386 | 0.612615 | 0.661313 | — | — | — |
| ip_address_v4_select.test | LINK | 0.194829 | 0.608071 | 0.665813 | — | — | — |
| ip_address_v6.test | LINK | 0.231234 | 0.796060 | 0.817560 | — | — | — |
| ip_address_v6_select.test | LINK | 0.231086 | 0.798263 | 0.816625 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.169959 | 0.392202 | 0.525748 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.168404 | 0.392290 | 0.525855 | — | — | — |
| ip_basic_resolver.test | LINK | 0.266252 | 0.564516 | 1.056625 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.272129 | 0.575580 | 1.195549 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.094880 | 0.187199 | 0.395365 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.095431 | 0.186123 | 0.396416 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.169761 | 0.383278 | 0.886271 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.166459 | 0.381789 | 0.909331 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.163910 | 0.367893 | 0.872886 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.159433 | 0.367877 | 0.853526 | — | — | — |
| ip_host_name.test | RUN | 0.174321 | 0.543251 | 0.956465 | 0.001295 | 0.001266 | 0.001701 |
| ip_host_name_select.test | RUN | 0.172061 | 0.499977 | 0.976806 | 0.001338 | 0.001724 | 0.001642 |
| ip_icmp.test | RUN | 0.778087 | 6.637831 | 5.815269 | 0.001369 | 0.001831 | 0.001421 |
| ip_icmp_select.test | RUN | 0.770394 | 6.809223 | 5.629115 | 0.001363 | 0.001902 | 0.001567 |
| ip_multicast.test | RUN | 0.459474 | 3.335017 | 3.346500 | 0.001497 | 0.001933 | 0.002010 |
| ip_multicast_select.test | RUN | 0.474007 | 3.345450 | 3.320929 | 0.001486 | 0.001960 | 0.001855 |
| ip_resolver_query_base.test | LINK | 0.111244 | 0.316270 | 0.365496 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.113368 | 0.316526 | 0.373453 | — | — | — |
| ip_tcp.test | RUN | 1.165594 | 9.721474 | 8.949669 | 0.001910 | 0.002276 | 0.002290 |
| ip_tcp_select.test | RUN | 1.130300 | 10.121255 | 8.688251 | 0.001833 | 0.002282 | 0.002260 |
| ip_udp.test | RUN | 0.828516 | 7.000369 | 6.163613 | 0.001537 | 0.001838 | 0.001871 |
| ip_udp_select.test | RUN | 0.817253 | 7.145610 | 5.905275 | 0.001626 | 0.001954 | 0.001616 |
| ip_unicast.test | RUN | 0.426560 | 3.043611 | 2.871172 | 0.001461 | 0.001890 | 0.001837 |
| ip_unicast_select.test | RUN | 0.433226 | 3.098412 | 2.844039 | 0.001420 | 0.001872 | 0.001549 |
| ip_v6_only.test | RUN | 0.435265 | 3.152661 | 3.033181 | 0.001454 | 0.001772 | 0.001797 |
| ip_v6_only_select.test | RUN | 0.448296 | 3.239363 | 3.040366 | 0.001514 | 0.002010 | 0.001355 |
| is_read_buffered.test | RUN | 0.308181 | 0.972732 | 1.658966 | 0.001363 | 0.001851 | 0.001732 |
| is_read_buffered_select.test | RUN | 0.314929 | 1.020257 | 1.699833 | 0.001344 | 0.001812 | 0.001422 |
| is_write_buffered.test | RUN | 0.306952 | 0.977217 | 1.652199 | 0.001349 | 0.001816 | 0.001697 |
| is_write_buffered_select.test | RUN | 0.315974 | 1.006739 | 1.719456 | 0.001351 | 0.001778 | 0.001646 |
| local_basic_endpoint.test | LINK | 0.162574 | 0.579179 | 0.885198 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.162130 | 0.553780 | 0.888049 | — | — | — |
| local_connect_pair.test | LINK | 0.397594 | 3.114598 | 2.820780 | — | — | — |
| local_connect_pair_select.test | LINK | 0.410543 | 3.105886 | 2.808231 | — | — | — |
| local_datagram_protocol.test | LINK | 0.538070 | 4.021514 | 3.915217 | — | — | — |
| local_datagram_protocol_select.test | LINK | 0.548983 | 4.068787 | 3.859878 | — | — | — |
| local_seq_packet_protocol.test | LINK | 0.777330 | 3.967086 | 3.850889 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 0.815933 | 4.072803 | 3.842050 | — | — | — |
| local_stream_protocol.test | LINK | 0.764728 | 3.800591 | 3.707172 | — | — | — |
| local_stream_protocol_select.test | LINK | 0.773185 | 3.802111 | 3.624653 | — | — | — |
| placeholders.test | LINK | 0.150377 | 0.300525 | 0.451968 | — | — | — |
| placeholders_select.test | LINK | 0.154115 | 0.296078 | 0.426970 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.405395 | 0.836747 | 1.209594 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.413040 | 0.882626 | 1.489922 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.406402 | 0.844436 | 1.203024 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.421693 | 0.913831 | 1.495012 | — | — | — |
| posix_descriptor_base.test | LINK | 0.162456 | 0.317361 | 0.431668 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.179310 | 0.319813 | 0.428112 | — | — | — |
| posix_stream_descriptor.test | LINK | 0.779574 | 3.829360 | 3.598692 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 0.782451 | 3.881308 | 3.705626 | — | — | — |
| prepend.test | RUN | 0.607832 | 3.140837 | 2.906692 | 0.001577 | 0.001847 | 0.001754 |
| prepend_select.test | RUN | 0.619774 | 3.219114 | 2.868312 | 0.001655 | 0.001754 | 0.001829 |
| random_access_file.test | LINK | 0.369960 | 0.757038 | 0.992804 | — | — | — |
| random_access_file_select.test | LINK | 0.381493 | 0.774982 | 1.262551 | — | — | — |
| read.test | RUN | 2.870780 | 19.296594 | 16.394169 | 0.002287 | 0.002483 | 0.002163 |
| read_select.test | RUN | 2.890766 | 19.402619 | 16.716484 | 0.002426 | 0.002424 | 0.002500 |
| read_at.test | RUN | 2.785285 | 27.235072 | 21.923282 | 0.002704 | 0.003016 | 0.002550 |
| read_at_select.test | RUN | 2.845471 | 26.650246 | 21.907793 | 0.002980 | 0.003006 | 0.002738 |
| read_until.test | RUN | 1.246789 | 7.406778 | 6.390917 | 0.001838 | 0.001996 | 0.001920 |
| read_until_select.test | RUN | 1.261950 | 7.408511 | 6.573651 | 0.001868 | 0.002170 | 0.001994 |
| readable_pipe.test | LINK | 0.634408 | 3.149010 | 2.820744 | — | — | — |
| readable_pipe_select.test | LINK | 0.652492 | 3.361722 | 3.038896 | — | — | — |
| recycling_allocator.test | RUN | 0.204269 | 0.494266 | 0.625370 | 0.001515 | 0.001770 | 0.001636 |
| recycling_allocator_select.test | RUN | 0.203064 | 0.487240 | 0.614608 | 0.001690 | 0.002002 | 0.001700 |
| redirect_disposition.test | LINK | 0.817750 | 4.475831 | 4.407488 | — | — | — |
| redirect_disposition_select.test | LINK | 0.831454 | 4.437100 | 4.327345 | — | — | — |
| redirect_error.test | LINK | 0.758089 | 3.672849 | 3.766654 | — | — | — |
| redirect_error_select.test | LINK | 0.763357 | 3.680125 | 3.768385 | — | — | — |
| registered_buffer.test | LINK | 0.194167 | 0.403718 | 0.544695 | — | — | — |
| registered_buffer_select.test | LINK | 0.194658 | 0.401636 | 0.541524 | — | — | — |
| signal_set.test | RUN | 0.602710 | 3.079393 | 2.659467 | 0.001755 | 0.001814 | 0.001790 |
| signal_set_select.test | RUN | 0.626367 | 3.204757 | 2.938690 | 0.001598 | 0.001776 | 0.001663 |
| signal_set_base.test | LINK | 0.171113 | 0.321021 | 0.364289 | — | — | — |
| signal_set_base_select.test | LINK | 0.170666 | 0.333847 | 0.373706 | — | — | — |
| socket_base.test | RUN | 0.817885 | 4.712398 | 4.043152 | 0.001888 | 0.001727 | 0.001584 |
| socket_base_select.test | RUN | 0.830978 | 4.520760 | 4.017599 | 0.001548 | 0.001795 | 0.001828 |
| spawn.test | RUN | 1.282603 | 7.451391 | 7.057508 | 0.001933 | 0.002160 | 0.002098 |
| spawn_select.test | RUN | 1.307177 | 7.415320 | 7.065612 | 0.001934 | 0.002122 | 0.002032 |
| static_thread_pool.test | RUN | 0.349066 | 0.736782 | 0.960752 | 0.001672 | 0.001624 | 0.001760 |
| static_thread_pool_select.test | RUN | 0.360901 | 0.781260 | 1.237709 | 0.001521 | 0.001708 | 0.001858 |
| steady_timer.test | LINK | 0.389543 | 0.854246 | 1.402022 | — | — | — |
| steady_timer_select.test | LINK | 0.395517 | 0.858004 | 1.418327 | — | — | — |
| strand.test | RUN | 0.805737 | 4.172933 | 4.132364 | 0.002421 | 0.002497 | 0.002576 |
| strand_select.test | RUN | 0.830995 | 4.132469 | 4.126054 | 0.002200 | 0.002393 | 0.002516 |
| stream_file.test | LINK | 0.378404 | 0.770989 | 1.020529 | — | — | — |
| stream_file_select.test | LINK | 0.380262 | 0.812047 | 1.246889 | — | — | — |
| streambuf.test | RUN | 0.155970 | 0.597987 | 0.693627 | 0.001346 | 0.001334 | 0.001615 |
| streambuf_select.test | RUN | 0.153703 | 0.428398 | 0.449485 | 0.001338 | 0.001322 | 0.001276 |
| system_timer.test | LINK | 0.522557 | 2.736698 | 2.509576 | — | — | — |
| system_timer_select.test | LINK | 0.524281 | 2.691850 | 2.315214 | — | — | — |
| system_context.test | LINK | 0.235531 | 0.495116 | 0.582807 | — | — | — |
| system_context_select.test | LINK | 0.245994 | 0.531741 | 0.718299 | — | — | — |
| system_executor.test | LINK | 0.311618 | 1.559142 | 1.116402 | — | — | — |
| system_executor_select.test | LINK | 0.317850 | 1.527373 | 1.235635 | — | — | — |
| this_coro.test | LINK | 0.094161 | 0.188406 | 0.231492 | — | — | — |
| this_coro_select.test | LINK | 0.093620 | 0.189561 | 0.232382 | — | — | — |
| thread_pool.test | RUN | 0.366349 | 1.978011 | 1.421960 | 0.002530 | 0.002536 | 0.002426 |
| thread_pool_select.test | RUN | 0.372075 | 2.042568 | 1.552209 | 0.002260 | 0.002918 | 0.002572 |
| time_traits.test | LINK | 0.206379 | 0.550078 | 0.474042 | — | — | — |
| time_traits_select.test | LINK | 0.205298 | 0.586341 | 0.483028 | — | — | — |
| ts_buffer.test | LINK | 0.198762 | 0.641746 | 0.504860 | — | — | — |
| ts_buffer_select.test | LINK | 0.195736 | 0.656498 | 0.553917 | — | — | — |
| ts_executor.test | LINK | 0.273078 | 0.884617 | 1.300503 | — | — | — |
| ts_executor_select.test | LINK | 0.286110 | 0.945315 | 1.590153 | — | — | — |
| ts_internet.test | LINK | 0.296969 | 0.996006 | 1.664522 | — | — | — |
| ts_internet_select.test | LINK | 0.301888 | 1.013349 | 1.694007 | — | — | — |
| ts_io_context.test | LINK | 0.242018 | 0.739221 | 0.934976 | — | — | — |
| ts_io_context_select.test | LINK | 0.249760 | 0.790703 | 1.278138 | — | — | — |
| ts_net.test | LINK | 0.367118 | 1.149748 | 1.988445 | — | — | — |
| ts_net_select.test | LINK | 0.367731 | 1.219087 | 2.027667 | — | — | — |
| ts_netfwd.test | LINK | 0.359249 | 1.189903 | 2.021699 | — | — | — |
| ts_netfwd_select.test | LINK | 0.369385 | 1.207734 | 2.023055 | — | — | — |
| ts_socket.test | LINK | 0.299236 | 0.912635 | 1.532038 | — | — | — |
| ts_socket_select.test | LINK | 0.298969 | 0.954930 | 1.571559 | — | — | — |
| ts_timer.test | LINK | 0.261912 | 0.834574 | 1.333924 | — | — | — |
| ts_timer_select.test | LINK | 0.265334 | 0.853735 | 1.356054 | — | — | — |
| use_awaitable.test | LINK | 0.094447 | 0.289184 | 0.348627 | — | — | — |
| use_awaitable_select.test | LINK | 0.094354 | 0.293432 | 0.402474 | — | — | — |
| wait_traits.test | LINK | 0.094076 | 0.284213 | 0.350892 | — | — | — |
| wait_traits_select.test | LINK | 0.094268 | 0.286552 | 0.359299 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.093440 | 0.283361 | 0.335416 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.094673 | 0.284910 | 0.368480 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.095741 | 0.280383 | 0.364146 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.095595 | 0.285542 | 0.339581 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.094329 | 0.283702 | 0.352244 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.095188 | 0.286346 | 0.354787 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.093701 | 0.274091 | 0.356037 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.094735 | 0.279341 | 0.358734 | — | — | — |
| windows_object_handle.test | LINK | 0.252737 | 0.761995 | 0.973394 | — | — | — |
| windows_object_handle_select.test | LINK | 0.281268 | 0.808176 | 1.248199 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.381213 | 0.795029 | 1.071092 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.395633 | 0.849905 | 1.370109 | — | — | — |
| windows_random_access_handle.test | LINK | 0.380222 | 0.755783 | 1.000632 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.392256 | 0.808760 | 1.216627 | — | — | — |
| windows_stream_handle.test | LINK | 0.367360 | 0.753212 | 0.998123 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.382080 | 0.826500 | 1.226322 | — | — | — |
| writable_pipe.test | LINK | 0.642372 | 3.146301 | 2.997316 | — | — | — |
| writable_pipe_select.test | LINK | 0.663336 | 3.271603 | 3.121576 | — | — | — |
| write.test | RUN | 2.832141 | 16.349525 | 16.115420 | 0.002511 | 0.002478 | 0.002461 |
| write_select.test | RUN | 2.857309 | 16.331144 | 16.310838 | 0.002473 | 0.002284 | 0.002465 |
| write_at.test | RUN | 2.867647 | 22.405198 | 20.663607 | 0.002685 | 0.002443 | 0.002751 |
| write_at_select.test | RUN | 2.885904 | 22.435157 | 20.795170 | 0.002652 | 0.002544 | 0.002644 |
| any_executor.test | RUN | 0.975547 | 7.486163 | 6.888794 | 0.002607 | 0.002545 | 0.002310 |
| blocking.test | RUN | 1.961212 | 9.252241 | 13.690931 | 0.007857 | 0.007388 | 0.007556 |
| blocking_adaptation.test | RUN | 0.992400 | 4.015993 | 6.153552 | 0.004028 | 0.003919 | 0.003978 |
| context_as.test | RUN | 0.549112 | 2.830495 | 2.054224 | 0.001935 | 0.001934 | 0.001795 |
| executor.test | RUN | 0.148851 | 0.294384 | 0.406055 | 0.001693 | 0.001640 | 0.001611 |
| inline_exception_handling.test | RUN | 1.891333 | 8.907023 | 13.747018 | 0.005380 | 0.005407 | 0.005408 |
| invocable_archetype.test | RUN | 0.149472 | 0.293611 | 0.385665 | 0.001840 | 0.001780 | 0.001658 |
| mapping.test | RUN | 1.915684 | 9.051395 | 12.670613 | 0.005802 | 0.005596 | 0.005595 |
| outstanding_work.test | RUN | 0.927098 | 3.898312 | 5.959771 | 0.004037 | 0.004090 | 0.004041 |
| prefer_only.test | RUN | 0.308105 | 1.591034 | 1.361407 | 0.001912 | 0.001744 | 0.001696 |
| relationship.test | RUN | 0.735472 | 3.375359 | 5.922226 | 0.002887 | 0.003025 | 0.003071 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.994× | 0.995×, 0.993× | 0.998× |
| clang | 0.991× | 0.994×, 0.989× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52804612523).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 2 | 0.001600s | 0.001593s | 0.001570s | byte equality observed |
| any_completion_executor_select.test | 4 | 0.001561s | 0.001575s | 0.001613s | byte equality observed |
| any_completion_handler.test | 7 | 0.001244s | 0.001200s | 0.001208s | byte equality observed |
| any_completion_handler_select.test | 10 | 0.001237s | 0.001212s | 0.001216s | byte equality observed |
| any_io_executor.test | 4 | 0.001544s | 0.001534s | 0.001561s | byte equality observed |
| any_io_executor_select.test | 3 | 0.001580s | 0.001601s | 0.001542s | byte equality observed |
| append.test | 10 | 0.001187s | 0.001157s | 0.001167s | byte equality observed |
| append_select.test | 10 | 0.001148s | 0.001170s | 0.001141s | byte equality observed |
| as_tuple.test | 7 | 0.001244s | 0.001259s | 0.001251s | byte equality observed |
| as_tuple_select.test | 10 | 0.001169s | 0.001117s | 0.001136s | byte equality observed |
| bind_allocator.test | 1 | 0.001618s | 0.001615s | 0.001631s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001308s | 0.001240s | 0.001256s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.001119s | 0.001124s | 0.001100s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.001033s | 0.001042s | 0.001016s | byte equality observed |
| bind_executor.test | 1 | 0.001621s | 0.001623s | 0.001611s | byte equality observed |
| bind_executor_select.test | 1 | 0.001919s | 0.001890s | 0.001896s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.001055s | 0.001043s | 0.001055s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.001038s | 0.001054s | 0.001045s | byte equality observed |
| buffer.test | 10 | 0.001009s | 0.001005s | 0.001016s | byte equality observed |
| buffer_select.test | 10 | 0.000997s | 0.000976s | 0.001010s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001311s | 0.001327s | 0.001305s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.001297s | 0.001294s | 0.001267s | byte equality observed |
| buffered_stream.test | 10 | 0.001308s | 0.001309s | 0.001293s | byte equality observed |
| buffered_stream_select.test | 10 | 0.001263s | 0.001301s | 0.001291s | byte equality observed |
| buffered_write_stream.test | 10 | 0.001300s | 0.001298s | 0.001310s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.001277s | 0.001290s | 0.001280s | byte equality observed |
| buffers_iterator.test | 10 | 0.000997s | 0.000976s | 0.000966s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.000959s | 0.000943s | 0.000944s | byte equality observed |
| cancel_after.test | 1 | 0.003213s | 0.003192s | 0.003280s | byte equality observed |
| cancel_after_select.test | 1 | 0.002746s | 0.002667s | 0.002721s | byte equality observed |
| cancel_at.test | 1 | 0.003402s | 0.003389s | 0.003468s | byte equality observed |
| cancel_at_select.test | 1 | 0.003311s | 0.003260s | 0.003326s | byte equality observed |
| co_composed.test | 10 | 0.000994s | 0.000987s | 0.001003s | byte equality observed |
| co_composed_select.test | 10 | 0.000949s | 0.000940s | 0.000943s | byte equality observed |
| compose.test | 1 | 0.001665s | 0.001630s | 0.001707s | byte equality observed |
| compose_select.test | 1 | 0.001373s | 0.001383s | 0.001376s | byte equality observed |
| composed.test | 1 | 0.001973s | 0.001997s | 0.001981s | byte equality observed |
| composed_select.test | 1 | 0.001450s | 0.001458s | 0.001424s | byte equality observed |
| config.test | 10 | 0.001075s | 0.001062s | 0.001063s | byte equality observed |
| config_select.test | 10 | 0.001051s | 0.001087s | 0.001074s | byte equality observed |
| connect_pipe.test | 10 | 0.001060s | 0.001091s | 0.001071s | byte equality observed |
| connect_pipe_select.test | 10 | 0.001064s | 0.001066s | 0.001060s | byte equality observed |
| consign.test | 10 | 0.001066s | 0.001060s | 0.001056s | byte equality observed |
| consign_select.test | 10 | 0.001017s | 0.001019s | 0.001021s | byte equality observed |
| deadline_timer.test | 1 | 0.002291s | 0.002276s | 0.002274s | byte equality observed |
| deadline_timer_select.test | 1 | 0.002029s | 0.002044s | 0.002070s | byte equality observed |
| deferred.test | 10 | 0.000980s | 0.000983s | 0.000975s | byte equality observed |
| deferred_select.test | 10 | 0.000939s | 0.000937s | 0.000924s | byte equality observed |
| disposition.test | 10 | 0.000978s | 0.000989s | 0.000981s | byte equality observed |
| disposition_select.test | 10 | 0.000979s | 0.000984s | 0.000972s | byte equality observed |
| error.test | 10 | 0.000958s | 0.000955s | 0.000957s | byte equality observed |
| error_select.test | 10 | 0.000958s | 0.000961s | 0.000957s | byte equality observed |
| inline_executor.test | 10 | 0.000962s | 0.000967s | 0.000969s | byte equality observed |
| inline_executor_select.test | 10 | 0.000967s | 0.000971s | 0.000959s | byte equality observed |
| inline_or_executor.test | 10 | 0.000978s | 0.000978s | 0.000954s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.000977s | 0.000975s | 0.000955s | byte equality observed |
| io_context.test | 1 | 0.001838s | 0.001850s | 0.001854s | byte equality observed |
| io_context_select.test | 1 | 0.002194s | 0.002171s | 0.002208s | byte equality observed |
| io_context_strand.test | 1 | 0.002185s | 0.002175s | 0.002240s | byte equality observed |
| io_context_strand_select.test | 1 | 0.001965s | 0.001949s | 0.001959s | byte equality observed |
| ip_host_name.test | 10 | 0.000996s | 0.000987s | 0.000977s | byte equality observed |
| ip_host_name_select.test | 10 | 0.000942s | 0.000945s | 0.000931s | byte equality observed |
| ip_icmp.test | 10 | 0.000978s | 0.000976s | 0.000961s | byte equality observed |
| ip_icmp_select.test | 10 | 0.000976s | 0.000971s | 0.000963s | byte equality observed |
| ip_multicast.test | 10 | 0.001059s | 0.001050s | 0.001053s | byte equality observed |
| ip_multicast_select.test | 10 | 0.001035s | 0.001024s | 0.001027s | byte equality observed |
| ip_tcp.test | 10 | 0.001450s | 0.001429s | 0.001444s | byte equality observed |
| ip_tcp_select.test | 10 | 0.001374s | 0.001355s | 0.001360s | byte equality observed |
| ip_udp.test | 10 | 0.001066s | 0.001049s | 0.001056s | byte equality observed |
| ip_udp_select.test | 10 | 0.001060s | 0.001066s | 0.001047s | byte equality observed |
| ip_unicast.test | 10 | 0.001026s | 0.001038s | 0.001019s | byte equality observed |
| ip_unicast_select.test | 10 | 0.001005s | 0.001038s | 0.000997s | byte equality observed |
| ip_v6_only.test | 10 | 0.001044s | 0.001081s | 0.001015s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.001052s | 0.001043s | 0.000996s | byte equality observed |
| is_read_buffered.test | 10 | 0.000998s | 0.000971s | 0.000932s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.001016s | 0.000995s | 0.000935s | byte equality observed |
| is_write_buffered.test | 10 | 0.000982s | 0.000990s | 0.000938s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.000998s | 0.000998s | 0.000935s | byte equality observed |
| prepend.test | 10 | 0.001062s | 0.001054s | 0.001013s | byte equality observed |
| prepend_select.test | 10 | 0.001044s | 0.001086s | 0.001025s | byte equality observed |
| read.test | 10 | 0.001413s | 0.001411s | 0.001405s | byte equality observed |
| read_at.test | 10 | 0.001749s | 0.001797s | 0.001646s | byte equality observed |
| read_at_select.test | 10 | 0.001755s | 0.001830s | 0.001691s | byte equality observed |
| read_select.test | 10 | 0.001449s | 0.001431s | 0.001399s | byte equality observed |
| read_until.test | 10 | 0.001194s | 0.001187s | 0.001180s | byte equality observed |
| read_until_select.test | 10 | 0.001233s | 0.001155s | 0.001201s | byte equality observed |
| recycling_allocator.test | 10 | 0.000999s | 0.000971s | 0.000976s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.000995s | 0.001045s | 0.001024s | byte equality observed |
| signal_set.test | 10 | 0.001021s | 0.001006s | 0.001006s | byte equality observed |
| signal_set_select.test | 10 | 0.001011s | 0.001030s | 0.001006s | byte equality observed |
| socket_base.test | 10 | 0.001140s | 0.001125s | 0.001116s | byte equality observed |
| socket_base_select.test | 10 | 0.001125s | 0.001093s | 0.001090s | byte equality observed |
| spawn.test | 10 | 0.001209s | 0.001177s | 0.001208s | byte equality observed |
| spawn_select.test | 10 | 0.001210s | 0.001194s | 0.001207s | byte equality observed |
| static_thread_pool.test | 10 | 0.001002s | 0.000998s | 0.000990s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.000969s | 0.000956s | 0.000965s | byte equality observed |
| strand.test | 1 | 0.001978s | 0.001857s | 0.001927s | byte equality observed |
| strand_select.test | 1 | 0.001581s | 0.001565s | 0.001579s | byte equality observed |
| streambuf.test | 10 | 0.001022s | 0.001042s | 0.001022s | byte equality observed |
| streambuf_select.test | 10 | 0.001013s | 0.001043s | 0.001011s | byte equality observed |
| thread_pool.test | 10 | 0.002152s | 0.002156s | 0.002168s | byte equality observed |
| thread_pool_select.test | 10 | 0.002145s | 0.002134s | 0.002147s | byte equality observed |
| write.test | 10 | 0.001514s | 0.001476s | 0.001438s | byte equality observed |
| write_at.test | 10 | 0.001609s | 0.001562s | 0.001573s | byte equality observed |
| write_at_select.test | 10 | 0.001603s | 0.001550s | 0.001572s | byte equality observed |
| write_select.test | 10 | 0.001473s | 0.001462s | 0.001434s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52804612523).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
