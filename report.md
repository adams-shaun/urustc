# Public benchmarks: AMD EPYC

Measured compiler: [`85cf16510`](https://github.com/urustc/urustc/commit/85cf165105eee76f4e46893aa9568dad063cc159) · [CI run](https://github.com/urustc/urustc/actions/runs/52360571449) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: AMD EPYC 7763 64-Core Processor.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.26× | 79 | 3.41× | 79 |
| Compile CPU, `-O0` | 2.99× | 79 | 3.59× | 79 |
| Compile CPU, `-O3` | 4.24× | 81 | 4.27× | 81 |
| Compile peak RSS, `-O0` | 1.40× | 81 | 2.13× | 81 |
| Compile peak RSS, `-O3` | 1.67× | 81 | 2.25× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 0.99× | 81 | 0.95× | 81 |
| Run CPU, `-O0` | 1.19× | 81 | 1.22× | 81 |
| Run CPU, `-O3` | 1.04× | 81 | 1.03× | 80 |
| Run instructions, `-O3` | 1.04× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.930 to 1.027; raw observations and block ratios are retained in the artifact.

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
| Adobe-C++/functionobjects | 0.105 | 0.406 | 3.87× | 0.458 | 4.36× | ok |
| Adobe-C++/loop_unroll | 0.114 | 0.810 | 7.11× | 0.368 | 3.23× | ok |
| Adobe-C++/simple_types_constant_folding | 0.094 | 0.936 | 9.96× | 0.461 | 4.90× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.081 | 0.683 | 8.43× | 0.356 | 4.40× | ok |
| Adobe-C++/stepanov_abstraction | 0.081 | 0.284 | 3.51× | 0.301 | 3.72× | ok |
| Adobe-C++/stepanov_vector | 0.105 | 0.450 | 4.29× | 0.482 | 4.59× | ok |
| Bullet | 9.526 | 28.160 | 2.96× | 30.206 | 3.17× | ok |
| CLAMR | 3.522 | 14.043 | 3.99× | 13.004 | 3.69× | ok |
| CoyoteBench/almabench | 0.058 | 0.108 | 1.86× | 0.154 | 2.66× | ok |
| CoyoteBench/fftbench | 0.155 | 0.377 | 2.43× | 0.550 | 3.55× | ok |
| CoyoteBench/huffbench | 0.045 | 0.101 | 2.24× | 0.144 | 3.20× | ok |
| CoyoteBench/lpbench | 0.044 | 0.109 | 2.48× | 0.201 | 4.57× | ok |
| DOE/HACCKernels | 0.167 | 0.516 | 3.09× | 0.569 | 3.41× | ok |
| DOE/HPCCG | 0.972 | 2.481 | 2.55× | 3.547 | 3.65× | ok |
| DOE/PENNANT | 2.217 | 6.554 | 2.96× | 7.341 | 3.31× | ok |
| DOE/miniFE | 1.157 | 3.215 | 2.78× | 4.421 | 3.82× | ok |
| Misc-C++-EH/spirit | 0.615 | 3.633 | 5.91× | 3.951 | 6.42× | ok |
| Misc-C++-Large/ray | 0.183 | 0.447 | 2.44× | 0.644 | 3.52× | ok |
| Misc-C++-Large/sphereflake | 0.178 | 0.380 | 2.13× | 0.529 | 2.97× | ok |
| Misc-C++/bigfib | 0.180 | 0.652 | 3.62× | 0.775 | 4.31× | ok |
| Misc-C++/oopack_v1p8 | 0.049 | 0.149 | 3.04× | 0.189 | 3.86× | ok |
| Misc-C++/stepanov_container | 0.276 | 0.900 | 3.26× | 1.109 | 4.02× | ok |
| Misc-C++/stepanov_v1p2 | 0.052 | 0.183 | 3.52× | 0.163 | 3.13× | ok |
| PAQ8p | 0.101 | 0.646 | 6.40× | 0.469 | 4.64× | ok |
| Prolangs-C++/life | 0.006 | 0.048 | — | 0.043 | — | ok |
| Prolangs-C++/ocean | 0.019 | 0.098 | 5.16× | 0.080 | 4.21× | ok |
| Prolangs-C++/primes | 0.009 | 0.038 | — | 0.042 | — | ok |
| Shootout-C++-EH/except | 0.132 | 0.274 | 2.08× | 0.453 | 3.43× | ok |
| Shootout-C++/ackermann | 0.110 | 0.239 | 2.17× | 0.384 | 3.49× | ok |
| Shootout-C++/ary3 | 0.153 | 0.343 | 2.24× | 0.551 | 3.60× | ok |
| Shootout-C++/fibo | 0.128 | 0.243 | 1.90× | 0.389 | 3.04× | ok |
| Shootout-C++/hash | 0.164 | 0.454 | 2.77× | 0.540 | 3.29× | ok |
| Shootout-C++/hash2 | 0.195 | 0.491 | 2.52× | 0.588 | 3.02× | ok |
| Shootout-C++/heapsort | 0.144 | 0.287 | 1.99× | 0.453 | 3.15× | ok |
| Shootout-C++/lists | 0.121 | 0.309 | 2.55× | 0.445 | 3.68× | ok |
| Shootout-C++/lists1 | 0.142 | 0.352 | 2.48× | 0.506 | 3.56× | ok |
| Shootout-C++/matrix | 0.109 | 0.250 | 2.29× | 0.387 | 3.55× | ok |
| Shootout-C++/methcall | 0.112 | 0.240 | 2.14× | 0.394 | 3.52× | ok |
| Shootout-C++/moments | 0.148 | 0.417 | 2.82× | 0.494 | 3.34× | ok |
| Shootout-C++/random | 0.125 | 0.285 | 2.28× | 0.512 | 4.10× | ok |
| Shootout-C++/sieve | 0.152 | 0.362 | 2.38× | 0.491 | 3.23× | ok |
| SmallPT | 0.045 | 0.137 | 3.04× | 0.154 | 3.42× | ok |
| Stanford/Bubblesort | 0.014 | 0.042 | 3.00× | 0.048 | 3.43× | ok |
| Stanford/FloatMM | 0.015 | 0.044 | 2.93× | 0.053 | 3.53× | ok |
| Stanford/Puzzle | 0.015 | 0.055 | 3.67× | 0.055 | 3.67× | ok |
| Stanford/Treesort | 0.014 | 0.045 | 3.21× | 0.050 | 3.57× | ok |
| bg/binarytrees/2 | 0.111 | 0.240 | 2.16× | 0.379 | 3.41× | ok |
| bg/fannkuchredux/3 | 0.058 | 0.112 | 1.93× | 0.158 | 2.72× | ok |
| bg/fasta/1 | 0.079 | 0.187 | 2.37× | 0.280 | 3.54× | ok |
| bg/fasta/2 | 0.083 | 0.201 | 2.42× | 0.256 | 3.08× | ok |
| bg/fasta/3 | 0.134 | 0.288 | 2.15× | 0.486 | 3.63× | ok |
| bg/fasta/4 | 0.125 | 0.238 | 1.90× | 0.348 | 2.78× | ok |
| bg/fasta/6 | 0.225 | 0.653 | 2.90× | 0.806 | 3.58× | ok |
| bg/mandelbrot/0 | 0.229 | 0.680 | 2.97× | 0.792 | 3.46× | ok |
| bg/mandelbrot/2 | 0.137 | 0.432 | 3.15× | 0.495 | 3.61× | ok |
| bg/mandelbrot/3 | 0.150 | 0.316 | 2.11× | 0.491 | 3.27× | ok |
| bg/mandelbrot/5 | 0.071 | 0.191 | 2.69× | 0.217 | 3.06× | ok |
| bg/mandelbrot/7 | 0.075 | 0.220 | 2.93× | 0.231 | 3.08× | ok |
| bg/mandelbrot/9 | 0.074 | 0.173 | 2.34× | 0.238 | 3.22× | ok |
| bg/nbody/1 | 0.047 | 0.151 | 3.21× | 0.157 | 3.34× | ok |
| bg/nbody/2 | 0.044 | 0.103 | 2.34× | 0.168 | 3.82× | ok |
| bg/nbody/3 | 0.054 | 0.107 | 1.98× | 0.148 | 2.74× | ok |
| bg/nbody/6 | 0.043 | 0.160 | 3.72× | 0.165 | 3.84× | ok |
| bg/pidigits/4 | 0.231 | 0.471 | 2.04× | 0.926 | 4.01× | ok |
| bg/pidigits/5 | 0.114 | 0.282 | 2.47× | 0.417 | 3.66× | ok |
| bg/revcomp/1 | 0.132 | 0.333 | 2.52× | 0.580 | 4.39× | ok |
| bg/revcomp/5 | 0.137 | 0.306 | 2.23× | 0.422 | 3.08× | ok |
| bg/spectralnorm/1 | 0.196 | 0.438 | 2.23× | 0.730 | 3.72× | ok |
| box2d | 2.283 | 6.996 | 3.06× | 9.612 | 4.21× | ok |
| fmt | 0.750 | 3.520 | 4.69× | 3.217 | 4.29× | ok |
| hexxagon | 0.458 | 1.036 | 2.26× | 1.588 | 3.47× | ok |
| lambda | 0.095 | 0.471 | 4.96× | 0.408 | 4.29× | ok |
| minisat | 0.111 | 0.441 | 3.97× | 0.415 | 3.74× | ok |
| nlohmann-json | 0.705 | 2.950 | 4.18× | 3.309 | 4.69× | ok |
| pugixml | 0.498 | 1.741 | 3.50× | 1.781 | 3.58× | ok |
| pugixml-tests | 6.174 | 22.802 | 3.69× | 24.211 | 3.92× | ok |
| rapidjson | 0.206 | 0.684 | 3.32× | 0.696 | 3.38× | ok |
| re2 | 5.418 | 16.435 | 3.03× | 12.646 | 2.33× | ok |
| re2-test-re2 | 8.296 | 24.024 | 2.90× | 30.924 | 3.73× | ok |
| re2-test-search | 7.727 | 22.169 | 2.87× | 26.852 | 3.48× | ok |
| tramp3d-v4 | 1.086 | 12.942 | 11.92× | 4.711 | 4.34× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.177 | 1.301 | 7.35× | 0.860 | 4.86× | ok |
| Adobe-C++/loop_unroll | 0.754 | 8.178 | 10.85× | 7.320 | 9.71× | ok |
| Adobe-C++/simple_types_constant_folding | 0.388 | 4.054 | 10.45× | 3.342 | 8.61× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.313 | 3.187 | 10.18× | 3.045 | 9.73× | ok |
| Adobe-C++/stepanov_abstraction | 0.186 | 1.596 | 8.58× | 0.800 | 4.30× | ok |
| Adobe-C++/stepanov_vector | 0.192 | 1.823 | 9.49× | 0.843 | 4.39× | ok |
| Bullet | 9.583 | 53.236 | 5.56× | 43.858 | 4.58× | ok |
| CLAMR | 5.807 | 32.933 | 5.67× | 30.962 | 5.33× | ok |
| CoyoteBench/almabench | 0.058 | 0.224 | 3.86× | 0.244 | 4.21× | ok |
| CoyoteBench/fftbench | 0.185 | 0.595 | 3.22× | 0.721 | 3.90× | ok |
| CoyoteBench/huffbench | 0.055 | 0.297 | 5.40× | 0.209 | 3.80× | ok |
| CoyoteBench/lpbench | 0.063 | 0.232 | 3.68× | 0.395 | 6.27× | ok |
| DOE/HACCKernels | 0.180 | 0.717 | 3.98× | 0.653 | 3.63× | ok |
| DOE/HPCCG | 1.058 | 3.488 | 3.30× | 3.999 | 3.78× | ok |
| DOE/PENNANT | 2.762 | 9.032 | 3.27× | 9.704 | 3.51× | ok |
| DOE/miniFE | 1.452 | 6.406 | 4.41× | 6.717 | 4.63× | ok |
| Misc-C++-EH/spirit | 0.945 | 5.858 | 6.20× | 6.373 | 6.74× | ok |
| Misc-C++-Large/ray | 0.188 | 0.756 | 4.02× | 0.732 | 3.89× | ok |
| Misc-C++-Large/sphereflake | 0.168 | 1.217 | 7.24× | 0.666 | 3.96× | ok |
| Misc-C++/bigfib | 0.215 | 0.909 | 4.23× | 1.017 | 4.73× | ok |
| Misc-C++/oopack_v1p8 | 0.067 | 0.279 | 4.16× | 0.295 | 4.40× | ok |
| Misc-C++/stepanov_container | 0.350 | 1.470 | 4.20× | 1.686 | 4.82× | ok |
| Misc-C++/stepanov_v1p2 | 0.056 | 0.314 | 5.61× | 0.306 | 5.46× | ok |
| PAQ8p | 0.420 | 5.482 | 13.05× | 2.944 | 7.01× | ok |
| Prolangs-C++/life | 0.014 | 0.158 | 11.29× | 0.101 | 7.21× | ok |
| Prolangs-C++/ocean | 0.034 | 0.298 | 8.76× | 0.183 | 5.38× | ok |
| Prolangs-C++/primes | 0.011 | 0.053 | 4.82× | 0.054 | 4.91× | ok |
| Shootout-C++-EH/except | 0.122 | 0.315 | 2.58× | 0.497 | 4.07× | ok |
| Shootout-C++/ackermann | 0.119 | 0.301 | 2.53× | 0.399 | 3.35× | ok |
| Shootout-C++/ary3 | 0.160 | 0.397 | 2.48× | 0.582 | 3.64× | ok |
| Shootout-C++/fibo | 0.117 | 0.349 | 2.98× | 0.499 | 4.26× | ok |
| Shootout-C++/hash | 0.181 | 0.597 | 3.30× | 0.687 | 3.80× | ok |
| Shootout-C++/hash2 | 0.194 | 0.702 | 3.62× | 0.770 | 3.97× | ok |
| Shootout-C++/heapsort | 0.136 | 0.344 | 2.53× | 0.454 | 3.34× | ok |
| Shootout-C++/lists | 0.137 | 0.357 | 2.61× | 0.475 | 3.47× | ok |
| Shootout-C++/lists1 | 0.151 | 0.410 | 2.72× | 0.571 | 3.78× | ok |
| Shootout-C++/matrix | 0.160 | 0.330 | 2.06× | 0.519 | 3.24× | ok |
| Shootout-C++/methcall | 0.112 | 0.304 | 2.71× | 0.406 | 3.62× | ok |
| Shootout-C++/moments | 0.161 | 0.506 | 3.14× | 0.570 | 3.54× | ok |
| Shootout-C++/random | 0.131 | 0.313 | 2.39× | 0.473 | 3.61× | ok |
| Shootout-C++/sieve | 0.150 | 0.378 | 2.52× | 0.577 | 3.85× | ok |
| SmallPT | 0.058 | 0.428 | 7.38× | 0.284 | 4.90× | ok |
| Stanford/Bubblesort | 0.017 | 0.079 | 4.65× | 0.072 | 4.24× | ok |
| Stanford/FloatMM | 0.020 | 0.092 | 4.60× | 0.102 | 5.10× | ok |
| Stanford/Puzzle | 0.031 | 0.183 | 5.90× | 0.176 | 5.68× | ok |
| Stanford/Treesort | 0.026 | 0.122 | 4.69× | 0.077 | 2.96× | ok |
| bg/binarytrees/2 | 0.130 | 0.644 | 4.95× | 0.408 | 3.14× | ok |
| bg/fannkuchredux/3 | 0.064 | 0.199 | 3.11× | 0.190 | 2.97× | ok |
| bg/fasta/1 | 0.089 | 0.238 | 2.67× | 0.323 | 3.63× | ok |
| bg/fasta/2 | 0.092 | 0.258 | 2.80× | 0.303 | 3.29× | ok |
| bg/fasta/3 | 0.147 | 0.370 | 2.52× | 0.554 | 3.77× | ok |
| bg/fasta/4 | 0.141 | 0.293 | 2.08× | 0.416 | 2.95× | ok |
| bg/fasta/6 | 0.288 | 0.724 | 2.51× | 0.917 | 3.18× | ok |
| bg/mandelbrot/0 | 0.276 | 0.976 | 3.54× | 1.082 | 3.92× | ok |
| bg/mandelbrot/2 | 0.147 | 0.433 | 2.95× | 0.509 | 3.46× | ok |
| bg/mandelbrot/3 | 0.152 | 0.370 | 2.43× | 0.579 | 3.81× | ok |
| bg/mandelbrot/5 | 0.077 | 0.243 | 3.16× | 0.255 | 3.31× | ok |
| bg/mandelbrot/7 | 0.080 | 0.301 | 3.76× | 0.298 | 3.73× | ok |
| bg/mandelbrot/9 | 0.082 | 0.265 | 3.23× | 0.285 | 3.48× | ok |
| bg/nbody/1 | 0.056 | 0.231 | 4.12× | 0.277 | 4.95× | ok |
| bg/nbody/2 | 0.050 | 0.187 | 3.74× | 0.201 | 4.02× | ok |
| bg/nbody/3 | 0.049 | 0.182 | 3.71× | 0.187 | 3.82× | ok |
| bg/nbody/6 | 0.053 | 0.235 | 4.43× | 0.306 | 5.77× | ok |
| bg/pidigits/4 | 0.206 | 0.529 | 2.57× | 0.851 | 4.13× | ok |
| bg/pidigits/5 | 0.118 | 0.336 | 2.85× | 0.450 | 3.81× | ok |
| bg/revcomp/1 | 0.139 | 0.442 | 3.18× | 0.631 | 4.54× | ok |
| bg/revcomp/5 | 0.142 | 0.351 | 2.47× | 0.471 | 3.32× | ok |
| bg/spectralnorm/1 | 0.209 | 0.599 | 2.87× | 0.690 | 3.30× | ok |
| box2d | 3.059 | 11.964 | 3.91× | 11.186 | 3.66× | ok |
| fmt | 1.341 | 8.562 | 6.38× | 5.821 | 4.34× | ok |
| hexxagon | 0.525 | 1.721 | 3.28× | 1.813 | 3.45× | ok |
| lambda | 0.183 | 1.755 | 9.59× | 0.931 | 5.09× | ok |
| minisat | 0.226 | 1.531 | 6.77× | 0.982 | 4.35× | ok |
| nlohmann-json | 1.261 | 5.388 | 4.27× | 4.877 | 3.87× | ok |
| pugixml | 1.077 | 6.969 | 6.47× | 6.195 | 5.75× | ok |
| pugixml-tests | 8.755 | 53.967 | 6.16× | 43.217 | 4.94× | ok |
| rapidjson | 0.322 | 1.804 | 5.60× | 1.296 | 4.02× | ok |
| re2 | 5.114 | 27.755 | 5.43× | 16.966 | 3.32× | ok |
| re2-test-re2 | 9.903 | 42.880 | 4.33× | 41.881 | 4.23× | ok |
| re2-test-search | 9.272 | 39.956 | 4.31× | 37.771 | 4.07× | ok |
| tramp3d-v4 | 3.091 | 29.733 | 9.62× | 21.253 | 6.88× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.096 | 0.229 | 2.39× | 0.402 | 4.19× | ok |
| Adobe-C++/loop_unroll | 0.080 | 0.167 | 2.09× | 0.218 | 2.72× | ok |
| Adobe-C++/simple_types_constant_folding | 0.060 | 0.175 | 2.92× | 0.234 | 3.90× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.059 | 0.166 | 2.81× | 0.195 | 3.31× | ok |
| Adobe-C++/stepanov_abstraction | 0.066 | 0.120 | 1.82× | 0.232 | 3.52× | ok |
| Adobe-C++/stepanov_vector | 0.107 | 0.199 | 1.86× | 0.407 | 3.80× | ok |
| Bullet | 8.280 | 18.259 | 2.21× | 23.569 | 2.85× | ok |
| CLAMR | 3.087 | 8.458 | 2.74× | 11.332 | 3.67× | ok |
| CoyoteBench/almabench | 0.057 | 0.090 | 1.58× | 0.145 | 2.54× | ok |
| CoyoteBench/fftbench | 0.153 | 0.340 | 2.22× | 0.520 | 3.40× | ok |
| CoyoteBench/huffbench | 0.044 | 0.089 | 2.02× | 0.135 | 3.07× | ok |
| CoyoteBench/lpbench | 0.043 | 0.092 | 2.14× | 0.202 | 4.70× | ok |
| DOE/HACCKernels | 0.161 | 0.483 | 3.00× | 0.539 | 3.35× | ok |
| DOE/HPCCG | 0.951 | 2.180 | 2.29× | 3.282 | 3.45× | ok |
| DOE/PENNANT | 2.265 | 4.518 | 1.99× | 6.975 | 3.08× | ok |
| DOE/miniFE | 1.015 | 2.370 | 2.33× | 4.195 | 4.13× | ok |
| Misc-C++-EH/spirit | 0.508 | 1.326 | 2.61× | 2.529 | 4.98× | ok |
| Misc-C++-Large/ray | 0.177 | 0.378 | 2.14× | 0.591 | 3.34× | ok |
| Misc-C++-Large/sphereflake | 0.175 | 0.346 | 1.98× | 0.508 | 2.90× | ok |
| Misc-C++/bigfib | 0.166 | 0.443 | 2.67× | 0.782 | 4.71× | ok |
| Misc-C++/oopack_v1p8 | 0.059 | 0.111 | 1.88× | 0.175 | 2.97× | ok |
| Misc-C++/stepanov_container | 0.251 | 0.585 | 2.33× | 0.948 | 3.78× | ok |
| Misc-C++/stepanov_v1p2 | 0.046 | 0.108 | 2.35× | 0.211 | 4.59× | ok |
| PAQ8p | 0.069 | 0.183 | 2.65× | 0.286 | 4.14× | ok |
| Prolangs-C++/life | 0.004 | 0.016 | — | 0.029 | — | ok |
| Prolangs-C++/ocean | 0.015 | 0.038 | 2.53× | 0.054 | 3.60× | ok |
| Prolangs-C++/primes | 0.008 | 0.028 | — | 0.039 | — | ok |
| Shootout-C++-EH/except | 0.127 | 0.279 | 2.20× | 0.442 | 3.48× | ok |
| Shootout-C++/ackermann | 0.111 | 0.247 | 2.23× | 0.369 | 3.32× | ok |
| Shootout-C++/ary3 | 0.140 | 0.308 | 2.20× | 0.550 | 3.93× | ok |
| Shootout-C++/fibo | 0.128 | 0.253 | 1.98× | 0.387 | 3.02× | ok |
| Shootout-C++/hash | 0.158 | 0.456 | 2.89× | 0.500 | 3.16× | ok |
| Shootout-C++/hash2 | 0.183 | 0.409 | 2.23× | 0.515 | 2.81× | ok |
| Shootout-C++/heapsort | 0.148 | 0.290 | 1.96× | 0.428 | 2.89× | ok |
| Shootout-C++/lists | 0.116 | 0.265 | 2.28× | 0.460 | 3.97× | ok |
| Shootout-C++/lists1 | 0.136 | 0.299 | 2.20× | 0.458 | 3.37× | ok |
| Shootout-C++/matrix | 0.106 | 0.247 | 2.33× | 0.374 | 3.53× | ok |
| Shootout-C++/methcall | 0.110 | 0.240 | 2.18× | 0.380 | 3.45× | ok |
| Shootout-C++/moments | 0.145 | 0.335 | 2.31× | 0.465 | 3.21× | ok |
| Shootout-C++/random | 0.126 | 0.287 | 2.28× | 0.421 | 3.34× | ok |
| Shootout-C++/sieve | 0.147 | 0.304 | 2.07× | 0.450 | 3.06× | ok |
| SmallPT | 0.042 | 0.108 | 2.57× | 0.141 | 3.36× | ok |
| Stanford/Bubblesort | 0.014 | 0.038 | 2.71× | 0.046 | 3.29× | ok |
| Stanford/FloatMM | 0.015 | 0.038 | 2.53× | 0.050 | 3.33× | ok |
| Stanford/Puzzle | 0.015 | 0.041 | 2.73× | 0.049 | 3.27× | ok |
| Stanford/Treesort | 0.014 | 0.038 | 2.71× | 0.047 | 3.36× | ok |
| bg/binarytrees/2 | 0.110 | 0.240 | 2.18× | 0.362 | 3.29× | ok |
| bg/fannkuchredux/3 | 0.058 | 0.101 | 1.74× | 0.161 | 2.78× | ok |
| bg/fasta/1 | 0.076 | 0.154 | 2.03× | 0.259 | 3.41× | ok |
| bg/fasta/2 | 0.080 | 0.166 | 2.08× | 0.238 | 2.97× | ok |
| bg/fasta/3 | 0.132 | 0.280 | 2.12× | 0.412 | 3.12× | ok |
| bg/fasta/4 | 0.122 | 0.237 | 1.94× | 0.331 | 2.71× | ok |
| bg/fasta/6 | 0.269 | 0.470 | 1.75× | 0.892 | 3.32× | ok |
| bg/mandelbrot/0 | 0.208 | 0.481 | 2.31× | 0.726 | 3.49× | ok |
| bg/mandelbrot/2 | 0.133 | 0.405 | 3.05× | 0.451 | 3.39× | ok |
| bg/mandelbrot/3 | 0.145 | 0.310 | 2.14× | 0.475 | 3.28× | ok |
| bg/mandelbrot/5 | 0.065 | 0.139 | 2.14× | 0.199 | 3.06× | ok |
| bg/mandelbrot/7 | 0.071 | 0.139 | 1.96× | 0.212 | 2.99× | ok |
| bg/mandelbrot/9 | 0.069 | 0.131 | 1.90× | 0.208 | 3.01× | ok |
| bg/nbody/1 | 0.044 | 0.093 | 2.11× | 0.137 | 3.11× | ok |
| bg/nbody/2 | 0.043 | 0.088 | 2.05× | 0.136 | 3.16× | ok |
| bg/nbody/3 | 0.055 | 0.089 | 1.62× | 0.145 | 2.64× | ok |
| bg/nbody/6 | 0.041 | 0.094 | 2.29× | 0.141 | 3.44× | ok |
| bg/pidigits/4 | 0.226 | 0.428 | 1.89× | 0.646 | 2.86× | ok |
| bg/pidigits/5 | 0.113 | 0.279 | 2.47× | 0.430 | 3.81× | ok |
| bg/revcomp/1 | 0.125 | 0.281 | 2.25× | 0.549 | 4.39× | ok |
| bg/revcomp/5 | 0.139 | 0.275 | 1.98× | 0.386 | 2.78× | ok |
| bg/spectralnorm/1 | 0.192 | 0.403 | 2.10× | 0.697 | 3.63× | ok |
| box2d | 2.267 | 4.822 | 2.13× | 8.928 | 3.94× | ok |
| fmt | 0.715 | 1.663 | 2.33× | 3.339 | 4.67× | ok |
| hexxagon | 0.434 | 0.872 | 2.01× | 1.538 | 3.54× | ok |
| lambda | 0.080 | 0.206 | 2.57× | 0.293 | 3.66× | ok |
| minisat | 0.093 | 0.212 | 2.28× | 0.313 | 3.37× | ok |
| nlohmann-json | 0.555 | 1.251 | 2.25× | 2.599 | 4.68× | ok |
| pugixml | 0.373 | 0.720 | 1.93× | 1.250 | 3.35× | ok |
| pugixml-tests | 5.356 | 12.402 | 2.32× | 18.906 | 3.53× | ok |
| rapidjson | 0.169 | 0.395 | 2.34× | 0.524 | 3.10× | ok |
| re2 | 4.965 | 10.933 | 2.20× | 10.634 | 2.14× | ok |
| re2-test-re2 | 7.801 | 16.793 | 2.15× | 26.652 | 3.42× | ok |
| re2-test-search | 6.178 | 16.428 | 2.66× | 27.506 | 4.45× | ok |
| tramp3d-v4 | 0.646 | 3.862 | 5.98× | 2.853 | 4.42× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
