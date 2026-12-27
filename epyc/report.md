# Public benchmarks: AMD EPYC

Measured compiler: [`42e8d622e`](https://github.com/urustc/urustc/commit/42e8d622e1e56249f513ef5869c2fdfe64e2f1a9) · [CI run](https://github.com/urustc/urustc/actions/runs/52090319098) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: AMD EPYC 7763 64-Core Processor.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.23× | 79 | 3.23× | 79 |
| Compile CPU, `-O0` | 2.87× | 79 | 3.38× | 79 |
| Compile CPU, `-O3` | 4.10× | 81 | 4.19× | 81 |
| Compile peak RSS, `-O0` | 1.43× | 81 | 2.28× | 81 |
| Compile peak RSS, `-O3` | 1.71× | 81 | 2.42× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 0.99× | 81 | 0.95× | 81 |
| Run CPU, `-O0` | 1.21× | 81 | 1.23× | 81 |
| Run CPU, `-O3` | 1.04× | 81 | 1.03× | 80 |
| Run instructions, `-O3` | 1.04× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.922 to 1.081; raw observations and block ratios are retained in the artifact.

## Slowest generated code, by run-time instructions

| Program | vs g++ |
| --- | ---: |
| tramp3d-v4 | 0.72× |
| bg/nbody/2 | 0.82× |
| bg/spectralnorm/1 | 0.83× |
| bg/nbody/1 | 0.84× |
| bg/mandelbrot/7 | 0.86× |
| bg/mandelbrot/9 | 0.87× |
| bg/mandelbrot/5 | 0.88× |
| bg/nbody/3 | 0.89× |
| CoyoteBench/fftbench | 0.89× |
| bg/mandelbrot/2 | 0.91× |

## Compile CPU times

Times are CPU seconds, excluding linking. Speed is reference time divided by cppgm time; higher is better. Every program is listed. Missing times show a dash. Ratios are omitted for failed programs or when either time is below 10 ms.

Compilation is measured once per compiler and level; the ABBA/BAAB repetitions apply to generated-program execution and self-built compiler speed.

### O0 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.103 | 0.409 | 3.97× | 0.367 | 3.56× | ok |
| Adobe-C++/loop_unroll | 0.096 | 0.812 | 8.46× | 0.363 | 3.78× | ok |
| Adobe-C++/simple_types_constant_folding | 0.125 | 0.964 | 7.71× | 0.460 | 3.68× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.083 | 0.706 | 8.51× | 0.370 | 4.46× | ok |
| Adobe-C++/stepanov_abstraction | 0.086 | 0.260 | 3.02× | 0.210 | 2.44× | ok |
| Adobe-C++/stepanov_vector | 0.109 | 0.414 | 3.80× | 0.380 | 3.49× | ok |
| Bullet | 7.556 | 27.083 | 3.58× | 30.491 | 4.04× | ok |
| CLAMR | 4.339 | 13.333 | 3.07× | 13.357 | 3.08× | ok |
| CoyoteBench/almabench | 0.063 | 0.130 | 2.06× | 0.136 | 2.16× | ok |
| CoyoteBench/fftbench | 0.202 | 0.385 | 1.91× | 0.787 | 3.90× | ok |
| CoyoteBench/huffbench | 0.045 | 0.104 | 2.31× | 0.138 | 3.07× | ok |
| CoyoteBench/lpbench | 0.062 | 0.139 | 2.24× | 0.207 | 3.34× | ok |
| DOE/HACCKernels | 0.234 | 0.508 | 2.17× | 0.559 | 2.39× | ok |
| DOE/HPCCG | 1.357 | 2.574 | 1.90× | 3.469 | 2.56× | ok |
| DOE/PENNANT | 2.256 | 5.755 | 2.55× | 8.019 | 3.55× | ok |
| DOE/miniFE | 1.104 | 2.875 | 2.60× | 4.496 | 4.07× | ok |
| Misc-C++-EH/spirit | 0.818 | 4.197 | 5.13× | 3.856 | 4.71× | ok |
| Misc-C++-Large/ray | 0.188 | 0.435 | 2.31× | 0.651 | 3.46× | ok |
| Misc-C++-Large/sphereflake | 0.149 | 0.367 | 2.46× | 0.633 | 4.25× | ok |
| Misc-C++/bigfib | 0.207 | 0.615 | 2.97× | 0.903 | 4.36× | ok |
| Misc-C++/oopack_v1p8 | 0.049 | 0.135 | 2.76× | 0.182 | 3.71× | ok |
| Misc-C++/stepanov_container | 0.311 | 0.860 | 2.77× | 1.064 | 3.42× | ok |
| Misc-C++/stepanov_v1p2 | 0.048 | 0.179 | 3.73× | 0.150 | 3.12× | ok |
| PAQ8p | 0.138 | 0.692 | 5.01× | 0.432 | 3.13× | ok |
| Prolangs-C++/life | 0.005 | 0.046 | — | 0.045 | — | ok |
| Prolangs-C++/ocean | 0.018 | 0.096 | 5.33× | 0.079 | 4.39× | ok |
| Prolangs-C++/primes | 0.009 | 0.037 | — | 0.041 | — | ok |
| Shootout-C++-EH/except | 0.115 | 0.260 | 2.26× | 0.376 | 3.27× | ok |
| Shootout-C++/ackermann | 0.112 | 0.241 | 2.15× | 0.464 | 4.14× | ok |
| Shootout-C++/ary3 | 0.149 | 0.344 | 2.31× | 0.534 | 3.58× | ok |
| Shootout-C++/fibo | 0.133 | 0.262 | 1.97× | 0.350 | 2.63× | ok |
| Shootout-C++/hash | 0.155 | 0.407 | 2.63× | 0.554 | 3.57× | ok |
| Shootout-C++/hash2 | 0.164 | 0.560 | 3.41× | 0.673 | 4.10× | ok |
| Shootout-C++/heapsort | 0.130 | 0.285 | 2.19× | 0.428 | 3.29× | ok |
| Shootout-C++/lists | 0.123 | 0.409 | 3.33× | 0.428 | 3.48× | ok |
| Shootout-C++/lists1 | 0.140 | 0.348 | 2.49× | 0.470 | 3.36× | ok |
| Shootout-C++/matrix | 0.108 | 0.239 | 2.21× | 0.363 | 3.36× | ok |
| Shootout-C++/methcall | 0.105 | 0.237 | 2.26× | 0.348 | 3.31× | ok |
| Shootout-C++/moments | 0.154 | 0.382 | 2.48× | 0.500 | 3.25× | ok |
| Shootout-C++/random | 0.129 | 0.292 | 2.26× | 0.438 | 3.40× | ok |
| Shootout-C++/sieve | 0.152 | 0.368 | 2.42× | 0.475 | 3.12× | ok |
| SmallPT | 0.049 | 0.127 | 2.59× | 0.140 | 2.86× | ok |
| Stanford/Bubblesort | 0.014 | 0.041 | 2.93× | 0.048 | 3.43× | ok |
| Stanford/FloatMM | 0.014 | 0.042 | 3.00× | 0.046 | 3.29× | ok |
| Stanford/Puzzle | 0.015 | 0.057 | 3.80× | 0.050 | 3.33× | ok |
| Stanford/Treesort | 0.014 | 0.043 | 3.07× | 0.051 | 3.64× | ok |
| bg/binarytrees/2 | 0.114 | 0.247 | 2.17× | 0.383 | 3.36× | ok |
| bg/fannkuchredux/3 | 0.056 | 0.109 | 1.95× | 0.163 | 2.91× | ok |
| bg/fasta/1 | 0.089 | 0.200 | 2.25× | 0.235 | 2.64× | ok |
| bg/fasta/2 | 0.085 | 0.194 | 2.28× | 0.248 | 2.92× | ok |
| bg/fasta/3 | 0.132 | 0.286 | 2.17× | 0.416 | 3.15× | ok |
| bg/fasta/4 | 0.121 | 0.273 | 2.26× | 0.335 | 2.77× | ok |
| bg/fasta/6 | 0.255 | 0.588 | 2.31× | 0.727 | 2.85× | ok |
| bg/mandelbrot/0 | 0.251 | 0.656 | 2.61× | 0.772 | 3.08× | ok |
| bg/mandelbrot/2 | 0.156 | 0.339 | 2.17× | 0.490 | 3.14× | ok |
| bg/mandelbrot/3 | 0.155 | 0.310 | 2.00× | 0.481 | 3.10× | ok |
| bg/mandelbrot/5 | 0.070 | 0.167 | 2.39× | 0.212 | 3.03× | ok |
| bg/mandelbrot/7 | 0.074 | 0.187 | 2.53× | 0.228 | 3.08× | ok |
| bg/mandelbrot/9 | 0.068 | 0.168 | 2.47× | 0.252 | 3.71× | ok |
| bg/nbody/1 | 0.053 | 0.157 | 2.96× | 0.163 | 3.08× | ok |
| bg/nbody/2 | 0.048 | 0.104 | 2.17× | 0.131 | 2.73× | ok |
| bg/nbody/3 | 0.049 | 0.114 | 2.33× | 0.152 | 3.10× | ok |
| bg/nbody/6 | 0.054 | 0.152 | 2.81× | 0.170 | 3.15× | ok |
| bg/pidigits/4 | 0.239 | 0.439 | 1.84× | 0.753 | 3.15× | ok |
| bg/pidigits/5 | 0.169 | 0.300 | 1.78× | 0.495 | 2.93× | ok |
| bg/revcomp/1 | 0.130 | 0.319 | 2.45× | 0.433 | 3.33× | ok |
| bg/revcomp/5 | 0.133 | 0.307 | 2.31× | 0.499 | 3.75× | ok |
| bg/spectralnorm/1 | 0.177 | 0.396 | 2.24× | 0.806 | 4.55× | ok |
| box2d | 2.496 | 7.149 | 2.86× | 9.973 | 4.00× | ok |
| fmt | 0.801 | 3.688 | 4.60× | 3.492 | 4.36× | ok |
| hexxagon | 0.456 | 1.069 | 2.34× | 1.611 | 3.53× | ok |
| lambda | 0.094 | 0.481 | 5.12× | 0.388 | 4.13× | ok |
| minisat | 0.109 | 0.461 | 4.23× | 0.426 | 3.91× | ok |
| nlohmann-json | 0.581 | 2.921 | 5.03× | 2.702 | 4.65× | ok |
| pugixml | 0.486 | 1.711 | 3.52× | 1.879 | 3.87× | ok |
| pugixml-tests | 6.435 | 22.647 | 3.52× | 22.168 | 3.44× | ok |
| rapidjson | 0.226 | 0.727 | 3.22× | 0.738 | 3.27× | ok |
| re2 | 6.487 | 16.374 | 2.52× | 11.984 | 1.85× | ok |
| re2-test-re2 | 8.302 | 25.603 | 3.08× | 28.615 | 3.45× | ok |
| re2-test-search | 7.789 | 22.484 | 2.89× | 28.808 | 3.70× | ok |
| tramp3d-v4 | 1.041 | 12.335 | 11.85× | 4.637 | 4.45× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.174 | 1.306 | 7.51× | 1.010 | 5.80× | ok |
| Adobe-C++/loop_unroll | 0.708 | 8.083 | 11.42× | 6.287 | 8.88× | ok |
| Adobe-C++/simple_types_constant_folding | 0.393 | 4.010 | 10.20× | 3.334 | 8.48× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.335 | 3.149 | 9.40× | 2.824 | 8.43× | ok |
| Adobe-C++/stepanov_abstraction | 0.161 | 1.530 | 9.50× | 0.789 | 4.90× | ok |
| Adobe-C++/stepanov_vector | 0.189 | 2.150 | 11.38× | 1.103 | 5.84× | ok |
| Bullet | 10.103 | 55.091 | 5.45× | 43.582 | 4.31× | ok |
| CLAMR | 6.005 | 35.298 | 5.88× | 28.472 | 4.74× | ok |
| CoyoteBench/almabench | 0.051 | 0.236 | 4.63× | 0.187 | 3.67× | ok |
| CoyoteBench/fftbench | 0.212 | 0.599 | 2.83× | 0.985 | 4.65× | ok |
| CoyoteBench/huffbench | 0.055 | 0.293 | 5.33× | 0.275 | 5.00× | ok |
| CoyoteBench/lpbench | 0.073 | 0.309 | 4.23× | 0.382 | 5.23× | ok |
| DOE/HACCKernels | 0.193 | 0.667 | 3.46× | 0.639 | 3.31× | ok |
| DOE/HPCCG | 1.422 | 3.556 | 2.50× | 3.933 | 2.77× | ok |
| DOE/PENNANT | 2.675 | 8.742 | 3.27× | 9.987 | 3.73× | ok |
| DOE/miniFE | 1.541 | 5.814 | 3.77× | 6.135 | 3.98× | ok |
| Misc-C++-EH/spirit | 0.946 | 5.108 | 5.40× | 5.979 | 6.32× | ok |
| Misc-C++-Large/ray | 0.199 | 0.747 | 3.75× | 0.832 | 4.18× | ok |
| Misc-C++-Large/sphereflake | 0.207 | 1.338 | 6.46× | 0.667 | 3.22× | ok |
| Misc-C++/bigfib | 0.248 | 0.907 | 3.66× | 1.077 | 4.34× | ok |
| Misc-C++/oopack_v1p8 | 0.058 | 0.243 | 4.19× | 0.285 | 4.91× | ok |
| Misc-C++/stepanov_container | 0.405 | 1.518 | 3.75× | 1.370 | 3.38× | ok |
| Misc-C++/stepanov_v1p2 | 0.062 | 0.326 | 5.26× | 0.288 | 4.65× | ok |
| PAQ8p | 0.489 | 6.029 | 12.33× | 2.680 | 5.48× | ok |
| Prolangs-C++/life | 0.014 | 0.145 | 10.36× | 0.098 | 7.00× | ok |
| Prolangs-C++/ocean | 0.034 | 0.307 | 9.03× | 0.180 | 5.29× | ok |
| Prolangs-C++/primes | 0.011 | 0.053 | 4.82× | 0.052 | 4.73× | ok |
| Shootout-C++-EH/except | 0.114 | 0.308 | 2.70× | 0.385 | 3.38× | ok |
| Shootout-C++/ackermann | 0.116 | 0.297 | 2.56× | 0.445 | 3.84× | ok |
| Shootout-C++/ary3 | 0.135 | 0.396 | 2.93× | 0.634 | 4.70× | ok |
| Shootout-C++/fibo | 0.144 | 0.341 | 2.37× | 0.360 | 2.50× | ok |
| Shootout-C++/hash | 0.178 | 0.541 | 3.04× | 0.686 | 3.85× | ok |
| Shootout-C++/hash2 | 0.252 | 0.606 | 2.40× | 0.738 | 2.93× | ok |
| Shootout-C++/heapsort | 0.138 | 0.333 | 2.41× | 0.444 | 3.22× | ok |
| Shootout-C++/lists | 0.136 | 0.376 | 2.76× | 0.442 | 3.25× | ok |
| Shootout-C++/lists1 | 0.154 | 0.410 | 2.66× | 0.522 | 3.39× | ok |
| Shootout-C++/matrix | 0.120 | 0.326 | 2.72× | 0.497 | 4.14× | ok |
| Shootout-C++/methcall | 0.112 | 0.279 | 2.49× | 0.369 | 3.29× | ok |
| Shootout-C++/moments | 0.167 | 0.465 | 2.78× | 0.591 | 3.54× | ok |
| Shootout-C++/random | 0.138 | 0.292 | 2.12× | 0.433 | 3.14× | ok |
| Shootout-C++/sieve | 0.157 | 0.360 | 2.29× | 0.507 | 3.23× | ok |
| SmallPT | 0.059 | 0.474 | 8.03× | 0.250 | 4.24× | ok |
| Stanford/Bubblesort | 0.018 | 0.078 | 4.33× | 0.070 | 3.89× | ok |
| Stanford/FloatMM | 0.019 | 0.088 | 4.63× | 0.116 | 6.11× | ok |
| Stanford/Puzzle | 0.030 | 0.171 | 5.70× | 0.169 | 5.63× | ok |
| Stanford/Treesort | 0.019 | 0.117 | 6.16× | 0.077 | 4.05× | ok |
| bg/binarytrees/2 | 0.119 | 0.613 | 5.15× | 0.406 | 3.41× | ok |
| bg/fannkuchredux/3 | 0.067 | 0.189 | 2.82× | 0.201 | 3.00× | ok |
| bg/fasta/1 | 0.095 | 0.251 | 2.64× | 0.297 | 3.13× | ok |
| bg/fasta/2 | 0.091 | 0.240 | 2.64× | 0.400 | 4.40× | ok |
| bg/fasta/3 | 0.139 | 0.345 | 2.48× | 0.576 | 4.14× | ok |
| bg/fasta/4 | 0.125 | 0.293 | 2.34× | 0.469 | 3.75× | ok |
| bg/fasta/6 | 0.235 | 0.664 | 2.83× | 0.864 | 3.68× | ok |
| bg/mandelbrot/0 | 0.265 | 0.967 | 3.65× | 1.108 | 4.18× | ok |
| bg/mandelbrot/2 | 0.145 | 0.463 | 3.19× | 0.498 | 3.43× | ok |
| bg/mandelbrot/3 | 0.157 | 0.358 | 2.28× | 0.577 | 3.68× | ok |
| bg/mandelbrot/5 | 0.076 | 0.224 | 2.95× | 0.247 | 3.25× | ok |
| bg/mandelbrot/7 | 0.083 | 0.268 | 3.23× | 0.286 | 3.45× | ok |
| bg/mandelbrot/9 | 0.076 | 0.259 | 3.41× | 0.269 | 3.54× | ok |
| bg/nbody/1 | 0.063 | 0.232 | 3.68× | 0.301 | 4.78× | ok |
| bg/nbody/2 | 0.052 | 0.201 | 3.87× | 0.181 | 3.48× | ok |
| bg/nbody/3 | 0.057 | 0.195 | 3.42× | 0.235 | 4.12× | ok |
| bg/nbody/6 | 0.057 | 0.258 | 4.53× | 0.277 | 4.86× | ok |
| bg/pidigits/4 | 0.226 | 0.488 | 2.16× | 0.738 | 3.27× | ok |
| bg/pidigits/5 | 0.171 | 0.346 | 2.02× | 0.520 | 3.04× | ok |
| bg/revcomp/1 | 0.149 | 0.394 | 2.64× | 0.655 | 4.40× | ok |
| bg/revcomp/5 | 0.161 | 0.338 | 2.10× | 0.604 | 3.75× | ok |
| bg/spectralnorm/1 | 0.184 | 0.522 | 2.84× | 0.847 | 4.60× | ok |
| box2d | 3.164 | 10.791 | 3.41× | 11.005 | 3.48× | ok |
| fmt | 1.292 | 7.849 | 6.08× | 6.939 | 5.37× | ok |
| hexxagon | 0.558 | 1.638 | 2.94× | 1.937 | 3.47× | ok |
| lambda | 0.194 | 1.661 | 8.56× | 0.870 | 4.48× | ok |
| minisat | 0.236 | 1.520 | 6.44× | 1.087 | 4.61× | ok |
| nlohmann-json | 0.954 | 4.453 | 4.67× | 4.960 | 5.20× | ok |
| pugixml | 0.984 | 8.199 | 8.33× | 5.991 | 6.09× | ok |
| pugixml-tests | 9.218 | 52.236 | 5.67× | 42.131 | 4.57× | ok |
| rapidjson | 0.357 | 1.847 | 5.17× | 1.285 | 3.60× | ok |
| re2 | 4.975 | 26.633 | 5.35× | 16.521 | 3.32× | ok |
| re2-test-re2 | 10.003 | 40.311 | 4.03× | 40.932 | 4.09× | ok |
| re2-test-search | 9.215 | 36.721 | 3.98× | 35.592 | 3.86× | ok |
| tramp3d-v4 | 2.950 | 26.191 | 8.88× | 19.925 | 6.75× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.095 | 0.241 | 2.54× | 0.300 | 3.16× | ok |
| Adobe-C++/loop_unroll | 0.062 | 0.183 | 2.95× | 0.215 | 3.47× | ok |
| Adobe-C++/simple_types_constant_folding | 0.078 | 0.175 | 2.24× | 0.230 | 2.95× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.060 | 0.157 | 2.62× | 0.201 | 3.35× | ok |
| Adobe-C++/stepanov_abstraction | 0.064 | 0.112 | 1.75× | 0.159 | 2.48× | ok |
| Adobe-C++/stepanov_vector | 0.120 | 0.211 | 1.76× | 0.311 | 2.59× | ok |
| Bullet | 6.926 | 16.421 | 2.37× | 25.942 | 3.75× | ok |
| CLAMR | 4.095 | 7.559 | 1.85× | 11.488 | 2.81× | ok |
| CoyoteBench/almabench | 0.061 | 0.117 | 1.92× | 0.131 | 2.15× | ok |
| CoyoteBench/fftbench | 0.197 | 0.352 | 1.79× | 0.717 | 3.64× | ok |
| CoyoteBench/huffbench | 0.045 | 0.091 | 2.02× | 0.131 | 2.91× | ok |
| CoyoteBench/lpbench | 0.055 | 0.114 | 2.07× | 0.184 | 3.35× | ok |
| DOE/HACCKernels | 0.224 | 0.485 | 2.17× | 0.520 | 2.32× | ok |
| DOE/HPCCG | 1.309 | 2.241 | 1.71× | 3.242 | 2.48× | ok |
| DOE/PENNANT | 2.346 | 4.532 | 1.93× | 6.757 | 2.88× | ok |
| DOE/miniFE | 0.899 | 1.949 | 2.17× | 3.749 | 4.17× | ok |
| Misc-C++-EH/spirit | 0.478 | 1.369 | 2.86× | 2.298 | 4.81× | ok |
| Misc-C++-Large/ray | 0.181 | 0.371 | 2.05× | 0.592 | 3.27× | ok |
| Misc-C++-Large/sphereflake | 0.155 | 0.332 | 2.14× | 0.582 | 3.75× | ok |
| Misc-C++/bigfib | 0.209 | 0.484 | 2.32× | 0.769 | 3.68× | ok |
| Misc-C++/oopack_v1p8 | 0.047 | 0.100 | 2.13× | 0.167 | 3.55× | ok |
| Misc-C++/stepanov_container | 0.276 | 0.534 | 1.93× | 0.974 | 3.53× | ok |
| Misc-C++/stepanov_v1p2 | 0.044 | 0.106 | 2.41× | 0.127 | 2.89× | ok |
| PAQ8p | 0.073 | 0.227 | 3.11× | 0.267 | 3.66× | ok |
| Prolangs-C++/life | 0.004 | 0.014 | — | 0.031 | — | ok |
| Prolangs-C++/ocean | 0.015 | 0.038 | 2.53× | 0.053 | 3.53× | ok |
| Prolangs-C++/primes | 0.009 | 0.028 | — | 0.036 | — | ok |
| Shootout-C++-EH/except | 0.113 | 0.271 | 2.40× | 0.346 | 3.06× | ok |
| Shootout-C++/ackermann | 0.110 | 0.247 | 2.25× | 0.368 | 3.35× | ok |
| Shootout-C++/ary3 | 0.145 | 0.327 | 2.26× | 0.459 | 3.17× | ok |
| Shootout-C++/fibo | 0.140 | 0.274 | 1.96× | 0.340 | 2.43× | ok |
| Shootout-C++/hash | 0.146 | 0.318 | 2.18× | 0.507 | 3.47× | ok |
| Shootout-C++/hash2 | 0.155 | 0.444 | 2.86× | 0.578 | 3.73× | ok |
| Shootout-C++/heapsort | 0.133 | 0.288 | 2.17× | 0.408 | 3.07× | ok |
| Shootout-C++/lists | 0.119 | 0.347 | 2.92× | 0.395 | 3.32× | ok |
| Shootout-C++/lists1 | 0.136 | 0.292 | 2.15× | 0.436 | 3.21× | ok |
| Shootout-C++/matrix | 0.109 | 0.239 | 2.19× | 0.343 | 3.15× | ok |
| Shootout-C++/methcall | 0.106 | 0.237 | 2.24× | 0.332 | 3.13× | ok |
| Shootout-C++/moments | 0.148 | 0.309 | 2.09× | 0.452 | 3.05× | ok |
| Shootout-C++/random | 0.132 | 0.295 | 2.23× | 0.415 | 3.14× | ok |
| Shootout-C++/sieve | 0.163 | 0.309 | 1.90× | 0.423 | 2.60× | ok |
| SmallPT | 0.047 | 0.085 | 1.81× | 0.129 | 2.74× | ok |
| Stanford/Bubblesort | 0.015 | 0.038 | 2.53× | 0.046 | 3.07× | ok |
| Stanford/FloatMM | 0.014 | 0.037 | 2.64× | 0.045 | 3.21× | ok |
| Stanford/Puzzle | 0.015 | 0.046 | 3.07× | 0.047 | 3.13× | ok |
| Stanford/Treesort | 0.014 | 0.037 | 2.64× | 0.052 | 3.71× | ok |
| bg/binarytrees/2 | 0.113 | 0.246 | 2.18× | 0.406 | 3.59× | ok |
| bg/fannkuchredux/3 | 0.054 | 0.095 | 1.76× | 0.158 | 2.93× | ok |
| bg/fasta/1 | 0.087 | 0.164 | 1.89× | 0.218 | 2.51× | ok |
| bg/fasta/2 | 0.079 | 0.158 | 2.00× | 0.229 | 2.90× | ok |
| bg/fasta/3 | 0.132 | 0.271 | 2.05× | 0.393 | 2.98× | ok |
| bg/fasta/4 | 0.116 | 0.239 | 2.06× | 0.315 | 2.72× | ok |
| bg/fasta/6 | 0.195 | 0.481 | 2.47× | 0.676 | 3.47× | ok |
| bg/mandelbrot/0 | 0.218 | 0.513 | 2.35× | 0.705 | 3.23× | ok |
| bg/mandelbrot/2 | 0.148 | 0.349 | 2.36× | 0.497 | 3.36× | ok |
| bg/mandelbrot/3 | 0.152 | 0.302 | 1.99× | 0.475 | 3.12× | ok |
| bg/mandelbrot/5 | 0.067 | 0.139 | 2.07× | 0.196 | 2.93× | ok |
| bg/mandelbrot/7 | 0.069 | 0.142 | 2.06× | 0.281 | 4.07× | ok |
| bg/mandelbrot/9 | 0.064 | 0.126 | 1.97× | 0.210 | 3.28× | ok |
| bg/nbody/1 | 0.051 | 0.095 | 1.86× | 0.181 | 3.55× | ok |
| bg/nbody/2 | 0.047 | 0.084 | 1.79× | 0.124 | 2.64× | ok |
| bg/nbody/3 | 0.049 | 0.090 | 1.84× | 0.141 | 2.88× | ok |
| bg/nbody/6 | 0.050 | 0.102 | 2.04× | 0.194 | 3.88× | ok |
| bg/pidigits/4 | 0.239 | 0.395 | 1.65× | 0.755 | 3.16× | ok |
| bg/pidigits/5 | 0.139 | 0.301 | 2.17× | 0.480 | 3.45× | ok |
| bg/revcomp/1 | 0.127 | 0.265 | 2.09× | 0.402 | 3.17× | ok |
| bg/revcomp/5 | 0.127 | 0.290 | 2.28× | 0.434 | 3.42× | ok |
| bg/spectralnorm/1 | 0.174 | 0.366 | 2.10× | 0.773 | 4.44× | ok |
| box2d | 2.365 | 5.353 | 2.26× | 7.075 | 2.99× | ok |
| fmt | 0.763 | 1.796 | 2.35× | 2.805 | 3.68× | ok |
| hexxagon | 0.488 | 1.087 | 2.23× | 1.482 | 3.04× | ok |
| lambda | 0.076 | 0.226 | 2.97× | 0.286 | 3.76× | ok |
| minisat | 0.091 | 0.241 | 2.65× | 0.337 | 3.70× | ok |
| nlohmann-json | 0.473 | 1.382 | 2.92× | 2.058 | 4.35× | ok |
| pugixml | 0.380 | 0.906 | 2.38× | 1.450 | 3.82× | ok |
| pugixml-tests | 5.072 | 12.659 | 2.50× | 19.844 | 3.91× | ok |
| rapidjson | 0.169 | 0.441 | 2.61× | 0.607 | 3.59× | ok |
| re2 | 5.108 | 10.324 | 2.02× | 10.216 | 2.00× | ok |
| re2-test-re2 | 7.599 | 16.496 | 2.17× | 24.993 | 3.29× | ok |
| re2-test-search | 7.273 | 14.939 | 2.05× | 27.095 | 3.73× | ok |
| tramp3d-v4 | 0.650 | 3.801 | 5.85× | 2.716 | 4.18× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
