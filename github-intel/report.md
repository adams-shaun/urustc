# Public benchmarks: Intel (GitHub)

Measured compiler: [`766be12ee`](https://github.com/urustc/urustc/commit/766be12ee87d207f9e4ec55feb3e06a1678d2e06) · [CI run](https://github.com/urustc/urustc/actions/runs/52760970501) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: INTEL(R) XEON(R) PLATINUM 8573C.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.26× | 79 | 2.80× | 79 |
| Compile CPU, `-O0` | 3.09× | 79 | 3.01× | 79 |
| Compile CPU, `-O3` | 4.18× | 80 | 3.65× | 80 |
| Compile peak RSS, `-O0` | 1.37× | 81 | 2.02× | 81 |
| Compile peak RSS, `-O3` | 1.62× | 81 | 2.11× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 1.00× | 81 | 0.95× | 81 |
| Run CPU, `-O0` | 1.15× | 81 | 1.08× | 81 |
| Run CPU, `-O3` | 1.03× | 81 | 1.02× | 81 |
| Run instructions, `-O3` | 1.05× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.880 to 1.020; raw observations and block ratios are retained in the artifact.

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
| Adobe-C++/functionobjects | 0.082 | 0.308 | 3.76× | 0.259 | 3.16× | ok |
| Adobe-C++/loop_unroll | 0.063 | 0.668 | 10.60× | 0.211 | 3.35× | ok |
| Adobe-C++/simple_types_constant_folding | 0.065 | 0.787 | 12.11× | 0.255 | 3.92× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.059 | 0.565 | 9.58× | 0.295 | 5.00× | ok |
| Adobe-C++/stepanov_abstraction | 0.043 | 0.226 | 5.26× | 0.130 | 3.02× | ok |
| Adobe-C++/stepanov_vector | 0.078 | 0.344 | 4.41× | 0.288 | 3.69× | ok |
| Bullet | 5.754 | 20.796 | 3.61× | 19.729 | 3.43× | ok |
| CLAMR | 2.841 | 10.357 | 3.65× | 8.758 | 3.08× | ok |
| CoyoteBench/almabench | 0.035 | 0.095 | 2.71× | 0.088 | 2.51× | ok |
| CoyoteBench/fftbench | 0.135 | 0.308 | 2.28× | 0.363 | 2.69× | ok |
| CoyoteBench/huffbench | 0.033 | 0.072 | 2.18× | 0.097 | 2.94× | ok |
| CoyoteBench/lpbench | 0.037 | 0.096 | 2.59× | 0.104 | 2.81× | ok |
| DOE/HACCKernels | 0.146 | 0.351 | 2.40× | 0.359 | 2.46× | ok |
| DOE/HPCCG | 0.791 | 1.884 | 2.38× | 2.801 | 3.54× | ok |
| DOE/PENNANT | 1.832 | 4.544 | 2.48× | 5.238 | 2.86× | ok |
| DOE/miniFE | 0.792 | 2.532 | 3.20× | 2.593 | 3.27× | ok |
| Misc-C++-EH/spirit | 0.531 | 2.894 | 5.45× | 1.951 | 3.67× | ok |
| Misc-C++-Large/ray | 0.135 | 0.344 | 2.55× | 0.345 | 2.56× | ok |
| Misc-C++-Large/sphereflake | 0.108 | 0.272 | 2.52× | 0.315 | 2.92× | ok |
| Misc-C++/bigfib | 0.157 | 0.462 | 2.94× | 0.475 | 3.03× | ok |
| Misc-C++/oopack_v1p8 | 0.037 | 0.108 | 2.92× | 0.115 | 3.11× | ok |
| Misc-C++/stepanov_container | 0.198 | 0.673 | 3.40× | 0.553 | 2.79× | ok |
| Misc-C++/stepanov_v1p2 | 0.036 | 0.141 | 3.92× | 0.107 | 2.97× | ok |
| PAQ8p | 0.077 | 0.553 | 7.18× | 0.252 | 3.27× | ok |
| Prolangs-C++/life | 0.004 | 0.036 | — | 0.031 | — | ok |
| Prolangs-C++/ocean | 0.013 | 0.074 | 5.69× | 0.058 | 4.46× | ok |
| Prolangs-C++/primes | 0.007 | 0.028 | — | 0.032 | — | ok |
| Shootout-C++-EH/except | 0.088 | 0.191 | 2.17× | 0.249 | 2.83× | ok |
| Shootout-C++/ackermann | 0.095 | 0.200 | 2.11× | 0.277 | 2.92× | ok |
| Shootout-C++/ary3 | 0.099 | 0.240 | 2.42× | 0.264 | 2.67× | ok |
| Shootout-C++/fibo | 0.089 | 0.195 | 2.19× | 0.272 | 3.06× | ok |
| Shootout-C++/hash | 0.132 | 0.359 | 2.72× | 0.403 | 3.05× | ok |
| Shootout-C++/hash2 | 0.124 | 0.332 | 2.68× | 0.350 | 2.82× | ok |
| Shootout-C++/heapsort | 0.117 | 0.234 | 2.00× | 0.331 | 2.83× | ok |
| Shootout-C++/lists | 0.095 | 0.240 | 2.53× | 0.271 | 2.85× | ok |
| Shootout-C++/lists1 | 0.123 | 0.252 | 2.05× | 0.341 | 2.77× | ok |
| Shootout-C++/matrix | 0.096 | 0.209 | 2.18× | 0.216 | 2.25× | ok |
| Shootout-C++/methcall | 0.084 | 0.179 | 2.13× | 0.240 | 2.86× | ok |
| Shootout-C++/moments | 0.117 | 0.301 | 2.57× | 0.306 | 2.62× | ok |
| Shootout-C++/random | 0.098 | 0.212 | 2.16× | 0.274 | 2.80× | ok |
| Shootout-C++/sieve | 0.110 | 0.278 | 2.53× | 0.349 | 3.17× | ok |
| SmallPT | 0.034 | 0.103 | 3.03× | 0.098 | 2.88× | ok |
| Stanford/Bubblesort | 0.011 | 0.033 | 3.00× | 0.037 | 3.36× | ok |
| Stanford/FloatMM | 0.010 | 0.033 | 3.30× | 0.036 | 3.60× | ok |
| Stanford/Puzzle | 0.013 | 0.040 | 3.08× | 0.043 | 3.31× | ok |
| Stanford/Treesort | 0.011 | 0.035 | 3.18× | 0.038 | 3.45× | ok |
| bg/binarytrees/2 | 0.088 | 0.197 | 2.24× | 0.258 | 2.93× | ok |
| bg/fannkuchredux/3 | 0.043 | 0.091 | 2.12× | 0.099 | 2.30× | ok |
| bg/fasta/1 | 0.068 | 0.155 | 2.28× | 0.155 | 2.28× | ok |
| bg/fasta/2 | 0.068 | 0.151 | 2.22× | 0.197 | 2.90× | ok |
| bg/fasta/3 | 0.098 | 0.216 | 2.20× | 0.298 | 3.04× | ok |
| bg/fasta/4 | 0.094 | 0.201 | 2.14× | 0.244 | 2.60× | ok |
| bg/fasta/6 | 0.189 | 0.540 | 2.86× | 0.585 | 3.10× | ok |
| bg/mandelbrot/0 | 0.190 | 0.525 | 2.76× | 0.602 | 3.17× | ok |
| bg/mandelbrot/2 | 0.112 | 0.298 | 2.66× | 0.328 | 2.93× | ok |
| bg/mandelbrot/3 | 0.121 | 0.271 | 2.24× | 0.317 | 2.62× | ok |
| bg/mandelbrot/5 | 0.055 | 0.145 | 2.64× | 0.138 | 2.51× | ok |
| bg/mandelbrot/7 | 0.060 | 0.151 | 2.52× | 0.150 | 2.50× | ok |
| bg/mandelbrot/9 | 0.053 | 0.133 | 2.51× | 0.133 | 2.51× | ok |
| bg/nbody/1 | 0.034 | 0.123 | 3.62× | 0.105 | 3.09× | ok |
| bg/nbody/2 | 0.034 | 0.082 | 2.41× | 0.091 | 2.68× | ok |
| bg/nbody/3 | 0.032 | 0.084 | 2.62× | 0.089 | 2.78× | ok |
| bg/nbody/6 | 0.033 | 0.125 | 3.79× | 0.103 | 3.12× | ok |
| bg/pidigits/4 | 0.148 | 0.366 | 2.47× | 0.435 | 2.94× | ok |
| bg/pidigits/5 | 0.091 | 0.202 | 2.22× | 0.301 | 3.31× | ok |
| bg/revcomp/1 | 0.104 | 0.289 | 2.78× | 0.293 | 2.82× | ok |
| bg/revcomp/5 | 0.100 | 0.257 | 2.57× | 0.283 | 2.83× | ok |
| bg/spectralnorm/1 | 0.146 | 0.302 | 2.07× | 0.423 | 2.90× | ok |
| box2d | 1.865 | 5.211 | 2.79× | 5.288 | 2.84× | ok |
| fmt | 0.652 | 2.767 | 4.24× | 2.319 | 3.56× | ok |
| hexxagon | 0.311 | 0.794 | 2.55× | 0.868 | 2.79× | ok |
| lambda | 0.061 | 0.361 | 5.92× | 0.271 | 4.44× | ok |
| minisat | 0.082 | 0.321 | 3.91× | 0.251 | 3.06× | ok |
| nlohmann-json | 0.489 | 2.105 | 4.30× | 2.025 | 4.14× | ok |
| pugixml | 0.314 | 1.589 | 5.06× | 1.051 | 3.35× | ok |
| pugixml-tests | 4.327 | 17.626 | 4.07× | 14.670 | 3.39× | ok |
| rapidjson | 0.145 | 0.541 | 3.73× | 0.396 | 2.73× | ok |
| re2 | 2.594 | 12.802 | 4.94× | 7.681 | 2.96× | ok |
| re2-test-re2 | 5.575 | 17.577 | 3.15× | 18.445 | 3.31× | ok |
| re2-test-search | 5.848 | 16.950 | 2.90× | 17.552 | 3.00× | ok |
| tramp3d-v4 | 1.265 | 8.206 | 6.49× | 2.995 | 2.37× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.151 | 1.146 | 7.59× | 0.577 | 3.82× | ok |
| Adobe-C++/loop_unroll | 0.630 | 6.511 | 10.33× | 4.862 | 7.72× | ok |
| Adobe-C++/simple_types_constant_folding | 0.336 | 3.483 | 10.37× | 2.713 | 8.07× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.325 | 2.835 | 8.72× | 2.175 | 6.69× | ok |
| Adobe-C++/stepanov_abstraction | 0.132 | 1.310 | 9.92× | 0.561 | 4.25× | ok |
| Adobe-C++/stepanov_vector | 0.160 | 1.673 | 10.46× | 0.767 | 4.79× | ok |
| Bullet | 7.169 | 41.588 | 5.80× | 32.731 | 4.57× | ok |
| CLAMR | 5.104 | 27.664 | 5.42× | 20.983 | 4.11× | ok |
| CoyoteBench/almabench | 0.044 | 0.208 | 4.73× | 0.139 | 3.16× | ok |
| CoyoteBench/fftbench | 0.153 | 0.510 | 3.33× | 0.582 | 3.80× | ok |
| CoyoteBench/huffbench | 0.046 | 0.244 | 5.30× | 0.151 | 3.28× | ok |
| CoyoteBench/lpbench | 0.050 | 0.228 | 4.56× | 0.245 | 4.90× | ok |
| DOE/HACCKernels | 0.138 | 0.490 | 3.55× | 0.518 | 3.75× | ok |
| DOE/HPCCG | 0.832 | 3.022 | 3.63× | 3.151 | 3.79× | ok |
| DOE/PENNANT | 2.188 | 7.427 | 3.39× | 6.474 | 2.96× | ok |
| DOE/miniFE | 1.084 | 5.021 | 4.63× | 3.687 | 3.40× | ok |
| Misc-C++-EH/spirit | 0.865 | 3.999 | 4.62× | 4.164 | 4.81× | ok |
| Misc-C++-Large/ray | 0.125 | 0.520 | 4.16× | 0.464 | 3.71× | ok |
| Misc-C++-Large/sphereflake | 0.134 | 0.832 | 6.21× | 0.489 | 3.65× | ok |
| Misc-C++/bigfib | 0.192 | 0.667 | 3.47× | 0.638 | 3.32× | ok |
| Misc-C++/oopack_v1p8 | 0.048 | 0.217 | 4.52× | 0.201 | 4.19× | ok |
| Misc-C++/stepanov_container | 0.276 | 1.097 | 3.97× | 1.123 | 4.07× | ok |
| Misc-C++/stepanov_v1p2 | 0.050 | 0.243 | 4.86× | 0.215 | 4.30× | ok |
| PAQ8p | 0.392 | 4.818 | 12.29× | 1.892 | 4.83× | ok |
| Prolangs-C++/life | 0.011 | 0.114 | 10.36× | 0.074 | 6.73× | ok |
| Prolangs-C++/ocean | 0.028 | 0.249 | 8.89× | 0.146 | 5.21× | ok |
| Prolangs-C++/primes | 0.009 | 0.043 | — | 0.041 | — | ok |
| Shootout-C++-EH/except | 0.091 | 0.225 | 2.47× | 0.265 | 2.91× | ok |
| Shootout-C++/ackermann | 0.095 | 0.247 | 2.60× | 0.286 | 3.01× | ok |
| Shootout-C++/ary3 | 0.094 | 0.272 | 2.89× | 0.299 | 3.18× | ok |
| Shootout-C++/fibo | 0.093 | 0.244 | 2.62× | 0.270 | 2.90× | ok |
| Shootout-C++/hash | 0.151 | 0.480 | 3.18× | 0.530 | 3.51× | ok |
| Shootout-C++/hash2 | 0.148 | 0.485 | 3.28× | 0.500 | 3.38× | ok |
| Shootout-C++/heapsort | 0.121 | 0.279 | 2.31× | 0.316 | 2.61× | ok |
| Shootout-C++/lists | 0.102 | 0.274 | 2.69× | 0.299 | 2.93× | ok |
| Shootout-C++/lists1 | 0.120 | 0.300 | 2.50× | 0.421 | 3.51× | ok |
| Shootout-C++/matrix | 0.085 | 0.254 | 2.99× | 0.308 | 3.62× | ok |
| Shootout-C++/methcall | 0.088 | 0.219 | 2.49× | 0.260 | 2.95× | ok |
| Shootout-C++/moments | 0.130 | 0.395 | 3.04× | 0.374 | 2.88× | ok |
| Shootout-C++/random | 0.102 | 0.237 | 2.32× | 0.301 | 2.95× | ok |
| Shootout-C++/sieve | 0.121 | 0.301 | 2.49× | 0.380 | 3.14× | ok |
| SmallPT | 0.045 | 0.339 | 7.53× | 0.188 | 4.18× | ok |
| Stanford/Bubblesort | 0.014 | 0.064 | 4.57× | 0.056 | 4.00× | ok |
| Stanford/FloatMM | 0.016 | 0.073 | 4.56× | 0.076 | 4.75× | ok |
| Stanford/Puzzle | 0.025 | 0.142 | 5.68× | 0.138 | 5.52× | ok |
| Stanford/Treesort | 0.017 | 0.101 | 5.94× | 0.064 | 3.76× | ok |
| bg/binarytrees/2 | 0.091 | 0.512 | 5.63× | 0.274 | 3.01× | ok |
| bg/fannkuchredux/3 | 0.049 | 0.152 | 3.10× | 0.139 | 2.84× | ok |
| bg/fasta/1 | 0.073 | 0.202 | 2.77× | 0.206 | 2.82× | ok |
| bg/fasta/2 | 0.076 | 0.192 | 2.53× | 0.220 | 2.89× | ok |
| bg/fasta/3 | 0.120 | 0.302 | 2.52× | 0.318 | 2.65× | ok |
| bg/fasta/4 | 0.100 | 0.232 | 2.32× | 0.257 | 2.57× | ok |
| bg/fasta/6 | 0.203 | 0.559 | 2.75× | 0.632 | 3.11× | ok |
| bg/mandelbrot/0 | 0.222 | 0.794 | 3.58× | 0.797 | 3.59× | ok |
| bg/mandelbrot/2 | 0.118 | 0.329 | 2.79× | 0.353 | 2.99× | ok |
| bg/mandelbrot/3 | 0.120 | 0.294 | 2.45× | 0.337 | 2.81× | ok |
| bg/mandelbrot/5 | 0.060 | 0.170 | 2.83× | 0.191 | 3.18× | ok |
| bg/mandelbrot/7 | 0.071 | 0.246 | 3.46× | 0.202 | 2.85× | ok |
| bg/mandelbrot/9 | 0.063 | 0.192 | 3.05× | 0.185 | 2.94× | ok |
| bg/nbody/1 | 0.049 | 0.190 | 3.88× | 0.197 | 4.02× | ok |
| bg/nbody/2 | 0.043 | 0.150 | 3.49× | 0.140 | 3.26× | ok |
| bg/nbody/3 | 0.038 | 0.141 | 3.71× | 0.123 | 3.24× | ok |
| bg/nbody/6 | 0.047 | 0.201 | 4.28× | 0.194 | 4.13× | ok |
| bg/pidigits/4 | 0.152 | 0.421 | 2.77× | 0.487 | 3.20× | ok |
| bg/pidigits/5 | 0.097 | 0.240 | 2.47× | 0.325 | 3.35× | ok |
| bg/revcomp/1 | 0.108 | 0.293 | 2.71× | 0.345 | 3.19× | ok |
| bg/revcomp/5 | 0.111 | 0.286 | 2.58× | 0.382 | 3.44× | ok |
| bg/spectralnorm/1 | 0.158 | 0.417 | 2.64× | 0.432 | 2.73× | ok |
| box2d | 2.191 | 8.997 | 4.11× | 6.404 | 2.92× | ok |
| fmt | 1.198 | 6.327 | 5.28× | 4.787 | 4.00× | ok |
| hexxagon | 0.366 | 1.259 | 3.44× | 1.138 | 3.11× | ok |
| lambda | 0.151 | 1.327 | 8.79× | 0.656 | 4.34× | ok |
| minisat | 0.173 | 1.123 | 6.49× | 0.748 | 4.32× | ok |
| nlohmann-json | 0.868 | 3.837 | 4.42× | 3.431 | 3.95× | ok |
| pugixml | 0.896 | 6.608 | 7.38× | 4.127 | 4.61× | ok |
| pugixml-tests | 6.253 | 40.841 | 6.53× | 28.381 | 4.54× | ok |
| rapidjson | 0.262 | 1.365 | 5.21× | 0.868 | 3.31× | ok |
| re2 | 3.686 | 21.438 | 5.82× | 11.399 | 3.09× | ok |
| re2-test-re2 | 7.163 | 31.440 | 4.39× | 25.190 | 3.52× | ok |
| re2-test-search | 7.391 | 27.881 | 3.77× | 24.332 | 3.29× | ok |
| tramp3d-v4 | 3.820 | 24.505 | 6.41× | 16.119 | 4.22× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.074 | 0.166 | 2.24× | 0.219 | 2.96× | ok |
| Adobe-C++/loop_unroll | 0.044 | 0.126 | 2.86× | 0.122 | 2.77× | ok |
| Adobe-C++/simple_types_constant_folding | 0.045 | 0.125 | 2.78× | 0.128 | 2.84× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.042 | 0.113 | 2.69× | 0.149 | 3.55× | ok |
| Adobe-C++/stepanov_abstraction | 0.036 | 0.088 | 2.44× | 0.101 | 2.81× | ok |
| Adobe-C++/stepanov_vector | 0.081 | 0.153 | 1.89× | 0.229 | 2.83× | ok |
| Bullet | 5.026 | 11.923 | 2.37× | 16.353 | 3.25× | ok |
| CLAMR | 2.465 | 5.727 | 2.32× | 7.127 | 2.89× | ok |
| CoyoteBench/almabench | 0.037 | 0.079 | 2.14× | 0.085 | 2.30× | ok |
| CoyoteBench/fftbench | 0.132 | 0.275 | 2.08× | 0.339 | 2.57× | ok |
| CoyoteBench/huffbench | 0.032 | 0.061 | 1.91× | 0.092 | 2.88× | ok |
| CoyoteBench/lpbench | 0.037 | 0.075 | 2.03× | 0.101 | 2.73× | ok |
| DOE/HACCKernels | 0.145 | 0.311 | 2.14× | 0.403 | 2.78× | ok |
| DOE/HPCCG | 0.849 | 1.556 | 1.83× | 2.625 | 3.09× | ok |
| DOE/PENNANT | 1.721 | 3.830 | 2.23× | 4.219 | 2.45× | ok |
| DOE/miniFE | 0.716 | 1.634 | 2.28× | 2.179 | 3.04× | ok |
| Misc-C++-EH/spirit | 0.377 | 1.030 | 2.73× | 1.275 | 3.38× | ok |
| Misc-C++-Large/ray | 0.132 | 0.253 | 1.92× | 0.300 | 2.27× | ok |
| Misc-C++-Large/sphereflake | 0.105 | 0.250 | 2.38× | 0.296 | 2.82× | ok |
| Misc-C++/bigfib | 0.142 | 0.307 | 2.16× | 0.412 | 2.90× | ok |
| Misc-C++/oopack_v1p8 | 0.035 | 0.077 | 2.20× | 0.101 | 2.89× | ok |
| Misc-C++/stepanov_container | 0.178 | 0.398 | 2.24× | 0.466 | 2.62× | ok |
| Misc-C++/stepanov_v1p2 | 0.034 | 0.077 | 2.26× | 0.090 | 2.65× | ok |
| PAQ8p | 0.054 | 0.148 | 2.74× | 0.141 | 2.61× | ok |
| Prolangs-C++/life | 0.003 | 0.011 | — | 0.022 | — | ok |
| Prolangs-C++/ocean | 0.010 | 0.027 | 2.70× | 0.037 | 3.70× | ok |
| Prolangs-C++/primes | 0.006 | 0.019 | — | 0.029 | — | ok |
| Shootout-C++-EH/except | 0.087 | 0.191 | 2.20× | 0.236 | 2.71× | ok |
| Shootout-C++/ackermann | 0.094 | 0.204 | 2.17× | 0.265 | 2.82× | ok |
| Shootout-C++/ary3 | 0.096 | 0.220 | 2.29× | 0.242 | 2.52× | ok |
| Shootout-C++/fibo | 0.088 | 0.199 | 2.26× | 0.264 | 3.00× | ok |
| Shootout-C++/hash | 0.123 | 0.276 | 2.24× | 0.360 | 2.93× | ok |
| Shootout-C++/hash2 | 0.116 | 0.245 | 2.11× | 0.309 | 2.66× | ok |
| Shootout-C++/heapsort | 0.116 | 0.236 | 2.03× | 0.288 | 2.48× | ok |
| Shootout-C++/lists | 0.091 | 0.201 | 2.21× | 0.246 | 2.70× | ok |
| Shootout-C++/lists1 | 0.117 | 0.208 | 1.78× | 0.306 | 2.62× | ok |
| Shootout-C++/matrix | 0.089 | 0.212 | 2.38× | 0.203 | 2.28× | ok |
| Shootout-C++/methcall | 0.083 | 0.177 | 2.13× | 0.228 | 2.75× | ok |
| Shootout-C++/moments | 0.110 | 0.237 | 2.15× | 0.273 | 2.48× | ok |
| Shootout-C++/random | 0.098 | 0.214 | 2.18× | 0.260 | 2.65× | ok |
| Shootout-C++/sieve | 0.105 | 0.230 | 2.19× | 0.319 | 3.04× | ok |
| SmallPT | 0.032 | 0.068 | 2.12× | 0.086 | 2.69× | ok |
| Stanford/Bubblesort | 0.011 | 0.028 | 2.55× | 0.034 | 3.09× | ok |
| Stanford/FloatMM | 0.011 | 0.027 | 2.45× | 0.034 | 3.09× | ok |
| Stanford/Puzzle | 0.012 | 0.028 | 2.33× | 0.038 | 3.17× | ok |
| Stanford/Treesort | 0.011 | 0.028 | 2.55× | 0.036 | 3.27× | ok |
| bg/binarytrees/2 | 0.086 | 0.193 | 2.24× | 0.241 | 2.80× | ok |
| bg/fannkuchredux/3 | 0.042 | 0.078 | 1.86× | 0.093 | 2.21× | ok |
| bg/fasta/1 | 0.064 | 0.125 | 1.95× | 0.138 | 2.16× | ok |
| bg/fasta/2 | 0.064 | 0.120 | 1.88× | 0.186 | 2.91× | ok |
| bg/fasta/3 | 0.097 | 0.200 | 2.06× | 0.284 | 2.93× | ok |
| bg/fasta/4 | 0.090 | 0.202 | 2.24× | 0.223 | 2.48× | ok |
| bg/fasta/6 | 0.172 | 0.346 | 2.01× | 0.471 | 2.74× | ok |
| bg/mandelbrot/0 | 0.167 | 0.412 | 2.47× | 0.478 | 2.86× | ok |
| bg/mandelbrot/2 | 0.107 | 0.267 | 2.50× | 0.356 | 3.33× | ok |
| bg/mandelbrot/3 | 0.119 | 0.230 | 1.93× | 0.327 | 2.75× | ok |
| bg/mandelbrot/5 | 0.051 | 0.116 | 2.27× | 0.122 | 2.39× | ok |
| bg/mandelbrot/7 | 0.056 | 0.106 | 1.89× | 0.133 | 2.38× | ok |
| bg/mandelbrot/9 | 0.049 | 0.091 | 1.86× | 0.126 | 2.57× | ok |
| bg/nbody/1 | 0.032 | 0.072 | 2.25× | 0.088 | 2.75× | ok |
| bg/nbody/2 | 0.033 | 0.068 | 2.06× | 0.085 | 2.58× | ok |
| bg/nbody/3 | 0.032 | 0.067 | 2.09× | 0.083 | 2.59× | ok |
| bg/nbody/6 | 0.034 | 0.074 | 2.18× | 0.086 | 2.53× | ok |
| bg/pidigits/4 | 0.143 | 0.336 | 2.35× | 0.425 | 2.97× | ok |
| bg/pidigits/5 | 0.088 | 0.197 | 2.24× | 0.279 | 3.17× | ok |
| bg/revcomp/1 | 0.099 | 0.213 | 2.15× | 0.262 | 2.65× | ok |
| bg/revcomp/5 | 0.097 | 0.212 | 2.19× | 0.256 | 2.64× | ok |
| bg/spectralnorm/1 | 0.132 | 0.279 | 2.11× | 0.407 | 3.08× | ok |
| box2d | 1.710 | 3.548 | 2.07× | 4.080 | 2.39× | ok |
| fmt | 0.514 | 1.211 | 2.36× | 1.867 | 3.63× | ok |
| hexxagon | 0.302 | 0.734 | 2.43× | 0.802 | 2.66× | ok |
| lambda | 0.049 | 0.148 | 3.02× | 0.191 | 3.90× | ok |
| minisat | 0.066 | 0.145 | 2.20× | 0.184 | 2.79× | ok |
| nlohmann-json | 0.383 | 1.095 | 2.86× | 1.550 | 4.05× | ok |
| pugixml | 0.260 | 0.622 | 2.39× | 0.763 | 2.93× | ok |
| pugixml-tests | 3.735 | 8.959 | 2.40× | 10.838 | 2.90× | ok |
| rapidjson | 0.112 | 0.287 | 2.56× | 0.314 | 2.80× | ok |
| re2 | 3.178 | 8.043 | 2.53× | 6.543 | 2.06× | ok |
| re2-test-re2 | 5.026 | 11.748 | 2.34× | 15.487 | 3.08× | ok |
| re2-test-search | 5.024 | 10.658 | 2.12× | 15.936 | 3.17× | ok |
| tramp3d-v4 | 0.755 | 2.868 | 3.80× | 1.746 | 2.31× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
