# Public benchmarks: AMD EPYC

Measured compiler: [`766be12ee`](https://github.com/urustc/urustc/commit/766be12ee87d207f9e4ec55feb3e06a1678d2e06) · [CI run](https://github.com/urustc/urustc/actions/runs/52757045225) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: AMD EPYC 9V74 80-Core Processor.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.20× | 79 | 2.95× | 79 |
| Compile CPU, `-O0` | 2.97× | 79 | 3.16× | 79 |
| Compile CPU, `-O3` | 4.10× | 80 | 3.83× | 80 |
| Compile peak RSS, `-O0` | 1.42× | 81 | 2.26× | 81 |
| Compile peak RSS, `-O3` | 1.69× | 81 | 2.39× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 1.00× | 81 | 0.95× | 81 |
| Run CPU, `-O0` | 1.21× | 81 | 1.23× | 81 |
| Run CPU, `-O3` | 1.02× | 80 | 1.02× | 80 |
| Run instructions, `-O3` | 1.05× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.866 to 1.026; raw observations and block ratios are retained in the artifact.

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
| Adobe-C++/functionobjects | 0.081 | 0.293 | 3.62× | 0.240 | 2.96× | ok |
| Adobe-C++/loop_unroll | 0.068 | 0.603 | 8.87× | 0.239 | 3.51× | ok |
| Adobe-C++/simple_types_constant_folding | 0.066 | 0.717 | 10.86× | 0.293 | 4.44× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.061 | 0.516 | 8.46× | 0.243 | 3.98× | ok |
| Adobe-C++/stepanov_abstraction | 0.045 | 0.200 | 4.44× | 0.138 | 3.07× | ok |
| Adobe-C++/stepanov_vector | 0.095 | 0.293 | 3.08× | 0.314 | 3.31× | ok |
| Bullet | 5.697 | 20.669 | 3.63× | 20.767 | 3.65× | ok |
| CLAMR | 2.877 | 10.200 | 3.55× | 11.343 | 3.94× | ok |
| CoyoteBench/almabench | 0.043 | 0.083 | 1.93× | 0.100 | 2.33× | ok |
| CoyoteBench/fftbench | 0.130 | 0.297 | 2.28× | 0.483 | 3.72× | ok |
| CoyoteBench/huffbench | 0.035 | 0.086 | 2.46× | 0.117 | 3.34× | ok |
| CoyoteBench/lpbench | 0.034 | 0.097 | 2.85× | 0.121 | 3.56× | ok |
| DOE/HACCKernels | 0.131 | 0.354 | 2.70× | 0.399 | 3.05× | ok |
| DOE/HPCCG | 0.929 | 1.891 | 2.04× | 2.375 | 2.56× | ok |
| DOE/PENNANT | 1.766 | 4.704 | 2.66× | 4.946 | 2.80× | ok |
| DOE/miniFE | 0.863 | 2.400 | 2.78× | 2.860 | 3.31× | ok |
| Misc-C++-EH/spirit | 0.462 | 2.812 | 6.09× | 2.123 | 4.60× | ok |
| Misc-C++-Large/ray | 0.141 | 0.313 | 2.22× | 0.440 | 3.12× | ok |
| Misc-C++-Large/sphereflake | 0.128 | 0.275 | 2.15× | 0.342 | 2.67× | ok |
| Misc-C++/bigfib | 0.152 | 0.477 | 3.14× | 0.452 | 2.97× | ok |
| Misc-C++/oopack_v1p8 | 0.044 | 0.104 | 2.36× | 0.127 | 2.89× | ok |
| Misc-C++/stepanov_container | 0.220 | 0.632 | 2.87× | 0.750 | 3.41× | ok |
| Misc-C++/stepanov_v1p2 | 0.036 | 0.146 | 4.06× | 0.109 | 3.03× | ok |
| PAQ8p | 0.086 | 0.506 | 5.88× | 0.297 | 3.45× | ok |
| Prolangs-C++/life | 0.004 | 0.036 | — | 0.035 | — | ok |
| Prolangs-C++/ocean | 0.017 | 0.074 | 4.35× | 0.056 | 3.29× | ok |
| Prolangs-C++/primes | 0.006 | 0.028 | — | 0.034 | — | ok |
| Shootout-C++-EH/except | 0.084 | 0.189 | 2.25× | 0.257 | 3.06× | ok |
| Shootout-C++/ackermann | 0.089 | 0.193 | 2.17× | 0.291 | 3.27× | ok |
| Shootout-C++/ary3 | 0.095 | 0.226 | 2.38× | 0.285 | 3.00× | ok |
| Shootout-C++/fibo | 0.087 | 0.177 | 2.03× | 0.255 | 2.93× | ok |
| Shootout-C++/hash | 0.129 | 0.333 | 2.58× | 0.341 | 2.64× | ok |
| Shootout-C++/hash2 | 0.126 | 0.347 | 2.75× | 0.355 | 2.82× | ok |
| Shootout-C++/heapsort | 0.106 | 0.214 | 2.02× | 0.292 | 2.75× | ok |
| Shootout-C++/lists | 0.093 | 0.214 | 2.30× | 0.307 | 3.30× | ok |
| Shootout-C++/lists1 | 0.125 | 0.265 | 2.12× | 0.314 | 2.51× | ok |
| Shootout-C++/matrix | 0.098 | 0.182 | 1.86× | 0.243 | 2.48× | ok |
| Shootout-C++/methcall | 0.084 | 0.181 | 2.15× | 0.252 | 3.00× | ok |
| Shootout-C++/moments | 0.114 | 0.285 | 2.50× | 0.320 | 2.81× | ok |
| Shootout-C++/random | 0.099 | 0.206 | 2.08× | 0.297 | 3.00× | ok |
| Shootout-C++/sieve | 0.107 | 0.261 | 2.44× | 0.328 | 3.07× | ok |
| SmallPT | 0.033 | 0.104 | 3.15× | 0.104 | 3.15× | ok |
| Stanford/Bubblesort | 0.010 | 0.032 | 3.20× | 0.035 | 3.50× | ok |
| Stanford/FloatMM | 0.010 | 0.032 | 3.20× | 0.035 | 3.50× | ok |
| Stanford/Puzzle | 0.011 | 0.040 | 3.64× | 0.037 | 3.36× | ok |
| Stanford/Treesort | 0.010 | 0.033 | 3.30× | 0.036 | 3.60× | ok |
| bg/binarytrees/2 | 0.083 | 0.184 | 2.22× | 0.255 | 3.07× | ok |
| bg/fannkuchredux/3 | 0.041 | 0.092 | 2.24× | 0.113 | 2.76× | ok |
| bg/fasta/1 | 0.062 | 0.149 | 2.40× | 0.157 | 2.53× | ok |
| bg/fasta/2 | 0.060 | 0.139 | 2.32× | 0.164 | 2.73× | ok |
| bg/fasta/3 | 0.095 | 0.207 | 2.18× | 0.274 | 2.88× | ok |
| bg/fasta/4 | 0.089 | 0.176 | 1.98× | 0.218 | 2.45× | ok |
| bg/fasta/6 | 0.153 | 0.439 | 2.87× | 0.548 | 3.58× | ok |
| bg/mandelbrot/0 | 0.171 | 0.489 | 2.86× | 0.525 | 3.07× | ok |
| bg/mandelbrot/2 | 0.106 | 0.283 | 2.67× | 0.317 | 2.99× | ok |
| bg/mandelbrot/3 | 0.130 | 0.233 | 1.79× | 0.382 | 2.94× | ok |
| bg/mandelbrot/5 | 0.053 | 0.112 | 2.11× | 0.141 | 2.66× | ok |
| bg/mandelbrot/7 | 0.049 | 0.142 | 2.90× | 0.156 | 3.18× | ok |
| bg/mandelbrot/9 | 0.052 | 0.126 | 2.42× | 0.143 | 2.75× | ok |
| bg/nbody/1 | 0.033 | 0.114 | 3.45× | 0.105 | 3.18× | ok |
| bg/nbody/2 | 0.031 | 0.079 | 2.55× | 0.096 | 3.10× | ok |
| bg/nbody/3 | 0.032 | 0.077 | 2.41× | 0.089 | 2.78× | ok |
| bg/nbody/6 | 0.034 | 0.117 | 3.44× | 0.107 | 3.15× | ok |
| bg/pidigits/4 | 0.155 | 0.364 | 2.35× | 0.548 | 3.54× | ok |
| bg/pidigits/5 | 0.098 | 0.219 | 2.23× | 0.350 | 3.57× | ok |
| bg/revcomp/1 | 0.097 | 0.243 | 2.51× | 0.288 | 2.97× | ok |
| bg/revcomp/5 | 0.086 | 0.266 | 3.09× | 0.270 | 3.14× | ok |
| bg/spectralnorm/1 | 0.131 | 0.312 | 2.38× | 0.366 | 2.79× | ok |
| box2d | 1.917 | 4.802 | 2.50× | 6.502 | 3.39× | ok |
| fmt | 0.572 | 2.556 | 4.47× | 2.265 | 3.96× | ok |
| hexxagon | 0.322 | 0.773 | 2.40× | 1.111 | 3.45× | ok |
| lambda | 0.066 | 0.351 | 5.32× | 0.274 | 4.15× | ok |
| minisat | 0.081 | 0.328 | 4.05× | 0.291 | 3.59× | ok |
| nlohmann-json | 0.534 | 2.111 | 3.95× | 1.832 | 3.43× | ok |
| pugixml | 0.297 | 1.389 | 4.68× | 1.230 | 4.14× | ok |
| pugixml-tests | 4.093 | 16.379 | 4.00× | 16.958 | 4.14× | ok |
| rapidjson | 0.149 | 0.515 | 3.46× | 0.441 | 2.96× | ok |
| re2 | 3.904 | 11.487 | 2.94× | 8.216 | 2.10× | ok |
| re2-test-re2 | 6.023 | 17.059 | 2.83× | 19.420 | 3.22× | ok |
| re2-test-search | 5.913 | 16.101 | 2.72× | 19.091 | 3.23× | ok |
| tramp3d-v4 | 0.839 | 9.246 | 11.02× | 3.131 | 3.73× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.138 | 0.989 | 7.17× | 0.692 | 5.01× | ok |
| Adobe-C++/loop_unroll | 0.641 | 6.107 | 9.53× | 4.704 | 7.34× | ok |
| Adobe-C++/simple_types_constant_folding | 0.304 | 2.958 | 9.73× | 2.528 | 8.32× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.266 | 2.381 | 8.95× | 2.046 | 7.69× | ok |
| Adobe-C++/stepanov_abstraction | 0.136 | 1.116 | 8.21× | 0.541 | 3.98× | ok |
| Adobe-C++/stepanov_vector | 0.159 | 1.538 | 9.67× | 0.583 | 3.67× | ok |
| Bullet | 7.294 | 44.957 | 6.16× | 30.967 | 4.25× | ok |
| CLAMR | 5.137 | 26.442 | 5.15× | 20.797 | 4.05× | ok |
| CoyoteBench/almabench | 0.043 | 0.200 | 4.65× | 0.137 | 3.19× | ok |
| CoyoteBench/fftbench | 0.158 | 0.478 | 3.03× | 0.626 | 3.96× | ok |
| CoyoteBench/huffbench | 0.043 | 0.247 | 5.74× | 0.148 | 3.44× | ok |
| CoyoteBench/lpbench | 0.048 | 0.220 | 4.58× | 0.258 | 5.38× | ok |
| DOE/HACCKernels | 0.143 | 0.429 | 3.00× | 0.474 | 3.31× | ok |
| DOE/HPCCG | 0.829 | 2.980 | 3.59× | 2.767 | 3.34× | ok |
| DOE/PENNANT | 2.101 | 6.945 | 3.31× | 6.772 | 3.22× | ok |
| DOE/miniFE | 1.054 | 4.512 | 4.28× | 4.511 | 4.28× | ok |
| Misc-C++-EH/spirit | 0.749 | 3.980 | 5.31× | 4.188 | 5.59× | ok |
| Misc-C++-Large/ray | 0.138 | 0.533 | 3.86× | 0.564 | 4.09× | ok |
| Misc-C++-Large/sphereflake | 0.140 | 0.808 | 5.77× | 0.426 | 3.04× | ok |
| Misc-C++/bigfib | 0.186 | 0.605 | 3.25× | 0.583 | 3.13× | ok |
| Misc-C++/oopack_v1p8 | 0.050 | 0.198 | 3.96× | 0.242 | 4.84× | ok |
| Misc-C++/stepanov_container | 0.255 | 0.999 | 3.92× | 0.971 | 3.81× | ok |
| Misc-C++/stepanov_v1p2 | 0.044 | 0.271 | 6.16× | 0.246 | 5.59× | ok |
| PAQ8p | 0.369 | 4.413 | 11.96× | 1.957 | 5.30× | ok |
| Prolangs-C++/life | 0.012 | 0.111 | 9.25× | 0.075 | 6.25× | ok |
| Prolangs-C++/ocean | 0.025 | 0.221 | 8.84× | 0.128 | 5.12× | ok |
| Prolangs-C++/primes | 0.009 | 0.040 | — | 0.044 | — | ok |
| Shootout-C++-EH/except | 0.088 | 0.219 | 2.49× | 0.265 | 3.01× | ok |
| Shootout-C++/ackermann | 0.096 | 0.239 | 2.49× | 0.259 | 2.70× | ok |
| Shootout-C++/ary3 | 0.099 | 0.263 | 2.66× | 0.356 | 3.60× | ok |
| Shootout-C++/fibo | 0.090 | 0.232 | 2.58× | 0.263 | 2.92× | ok |
| Shootout-C++/hash | 0.143 | 0.440 | 3.08× | 0.446 | 3.12× | ok |
| Shootout-C++/hash2 | 0.137 | 0.423 | 3.09× | 0.500 | 3.65× | ok |
| Shootout-C++/heapsort | 0.102 | 0.273 | 2.68× | 0.309 | 3.03× | ok |
| Shootout-C++/lists | 0.107 | 0.281 | 2.63× | 0.327 | 3.06× | ok |
| Shootout-C++/lists1 | 0.117 | 0.311 | 2.66× | 0.357 | 3.05× | ok |
| Shootout-C++/matrix | 0.089 | 0.233 | 2.62× | 0.345 | 3.88× | ok |
| Shootout-C++/methcall | 0.087 | 0.219 | 2.52× | 0.262 | 3.01× | ok |
| Shootout-C++/moments | 0.125 | 0.349 | 2.79× | 0.379 | 3.03× | ok |
| Shootout-C++/random | 0.105 | 0.231 | 2.20× | 0.316 | 3.01× | ok |
| Shootout-C++/sieve | 0.113 | 0.264 | 2.34× | 0.404 | 3.58× | ok |
| SmallPT | 0.046 | 0.328 | 7.13× | 0.180 | 3.91× | ok |
| Stanford/Bubblesort | 0.013 | 0.061 | 4.69× | 0.051 | 3.92× | ok |
| Stanford/FloatMM | 0.014 | 0.066 | 4.71× | 0.074 | 5.29× | ok |
| Stanford/Puzzle | 0.023 | 0.131 | 5.70× | 0.120 | 5.22× | ok |
| Stanford/Treesort | 0.015 | 0.087 | 5.80× | 0.056 | 3.73× | ok |
| bg/binarytrees/2 | 0.088 | 0.470 | 5.34× | 0.268 | 3.05× | ok |
| bg/fannkuchredux/3 | 0.047 | 0.143 | 3.04× | 0.139 | 2.96× | ok |
| bg/fasta/1 | 0.068 | 0.190 | 2.79× | 0.197 | 2.90× | ok |
| bg/fasta/2 | 0.068 | 0.178 | 2.62× | 0.206 | 3.03× | ok |
| bg/fasta/3 | 0.102 | 0.248 | 2.43× | 0.315 | 3.09× | ok |
| bg/fasta/4 | 0.092 | 0.211 | 2.29× | 0.257 | 2.79× | ok |
| bg/fasta/6 | 0.204 | 0.496 | 2.43× | 0.581 | 2.85× | ok |
| bg/mandelbrot/0 | 0.202 | 0.753 | 3.73× | 0.777 | 3.85× | ok |
| bg/mandelbrot/2 | 0.109 | 0.323 | 2.96× | 0.354 | 3.25× | ok |
| bg/mandelbrot/3 | 0.113 | 0.278 | 2.46× | 0.344 | 3.04× | ok |
| bg/mandelbrot/5 | 0.058 | 0.149 | 2.57× | 0.172 | 2.97× | ok |
| bg/mandelbrot/7 | 0.057 | 0.225 | 3.95× | 0.254 | 4.46× | ok |
| bg/mandelbrot/9 | 0.060 | 0.193 | 3.22× | 0.199 | 3.32× | ok |
| bg/nbody/1 | 0.043 | 0.174 | 4.05× | 0.186 | 4.33× | ok |
| bg/nbody/2 | 0.045 | 0.147 | 3.27× | 0.143 | 3.18× | ok |
| bg/nbody/3 | 0.038 | 0.132 | 3.47× | 0.153 | 4.03× | ok |
| bg/nbody/6 | 0.044 | 0.187 | 4.25× | 0.206 | 4.68× | ok |
| bg/pidigits/4 | 0.142 | 0.425 | 2.99× | 0.560 | 3.94× | ok |
| bg/pidigits/5 | 0.091 | 0.240 | 2.64× | 0.379 | 4.16× | ok |
| bg/revcomp/1 | 0.104 | 0.272 | 2.62× | 0.329 | 3.16× | ok |
| bg/revcomp/5 | 0.106 | 0.276 | 2.60× | 0.299 | 2.82× | ok |
| bg/spectralnorm/1 | 0.139 | 0.382 | 2.75× | 0.469 | 3.37× | ok |
| box2d | 2.264 | 8.532 | 3.77× | 8.970 | 3.96× | ok |
| fmt | 1.016 | 5.364 | 5.28× | 4.647 | 4.57× | ok |
| hexxagon | 0.417 | 1.267 | 3.04× | 1.322 | 3.17× | ok |
| lambda | 0.136 | 1.162 | 8.54× | 0.651 | 4.79× | ok |
| minisat | 0.166 | 1.127 | 6.79× | 0.674 | 4.06× | ok |
| nlohmann-json | 0.868 | 3.922 | 4.52× | 3.602 | 4.15× | ok |
| pugixml | 0.744 | 5.108 | 6.87× | 4.250 | 5.71× | ok |
| pugixml-tests | 6.258 | 38.713 | 6.19× | 29.466 | 4.71× | ok |
| rapidjson | 0.248 | 1.294 | 5.22× | 0.749 | 3.02× | ok |
| re2 | 3.855 | 19.680 | 5.11× | 11.635 | 3.02× | ok |
| re2-test-re2 | 7.235 | 30.727 | 4.25× | 27.549 | 3.81× | ok |
| re2-test-search | 7.369 | 28.051 | 3.81× | 22.668 | 3.08× | ok |
| tramp3d-v4 | 2.422 | 18.963 | 7.83× | 14.889 | 6.15× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.075 | 0.163 | 2.17× | 0.187 | 2.49× | ok |
| Adobe-C++/loop_unroll | 0.048 | 0.119 | 2.48× | 0.142 | 2.96× | ok |
| Adobe-C++/simple_types_constant_folding | 0.046 | 0.123 | 2.67× | 0.145 | 3.15× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.045 | 0.117 | 2.60× | 0.129 | 2.87× | ok |
| Adobe-C++/stepanov_abstraction | 0.039 | 0.083 | 2.13× | 0.106 | 2.72× | ok |
| Adobe-C++/stepanov_vector | 0.084 | 0.135 | 1.61× | 0.261 | 3.11× | ok |
| Bullet | 6.059 | 12.927 | 2.13× | 17.206 | 2.84× | ok |
| CLAMR | 2.508 | 5.716 | 2.28× | 9.328 | 3.72× | ok |
| CoyoteBench/almabench | 0.041 | 0.069 | 1.68× | 0.100 | 2.44× | ok |
| CoyoteBench/fftbench | 0.127 | 0.264 | 2.08× | 0.453 | 3.57× | ok |
| CoyoteBench/huffbench | 0.037 | 0.067 | 1.81× | 0.122 | 3.30× | ok |
| CoyoteBench/lpbench | 0.034 | 0.084 | 2.47× | 0.118 | 3.47× | ok |
| DOE/HACCKernels | 0.127 | 0.324 | 2.55× | 0.370 | 2.91× | ok |
| DOE/HPCCG | 0.907 | 1.650 | 1.82× | 2.215 | 2.44× | ok |
| DOE/PENNANT | 1.743 | 3.507 | 2.01× | 4.436 | 2.55× | ok |
| DOE/miniFE | 0.756 | 1.635 | 2.16× | 2.515 | 3.33× | ok |
| Misc-C++-EH/spirit | 0.346 | 1.003 | 2.90× | 1.602 | 4.63× | ok |
| Misc-C++-Large/ray | 0.125 | 0.263 | 2.10× | 0.424 | 3.39× | ok |
| Misc-C++-Large/sphereflake | 0.121 | 0.244 | 2.02× | 0.317 | 2.62× | ok |
| Misc-C++/bigfib | 0.139 | 0.319 | 2.29× | 0.395 | 2.84× | ok |
| Misc-C++/oopack_v1p8 | 0.042 | 0.077 | 1.83× | 0.125 | 2.98× | ok |
| Misc-C++/stepanov_container | 0.198 | 0.372 | 1.88× | 0.600 | 3.03× | ok |
| Misc-C++/stepanov_v1p2 | 0.034 | 0.084 | 2.47× | 0.092 | 2.71× | ok |
| PAQ8p | 0.055 | 0.139 | 2.53× | 0.177 | 3.22× | ok |
| Prolangs-C++/life | 0.003 | 0.012 | — | 0.025 | — | ok |
| Prolangs-C++/ocean | 0.013 | 0.027 | 2.08× | 0.039 | 3.00× | ok |
| Prolangs-C++/primes | 0.007 | 0.020 | — | 0.031 | — | ok |
| Shootout-C++-EH/except | 0.083 | 0.186 | 2.24× | 0.239 | 2.88× | ok |
| Shootout-C++/ackermann | 0.096 | 0.199 | 2.07× | 0.278 | 2.90× | ok |
| Shootout-C++/ary3 | 0.092 | 0.208 | 2.26× | 0.269 | 2.92× | ok |
| Shootout-C++/fibo | 0.086 | 0.180 | 2.09× | 0.244 | 2.84× | ok |
| Shootout-C++/hash | 0.137 | 0.254 | 1.85× | 0.312 | 2.28× | ok |
| Shootout-C++/hash2 | 0.119 | 0.255 | 2.14× | 0.320 | 2.69× | ok |
| Shootout-C++/heapsort | 0.103 | 0.216 | 2.10× | 0.273 | 2.65× | ok |
| Shootout-C++/lists | 0.090 | 0.185 | 2.06× | 0.282 | 3.13× | ok |
| Shootout-C++/lists1 | 0.104 | 0.222 | 2.13× | 0.285 | 2.74× | ok |
| Shootout-C++/matrix | 0.081 | 0.181 | 2.23× | 0.231 | 2.85× | ok |
| Shootout-C++/methcall | 0.083 | 0.177 | 2.13× | 0.243 | 2.93× | ok |
| Shootout-C++/moments | 0.109 | 0.228 | 2.09× | 0.288 | 2.64× | ok |
| Shootout-C++/random | 0.100 | 0.209 | 2.09× | 0.286 | 2.86× | ok |
| Shootout-C++/sieve | 0.102 | 0.216 | 2.12× | 0.298 | 2.92× | ok |
| SmallPT | 0.032 | 0.070 | 2.19× | 0.093 | 2.91× | ok |
| Stanford/Bubblesort | 0.011 | 0.029 | 2.64× | 0.034 | 3.09× | ok |
| Stanford/FloatMM | 0.010 | 0.027 | 2.70× | 0.033 | 3.30× | ok |
| Stanford/Puzzle | 0.011 | 0.030 | 2.73× | 0.035 | 3.18× | ok |
| Stanford/Treesort | 0.010 | 0.027 | 2.70× | 0.034 | 3.40× | ok |
| bg/binarytrees/2 | 0.083 | 0.167 | 2.01× | 0.241 | 2.90× | ok |
| bg/fannkuchredux/3 | 0.041 | 0.081 | 1.98× | 0.110 | 2.68× | ok |
| bg/fasta/1 | 0.059 | 0.121 | 2.05× | 0.145 | 2.46× | ok |
| bg/fasta/2 | 0.059 | 0.111 | 1.88× | 0.152 | 2.58× | ok |
| bg/fasta/3 | 0.093 | 0.195 | 2.10× | 0.262 | 2.82× | ok |
| bg/fasta/4 | 0.087 | 0.171 | 1.97× | 0.213 | 2.45× | ok |
| bg/fasta/6 | 0.141 | 0.315 | 2.23× | 0.442 | 3.13× | ok |
| bg/mandelbrot/0 | 0.155 | 0.375 | 2.42× | 0.506 | 3.26× | ok |
| bg/mandelbrot/2 | 0.100 | 0.231 | 2.31× | 0.297 | 2.97× | ok |
| bg/mandelbrot/3 | 0.133 | 0.229 | 1.72× | 0.329 | 2.47× | ok |
| bg/mandelbrot/5 | 0.051 | 0.093 | 1.82× | 0.131 | 2.57× | ok |
| bg/mandelbrot/7 | 0.047 | 0.105 | 2.23× | 0.141 | 3.00× | ok |
| bg/mandelbrot/9 | 0.049 | 0.093 | 1.90× | 0.127 | 2.59× | ok |
| bg/nbody/1 | 0.032 | 0.068 | 2.12× | 0.088 | 2.75× | ok |
| bg/nbody/2 | 0.032 | 0.067 | 2.09× | 0.092 | 2.88× | ok |
| bg/nbody/3 | 0.032 | 0.064 | 2.00× | 0.083 | 2.59× | ok |
| bg/nbody/6 | 0.033 | 0.072 | 2.18× | 0.090 | 2.73× | ok |
| bg/pidigits/4 | 0.136 | 0.293 | 2.15× | 0.508 | 3.74× | ok |
| bg/pidigits/5 | 0.095 | 0.204 | 2.15× | 0.264 | 2.78× | ok |
| bg/revcomp/1 | 0.093 | 0.196 | 2.11× | 0.262 | 2.82× | ok |
| bg/revcomp/5 | 0.081 | 0.192 | 2.37× | 0.240 | 2.96× | ok |
| bg/spectralnorm/1 | 0.127 | 0.267 | 2.10× | 0.347 | 2.73× | ok |
| box2d | 1.689 | 3.293 | 1.95× | 6.081 | 3.60× | ok |
| fmt | 0.556 | 1.105 | 1.99× | 1.817 | 3.27× | ok |
| hexxagon | 0.341 | 0.714 | 2.09× | 1.055 | 3.09× | ok |
| lambda | 0.054 | 0.167 | 3.09× | 0.196 | 3.63× | ok |
| minisat | 0.069 | 0.168 | 2.43× | 0.207 | 3.00× | ok |
| nlohmann-json | 0.435 | 1.019 | 2.34× | 1.372 | 3.15× | ok |
| pugixml | 0.240 | 0.582 | 2.42× | 0.906 | 3.78× | ok |
| pugixml-tests | 3.531 | 8.805 | 2.49× | 12.680 | 3.59× | ok |
| rapidjson | 0.116 | 0.287 | 2.47× | 0.347 | 2.99× | ok |
| re2 | 3.650 | 7.830 | 2.15× | 7.136 | 1.96× | ok |
| re2-test-re2 | 5.452 | 11.789 | 2.16× | 16.761 | 3.07× | ok |
| re2-test-search | 5.288 | 11.617 | 2.20× | 17.509 | 3.31× | ok |
| tramp3d-v4 | 0.516 | 2.817 | 5.46× | 1.807 | 3.50× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
