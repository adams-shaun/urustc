# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.577760 | 3.207544 | 2.656674 | 0.002241 | 0.002157 | 0.002056 |
| any_completion_executor_select.test | RUN | 0.616594 | 3.182181 | 2.768542 | 0.001958 | 0.001819 | 0.002212 |
| any_completion_handler.test | RUN | 0.620577 | 2.905055 | 2.477320 | 0.002107 | 0.001886 | 0.001848 |
| any_completion_handler_select.test | RUN | 0.655081 | 3.036430 | 2.634020 | 0.002025 | 0.001943 | 0.001827 |
| any_io_executor.test | RUN | 0.613964 | 3.460103 | 2.846893 | 0.002284 | 0.002218 | 0.002149 |
| any_io_executor_select.test | RUN | 0.622664 | 3.372939 | 2.979859 | 0.002214 | 0.002708 | 0.002780 |
| append.test | RUN | 0.536641 | 2.718320 | 2.202929 | 0.001891 | 0.001915 | 0.001808 |
| append_select.test | RUN | 0.548208 | 2.802634 | 2.150743 | 0.001543 | 0.001852 | 0.001668 |
| as_tuple.test | RUN | 0.714164 | 3.367888 | 3.076188 | 0.001980 | 0.001967 | 0.001621 |
| as_tuple_select.test | RUN | 0.717648 | 3.305980 | 3.077864 | 0.001655 | 0.001871 | 0.001738 |
| associated_allocator.test | LINK | 0.151389 | 0.277204 | 0.319997 | — | — | — |
| associated_allocator_select.test | LINK | 0.153729 | 0.288808 | 0.327142 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.161090 | 0.323219 | 0.347051 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.165785 | 0.328435 | 0.347637 | — | — | — |
| associated_executor.test | LINK | 0.232948 | 0.571275 | 0.540151 | — | — | — |
| associated_executor_select.test | LINK | 0.234348 | 0.552817 | 0.557153 | — | — | — |
| associated_immediate_executor.test | LINK | 0.214853 | 0.496812 | 0.510439 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.217705 | 0.508389 | 0.508959 | — | — | — |
| associator.test | LINK | 0.121828 | 0.228959 | 0.273458 | — | — | — |
| associator_select.test | LINK | 0.120503 | 0.236643 | 0.278355 | — | — | — |
| awaitable.test | LINK | 0.127470 | 0.229900 | 0.268109 | — | — | — |
| awaitable_select.test | LINK | 0.125708 | 0.230792 | 0.273680 | — | — | — |
| basic_datagram_socket.test | LINK | 0.361108 | 0.733785 | 0.994196 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.364165 | 0.746795 | 1.049192 | — | — | — |
| basic_deadline_timer.test | LINK | 0.427970 | 0.869055 | 1.154969 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.438910 | 0.901046 | 1.177138 | — | — | — |
| basic_file.test | LINK | 0.124183 | 0.231993 | 0.264599 | — | — | — |
| basic_file_select.test | LINK | 0.123456 | 0.225253 | 0.265413 | — | — | — |
| basic_random_access_file.test | LINK | 0.125103 | 0.232494 | 0.264600 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.119638 | 0.225691 | 0.280405 | — | — | — |
| basic_raw_socket.test | LINK | 0.368527 | 0.733452 | 0.998657 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.367120 | 0.751921 | 1.024211 | — | — | — |
| basic_readable_pipe.test | LINK | 0.346598 | 0.718660 | 0.863467 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.368416 | 0.738697 | 1.044953 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.353088 | 0.714267 | 1.011653 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.370792 | 0.734893 | 1.009567 | — | — | — |
| basic_signal_set.test | LINK | 0.351211 | 0.668283 | 0.788034 | — | — | — |
| basic_signal_set_select.test | LINK | 0.354266 | 0.713554 | 0.971745 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.361969 | 0.708102 | 0.991306 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.365942 | 0.719920 | 1.028441 | — | — | — |
| basic_stream_file.test | LINK | 0.122278 | 0.235831 | 0.289583 | — | — | — |
| basic_stream_file_select.test | LINK | 0.122307 | 0.228069 | 0.268530 | — | — | — |
| basic_stream_socket.test | LINK | 0.357652 | 0.717405 | 0.981543 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.365149 | 0.751849 | 1.004064 | — | — | — |
| basic_streambuf.test | LINK | 0.177140 | 0.317418 | 0.387862 | — | — | — |
| basic_streambuf_select.test | LINK | 0.178904 | 0.326292 | 0.391342 | — | — | — |
| basic_waitable_timer.test | LINK | 0.340795 | 0.681113 | 0.934247 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.351487 | 0.695127 | 0.983231 | — | — | — |
| basic_writable_pipe.test | LINK | 0.351574 | 0.688401 | 0.880245 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.359751 | 0.723885 | 1.057846 | — | — | — |
| bind_allocator.test | RUN | 0.579467 | 2.735897 | 2.380465 | 0.002308 | 0.002343 | 0.001940 |
| bind_allocator_select.test | RUN | 0.586430 | 2.802400 | 2.338268 | 0.001887 | 0.001975 | 0.001560 |
| bind_cancellation_slot.test | RUN | 0.588161 | 2.799933 | 2.381180 | 0.001336 | 0.001566 | 0.001309 |
| bind_cancellation_slot_select.test | RUN | 0.604187 | 2.808426 | 2.288932 | 0.001382 | 0.001584 | 0.001288 |
| bind_executor.test | RUN | 0.417319 | 1.938938 | 1.520976 | 0.002320 | 0.002233 | 0.002204 |
| bind_executor_select.test | RUN | 0.430454 | 1.959840 | 1.503951 | 0.002087 | 0.001907 | 0.001760 |
| bind_immediate_executor.test | RUN | 0.318476 | 1.580246 | 0.983207 | 0.001530 | 0.001436 | 0.001364 |
| bind_immediate_executor_select.test | RUN | 0.323284 | 1.566976 | 1.071096 | 0.001439 | 0.001373 | 0.001297 |
| buffer.test | RUN | 0.203778 | 0.644874 | 0.575516 | 0.001482 | 0.001340 | 0.001173 |
| buffer_select.test | RUN | 0.203312 | 0.658197 | 0.581487 | 0.001429 | 0.001215 | 0.001222 |
| buffer_registration.test | LINK | 0.155715 | 0.330785 | 0.326126 | — | — | — |
| buffer_registration_select.test | LINK | 0.157248 | 0.336591 | 0.332102 | — | — | — |
| buffered_read_stream.test | RUN | 0.666329 | 4.105544 | 3.424706 | 0.001773 | 0.003680 | 0.002338 |
| buffered_read_stream_select.test | RUN | 0.693314 | 4.326387 | 3.339438 | 0.001896 | 0.002398 | 0.002142 |
| buffered_stream.test | RUN | 0.940389 | 6.786041 | 6.272619 | 0.002491 | 0.002193 | 0.001835 |
| buffered_stream_select.test | RUN | 1.012840 | 6.868795 | 6.013941 | 0.002396 | 0.002338 | 0.002140 |
| buffered_write_stream.test | RUN | 1.127252 | 5.856149 | 5.381114 | 0.002232 | 0.002449 | 0.002420 |
| buffered_write_stream_select.test | RUN | 1.146943 | 5.924468 | 5.019455 | 0.001866 | 0.002444 | 0.002005 |
| buffers_iterator.test | RUN | 0.286910 | 0.544016 | 0.813083 | 0.001940 | 0.001678 | 0.001467 |
| buffers_iterator_select.test | RUN | 0.303406 | 0.507295 | 0.815015 | 0.001918 | 0.001861 | 0.001537 |
| cancel_after.test | RUN | 0.895339 | 4.521965 | 3.841418 | 0.004484 | 0.003959 | 0.004121 |
| cancel_after_select.test | RUN | 0.903932 | 4.468479 | 3.830232 | 0.004247 | 0.003403 | 0.003334 |
| cancel_at.test | RUN | 0.892414 | 4.248208 | 3.852520 | 0.003963 | 0.003617 | 0.003893 |
| cancel_at_select.test | RUN | 0.905523 | 4.118424 | 3.784636 | 0.002856 | 0.003355 | 0.003435 |
| cancellation_signal.test | LINK | 0.110056 | 0.189772 | 0.265616 | — | — | — |
| cancellation_signal_select.test | LINK | 0.116238 | 0.197756 | 0.326022 | — | — | — |
| cancellation_state.test | LINK | 0.126713 | 0.198484 | 0.348303 | — | — | — |
| cancellation_state_select.test | LINK | 0.157364 | 0.198118 | 0.334578 | — | — | — |
| cancellation_type.test | LINK | 0.120151 | 0.156804 | 0.269096 | — | — | — |
| cancellation_type_select.test | LINK | 0.119563 | 0.165917 | 0.282632 | — | — | — |
| co_composed.test | RUN | 0.125072 | 0.197880 | 0.280179 | 0.001799 | 0.001630 | 0.001698 |
| co_composed_select.test | RUN | 0.122529 | 0.226795 | 0.263755 | 0.001638 | 0.001545 | 0.001573 |
| co_spawn.test | LINK | 0.120162 | 0.225666 | 0.268141 | — | — | — |
| co_spawn_select.test | LINK | 0.117948 | 0.228233 | 0.282449 | — | — | — |
| completion_condition.test | LINK | 0.154549 | 0.362603 | 0.370905 | — | — | — |
| completion_condition_select.test | LINK | 0.153674 | 0.355057 | 0.390437 | — | — | — |
| compose.test | RUN | 0.714723 | 3.515838 | 3.252665 | 0.002163 | 0.002029 | 0.002334 |
| compose_select.test | RUN | 0.715774 | 3.488455 | 3.215193 | 0.001849 | 0.002128 | 0.002314 |
| composed.test | RUN | 0.690419 | 3.510053 | 3.168683 | 0.002130 | 0.001966 | 0.001964 |
| composed_select.test | RUN | 0.673780 | 3.434613 | 3.129282 | 0.002047 | 0.002029 | 0.001937 |
| config.test | RUN | 0.361875 | 2.170631 | 1.341977 | 0.001772 | 0.001771 | 0.001878 |
| config_select.test | RUN | 0.360878 | 2.219569 | 1.625352 | 0.001786 | 0.001603 | 0.001878 |
| connect.test | LINK | 1.227144 | 7.175298 | 6.822969 | — | — | — |
| connect_select.test | LINK | 1.220983 | 7.172046 | 6.797236 | — | — | — |
| connect_pipe.test | RUN | 0.617622 | 2.775337 | 2.485430 | 0.001858 | 0.001723 | 0.001944 |
| connect_pipe_select.test | RUN | 0.639874 | 2.863180 | 2.697363 | 0.001649 | 0.001920 | 0.001765 |
| consign.test | RUN | 0.535314 | 2.759721 | 2.275617 | 0.002016 | 0.001832 | 0.001916 |
| consign_select.test | RUN | 0.529869 | 2.836158 | 2.254521 | 0.001720 | 0.001956 | 0.001343 |
| coroutine.test | LINK | 0.128282 | 0.275319 | 0.319433 | — | — | — |
| coroutine_select.test | LINK | 0.134463 | 0.277508 | 0.318544 | — | — | — |
| deadline_timer.test | RUN | 0.750697 | 3.572137 | 3.149594 | 0.003605 | 0.003458 | 0.003070 |
| deadline_timer_select.test | RUN | 0.773000 | 3.550016 | 3.125490 | 0.003324 | 0.002812 | 0.002788 |
| deferred.test | RUN | 0.138239 | 0.248778 | 0.304969 | 0.001612 | 0.001804 | 0.001873 |
| deferred_select.test | RUN | 0.134978 | 0.248737 | 0.308471 | 0.001930 | 0.001772 | 0.001648 |
| detached.test | LINK | 0.157378 | 0.271768 | 0.340051 | — | — | — |
| detached_select.test | LINK | 0.152606 | 0.268641 | 0.352504 | — | — | — |
| disposition.test | RUN | 0.151926 | 0.651445 | 0.621991 | 0.001481 | 0.001883 | 0.001760 |
| disposition_select.test | RUN | 0.144309 | 0.664025 | 0.631184 | 0.001359 | 0.001880 | 0.001771 |
| error.test | RUN | 0.135732 | 0.620932 | 0.566197 | 0.001357 | 0.001746 | 0.001724 |
| error_select.test | RUN | 0.133402 | 0.623837 | 0.544715 | 0.001369 | 0.001768 | 0.001701 |
| file_base.test | LINK | 0.167971 | 0.525960 | 0.585425 | — | — | — |
| file_base_select.test | LINK | 0.167933 | 0.535709 | 0.426297 | — | — | — |
| fwd_first.test | LINK | 0.375195 | 0.833038 | 1.056641 | — | — | — |
| fwd_last.test | LINK | 0.374197 | 0.776525 | 1.045649 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.146743 | 0.321152 | 0.382747 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.147737 | 0.321707 | 0.370315 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.574189 | 2.816193 | 2.283375 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.570424 | 2.891351 | 2.246963 | — | — | — |
| generic_raw_protocol.test | LINK | 0.571522 | 2.905916 | 2.215621 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.563703 | 2.962534 | 2.155131 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.489389 | 2.407356 | 1.860932 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.488667 | 2.427250 | 1.860873 | — | — | — |
| generic_stream_protocol.test | LINK | 0.530790 | 2.622134 | 2.030828 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.528029 | 2.718602 | 1.984051 | — | — | — |
| high_resolution_timer.test | LINK | 0.238813 | 0.485528 | 0.590537 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.242435 | 0.493641 | 0.604751 | — | — | — |
| immediate.test | LINK | 0.165108 | 0.365003 | 0.362637 | — | — | — |
| immediate_select.test | LINK | 0.164825 | 0.366936 | 0.354916 | — | — | — |
| inline_executor.test | RUN | 0.203681 | 0.557525 | 0.556584 | 0.001424 | 0.001344 | 0.001379 |
| inline_executor_select.test | RUN | 0.202699 | 0.576579 | 0.538930 | 0.001456 | 0.001320 | 0.001379 |
| inline_or_executor.test | RUN | 0.330788 | 1.667854 | 1.096407 | 0.001442 | 0.001535 | 0.001267 |
| inline_or_executor_select.test | RUN | 0.340632 | 1.711703 | 1.221465 | 0.001336 | 0.001423 | 0.001390 |
| io_context.test | RUN | 0.482031 | 2.609337 | 1.903208 | 0.002312 | 0.002396 | 0.002225 |
| io_context_select.test | RUN | 0.482881 | 2.505215 | 1.948097 | 0.001938 | 0.002175 | 0.002003 |
| io_context_strand.test | RUN | 0.442995 | 2.194057 | 1.614960 | 0.002203 | 0.002289 | 0.001923 |
| io_context_strand_select.test | RUN | 0.456478 | 2.103277 | 1.571622 | 0.002034 | 0.002069 | 0.001798 |
| ip_address.test | LINK | 0.165582 | 0.494916 | 0.446966 | — | — | — |
| ip_address_select.test | LINK | 0.168502 | 0.492554 | 0.461002 | — | — | — |
| ip_address_v4.test | LINK | 0.173028 | 0.526621 | 0.684526 | — | — | — |
| ip_address_v4_select.test | LINK | 0.175082 | 0.518719 | 0.805548 | — | — | — |
| ip_address_v6.test | LINK | 0.203294 | 0.676683 | 0.977709 | — | — | — |
| ip_address_v6_select.test | LINK | 0.198359 | 0.678976 | 0.974937 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.151323 | 0.333324 | 0.622967 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.149400 | 0.333225 | 0.623389 | — | — | — |
| ip_basic_resolver.test | LINK | 0.241117 | 0.563088 | 0.916473 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.244962 | 0.703312 | 0.959725 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.085333 | 0.215761 | 0.275359 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.083023 | 0.233439 | 0.273374 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.152133 | 0.465473 | 0.623054 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.151567 | 0.467735 | 0.609738 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.143552 | 0.449242 | 0.574050 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.143791 | 0.446387 | 0.593467 | — | — | — |
| ip_host_name.test | RUN | 0.156509 | 0.618003 | 0.671542 | 0.001265 | 0.001758 | 0.001672 |
| ip_host_name_select.test | RUN | 0.154094 | 0.631473 | 0.670621 | 0.001342 | 0.001758 | 0.001666 |
| ip_icmp.test | RUN | 0.678868 | 5.793298 | 4.551473 | 0.001360 | 0.001948 | 0.001418 |
| ip_icmp_select.test | RUN | 0.683786 | 5.948451 | 4.453706 | 0.001355 | 0.001868 | 0.001468 |
| ip_multicast.test | RUN | 0.406484 | 2.895764 | 2.496669 | 0.001411 | 0.001900 | 0.001823 |
| ip_multicast_select.test | RUN | 0.425238 | 2.884259 | 2.462641 | 0.001344 | 0.001963 | 0.001774 |
| ip_resolver_query_base.test | LINK | 0.098106 | 0.274211 | 0.287195 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.097939 | 0.258889 | 0.295630 | — | — | — |
| ip_tcp.test | RUN | 1.022761 | 8.659537 | 7.020308 | 0.002017 | 0.002496 | 0.002324 |
| ip_tcp_select.test | RUN | 1.022073 | 8.937208 | 6.802930 | 0.001760 | 0.002563 | 0.002320 |
| ip_udp.test | RUN | 0.730305 | 6.263908 | 4.771387 | 0.001581 | 0.002026 | 0.001833 |
| ip_udp_select.test | RUN | 0.733542 | 6.407407 | 4.639075 | 0.001447 | 0.002022 | 0.001851 |
| ip_unicast.test | RUN | 0.377007 | 2.662303 | 2.165029 | 0.001446 | 0.001971 | 0.001568 |
| ip_unicast_select.test | RUN | 0.381345 | 2.666855 | 2.163491 | 0.001348 | 0.001920 | 0.001740 |
| ip_v6_only.test | RUN | 0.380038 | 2.855744 | 2.247441 | 0.001486 | 0.001948 | 0.001756 |
| ip_v6_only_select.test | RUN | 0.396620 | 2.920199 | 2.240402 | 0.001353 | 0.002029 | 0.001371 |
| is_read_buffered.test | RUN | 0.283028 | 0.828854 | 1.186437 | 0.001434 | 0.001717 | 0.001436 |
| is_read_buffered_select.test | RUN | 0.287083 | 0.860690 | 1.215365 | 0.001231 | 0.001770 | 0.001513 |
| is_write_buffered.test | RUN | 0.275229 | 0.834064 | 1.173246 | 0.001353 | 0.001582 | 0.001416 |
| is_write_buffered_select.test | RUN | 0.283122 | 0.848420 | 1.219601 | 0.001212 | 0.001452 | 0.001472 |
| local_basic_endpoint.test | LINK | 0.143447 | 0.453800 | 0.592444 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.143665 | 0.457967 | 0.588080 | — | — | — |
| local_connect_pair.test | LINK | 0.367432 | 2.633768 | 2.106039 | — | — | — |
| local_connect_pair_select.test | LINK | 0.366022 | 2.623851 | 2.079923 | — | — | — |
| local_datagram_protocol.test | LINK | 0.486100 | 3.441336 | 2.951423 | — | — | — |
| local_datagram_protocol_select.test | LINK | 0.494763 | 3.476579 | 2.885410 | — | — | — |
| local_seq_packet_protocol.test | LINK | 0.497395 | 3.397377 | 2.998810 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 0.496229 | 3.471295 | 3.010296 | — | — | — |
| local_stream_protocol.test | LINK | 0.471580 | 3.332309 | 2.839832 | — | — | — |
| local_stream_protocol_select.test | LINK | 0.470889 | 3.342359 | 2.851371 | — | — | — |
| placeholders.test | LINK | 0.092945 | 0.238044 | 0.298870 | — | — | — |
| placeholders_select.test | LINK | 0.094448 | 0.245065 | 0.300412 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.254006 | 0.701417 | 0.904812 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.268457 | 0.748335 | 1.079008 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.337310 | 0.681082 | 0.886439 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.358479 | 0.714543 | 1.066964 | — | — | — |
| posix_descriptor_base.test | LINK | 0.147959 | 0.262667 | 0.274725 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.149015 | 0.267787 | 0.282410 | — | — | — |
| posix_stream_descriptor.test | LINK | 0.659322 | 3.278988 | 2.775888 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 0.668985 | 3.348852 | 2.803425 | — | — | — |
| prepend.test | RUN | 0.522551 | 2.682579 | 2.178077 | 0.001617 | 0.001770 | 0.001747 |
| prepend_select.test | RUN | 0.533587 | 2.705229 | 2.191892 | 0.001511 | 0.001842 | 0.001604 |
| random_access_file.test | LINK | 0.315333 | 0.618978 | 0.707239 | — | — | — |
| random_access_file_select.test | LINK | 0.324369 | 0.655761 | 0.890293 | — | — | — |
| read.test | RUN | 2.417609 | 16.904227 | 12.475743 | 0.002358 | 0.002278 | 0.001899 |
| read_select.test | RUN | 2.426632 | 16.780381 | 12.616364 | 0.002132 | 0.002460 | 0.002268 |
| read_at.test | RUN | 2.363489 | 24.603691 | 17.557626 | 0.002542 | 0.002778 | 0.002592 |
| read_at_select.test | RUN | 2.387846 | 24.337786 | 17.602505 | 0.002564 | 0.002634 | 0.002374 |
| read_until.test | RUN | 1.073993 | 6.353989 | 4.736505 | 0.001921 | 0.002004 | 0.002012 |
| read_until_select.test | RUN | 1.080404 | 6.458476 | 4.802207 | 0.001843 | 0.002110 | 0.001822 |
| readable_pipe.test | LINK | 0.545721 | 2.769304 | 2.198061 | — | — | — |
| readable_pipe_select.test | LINK | 0.571240 | 2.894726 | 2.275436 | — | — | — |
| recycling_allocator.test | RUN | 0.173496 | 0.381466 | 0.439945 | 0.001769 | 0.001633 | 0.001677 |
| recycling_allocator_select.test | RUN | 0.175358 | 0.389623 | 0.435064 | 0.001796 | 0.001696 | 0.001572 |
| redirect_disposition.test | LINK | 0.714397 | 3.732677 | 3.328090 | — | — | — |
| redirect_disposition_select.test | LINK | 0.731139 | 3.733496 | 3.342124 | — | — | — |
| redirect_error.test | LINK | 0.673308 | 3.164923 | 2.890062 | — | — | — |
| redirect_error_select.test | LINK | 0.663274 | 3.205479 | 2.898442 | — | — | — |
| registered_buffer.test | LINK | 0.164344 | 0.316186 | 0.408879 | — | — | — |
| registered_buffer_select.test | LINK | 0.170832 | 0.323441 | 0.388835 | — | — | — |
| signal_set.test | RUN | 0.529937 | 2.655937 | 2.040960 | 0.001729 | 0.001841 | 0.001661 |
| signal_set_select.test | RUN | 0.548856 | 2.765423 | 2.220131 | 0.001874 | 0.001840 | 0.001679 |
| signal_set_base.test | LINK | 0.144435 | 0.256383 | 0.283035 | — | — | — |
| signal_set_base_select.test | LINK | 0.148430 | 0.260020 | 0.291855 | — | — | — |
| socket_base.test | RUN | 0.726858 | 4.240625 | 3.091118 | 0.002039 | 0.002078 | 0.001757 |
| socket_base_select.test | RUN | 0.735641 | 4.102265 | 3.127126 | 0.001846 | 0.001697 | 0.001473 |
| spawn.test | RUN | 1.168629 | 6.505516 | 5.410319 | 0.001764 | 0.002000 | 0.002058 |
| spawn_select.test | RUN | 1.167059 | 6.410471 | 5.393150 | 0.002181 | 0.001729 | 0.002086 |
| static_thread_pool.test | RUN | 0.322418 | 0.625436 | 0.695683 | 0.001786 | 0.001524 | 0.001675 |
| static_thread_pool_select.test | RUN | 0.341258 | 0.669832 | 0.874042 | 0.001798 | 0.001826 | 0.001607 |
| steady_timer.test | LINK | 0.341714 | 0.716071 | 0.985477 | — | — | — |
| steady_timer_select.test | LINK | 0.351437 | 0.727036 | 1.023389 | — | — | — |
| strand.test | RUN | 0.721746 | 3.649919 | 3.228262 | 0.002509 | 0.002558 | 0.002496 |
| strand_select.test | RUN | 0.719336 | 3.600986 | 3.197386 | 0.002514 | 0.002254 | 0.002194 |
| stream_file.test | LINK | 0.331540 | 0.665017 | 0.718086 | — | — | — |
| stream_file_select.test | LINK | 0.347423 | 0.679106 | 0.891794 | — | — | — |
| streambuf.test | RUN | 0.150254 | 0.449837 | 0.511242 | 0.001742 | 0.001290 | 0.001811 |
| streambuf_select.test | RUN | 0.146030 | 0.377125 | 0.511543 | 0.001373 | 0.001376 | 0.001251 |
| system_timer.test | LINK | 0.481681 | 2.429779 | 1.983630 | — | — | — |
| system_timer_select.test | LINK | 0.491986 | 2.383302 | 1.802316 | — | — | — |
| system_context.test | LINK | 0.227806 | 0.420919 | 0.433069 | — | — | — |
| system_context_select.test | LINK | 0.266678 | 0.442174 | 0.540300 | — | — | — |
| system_executor.test | LINK | 0.293971 | 1.366732 | 0.847403 | — | — | — |
| system_executor_select.test | LINK | 0.306627 | 1.335624 | 0.969298 | — | — | — |
| this_coro.test | LINK | 0.090237 | 0.162398 | 0.169254 | — | — | — |
| this_coro_select.test | LINK | 0.089394 | 0.160833 | 0.175120 | — | — | — |
| thread_pool.test | RUN | 0.343249 | 1.736875 | 1.117581 | 0.002512 | 0.002381 | 0.002346 |
| thread_pool_select.test | RUN | 0.347488 | 1.733092 | 1.200869 | 0.002605 | 0.002759 | 0.002230 |
| time_traits.test | LINK | 0.192819 | 0.334171 | 0.349812 | — | — | — |
| time_traits_select.test | LINK | 0.191170 | 0.326755 | 0.346359 | — | — | — |
| ts_buffer.test | LINK | 0.182948 | 0.359813 | 0.376613 | — | — | — |
| ts_buffer_select.test | LINK | 0.182691 | 0.378932 | 0.370667 | — | — | — |
| ts_executor.test | LINK | 0.256645 | 0.720422 | 0.590672 | — | — | — |
| ts_executor_select.test | LINK | 0.272522 | 0.760695 | 0.716020 | — | — | — |
| ts_internet.test | LINK | 0.282364 | 0.785432 | 0.714785 | — | — | — |
| ts_internet_select.test | LINK | 0.281219 | 0.831106 | 0.723725 | — | — | — |
| ts_io_context.test | LINK | 0.228125 | 0.610055 | 0.611923 | — | — | — |
| ts_io_context_select.test | LINK | 0.234013 | 0.644039 | 0.889005 | — | — | — |
| ts_net.test | LINK | 0.327101 | 0.953291 | 1.376477 | — | — | — |
| ts_net_select.test | LINK | 0.338767 | 1.005516 | 1.445232 | — | — | — |
| ts_netfwd.test | LINK | 0.324577 | 0.963213 | 1.416378 | — | — | — |
| ts_netfwd_select.test | LINK | 0.337701 | 0.976039 | 1.431371 | — | — | — |
| ts_socket.test | LINK | 0.263403 | 0.769811 | 1.067037 | — | — | — |
| ts_socket_select.test | LINK | 0.272126 | 0.773138 | 1.087870 | — | — | — |
| ts_timer.test | LINK | 0.235075 | 0.679377 | 0.936533 | — | — | — |
| ts_timer_select.test | LINK | 0.249213 | 0.690596 | 0.947112 | — | — | — |
| use_awaitable.test | LINK | 0.087131 | 0.226617 | 0.284873 | — | — | — |
| use_awaitable_select.test | LINK | 0.089013 | 0.238094 | 0.266698 | — | — | — |
| wait_traits.test | LINK | 0.086302 | 0.241599 | 0.257733 | — | — | — |
| wait_traits_select.test | LINK | 0.087121 | 0.229440 | 0.275137 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.089295 | 0.231779 | 0.271170 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.082427 | 0.225470 | 0.281801 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.084800 | 0.227577 | 0.272200 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.088954 | 0.225539 | 0.269830 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.088560 | 0.219044 | 0.265449 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.088204 | 0.228061 | 0.270000 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.083727 | 0.232349 | 0.269480 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.090323 | 0.220513 | 0.268684 | — | — | — |
| windows_object_handle.test | LINK | 0.229415 | 0.640048 | 0.720746 | — | — | — |
| windows_object_handle_select.test | LINK | 0.244550 | 0.682517 | 0.897688 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.238503 | 0.663755 | 0.771003 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.275602 | 0.702388 | 0.928331 | — | — | — |
| windows_random_access_handle.test | LINK | 0.304642 | 0.616071 | 0.715492 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.332726 | 0.664279 | 0.881202 | — | — | — |
| windows_stream_handle.test | LINK | 0.328611 | 0.632845 | 0.712193 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.327501 | 0.673547 | 0.903785 | — | — | — |
| writable_pipe.test | LINK | 0.572664 | 2.717518 | 2.249529 | — | — | — |
| writable_pipe_select.test | LINK | 0.592981 | 2.843142 | 2.396088 | — | — | — |
| write.test | RUN | 2.383569 | 13.752988 | 12.280906 | 0.002622 | 0.002389 | 0.002274 |
| write_select.test | RUN | 2.398654 | 13.889047 | 12.268602 | 0.002344 | 0.002402 | 0.001814 |
| write_at.test | RUN | 2.343559 | 20.192335 | 15.706281 | 0.002751 | 0.002415 | 0.002413 |
| write_at_select.test | RUN | 2.379597 | 19.911146 | 15.934083 | 0.002652 | 0.002154 | 0.002481 |
| any_executor.test | RUN | 0.803643 | 6.690510 | 5.142501 | 0.002436 | 0.002608 | 0.002303 |
| blocking.test | RUN | 1.440977 | 8.052875 | 10.107767 | 0.006476 | 0.005595 | 0.006384 |
| blocking_adaptation.test | RUN | 0.757151 | 3.422512 | 4.459358 | 0.003526 | 0.003787 | 0.003750 |
| context_as.test | RUN | 0.455098 | 2.453699 | 1.563940 | 0.001746 | 0.001992 | 0.001525 |
| executor.test | RUN | 0.130091 | 0.240377 | 0.284731 | 0.001784 | 0.001813 | 0.001674 |
| inline_exception_handling.test | RUN | 1.473582 | 7.457868 | 9.319510 | 0.005432 | 0.004732 | 0.005626 |
| invocable_archetype.test | RUN | 0.119800 | 0.248791 | 0.274382 | 0.002232 | 0.001817 | 0.001595 |
| mapping.test | RUN | 1.367989 | 7.424242 | 9.986424 | 0.004844 | 0.004698 | 0.004724 |
| outstanding_work.test | RUN | 0.685798 | 3.056577 | 4.370268 | 0.003678 | 0.003854 | 0.003105 |
| prefer_only.test | RUN | 0.253064 | 1.226922 | 0.964752 | 0.001819 | 0.001802 | 0.001609 |
| relationship.test | RUN | 0.658952 | 3.098000 | 4.310824 | 0.002881 | 0.003609 | 0.002506 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.015× | 1.036×, 0.993× | 0.994× |
| clang | 0.993× | 0.998×, 0.988× | 0.998× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52744780904).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 6 | 0.001471s | 0.001470s | 0.001491s | byte equality observed |
| any_completion_executor_select.test | 7 | 0.001439s | 0.001424s | 0.001459s | byte equality observed |
| any_completion_handler.test | 7 | 0.001159s | 0.001130s | 0.001161s | byte equality observed |
| any_completion_handler_select.test | 10 | 0.001148s | 0.001144s | 0.001172s | byte equality observed |
| any_io_executor.test | 7 | 0.001451s | 0.001413s | 0.001469s | byte equality observed |
| any_io_executor_select.test | 5 | 0.001448s | 0.001444s | 0.001479s | byte equality observed |
| append.test | 10 | 0.001122s | 0.001061s | 0.001109s | byte equality observed |
| append_select.test | 9 | 0.001104s | 0.001081s | 0.001115s | byte equality observed |
| as_tuple.test | 10 | 0.001190s | 0.001134s | 0.001179s | byte equality observed |
| as_tuple_select.test | 10 | 0.001142s | 0.001074s | 0.001129s | byte equality observed |
| bind_allocator.test | 1 | 0.001597s | 0.001532s | 0.001663s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001319s | 0.001151s | 0.001324s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.001109s | 0.001077s | 0.001129s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.000996s | 0.000953s | 0.000965s | byte equality observed |
| bind_executor.test | 1 | 0.001648s | 0.001554s | 0.001650s | byte equality observed |
| bind_executor_select.test | 1 | 0.001917s | 0.001924s | 0.001891s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.000990s | 0.000993s | 0.001013s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.000957s | 0.000968s | 0.000993s | byte equality observed |
| buffer.test | 10 | 0.000951s | 0.000953s | 0.000946s | byte equality observed |
| buffer_select.test | 10 | 0.000931s | 0.000915s | 0.000945s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001245s | 0.001237s | 0.001242s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.001196s | 0.001180s | 0.001184s | byte equality observed |
| buffered_stream.test | 10 | 0.001220s | 0.001202s | 0.001220s | byte equality observed |
| buffered_stream_select.test | 10 | 0.001218s | 0.001183s | 0.001213s | byte equality observed |
| buffered_write_stream.test | 10 | 0.001196s | 0.001209s | 0.001230s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.001212s | 0.001179s | 0.001221s | byte equality observed |
| buffers_iterator.test | 10 | 0.000921s | 0.000928s | 0.000933s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.000905s | 0.000880s | 0.000896s | byte equality observed |
| cancel_after.test | 1 | 0.003318s | 0.003149s | 0.003434s | byte equality observed |
| cancel_after_select.test | 1 | 0.002616s | 0.002465s | 0.002719s | byte equality observed |
| cancel_at.test | 1 | 0.003590s | 0.003481s | 0.003718s | byte equality observed |
| cancel_at_select.test | 1 | 0.003466s | 0.003207s | 0.003659s | byte equality observed |
| co_composed.test | 10 | 0.000937s | 0.000941s | 0.000994s | byte equality observed |
| co_composed_select.test | 10 | 0.000899s | 0.000881s | 0.000942s | byte equality observed |
| compose.test | 1 | 0.001579s | 0.001544s | 0.001615s | byte equality observed |
| compose_select.test | 1 | 0.001279s | 0.001347s | 0.001301s | byte equality observed |
| composed.test | 1 | 0.001981s | 0.001952s | 0.001967s | byte equality observed |
| composed_select.test | 1 | 0.001444s | 0.001473s | 0.001449s | byte equality observed |
| config.test | 10 | 0.000997s | 0.001014s | 0.001023s | byte equality observed |
| config_select.test | 10 | 0.000988s | 0.000972s | 0.000998s | byte equality observed |
| connect_pipe.test | 10 | 0.000993s | 0.001018s | 0.001022s | byte equality observed |
| connect_pipe_select.test | 10 | 0.000987s | 0.000992s | 0.000999s | byte equality observed |
| consign.test | 10 | 0.000974s | 0.001000s | 0.001007s | byte equality observed |
| consign_select.test | 10 | 0.000941s | 0.000930s | 0.000966s | byte equality observed |
| deadline_timer.test | 1 | 0.002217s | 0.002199s | 0.002378s | byte equality observed |
| deadline_timer_select.test | 1 | 0.001997s | 0.001989s | 0.002059s | byte equality observed |
| deferred.test | 10 | 0.000916s | 0.000895s | 0.000899s | byte equality observed |
| deferred_select.test | 10 | 0.000856s | 0.000846s | 0.000844s | byte equality observed |
| disposition.test | 10 | 0.000913s | 0.000896s | 0.000893s | byte equality observed |
| disposition_select.test | 10 | 0.000923s | 0.000897s | 0.000888s | byte equality observed |
| error.test | 10 | 0.000869s | 0.000881s | 0.000885s | byte equality observed |
| error_select.test | 10 | 0.000887s | 0.000875s | 0.000876s | byte equality observed |
| inline_executor.test | 10 | 0.000905s | 0.000900s | 0.000892s | byte equality observed |
| inline_executor_select.test | 10 | 0.000896s | 0.000904s | 0.000876s | byte equality observed |
| inline_or_executor.test | 10 | 0.000891s | 0.000909s | 0.000902s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.000897s | 0.000906s | 0.000899s | byte equality observed |
| io_context.test | 1 | 0.001795s | 0.001778s | 0.001805s | byte equality observed |
| io_context_select.test | 1 | 0.002124s | 0.002161s | 0.002251s | byte equality observed |
| io_context_strand.test | 1 | 0.002190s | 0.002126s | 0.002280s | byte equality observed |
| io_context_strand_select.test | 1 | 0.001955s | 0.001889s | 0.001966s | byte equality observed |
| ip_host_name.test | 10 | 0.000925s | 0.000942s | 0.000927s | byte equality observed |
| ip_host_name_select.test | 10 | 0.000867s | 0.000885s | 0.000883s | byte equality observed |
| ip_icmp.test | 10 | 0.000892s | 0.000911s | 0.000896s | byte equality observed |
| ip_icmp_select.test | 10 | 0.000894s | 0.000914s | 0.000896s | byte equality observed |
| ip_multicast.test | 10 | 0.000979s | 0.000983s | 0.000986s | byte equality observed |
| ip_multicast_select.test | 10 | 0.000942s | 0.000954s | 0.000970s | byte equality observed |
| ip_tcp.test | 10 | 0.001358s | 0.001344s | 0.001370s | byte equality observed |
| ip_tcp_select.test | 10 | 0.001290s | 0.001287s | 0.001300s | byte equality observed |
| ip_udp.test | 10 | 0.000989s | 0.000989s | 0.001004s | byte equality observed |
| ip_udp_select.test | 10 | 0.000993s | 0.000981s | 0.000989s | byte equality observed |
| ip_unicast.test | 10 | 0.000952s | 0.000954s | 0.000955s | byte equality observed |
| ip_unicast_select.test | 10 | 0.000942s | 0.000939s | 0.000934s | byte equality observed |
| ip_v6_only.test | 10 | 0.000958s | 0.000965s | 0.000956s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.000939s | 0.000984s | 0.000942s | byte equality observed |
| is_read_buffered.test | 10 | 0.000887s | 0.000906s | 0.000888s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.000913s | 0.000901s | 0.000899s | byte equality observed |
| is_write_buffered.test | 10 | 0.000914s | 0.000909s | 0.000887s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.000927s | 0.000925s | 0.000881s | byte equality observed |
| prepend.test | 10 | 0.000969s | 0.000990s | 0.000995s | byte equality observed |
| prepend_select.test | 10 | 0.000963s | 0.000964s | 0.000942s | byte equality observed |
| read.test | 10 | 0.001361s | 0.001335s | 0.001306s | byte equality observed |
| read_at.test | 10 | 0.001559s | 0.001580s | 0.001462s | byte equality observed |
| read_at_select.test | 10 | 0.001532s | 0.001597s | 0.001480s | byte equality observed |
| read_select.test | 10 | 0.001344s | 0.001314s | 0.001327s | byte equality observed |
| read_until.test | 10 | 0.001117s | 0.001085s | 0.001106s | byte equality observed |
| read_until_select.test | 10 | 0.001104s | 0.001082s | 0.001099s | byte equality observed |
| recycling_allocator.test | 10 | 0.000942s | 0.000906s | 0.000935s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.000913s | 0.000909s | 0.000939s | byte equality observed |
| signal_set.test | 10 | 0.000936s | 0.000950s | 0.000915s | byte equality observed |
| signal_set_select.test | 10 | 0.000934s | 0.000928s | 0.000923s | byte equality observed |
| socket_base.test | 10 | 0.001064s | 0.001015s | 0.001052s | byte equality observed |
| socket_base_select.test | 10 | 0.001027s | 0.000995s | 0.001013s | byte equality observed |
| spawn.test | 10 | 0.001124s | 0.001133s | 0.001125s | byte equality observed |
| spawn_select.test | 10 | 0.001112s | 0.001102s | 0.001117s | byte equality observed |
| static_thread_pool.test | 10 | 0.000911s | 0.000894s | 0.000909s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.000883s | 0.000869s | 0.000881s | byte equality observed |
| strand.test | 1 | 0.001861s | 0.001745s | 0.001891s | byte equality observed |
| strand_select.test | 1 | 0.001473s | 0.001454s | 0.001572s | byte equality observed |
| streambuf.test | 7 | 0.000988s | 0.000964s | 0.000970s | byte equality observed |
| streambuf_select.test | 9 | 0.000934s | 0.000938s | 0.000954s | byte equality observed |
| thread_pool.test | 5 | 0.002009s | 0.001955s | 0.002033s | byte equality observed |
| thread_pool_select.test | 8 | 0.001965s | 0.001975s | 0.001962s | byte equality observed |
| write.test | 10 | 0.001380s | 0.001352s | 0.001362s | byte equality observed |
| write_at.test | 10 | 0.001466s | 0.001444s | 0.001404s | byte equality observed |
| write_at_select.test | 10 | 0.001443s | 0.001442s | 0.001409s | byte equality observed |
| write_select.test | 10 | 0.001388s | 0.001321s | 0.001330s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52744780904).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
