# Public benchmarks: Intel (GitHub)

Measured compiler: [`7acb7850c`](https://github.com/urustc/urustc/commit/7acb7850c23494116f6b41d0134ea4567229e447) · [CI run](https://github.com/urustc/urustc/actions/runs/52422796166) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: Intel(R) Xeon(R) 6975P-C.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.31× | 74 | 3.00× | 74 |
| Compile CPU, `-O0` | 3.31× | 75 | 3.27× | 75 |
| Compile CPU, `-O3` | 4.31× | 79 | 3.85× | 79 |
| Compile peak RSS, `-O0` | 1.41× | 81 | 2.15× | 81 |
| Compile peak RSS, `-O3` | 1.66× | 81 | 2.24× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 0.99× | 81 | 0.95× | 81 |
| Run CPU, `-O0` | 1.12× | 81 | 1.08× | 81 |
| Run CPU, `-O3` | 1.03× | 81 | 1.03× | 80 |
| Run instructions, `-O3` | 1.04× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.973 to 1.048; raw observations and block ratios are retained in the artifact.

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
| Adobe-C++/functionobjects | 0.063 | 0.250 | 3.97× | 0.214 | 3.40× | ok |
| Adobe-C++/loop_unroll | 0.050 | 0.556 | 11.12× | 0.173 | 3.46× | ok |
| Adobe-C++/simple_types_constant_folding | 0.050 | 0.643 | 12.86× | 0.207 | 4.14× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.046 | 0.477 | 10.37× | 0.228 | 4.96× | ok |
| Adobe-C++/stepanov_abstraction | 0.037 | 0.190 | 5.14× | 0.109 | 2.95× | ok |
| Adobe-C++/stepanov_vector | 0.064 | 0.276 | 4.31× | 0.195 | 3.05× | ok |
| Bullet | 4.806 | 17.170 | 3.57× | 16.867 | 3.51× | ok |
| CLAMR | 2.561 | 9.709 | 3.79× | 9.000 | 3.51× | ok |
| CoyoteBench/almabench | 0.025 | 0.066 | 2.64× | 0.075 | 3.00× | ok |
| CoyoteBench/fftbench | 0.108 | 0.247 | 2.29× | 0.313 | 2.90× | ok |
| CoyoteBench/huffbench | 0.029 | 0.060 | 2.07× | 0.073 | 2.52× | ok |
| CoyoteBench/lpbench | 0.028 | 0.075 | 2.68× | 0.088 | 3.14× | ok |
| DOE/HACCKernels | 0.101 | 0.290 | 2.87× | 0.315 | 3.12× | ok |
| DOE/HPCCG | 0.642 | 1.538 | 2.40× | 2.039 | 3.18× | ok |
| DOE/PENNANT | 1.301 | 3.865 | 2.97× | 3.911 | 3.01× | ok |
| DOE/miniFE | 0.559 | 1.832 | 3.28× | 1.817 | 3.25× | ok |
| Misc-C++-EH/spirit | 0.357 | 2.771 | 7.76× | 1.885 | 5.28× | ok |
| Misc-C++-Large/ray | 0.095 | 0.264 | 2.78× | 0.302 | 3.18× | ok |
| Misc-C++-Large/sphereflake | 0.088 | 0.223 | 2.53× | 0.290 | 3.30× | ok |
| Misc-C++/bigfib | 0.108 | 0.376 | 3.48× | 0.331 | 3.06× | ok |
| Misc-C++/oopack_v1p8 | 0.028 | 0.083 | 2.96× | 0.084 | 3.00× | ok |
| Misc-C++/stepanov_container | 0.153 | 0.550 | 3.59× | 0.437 | 2.86× | ok |
| Misc-C++/stepanov_v1p2 | 0.027 | 0.105 | 3.89× | 0.101 | 3.74× | ok |
| PAQ8p | 0.060 | 0.414 | 6.90× | 0.202 | 3.37× | ok |
| Prolangs-C++/life | 0.003 | 0.028 | — | 0.023 | — | ok |
| Prolangs-C++/ocean | 0.010 | 0.062 | 6.20× | 0.046 | 4.60× | ok |
| Prolangs-C++/primes | 0.005 | 0.022 | — | 0.025 | — | ok |
| Shootout-C++-EH/except | 0.061 | 0.144 | 2.36× | 0.194 | 3.18× | ok |
| Shootout-C++/ackermann | 0.070 | 0.158 | 2.26× | 0.237 | 3.39× | ok |
| Shootout-C++/ary3 | 0.073 | 0.181 | 2.48× | 0.216 | 2.96× | ok |
| Shootout-C++/fibo | 0.072 | 0.161 | 2.24× | 0.224 | 3.11× | ok |
| Shootout-C++/hash | 0.104 | 0.294 | 2.83× | 0.357 | 3.43× | ok |
| Shootout-C++/hash2 | 0.092 | 0.267 | 2.90× | 0.277 | 3.01× | ok |
| Shootout-C++/heapsort | 0.078 | 0.190 | 2.44× | 0.278 | 3.56× | ok |
| Shootout-C++/lists | 0.070 | 0.189 | 2.70× | 0.215 | 3.07× | ok |
| Shootout-C++/lists1 | 0.081 | 0.206 | 2.54× | 0.310 | 3.83× | ok |
| Shootout-C++/matrix | 0.061 | 0.144 | 2.36× | 0.218 | 3.57× | ok |
| Shootout-C++/methcall | 0.064 | 0.142 | 2.22× | 0.188 | 2.94× | ok |
| Shootout-C++/moments | 0.086 | 0.234 | 2.72× | 0.241 | 2.80× | ok |
| Shootout-C++/random | 0.076 | 0.165 | 2.17× | 0.226 | 2.97× | ok |
| Shootout-C++/sieve | 0.082 | 0.219 | 2.67× | 0.258 | 3.15× | ok |
| SmallPT | 0.026 | 0.085 | 3.27× | 0.079 | 3.04× | ok |
| Stanford/Bubblesort | 0.008 | 0.025 | — | 0.027 | — | ok |
| Stanford/FloatMM | 0.008 | 0.025 | — | 0.029 | — | ok |
| Stanford/Puzzle | 0.009 | 0.033 | — | 0.030 | — | ok |
| Stanford/Treesort | 0.008 | 0.026 | — | 0.028 | — | ok |
| bg/binarytrees/2 | 0.062 | 0.144 | 2.32× | 0.192 | 3.10× | ok |
| bg/fannkuchredux/3 | 0.030 | 0.068 | 2.27× | 0.081 | 2.70× | ok |
| bg/fasta/1 | 0.046 | 0.117 | 2.54× | 0.129 | 2.80× | ok |
| bg/fasta/2 | 0.049 | 0.117 | 2.39× | 0.124 | 2.53× | ok |
| bg/fasta/3 | 0.073 | 0.196 | 2.68× | 0.228 | 3.12× | ok |
| bg/fasta/4 | 0.066 | 0.143 | 2.17× | 0.212 | 3.21× | ok |
| bg/fasta/6 | 0.119 | 0.406 | 3.41× | 0.421 | 3.54× | ok |
| bg/mandelbrot/0 | 0.133 | 0.425 | 3.20× | 0.422 | 3.17× | ok |
| bg/mandelbrot/2 | 0.071 | 0.200 | 2.82× | 0.253 | 3.56× | ok |
| bg/mandelbrot/3 | 0.093 | 0.192 | 2.06× | 0.258 | 2.77× | ok |
| bg/mandelbrot/5 | 0.039 | 0.098 | 2.51× | 0.116 | 2.97× | ok |
| bg/mandelbrot/7 | 0.044 | 0.118 | 2.68× | 0.125 | 2.84× | ok |
| bg/mandelbrot/9 | 0.040 | 0.121 | 3.02× | 0.118 | 2.95× | ok |
| bg/nbody/1 | 0.027 | 0.096 | 3.56× | 0.080 | 2.96× | ok |
| bg/nbody/2 | 0.024 | 0.066 | 2.75× | 0.075 | 3.12× | ok |
| bg/nbody/3 | 0.022 | 0.064 | 2.91× | 0.071 | 3.23× | ok |
| bg/nbody/6 | 0.026 | 0.089 | 3.42× | 0.087 | 3.35× | ok |
| bg/pidigits/4 | 0.108 | 0.296 | 2.74× | 0.373 | 3.45× | ok |
| bg/pidigits/5 | 0.075 | 0.173 | 2.31× | 0.205 | 2.73× | ok |
| bg/revcomp/1 | 0.088 | 0.205 | 2.33× | 0.233 | 2.65× | ok |
| bg/revcomp/5 | 0.075 | 0.183 | 2.44× | 0.258 | 3.44× | ok |
| bg/spectralnorm/1 | 0.096 | 0.243 | 2.53× | 0.355 | 3.70× | ok |
| box2d | 1.328 | 4.143 | 3.12× | 3.183 | 2.40× | ok |
| fmt | 0.440 | 2.241 | 5.09× | 1.971 | 4.48× | ok |
| hexxagon | 0.243 | 0.648 | 2.67× | 0.783 | 3.22× | ok |
| lambda | 0.049 | 0.295 | 6.02× | 0.214 | 4.37× | ok |
| minisat | 0.057 | 0.286 | 5.02× | 0.193 | 3.39× | ok |
| nlohmann-json | 0.395 | 1.889 | 4.78× | 1.740 | 4.41× | ok |
| pugixml | 0.258 | 1.234 | 4.78× | 0.959 | 3.72× | ok |
| pugixml-tests | 3.125 | 14.561 | 4.66× | 12.976 | 4.15× | ok |
| rapidjson | 0.108 | 0.446 | 4.13× | 0.346 | 3.20× | ok |
| re2 | 2.172 | 10.817 | 4.98× | 6.658 | 3.07× | ok |
| re2-test-re2 | 4.446 | 15.095 | 3.40× | 15.782 | 3.55× | ok |
| re2-test-search | 4.494 | 13.586 | 3.02× | 14.000 | 3.12× | ok |
| tramp3d-v4 | 0.701 | 7.616 | 10.86× | 2.616 | 3.73× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.113 | 0.806 | 7.13× | 0.485 | 4.29× | ok |
| Adobe-C++/loop_unroll | 0.496 | 5.231 | 10.55× | 4.109 | 8.28× | ok |
| Adobe-C++/simple_types_constant_folding | 0.251 | 2.890 | 11.51× | 2.223 | 8.86× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.266 | 2.153 | 8.09× | 1.791 | 6.73× | ok |
| Adobe-C++/stepanov_abstraction | 0.107 | 1.110 | 10.37× | 0.451 | 4.21× | ok |
| Adobe-C++/stepanov_vector | 0.125 | 1.192 | 9.54× | 0.513 | 4.10× | ok |
| Bullet | 6.127 | 39.263 | 6.41× | 26.690 | 4.36× | ok |
| CLAMR | 4.524 | 22.855 | 5.05× | 18.755 | 4.15× | ok |
| CoyoteBench/almabench | 0.031 | 0.150 | 4.84× | 0.111 | 3.58× | ok |
| CoyoteBench/fftbench | 0.130 | 0.405 | 3.12× | 0.492 | 3.78× | ok |
| CoyoteBench/huffbench | 0.038 | 0.198 | 5.21× | 0.138 | 3.63× | ok |
| CoyoteBench/lpbench | 0.039 | 0.191 | 4.90× | 0.205 | 5.26× | ok |
| DOE/HACCKernels | 0.112 | 0.403 | 3.60× | 0.381 | 3.40× | ok |
| DOE/HPCCG | 0.629 | 2.443 | 3.88× | 2.595 | 4.13× | ok |
| DOE/PENNANT | 1.691 | 5.763 | 3.41× | 6.075 | 3.59× | ok |
| DOE/miniFE | 0.795 | 3.833 | 4.82× | 3.555 | 4.47× | ok |
| Misc-C++-EH/spirit | 0.673 | 3.760 | 5.59× | 3.475 | 5.16× | ok |
| Misc-C++-Large/ray | 0.105 | 0.443 | 4.22× | 0.359 | 3.42× | ok |
| Misc-C++-Large/sphereflake | 0.099 | 0.754 | 7.62× | 0.337 | 3.40× | ok |
| Misc-C++/bigfib | 0.134 | 0.552 | 4.12× | 0.449 | 3.35× | ok |
| Misc-C++/oopack_v1p8 | 0.037 | 0.191 | 5.16× | 0.155 | 4.19× | ok |
| Misc-C++/stepanov_container | 0.186 | 0.900 | 4.84× | 0.782 | 4.20× | ok |
| Misc-C++/stepanov_v1p2 | 0.040 | 0.195 | 4.88× | 0.175 | 4.38× | ok |
| PAQ8p | 0.308 | 3.503 | 11.37× | 1.489 | 4.83× | ok |
| Prolangs-C++/life | 0.009 | 0.094 | — | 0.061 | — | ok |
| Prolangs-C++/ocean | 0.022 | 0.204 | 9.27× | 0.118 | 5.36× | ok |
| Prolangs-C++/primes | 0.007 | 0.036 | — | 0.036 | — | ok |
| Shootout-C++-EH/except | 0.065 | 0.172 | 2.65× | 0.206 | 3.17× | ok |
| Shootout-C++/ackermann | 0.074 | 0.201 | 2.72× | 0.236 | 3.19× | ok |
| Shootout-C++/ary3 | 0.071 | 0.219 | 3.08× | 0.247 | 3.48× | ok |
| Shootout-C++/fibo | 0.076 | 0.201 | 2.64× | 0.233 | 3.07× | ok |
| Shootout-C++/hash | 0.122 | 0.400 | 3.28× | 0.441 | 3.61× | ok |
| Shootout-C++/hash2 | 0.112 | 0.385 | 3.44× | 0.406 | 3.62× | ok |
| Shootout-C++/heapsort | 0.095 | 0.214 | 2.25× | 0.240 | 2.53× | ok |
| Shootout-C++/lists | 0.075 | 0.215 | 2.87× | 0.247 | 3.29× | ok |
| Shootout-C++/lists1 | 0.090 | 0.249 | 2.77× | 0.287 | 3.19× | ok |
| Shootout-C++/matrix | 0.068 | 0.193 | 2.84× | 0.271 | 3.99× | ok |
| Shootout-C++/methcall | 0.074 | 0.181 | 2.45× | 0.207 | 2.80× | ok |
| Shootout-C++/moments | 0.098 | 0.304 | 3.10× | 0.303 | 3.09× | ok |
| Shootout-C++/random | 0.081 | 0.193 | 2.38× | 0.238 | 2.94× | ok |
| Shootout-C++/sieve | 0.088 | 0.238 | 2.70× | 0.279 | 3.17× | ok |
| SmallPT | 0.035 | 0.289 | 8.26× | 0.163 | 4.66× | ok |
| Stanford/Bubblesort | 0.011 | 0.050 | 4.55× | 0.045 | 4.09× | ok |
| Stanford/FloatMM | 0.012 | 0.058 | 4.83× | 0.065 | 5.42× | ok |
| Stanford/Puzzle | 0.021 | 0.115 | 5.48× | 0.108 | 5.14× | ok |
| Stanford/Treesort | 0.013 | 0.078 | 6.00× | 0.049 | 3.77× | ok |
| bg/binarytrees/2 | 0.067 | 0.392 | 5.85× | 0.211 | 3.15× | ok |
| bg/fannkuchredux/3 | 0.036 | 0.111 | 3.08× | 0.109 | 3.03× | ok |
| bg/fasta/1 | 0.055 | 0.153 | 2.78× | 0.166 | 3.02× | ok |
| bg/fasta/2 | 0.055 | 0.178 | 3.24× | 0.161 | 2.93× | ok |
| bg/fasta/3 | 0.080 | 0.219 | 2.74× | 0.315 | 3.94× | ok |
| bg/fasta/4 | 0.071 | 0.176 | 2.48× | 0.255 | 3.59× | ok |
| bg/fasta/6 | 0.142 | 0.421 | 2.96× | 0.516 | 3.63× | ok |
| bg/mandelbrot/0 | 0.171 | 0.604 | 3.53× | 0.649 | 3.80× | ok |
| bg/mandelbrot/2 | 0.079 | 0.258 | 3.27× | 0.285 | 3.61× | ok |
| bg/mandelbrot/3 | 0.094 | 0.226 | 2.40× | 0.281 | 2.99× | ok |
| bg/mandelbrot/5 | 0.052 | 0.137 | 2.63× | 0.143 | 2.75× | ok |
| bg/mandelbrot/7 | 0.052 | 0.189 | 3.63× | 0.169 | 3.25× | ok |
| bg/mandelbrot/9 | 0.052 | 0.166 | 3.19× | 0.152 | 2.92× | ok |
| bg/nbody/1 | 0.035 | 0.156 | 4.46× | 0.151 | 4.31× | ok |
| bg/nbody/2 | 0.032 | 0.119 | 3.72× | 0.120 | 3.75× | ok |
| bg/nbody/3 | 0.028 | 0.115 | 4.11× | 0.104 | 3.71× | ok |
| bg/nbody/6 | 0.036 | 0.152 | 4.22× | 0.165 | 4.58× | ok |
| bg/pidigits/4 | 0.115 | 0.329 | 2.86× | 0.430 | 3.74× | ok |
| bg/pidigits/5 | 0.082 | 0.188 | 2.29× | 0.233 | 2.84× | ok |
| bg/revcomp/1 | 0.081 | 0.234 | 2.89× | 0.270 | 3.33× | ok |
| bg/revcomp/5 | 0.079 | 0.235 | 2.97× | 0.298 | 3.77× | ok |
| bg/spectralnorm/1 | 0.105 | 0.326 | 3.10× | 0.401 | 3.82× | ok |
| box2d | 1.725 | 7.375 | 4.28× | 5.617 | 3.26× | ok |
| fmt | 0.859 | 5.170 | 6.02× | 3.616 | 4.21× | ok |
| hexxagon | 0.272 | 1.048 | 3.85× | 1.058 | 3.89× | ok |
| lambda | 0.117 | 1.117 | 9.55× | 0.545 | 4.66× | ok |
| minisat | 0.150 | 0.984 | 6.56× | 0.606 | 4.04× | ok |
| nlohmann-json | 0.727 | 3.403 | 4.68× | 2.925 | 4.02× | ok |
| pugixml | 0.656 | 5.140 | 7.84× | 3.686 | 5.62× | ok |
| pugixml-tests | 4.892 | 33.702 | 6.89× | 24.583 | 5.03× | ok |
| rapidjson | 0.205 | 1.127 | 5.50× | 0.689 | 3.36× | ok |
| re2 | 2.922 | 17.758 | 6.08× | 9.824 | 3.36× | ok |
| re2-test-re2 | 5.652 | 25.887 | 4.58× | 21.337 | 3.78× | ok |
| re2-test-search | 5.840 | 23.371 | 4.00× | 20.458 | 3.50× | ok |
| tramp3d-v4 | 3.201 | 18.326 | 5.73× | 13.843 | 4.32× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.058 | 0.134 | 2.31× | 0.183 | 3.16× | ok |
| Adobe-C++/loop_unroll | 0.033 | 0.093 | 2.82× | 0.100 | 3.03× | ok |
| Adobe-C++/simple_types_constant_folding | 0.034 | 0.102 | 3.00× | 0.106 | 3.12× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.033 | 0.091 | 2.76× | 0.116 | 3.52× | ok |
| Adobe-C++/stepanov_abstraction | 0.030 | 0.067 | 2.23× | 0.083 | 2.77× | ok |
| Adobe-C++/stepanov_vector | 0.054 | 0.122 | 2.26× | 0.158 | 2.93× | ok |
| Bullet | 4.371 | 10.503 | 2.40× | 13.880 | 3.18× | ok |
| CLAMR | 2.232 | 4.806 | 2.15× | 7.188 | 3.22× | ok |
| CoyoteBench/almabench | 0.025 | 0.053 | 2.12× | 0.070 | 2.80× | ok |
| CoyoteBench/fftbench | 0.106 | 0.218 | 2.06× | 0.293 | 2.76× | ok |
| CoyoteBench/huffbench | 0.029 | 0.052 | 1.79× | 0.071 | 2.45× | ok |
| CoyoteBench/lpbench | 0.028 | 0.061 | 2.18× | 0.084 | 3.00× | ok |
| DOE/HACCKernels | 0.099 | 0.259 | 2.62× | 0.293 | 2.96× | ok |
| DOE/HPCCG | 0.663 | 1.325 | 2.00× | 1.730 | 2.61× | ok |
| DOE/PENNANT | 1.313 | 2.791 | 2.13× | 3.442 | 2.62× | ok |
| DOE/miniFE | 0.494 | 1.172 | 2.37× | 1.551 | 3.14× | ok |
| Misc-C++-EH/spirit | 0.282 | 0.959 | 3.40× | 1.253 | 4.44× | ok |
| Misc-C++-Large/ray | 0.091 | 0.222 | 2.44× | 0.274 | 3.01× | ok |
| Misc-C++-Large/sphereflake | 0.086 | 0.195 | 2.27× | 0.270 | 3.14× | ok |
| Misc-C++/bigfib | 0.097 | 0.237 | 2.44× | 0.287 | 2.96× | ok |
| Misc-C++/oopack_v1p8 | 0.026 | 0.057 | 2.19× | 0.074 | 2.85× | ok |
| Misc-C++/stepanov_container | 0.127 | 0.287 | 2.26× | 0.371 | 2.92× | ok |
| Misc-C++/stepanov_v1p2 | 0.026 | 0.057 | 2.19× | 0.086 | 3.31× | ok |
| PAQ8p | 0.038 | 0.106 | 2.79× | 0.115 | 3.03× | ok |
| Prolangs-C++/life | 0.003 | 0.008 | — | 0.018 | — | ok |
| Prolangs-C++/ocean | 0.008 | 0.020 | — | 0.032 | — | ok |
| Prolangs-C++/primes | 0.005 | 0.014 | — | 0.024 | — | ok |
| Shootout-C++-EH/except | 0.062 | 0.144 | 2.32× | 0.184 | 2.97× | ok |
| Shootout-C++/ackermann | 0.069 | 0.163 | 2.36× | 0.231 | 3.35× | ok |
| Shootout-C++/ary3 | 0.069 | 0.164 | 2.38× | 0.200 | 2.90× | ok |
| Shootout-C++/fibo | 0.068 | 0.162 | 2.38× | 0.220 | 3.24× | ok |
| Shootout-C++/hash | 0.099 | 0.218 | 2.20× | 0.306 | 3.09× | ok |
| Shootout-C++/hash2 | 0.086 | 0.195 | 2.27× | 0.248 | 2.88× | ok |
| Shootout-C++/heapsort | 0.081 | 0.190 | 2.35× | 0.275 | 3.40× | ok |
| Shootout-C++/lists | 0.066 | 0.156 | 2.36× | 0.197 | 2.98× | ok |
| Shootout-C++/lists1 | 0.078 | 0.168 | 2.15× | 0.256 | 3.28× | ok |
| Shootout-C++/matrix | 0.061 | 0.141 | 2.31× | 0.176 | 2.89× | ok |
| Shootout-C++/methcall | 0.064 | 0.140 | 2.19× | 0.183 | 2.86× | ok |
| Shootout-C++/moments | 0.082 | 0.182 | 2.22× | 0.215 | 2.62× | ok |
| Shootout-C++/random | 0.077 | 0.166 | 2.16× | 0.216 | 2.81× | ok |
| Shootout-C++/sieve | 0.078 | 0.172 | 2.21× | 0.235 | 3.01× | ok |
| SmallPT | 0.025 | 0.056 | 2.24× | 0.075 | 3.00× | ok |
| Stanford/Bubblesort | 0.008 | 0.021 | — | 0.027 | — | ok |
| Stanford/FloatMM | 0.008 | 0.021 | — | 0.028 | — | ok |
| Stanford/Puzzle | 0.009 | 0.022 | — | 0.028 | — | ok |
| Stanford/Treesort | 0.008 | 0.021 | — | 0.028 | — | ok |
| bg/binarytrees/2 | 0.062 | 0.141 | 2.27× | 0.184 | 2.97× | ok |
| bg/fannkuchredux/3 | 0.029 | 0.058 | 2.00× | 0.076 | 2.62× | ok |
| bg/fasta/1 | 0.045 | 0.093 | 2.07× | 0.118 | 2.62× | ok |
| bg/fasta/2 | 0.047 | 0.091 | 1.94× | 0.114 | 2.43× | ok |
| bg/fasta/3 | 0.072 | 0.175 | 2.43× | 0.219 | 3.04× | ok |
| bg/fasta/4 | 0.066 | 0.136 | 2.06× | 0.199 | 3.02× | ok |
| bg/fasta/6 | 0.123 | 0.277 | 2.25× | 0.376 | 3.06× | ok |
| bg/mandelbrot/0 | 0.121 | 0.275 | 2.27× | 0.393 | 3.25× | ok |
| bg/mandelbrot/2 | 0.070 | 0.182 | 2.60× | 0.238 | 3.40× | ok |
| bg/mandelbrot/3 | 0.093 | 0.192 | 2.06× | 0.245 | 2.63× | ok |
| bg/mandelbrot/5 | 0.038 | 0.079 | 2.08× | 0.107 | 2.82× | ok |
| bg/mandelbrot/7 | 0.042 | 0.084 | 2.00× | 0.112 | 2.67× | ok |
| bg/mandelbrot/9 | 0.038 | 0.084 | 2.21× | 0.115 | 3.03× | ok |
| bg/nbody/1 | 0.026 | 0.060 | 2.31× | 0.069 | 2.65× | ok |
| bg/nbody/2 | 0.024 | 0.057 | 2.38× | 0.079 | 3.29× | ok |
| bg/nbody/3 | 0.023 | 0.048 | 2.09× | 0.069 | 3.00× | ok |
| bg/nbody/6 | 0.026 | 0.051 | 1.96× | 0.073 | 2.81× | ok |
| bg/pidigits/4 | 0.108 | 0.261 | 2.42× | 0.346 | 3.20× | ok |
| bg/pidigits/5 | 0.077 | 0.158 | 2.05× | 0.204 | 2.65× | ok |
| bg/revcomp/1 | 0.075 | 0.165 | 2.20× | 0.210 | 2.80× | ok |
| bg/revcomp/5 | 0.074 | 0.149 | 2.01× | 0.235 | 3.18× | ok |
| bg/spectralnorm/1 | 0.108 | 0.223 | 2.06× | 0.338 | 3.13× | ok |
| box2d | 1.301 | 2.734 | 2.10× | 2.671 | 2.05× | ok |
| fmt | 0.394 | 0.962 | 2.44× | 1.413 | 3.59× | ok |
| hexxagon | 0.240 | 0.580 | 2.42× | 0.765 | 3.19× | ok |
| lambda | 0.038 | 0.119 | 3.13× | 0.158 | 4.16× | ok |
| minisat | 0.048 | 0.123 | 2.56× | 0.144 | 3.00× | ok |
| nlohmann-json | 0.309 | 0.824 | 2.67× | 1.256 | 4.06× | ok |
| pugixml | 0.202 | 0.454 | 2.25× | 0.715 | 3.54× | ok |
| pugixml-tests | 2.604 | 7.031 | 2.70× | 8.998 | 3.46× | ok |
| rapidjson | 0.084 | 0.229 | 2.73× | 0.272 | 3.24× | ok |
| re2 | 2.749 | 6.506 | 2.37× | 5.604 | 2.04× | ok |
| re2-test-re2 | 3.983 | 9.431 | 2.37× | 12.668 | 3.18× | ok |
| re2-test-search | 4.023 | 8.554 | 2.13× | 13.282 | 3.30× | ok |
| tramp3d-v4 | 0.596 | 2.208 | 3.70× | 1.516 | 2.54× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
