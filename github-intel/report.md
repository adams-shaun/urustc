# Public benchmarks: Intel (GitHub)

Measured compiler: [`b694319b6`](https://github.com/urustc/urustc/commit/b694319b623e849b9a72ef08e038bd536638455e) · [CI run](https://github.com/urustc/urustc/actions/runs/52804612523) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: Intel(R) Xeon(R) 6975P-C.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.27× | 74 | 2.93× | 74 |
| Compile CPU, `-O0` | 3.20× | 74 | 3.19× | 74 |
| Compile CPU, `-O3` | 4.29× | 80 | 3.76× | 80 |
| Compile peak RSS, `-O0` | 1.37× | 81 | 2.08× | 81 |
| Compile peak RSS, `-O3` | 1.64× | 81 | 2.19× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 1.00× | 81 | 0.95× | 81 |
| Run CPU, `-O0` | 1.11× | 81 | 1.07× | 81 |
| Run CPU, `-O3` | 1.03× | 81 | 1.03× | 80 |
| Run instructions, `-O3` | 1.05× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.909 to 1.013; raw observations and block ratios are retained in the artifact.

## Slowest generated code, by run-time instructions

| Program | vs g++ |
| --- | ---: |
| tramp3d-v4 | 0.82× |
| bg/spectralnorm/1 | 0.83× |
| bg/nbody/1 | 0.84× |
| bg/mandelbrot/7 | 0.86× |
| bg/mandelbrot/9 | 0.87× |
| bg/nbody/2 | 0.88× |
| bg/mandelbrot/5 | 0.88× |
| bg/nbody/3 | 0.89× |
| CoyoteBench/fftbench | 0.90× |
| bg/mandelbrot/2 | 0.91× |

## Compile CPU times

Times are CPU seconds, excluding linking. Speed is reference time divided by cppgm time; higher is better. Every program is listed. Missing times show a dash. Ratios are omitted for failed programs or when either time is below 10 ms.

Compilation is measured once per compiler and level; the ABBA/BAAB repetitions apply to generated-program execution and self-built compiler speed.

### O0 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.064 | 0.251 | 3.92× | 0.199 | 3.11× | ok |
| Adobe-C++/loop_unroll | 0.048 | 0.557 | 11.60× | 0.172 | 3.58× | ok |
| Adobe-C++/simple_types_constant_folding | 0.050 | 0.641 | 12.82× | 0.203 | 4.06× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.047 | 0.480 | 10.21× | 0.229 | 4.87× | ok |
| Adobe-C++/stepanov_abstraction | 0.039 | 0.171 | 4.38× | 0.109 | 2.79× | ok |
| Adobe-C++/stepanov_vector | 0.075 | 0.296 | 3.95× | 0.240 | 3.20× | ok |
| Bullet | 4.147 | 16.304 | 3.93× | 14.433 | 3.48× | ok |
| CLAMR | 2.461 | 8.438 | 3.43× | 7.161 | 2.91× | ok |
| CoyoteBench/almabench | 0.029 | 0.075 | 2.59× | 0.079 | 2.72× | ok |
| CoyoteBench/fftbench | 0.097 | 0.244 | 2.52× | 0.300 | 3.09× | ok |
| CoyoteBench/huffbench | 0.029 | 0.066 | 2.28× | 0.081 | 2.79× | ok |
| CoyoteBench/lpbench | 0.025 | 0.067 | 2.68× | 0.072 | 2.88× | ok |
| DOE/HACCKernels | 0.093 | 0.240 | 2.58× | 0.292 | 3.14× | ok |
| DOE/HPCCG | 0.695 | 1.520 | 2.19× | 1.774 | 2.55× | ok |
| DOE/PENNANT | 1.374 | 3.861 | 2.81× | 3.770 | 2.74× | ok |
| DOE/miniFE | 0.588 | 1.839 | 3.13× | 1.938 | 3.30× | ok |
| Misc-C++-EH/spirit | 0.359 | 2.715 | 7.56× | 1.741 | 4.85× | ok |
| Misc-C++-Large/ray | 0.096 | 0.263 | 2.74× | 0.291 | 3.03× | ok |
| Misc-C++-Large/sphereflake | 0.081 | 0.219 | 2.70× | 0.265 | 3.27× | ok |
| Misc-C++/bigfib | 0.116 | 0.384 | 3.31× | 0.391 | 3.37× | ok |
| Misc-C++/oopack_v1p8 | 0.030 | 0.089 | 2.97× | 0.088 | 2.93× | ok |
| Misc-C++/stepanov_container | 0.142 | 0.574 | 4.04× | 0.570 | 4.01× | ok |
| Misc-C++/stepanov_v1p2 | 0.026 | 0.112 | 4.31× | 0.083 | 3.19× | ok |
| PAQ8p | 0.061 | 0.428 | 7.02× | 0.202 | 3.31× | ok |
| Prolangs-C++/life | 0.004 | 0.030 | — | 0.025 | — | ok |
| Prolangs-C++/ocean | 0.009 | 0.057 | — | 0.042 | — | ok |
| Prolangs-C++/primes | 0.005 | 0.021 | — | 0.025 | — | ok |
| Shootout-C++-EH/except | 0.060 | 0.142 | 2.37× | 0.187 | 3.12× | ok |
| Shootout-C++/ackermann | 0.065 | 0.151 | 2.32× | 0.215 | 3.31× | ok |
| Shootout-C++/ary3 | 0.075 | 0.172 | 2.29× | 0.211 | 2.81× | ok |
| Shootout-C++/fibo | 0.065 | 0.148 | 2.28× | 0.224 | 3.45× | ok |
| Shootout-C++/hash | 0.101 | 0.290 | 2.87× | 0.296 | 2.93× | ok |
| Shootout-C++/hash2 | 0.089 | 0.260 | 2.92× | 0.273 | 3.07× | ok |
| Shootout-C++/heapsort | 0.084 | 0.167 | 1.99× | 0.223 | 2.65× | ok |
| Shootout-C++/lists | 0.070 | 0.184 | 2.63× | 0.215 | 3.07× | ok |
| Shootout-C++/lists1 | 0.075 | 0.211 | 2.81× | 0.229 | 3.05× | ok |
| Shootout-C++/matrix | 0.059 | 0.136 | 2.31× | 0.197 | 3.34× | ok |
| Shootout-C++/methcall | 0.061 | 0.144 | 2.36× | 0.185 | 3.03× | ok |
| Shootout-C++/moments | 0.084 | 0.228 | 2.71× | 0.237 | 2.82× | ok |
| Shootout-C++/random | 0.074 | 0.159 | 2.15× | 0.236 | 3.19× | ok |
| Shootout-C++/sieve | 0.079 | 0.244 | 3.09× | 0.246 | 3.11× | ok |
| SmallPT | 0.026 | 0.079 | 3.04× | 0.082 | 3.15× | ok |
| Stanford/Bubblesort | 0.008 | 0.025 | — | 0.028 | — | ok |
| Stanford/FloatMM | 0.008 | 0.024 | — | 0.028 | — | ok |
| Stanford/Puzzle | 0.009 | 0.034 | — | 0.030 | — | ok |
| Stanford/Treesort | 0.008 | 0.027 | — | 0.030 | — | ok |
| bg/binarytrees/2 | 0.062 | 0.146 | 2.35× | 0.188 | 3.03× | ok |
| bg/fannkuchredux/3 | 0.030 | 0.066 | 2.20× | 0.076 | 2.53× | ok |
| bg/fasta/1 | 0.050 | 0.114 | 2.28× | 0.126 | 2.52× | ok |
| bg/fasta/2 | 0.047 | 0.115 | 2.45× | 0.118 | 2.51× | ok |
| bg/fasta/3 | 0.074 | 0.166 | 2.24× | 0.218 | 2.95× | ok |
| bg/fasta/4 | 0.067 | 0.139 | 2.07× | 0.219 | 3.27× | ok |
| bg/fasta/6 | 0.125 | 0.435 | 3.48× | 0.420 | 3.36× | ok |
| bg/mandelbrot/0 | 0.144 | 0.393 | 2.73× | 0.512 | 3.56× | ok |
| bg/mandelbrot/2 | 0.076 | 0.222 | 2.92× | 0.315 | 4.14× | ok |
| bg/mandelbrot/3 | 0.081 | 0.184 | 2.27× | 0.252 | 3.11× | ok |
| bg/mandelbrot/5 | 0.043 | 0.099 | 2.30× | 0.118 | 2.74× | ok |
| bg/mandelbrot/7 | 0.045 | 0.114 | 2.53× | 0.120 | 2.67× | ok |
| bg/mandelbrot/9 | 0.037 | 0.100 | 2.70× | 0.116 | 3.14× | ok |
| bg/nbody/1 | 0.027 | 0.096 | 3.56× | 0.088 | 3.26× | ok |
| bg/nbody/2 | 0.024 | 0.066 | 2.75× | 0.066 | 2.75× | ok |
| bg/nbody/3 | 0.022 | 0.065 | 2.95× | 0.073 | 3.32× | ok |
| bg/nbody/6 | 0.026 | 0.093 | 3.58× | 0.087 | 3.35× | ok |
| bg/pidigits/4 | 0.111 | 0.285 | 2.57× | 0.406 | 3.66× | ok |
| bg/pidigits/5 | 0.076 | 0.155 | 2.04× | 0.246 | 3.24× | ok |
| bg/revcomp/1 | 0.080 | 0.213 | 2.66× | 0.240 | 3.00× | ok |
| bg/revcomp/5 | 0.075 | 0.188 | 2.51× | 0.264 | 3.52× | ok |
| bg/spectralnorm/1 | 0.097 | 0.246 | 2.54× | 0.347 | 3.58× | ok |
| box2d | 1.343 | 4.155 | 3.09× | 3.603 | 2.68× | ok |
| fmt | 0.451 | 2.248 | 4.98× | 1.689 | 3.75× | ok |
| hexxagon | 0.227 | 0.646 | 2.85× | 0.747 | 3.29× | ok |
| lambda | 0.048 | 0.292 | 6.08× | 0.208 | 4.33× | ok |
| minisat | 0.062 | 0.272 | 4.39× | 0.212 | 3.42× | ok |
| nlohmann-json | 0.399 | 1.767 | 4.43× | 1.663 | 4.17× | ok |
| pugixml | 0.246 | 1.226 | 4.98× | 0.887 | 3.61× | ok |
| pugixml-tests | 3.260 | 14.496 | 4.45× | 12.018 | 3.69× | ok |
| rapidjson | 0.111 | 0.443 | 3.99× | 0.379 | 3.41× | ok |
| re2 | 2.866 | 10.447 | 3.65× | 6.483 | 2.26× | ok |
| re2-test-re2 | 4.273 | 14.697 | 3.44× | 15.144 | 3.54× | ok |
| re2-test-search | 4.300 | 13.221 | 3.07× | 13.992 | 3.25× | ok |
| tramp3d-v4 | 0.967 | 5.864 | 6.06× | 2.485 | 2.57× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.131 | 0.802 | 6.12× | 0.479 | 3.66× | ok |
| Adobe-C++/loop_unroll | 0.519 | 5.116 | 9.86× | 4.103 | 7.91× | ok |
| Adobe-C++/simple_types_constant_folding | 0.264 | 2.950 | 11.17× | 2.227 | 8.44× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.286 | 2.230 | 7.80× | 1.762 | 6.16× | ok |
| Adobe-C++/stepanov_abstraction | 0.106 | 0.958 | 9.04× | 0.440 | 4.15× | ok |
| Adobe-C++/stepanov_vector | 0.125 | 1.415 | 11.32× | 0.634 | 5.07× | ok |
| Bullet | 5.799 | 35.067 | 6.05× | 25.602 | 4.41× | ok |
| CLAMR | 4.261 | 22.337 | 5.24× | 16.907 | 3.97× | ok |
| CoyoteBench/almabench | 0.031 | 0.169 | 5.45× | 0.110 | 3.55× | ok |
| CoyoteBench/fftbench | 0.116 | 0.399 | 3.44× | 0.409 | 3.53× | ok |
| CoyoteBench/huffbench | 0.038 | 0.198 | 5.21× | 0.135 | 3.55× | ok |
| CoyoteBench/lpbench | 0.036 | 0.168 | 4.67× | 0.175 | 4.86× | ok |
| DOE/HACCKernels | 0.111 | 0.332 | 2.99× | 0.348 | 3.14× | ok |
| DOE/HPCCG | 0.736 | 2.427 | 3.30× | 2.325 | 3.16× | ok |
| DOE/PENNANT | 1.601 | 5.733 | 3.58× | 6.028 | 3.77× | ok |
| DOE/miniFE | 0.828 | 4.153 | 5.02× | 3.342 | 4.04× | ok |
| Misc-C++-EH/spirit | 0.613 | 3.692 | 6.02× | 3.290 | 5.37× | ok |
| Misc-C++-Large/ray | 0.103 | 0.472 | 4.58× | 0.352 | 3.42× | ok |
| Misc-C++-Large/sphereflake | 0.100 | 0.694 | 6.94× | 0.379 | 3.79× | ok |
| Misc-C++/bigfib | 0.155 | 0.549 | 3.54× | 0.548 | 3.54× | ok |
| Misc-C++/oopack_v1p8 | 0.040 | 0.180 | 4.50× | 0.165 | 4.12× | ok |
| Misc-C++/stepanov_container | 0.201 | 0.866 | 4.31× | 0.846 | 4.21× | ok |
| Misc-C++/stepanov_v1p2 | 0.037 | 0.256 | 6.92× | 0.178 | 4.81× | ok |
| PAQ8p | 0.327 | 3.687 | 11.28× | 1.525 | 4.66× | ok |
| Prolangs-C++/life | 0.011 | 0.099 | 9.00× | 0.064 | 5.82× | ok |
| Prolangs-C++/ocean | 0.020 | 0.189 | 9.45× | 0.110 | 5.50× | ok |
| Prolangs-C++/primes | 0.006 | 0.032 | — | 0.032 | — | ok |
| Shootout-C++-EH/except | 0.062 | 0.174 | 2.81× | 0.196 | 3.16× | ok |
| Shootout-C++/ackermann | 0.070 | 0.197 | 2.81× | 0.232 | 3.31× | ok |
| Shootout-C++/ary3 | 0.075 | 0.213 | 2.84× | 0.241 | 3.21× | ok |
| Shootout-C++/fibo | 0.067 | 0.196 | 2.93× | 0.244 | 3.64× | ok |
| Shootout-C++/hash | 0.118 | 0.384 | 3.25× | 0.393 | 3.33× | ok |
| Shootout-C++/hash2 | 0.112 | 0.381 | 3.40× | 0.400 | 3.57× | ok |
| Shootout-C++/heapsort | 0.094 | 0.210 | 2.23× | 0.244 | 2.60× | ok |
| Shootout-C++/lists | 0.096 | 0.209 | 2.18× | 0.250 | 2.60× | ok |
| Shootout-C++/lists1 | 0.084 | 0.237 | 2.82× | 0.267 | 3.18× | ok |
| Shootout-C++/matrix | 0.074 | 0.187 | 2.53× | 0.269 | 3.64× | ok |
| Shootout-C++/methcall | 0.066 | 0.180 | 2.73× | 0.203 | 3.08× | ok |
| Shootout-C++/moments | 0.093 | 0.285 | 3.06× | 0.295 | 3.17× | ok |
| Shootout-C++/random | 0.097 | 0.218 | 2.25× | 0.248 | 2.56× | ok |
| Shootout-C++/sieve | 0.087 | 0.256 | 2.94× | 0.271 | 3.11× | ok |
| SmallPT | 0.038 | 0.281 | 7.39× | 0.151 | 3.97× | ok |
| Stanford/Bubblesort | 0.010 | 0.050 | 5.00× | 0.042 | 4.20× | ok |
| Stanford/FloatMM | 0.012 | 0.057 | 4.75× | 0.064 | 5.33× | ok |
| Stanford/Puzzle | 0.021 | 0.120 | 5.71× | 0.109 | 5.19× | ok |
| Stanford/Treesort | 0.013 | 0.086 | 6.62× | 0.051 | 3.92× | ok |
| bg/binarytrees/2 | 0.067 | 0.398 | 5.94× | 0.207 | 3.09× | ok |
| bg/fannkuchredux/3 | 0.035 | 0.113 | 3.23× | 0.106 | 3.03× | ok |
| bg/fasta/1 | 0.058 | 0.150 | 2.59× | 0.162 | 2.79× | ok |
| bg/fasta/2 | 0.057 | 0.154 | 2.70× | 0.162 | 2.84× | ok |
| bg/fasta/3 | 0.078 | 0.216 | 2.77× | 0.263 | 3.37× | ok |
| bg/fasta/4 | 0.071 | 0.172 | 2.42× | 0.205 | 2.89× | ok |
| bg/fasta/6 | 0.146 | 0.470 | 3.22× | 0.482 | 3.30× | ok |
| bg/mandelbrot/0 | 0.164 | 0.599 | 3.65× | 0.623 | 3.80× | ok |
| bg/mandelbrot/2 | 0.092 | 0.249 | 2.71× | 0.283 | 3.08× | ok |
| bg/mandelbrot/3 | 0.105 | 0.228 | 2.17× | 0.277 | 2.64× | ok |
| bg/mandelbrot/5 | 0.051 | 0.137 | 2.69× | 0.147 | 2.88× | ok |
| bg/mandelbrot/7 | 0.059 | 0.191 | 3.24× | 0.170 | 2.88× | ok |
| bg/mandelbrot/9 | 0.046 | 0.179 | 3.89× | 0.157 | 3.41× | ok |
| bg/nbody/1 | 0.038 | 0.155 | 4.08× | 0.163 | 4.29× | ok |
| bg/nbody/2 | 0.031 | 0.124 | 4.00× | 0.114 | 3.68× | ok |
| bg/nbody/3 | 0.031 | 0.114 | 3.68× | 0.099 | 3.19× | ok |
| bg/nbody/6 | 0.036 | 0.155 | 4.31× | 0.166 | 4.61× | ok |
| bg/pidigits/4 | 0.117 | 0.328 | 2.80× | 0.418 | 3.57× | ok |
| bg/pidigits/5 | 0.078 | 0.192 | 2.46× | 0.274 | 3.51× | ok |
| bg/revcomp/1 | 0.092 | 0.240 | 2.61× | 0.278 | 3.02× | ok |
| bg/revcomp/5 | 0.086 | 0.254 | 2.95× | 0.298 | 3.47× | ok |
| bg/spectralnorm/1 | 0.107 | 0.324 | 3.03× | 0.412 | 3.85× | ok |
| box2d | 1.732 | 6.989 | 4.04× | 4.347 | 2.51× | ok |
| fmt | 0.942 | 5.118 | 5.43× | 3.570 | 3.79× | ok |
| hexxagon | 0.279 | 1.023 | 3.67× | 0.964 | 3.46× | ok |
| lambda | 0.123 | 1.108 | 9.01× | 0.560 | 4.55× | ok |
| minisat | 0.146 | 0.898 | 6.15× | 0.659 | 4.51× | ok |
| nlohmann-json | 0.742 | 3.194 | 4.30× | 2.852 | 3.84× | ok |
| pugixml | 0.668 | 5.712 | 8.55× | 3.357 | 5.03× | ok |
| pugixml-tests | 4.586 | 33.714 | 7.35× | 22.869 | 4.99× | ok |
| rapidjson | 0.227 | 1.145 | 5.04× | 0.710 | 3.13× | ok |
| re2 | 2.888 | 18.016 | 6.24× | 9.678 | 3.35× | ok |
| re2-test-re2 | 5.540 | 25.283 | 4.56× | 22.448 | 4.05× | ok |
| re2-test-search | 5.488 | 22.998 | 4.19× | 21.234 | 3.87× | ok |
| tramp3d-v4 | 2.877 | 16.787 | 5.83× | 13.300 | 4.62× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.065 | 0.133 | 2.05× | 0.181 | 2.78× | ok |
| Adobe-C++/loop_unroll | 0.034 | 0.099 | 2.91× | 0.100 | 2.94× | ok |
| Adobe-C++/simple_types_constant_folding | 0.035 | 0.098 | 2.80× | 0.104 | 2.97× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.034 | 0.092 | 2.71× | 0.118 | 3.47× | ok |
| Adobe-C++/stepanov_abstraction | 0.032 | 0.066 | 2.06× | 0.086 | 2.69× | ok |
| Adobe-C++/stepanov_vector | 0.056 | 0.135 | 2.41× | 0.190 | 3.39× | ok |
| Bullet | 3.841 | 9.812 | 2.55× | 11.742 | 3.06× | ok |
| CLAMR | 2.156 | 4.371 | 2.03× | 5.764 | 2.67× | ok |
| CoyoteBench/almabench | 0.029 | 0.062 | 2.14× | 0.074 | 2.55× | ok |
| CoyoteBench/fftbench | 0.094 | 0.214 | 2.28× | 0.277 | 2.95× | ok |
| CoyoteBench/huffbench | 0.029 | 0.058 | 2.00× | 0.079 | 2.72× | ok |
| CoyoteBench/lpbench | 0.026 | 0.054 | 2.08× | 0.068 | 2.62× | ok |
| DOE/HACCKernels | 0.092 | 0.217 | 2.36× | 0.276 | 3.00× | ok |
| DOE/HPCCG | 0.671 | 1.211 | 1.80× | 1.724 | 2.57× | ok |
| DOE/PENNANT | 1.208 | 3.006 | 2.49× | 3.541 | 2.93× | ok |
| DOE/miniFE | 0.522 | 1.185 | 2.27× | 1.649 | 3.16× | ok |
| Misc-C++-EH/spirit | 0.362 | 0.862 | 2.38× | 1.234 | 3.41× | ok |
| Misc-C++-Large/ray | 0.098 | 0.212 | 2.16× | 0.268 | 2.73× | ok |
| Misc-C++-Large/sphereflake | 0.081 | 0.193 | 2.38× | 0.250 | 3.09× | ok |
| Misc-C++/bigfib | 0.107 | 0.223 | 2.08× | 0.330 | 3.08× | ok |
| Misc-C++/oopack_v1p8 | 0.029 | 0.064 | 2.21× | 0.080 | 2.76× | ok |
| Misc-C++/stepanov_container | 0.135 | 0.333 | 2.47× | 0.468 | 3.47× | ok |
| Misc-C++/stepanov_v1p2 | 0.025 | 0.055 | 2.20× | 0.072 | 2.88× | ok |
| PAQ8p | 0.040 | 0.111 | 2.77× | 0.114 | 2.85× | ok |
| Prolangs-C++/life | 0.003 | 0.009 | — | 0.020 | — | ok |
| Prolangs-C++/ocean | 0.008 | 0.019 | — | 0.029 | — | ok |
| Prolangs-C++/primes | 0.005 | 0.014 | — | 0.024 | — | ok |
| Shootout-C++-EH/except | 0.062 | 0.147 | 2.37× | 0.182 | 2.94× | ok |
| Shootout-C++/ackermann | 0.068 | 0.155 | 2.28× | 0.211 | 3.10× | ok |
| Shootout-C++/ary3 | 0.083 | 0.159 | 1.92× | 0.202 | 2.43× | ok |
| Shootout-C++/fibo | 0.068 | 0.158 | 2.32× | 0.214 | 3.15× | ok |
| Shootout-C++/hash | 0.099 | 0.223 | 2.25× | 0.267 | 2.70× | ok |
| Shootout-C++/hash2 | 0.085 | 0.192 | 2.26× | 0.245 | 2.88× | ok |
| Shootout-C++/heapsort | 0.089 | 0.168 | 1.89× | 0.219 | 2.46× | ok |
| Shootout-C++/lists | 0.071 | 0.154 | 2.17× | 0.200 | 2.82× | ok |
| Shootout-C++/lists1 | 0.074 | 0.174 | 2.35× | 0.210 | 2.84× | ok |
| Shootout-C++/matrix | 0.061 | 0.138 | 2.26× | 0.192 | 3.15× | ok |
| Shootout-C++/methcall | 0.064 | 0.147 | 2.30× | 0.178 | 2.78× | ok |
| Shootout-C++/moments | 0.082 | 0.182 | 2.22× | 0.218 | 2.66× | ok |
| Shootout-C++/random | 0.078 | 0.161 | 2.06× | 0.228 | 2.92× | ok |
| Shootout-C++/sieve | 0.077 | 0.182 | 2.36× | 0.224 | 2.91× | ok |
| SmallPT | 0.025 | 0.052 | 2.08× | 0.074 | 2.96× | ok |
| Stanford/Bubblesort | 0.009 | 0.022 | — | 0.029 | — | ok |
| Stanford/FloatMM | 0.008 | 0.020 | — | 0.029 | — | ok |
| Stanford/Puzzle | 0.009 | 0.025 | — | 0.030 | — | ok |
| Stanford/Treesort | 0.009 | 0.022 | — | 0.030 | — | ok |
| bg/binarytrees/2 | 0.063 | 0.145 | 2.30× | 0.183 | 2.90× | ok |
| bg/fannkuchredux/3 | 0.030 | 0.057 | 1.90× | 0.074 | 2.47× | ok |
| bg/fasta/1 | 0.049 | 0.090 | 1.84× | 0.116 | 2.37× | ok |
| bg/fasta/2 | 0.046 | 0.091 | 1.98× | 0.109 | 2.37× | ok |
| bg/fasta/3 | 0.074 | 0.158 | 2.14× | 0.207 | 2.80× | ok |
| bg/fasta/4 | 0.068 | 0.136 | 2.00× | 0.204 | 3.00× | ok |
| bg/fasta/6 | 0.115 | 0.271 | 2.36× | 0.366 | 3.18× | ok |
| bg/mandelbrot/0 | 0.131 | 0.269 | 2.05× | 0.413 | 3.15× | ok |
| bg/mandelbrot/2 | 0.079 | 0.199 | 2.52× | 0.292 | 3.70× | ok |
| bg/mandelbrot/3 | 0.078 | 0.180 | 2.31× | 0.249 | 3.19× | ok |
| bg/mandelbrot/5 | 0.039 | 0.082 | 2.10× | 0.117 | 3.00× | ok |
| bg/mandelbrot/7 | 0.043 | 0.084 | 1.95× | 0.111 | 2.58× | ok |
| bg/mandelbrot/9 | 0.035 | 0.071 | 2.03× | 0.104 | 2.97× | ok |
| bg/nbody/1 | 0.027 | 0.057 | 2.11× | 0.076 | 2.81× | ok |
| bg/nbody/2 | 0.024 | 0.054 | 2.25× | 0.064 | 2.67× | ok |
| bg/nbody/3 | 0.023 | 0.052 | 2.26× | 0.070 | 3.04× | ok |
| bg/nbody/6 | 0.026 | 0.054 | 2.08× | 0.075 | 2.88× | ok |
| bg/pidigits/4 | 0.109 | 0.258 | 2.37× | 0.311 | 2.85× | ok |
| bg/pidigits/5 | 0.073 | 0.150 | 2.05× | 0.233 | 3.19× | ok |
| bg/revcomp/1 | 0.076 | 0.169 | 2.22× | 0.220 | 2.89× | ok |
| bg/revcomp/5 | 0.073 | 0.153 | 2.10× | 0.205 | 2.81× | ok |
| bg/spectralnorm/1 | 0.099 | 0.219 | 2.21× | 0.327 | 3.30× | ok |
| box2d | 1.304 | 2.771 | 2.12× | 2.946 | 2.26× | ok |
| fmt | 0.380 | 1.066 | 2.81× | 1.328 | 3.49× | ok |
| hexxagon | 0.233 | 0.595 | 2.55× | 0.752 | 3.23× | ok |
| lambda | 0.037 | 0.116 | 3.14× | 0.155 | 4.19× | ok |
| minisat | 0.053 | 0.121 | 2.28× | 0.158 | 2.98× | ok |
| nlohmann-json | 0.302 | 0.879 | 2.91× | 1.240 | 4.11× | ok |
| pugixml | 0.203 | 0.456 | 2.25× | 0.653 | 3.22× | ok |
| pugixml-tests | 2.746 | 6.995 | 2.55× | 9.097 | 3.31× | ok |
| rapidjson | 0.086 | 0.227 | 2.64× | 0.256 | 2.98× | ok |
| re2 | 2.673 | 6.049 | 2.26× | 5.525 | 2.07× | ok |
| re2-test-re2 | 3.795 | 9.385 | 2.47× | 12.115 | 3.19× | ok |
| re2-test-search | 3.492 | 9.269 | 2.65× | 12.452 | 3.57× | ok |
| tramp3d-v4 | 0.595 | 1.672 | 2.81× | 1.448 | 2.43× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
