# Public benchmarks: Intel (GitHub)

Measured compiler: [`ec5ef690e`](https://github.com/urustc/urustc/commit/ec5ef690eb3d5d344480293d04a810a3569a9af4) · [CI run](https://github.com/urustc/urustc/actions/runs/52742335248) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: Intel(R) Xeon(R) 6975P-C.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.28× | 75 | 2.90× | 75 |
| Compile CPU, `-O0` | 3.26× | 75 | 3.18× | 75 |
| Compile CPU, `-O3` | 4.30× | 80 | 3.83× | 80 |
| Compile peak RSS, `-O0` | 1.36× | 81 | 2.02× | 81 |
| Compile peak RSS, `-O3` | 1.63× | 81 | 2.12× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 1.00× | 81 | 0.95× | 81 |
| Run CPU, `-O0` | 1.13× | 81 | 1.09× | 81 |
| Run CPU, `-O3` | 1.04× | 81 | 1.03× | 80 |
| Run instructions, `-O3` | 1.05× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.795 to 1.025; raw observations and block ratios are retained in the artifact.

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
| Adobe-C++/functionobjects | 0.069 | 0.247 | 3.58× | 0.183 | 2.65× | ok |
| Adobe-C++/loop_unroll | 0.051 | 0.551 | 10.80× | 0.165 | 3.24× | ok |
| Adobe-C++/simple_types_constant_folding | 0.053 | 0.624 | 11.77× | 0.202 | 3.81× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.047 | 0.466 | 9.91× | 0.182 | 3.87× | ok |
| Adobe-C++/stepanov_abstraction | 0.036 | 0.166 | 4.61× | 0.109 | 3.03× | ok |
| Adobe-C++/stepanov_vector | 0.075 | 0.261 | 3.48× | 0.186 | 2.48× | ok |
| Bullet | 4.411 | 16.633 | 3.77× | 14.345 | 3.25× | ok |
| CLAMR | 2.438 | 8.120 | 3.33× | 7.464 | 3.06× | ok |
| CoyoteBench/almabench | 0.029 | 0.064 | 2.21× | 0.077 | 2.66× | ok |
| CoyoteBench/fftbench | 0.093 | 0.241 | 2.59× | 0.294 | 3.16× | ok |
| CoyoteBench/huffbench | 0.025 | 0.069 | 2.76× | 0.076 | 3.04× | ok |
| CoyoteBench/lpbench | 0.025 | 0.067 | 2.68× | 0.064 | 2.56× | ok |
| DOE/HACCKernels | 0.098 | 0.232 | 2.37× | 0.305 | 3.11× | ok |
| DOE/HPCCG | 0.618 | 1.710 | 2.77× | 1.826 | 2.95× | ok |
| DOE/PENNANT | 1.358 | 3.595 | 2.65× | 3.823 | 2.82× | ok |
| DOE/miniFE | 0.584 | 2.031 | 3.48× | 2.141 | 3.67× | ok |
| Misc-C++-EH/spirit | 0.358 | 2.346 | 6.55× | 1.596 | 4.46× | ok |
| Misc-C++-Large/ray | 0.096 | 0.264 | 2.75× | 0.328 | 3.42× | ok |
| Misc-C++-Large/sphereflake | 0.080 | 0.200 | 2.50× | 0.267 | 3.34× | ok |
| Misc-C++/bigfib | 0.108 | 0.371 | 3.44× | 0.389 | 3.60× | ok |
| Misc-C++/oopack_v1p8 | 0.030 | 0.082 | 2.73× | 0.091 | 3.03× | ok |
| Misc-C++/stepanov_container | 0.148 | 0.561 | 3.79× | 0.470 | 3.18× | ok |
| Misc-C++/stepanov_v1p2 | 0.028 | 0.111 | 3.96× | 0.085 | 3.04× | ok |
| PAQ8p | 0.061 | 0.432 | 7.08× | 0.230 | 3.77× | ok |
| Prolangs-C++/life | 0.004 | 0.030 | — | 0.026 | — | ok |
| Prolangs-C++/ocean | 0.010 | 0.061 | 6.10× | 0.047 | 4.70× | ok |
| Prolangs-C++/primes | 0.005 | 0.021 | — | 0.024 | — | ok |
| Shootout-C++-EH/except | 0.065 | 0.145 | 2.23× | 0.190 | 2.92× | ok |
| Shootout-C++/ackermann | 0.067 | 0.147 | 2.19× | 0.192 | 2.87× | ok |
| Shootout-C++/ary3 | 0.073 | 0.178 | 2.44× | 0.224 | 3.07× | ok |
| Shootout-C++/fibo | 0.061 | 0.138 | 2.26× | 0.318 | 5.21× | ok |
| Shootout-C++/hash | 0.093 | 0.266 | 2.86× | 0.284 | 3.05× | ok |
| Shootout-C++/hash2 | 0.107 | 0.292 | 2.73× | 0.281 | 2.63× | ok |
| Shootout-C++/heapsort | 0.090 | 0.194 | 2.16× | 0.271 | 3.01× | ok |
| Shootout-C++/lists | 0.070 | 0.186 | 2.66× | 0.207 | 2.96× | ok |
| Shootout-C++/lists1 | 0.077 | 0.207 | 2.69× | 0.247 | 3.21× | ok |
| Shootout-C++/matrix | 0.062 | 0.163 | 2.63× | 0.187 | 3.02× | ok |
| Shootout-C++/methcall | 0.064 | 0.140 | 2.19× | 0.187 | 2.92× | ok |
| Shootout-C++/moments | 0.085 | 0.233 | 2.74× | 0.240 | 2.82× | ok |
| Shootout-C++/random | 0.076 | 0.198 | 2.61× | 0.237 | 3.12× | ok |
| Shootout-C++/sieve | 0.085 | 0.211 | 2.48× | 0.266 | 3.13× | ok |
| SmallPT | 0.025 | 0.079 | 3.16× | 0.073 | 2.92× | ok |
| Stanford/Bubblesort | 0.008 | 0.025 | — | 0.028 | — | ok |
| Stanford/FloatMM | 0.008 | 0.024 | — | 0.029 | — | ok |
| Stanford/Puzzle | 0.009 | 0.032 | — | 0.031 | — | ok |
| Stanford/Treesort | 0.008 | 0.027 | — | 0.028 | — | ok |
| bg/binarytrees/2 | 0.061 | 0.142 | 2.33× | 0.196 | 3.21× | ok |
| bg/fannkuchredux/3 | 0.031 | 0.070 | 2.26× | 0.077 | 2.48× | ok |
| bg/fasta/1 | 0.045 | 0.115 | 2.56× | 0.121 | 2.69× | ok |
| bg/fasta/2 | 0.046 | 0.112 | 2.43× | 0.131 | 2.85× | ok |
| bg/fasta/3 | 0.072 | 0.177 | 2.46× | 0.219 | 3.04× | ok |
| bg/fasta/4 | 0.062 | 0.145 | 2.34× | 0.174 | 2.81× | ok |
| bg/fasta/6 | 0.144 | 0.428 | 2.97× | 0.413 | 2.87× | ok |
| bg/mandelbrot/0 | 0.127 | 0.456 | 3.59× | 0.397 | 3.13× | ok |
| bg/mandelbrot/2 | 0.075 | 0.210 | 2.80× | 0.238 | 3.17× | ok |
| bg/mandelbrot/3 | 0.079 | 0.204 | 2.58× | 0.247 | 3.13× | ok |
| bg/mandelbrot/5 | 0.042 | 0.097 | 2.31× | 0.111 | 2.64× | ok |
| bg/mandelbrot/7 | 0.040 | 0.121 | 3.02× | 0.124 | 3.10× | ok |
| bg/mandelbrot/9 | 0.044 | 0.108 | 2.45× | 0.113 | 2.57× | ok |
| bg/nbody/1 | 0.027 | 0.094 | 3.48× | 0.082 | 3.04× | ok |
| bg/nbody/2 | 0.022 | 0.062 | 2.82× | 0.071 | 3.23× | ok |
| bg/nbody/3 | 0.027 | 0.062 | 2.30× | 0.069 | 2.56× | ok |
| bg/nbody/6 | 0.026 | 0.092 | 3.54× | 0.084 | 3.23× | ok |
| bg/pidigits/4 | 0.101 | 0.274 | 2.71× | 0.353 | 3.50× | ok |
| bg/pidigits/5 | 0.066 | 0.166 | 2.52× | 0.200 | 3.03× | ok |
| bg/revcomp/1 | 0.077 | 0.208 | 2.70× | 0.229 | 2.97× | ok |
| bg/revcomp/5 | 0.073 | 0.178 | 2.44× | 0.221 | 3.03× | ok |
| bg/spectralnorm/1 | 0.093 | 0.240 | 2.58× | 0.346 | 3.72× | ok |
| box2d | 1.231 | 3.862 | 3.14× | 4.093 | 3.32× | ok |
| fmt | 0.479 | 2.320 | 4.84× | 1.931 | 4.03× | ok |
| hexxagon | 0.225 | 0.544 | 2.42× | 0.692 | 3.08× | ok |
| lambda | 0.048 | 0.287 | 5.98× | 0.206 | 4.29× | ok |
| minisat | 0.059 | 0.251 | 4.25× | 0.207 | 3.51× | ok |
| nlohmann-json | 0.366 | 1.819 | 4.97× | 1.654 | 4.52× | ok |
| pugixml | 0.241 | 1.299 | 5.39× | 0.928 | 3.85× | ok |
| pugixml-tests | 3.123 | 14.126 | 4.52× | 11.541 | 3.70× | ok |
| rapidjson | 0.108 | 0.427 | 3.95× | 0.362 | 3.35× | ok |
| re2 | 2.085 | 10.328 | 4.95× | 6.224 | 2.99× | ok |
| re2-test-re2 | 4.386 | 13.993 | 3.19× | 15.262 | 3.48× | ok |
| re2-test-search | 4.108 | 13.327 | 3.24× | 13.743 | 3.35× | ok |
| tramp3d-v4 | 0.781 | 6.241 | 7.99× | 2.468 | 3.16× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.119 | 0.793 | 6.66× | 0.461 | 3.87× | ok |
| Adobe-C++/loop_unroll | 0.515 | 5.315 | 10.32× | 3.959 | 7.69× | ok |
| Adobe-C++/simple_types_constant_folding | 0.264 | 3.090 | 11.70× | 2.217 | 8.40× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.249 | 2.129 | 8.55× | 1.778 | 7.14× | ok |
| Adobe-C++/stepanov_abstraction | 0.105 | 0.934 | 8.90× | 0.432 | 4.11× | ok |
| Adobe-C++/stepanov_vector | 0.123 | 1.387 | 11.28× | 0.627 | 5.10× | ok |
| Bullet | 5.723 | 36.636 | 6.40× | 26.170 | 4.57× | ok |
| CLAMR | 4.513 | 22.337 | 4.95× | 16.924 | 3.75× | ok |
| CoyoteBench/almabench | 0.031 | 0.144 | 4.65× | 0.126 | 4.06× | ok |
| CoyoteBench/fftbench | 0.125 | 0.392 | 3.14× | 0.400 | 3.20× | ok |
| CoyoteBench/huffbench | 0.039 | 0.196 | 5.03× | 0.137 | 3.51× | ok |
| CoyoteBench/lpbench | 0.035 | 0.167 | 4.77× | 0.164 | 4.69× | ok |
| DOE/HACCKernels | 0.111 | 0.358 | 3.23× | 0.367 | 3.31× | ok |
| DOE/HPCCG | 0.624 | 2.452 | 3.93× | 2.148 | 3.44× | ok |
| DOE/PENNANT | 1.589 | 5.735 | 3.61× | 6.211 | 3.91× | ok |
| DOE/miniFE | 0.842 | 4.079 | 4.84× | 3.434 | 4.08× | ok |
| Misc-C++-EH/spirit | 0.598 | 3.322 | 5.56× | 3.344 | 5.59× | ok |
| Misc-C++-Large/ray | 0.111 | 0.470 | 4.23× | 0.396 | 3.57× | ok |
| Misc-C++-Large/sphereflake | 0.106 | 0.701 | 6.61× | 0.375 | 3.54× | ok |
| Misc-C++/bigfib | 0.138 | 0.533 | 3.86× | 0.460 | 3.33× | ok |
| Misc-C++/oopack_v1p8 | 0.039 | 0.185 | 4.74× | 0.169 | 4.33× | ok |
| Misc-C++/stepanov_container | 0.204 | 0.868 | 4.25× | 0.840 | 4.12× | ok |
| Misc-C++/stepanov_v1p2 | 0.040 | 0.208 | 5.20× | 0.172 | 4.30× | ok |
| PAQ8p | 0.331 | 3.702 | 11.18× | 1.586 | 4.79× | ok |
| Prolangs-C++/life | 0.010 | 0.100 | 10.00× | 0.068 | 6.80× | ok |
| Prolangs-C++/ocean | 0.022 | 0.198 | 9.00× | 0.113 | 5.14× | ok |
| Prolangs-C++/primes | 0.008 | 0.036 | — | 0.033 | — | ok |
| Shootout-C++-EH/except | 0.065 | 0.190 | 2.92× | 0.203 | 3.12× | ok |
| Shootout-C++/ackermann | 0.073 | 0.190 | 2.60× | 0.203 | 2.78× | ok |
| Shootout-C++/ary3 | 0.090 | 0.216 | 2.40× | 0.266 | 2.96× | ok |
| Shootout-C++/fibo | 0.067 | 0.180 | 2.69× | 0.205 | 3.06× | ok |
| Shootout-C++/hash | 0.111 | 0.363 | 3.27× | 0.380 | 3.42× | ok |
| Shootout-C++/hash2 | 0.122 | 0.445 | 3.65× | 0.401 | 3.29× | ok |
| Shootout-C++/heapsort | 0.096 | 0.206 | 2.15× | 0.231 | 2.41× | ok |
| Shootout-C++/lists | 0.078 | 0.216 | 2.77× | 0.248 | 3.18× | ok |
| Shootout-C++/lists1 | 0.088 | 0.247 | 2.81× | 0.349 | 3.97× | ok |
| Shootout-C++/matrix | 0.070 | 0.195 | 2.79× | 0.324 | 4.63× | ok |
| Shootout-C++/methcall | 0.066 | 0.184 | 2.79× | 0.202 | 3.06× | ok |
| Shootout-C++/moments | 0.098 | 0.291 | 2.97× | 0.299 | 3.05× | ok |
| Shootout-C++/random | 0.088 | 0.192 | 2.18× | 0.248 | 2.82× | ok |
| Shootout-C++/sieve | 0.087 | 0.228 | 2.62× | 0.302 | 3.47× | ok |
| SmallPT | 0.036 | 0.273 | 7.58× | 0.160 | 4.44× | ok |
| Stanford/Bubblesort | 0.011 | 0.051 | 4.64× | 0.043 | 3.91× | ok |
| Stanford/FloatMM | 0.013 | 0.057 | 4.38× | 0.067 | 5.15× | ok |
| Stanford/Puzzle | 0.022 | 0.117 | 5.32× | 0.113 | 5.14× | ok |
| Stanford/Treesort | 0.015 | 0.081 | 5.40× | 0.046 | 3.07× | ok |
| bg/binarytrees/2 | 0.067 | 0.393 | 5.87× | 0.210 | 3.13× | ok |
| bg/fannkuchredux/3 | 0.037 | 0.119 | 3.22× | 0.114 | 3.08× | ok |
| bg/fasta/1 | 0.054 | 0.151 | 2.80× | 0.160 | 2.96× | ok |
| bg/fasta/2 | 0.052 | 0.149 | 2.87× | 0.194 | 3.73× | ok |
| bg/fasta/3 | 0.091 | 0.220 | 2.42× | 0.262 | 2.88× | ok |
| bg/fasta/4 | 0.067 | 0.182 | 2.72× | 0.205 | 3.06× | ok |
| bg/fasta/6 | 0.135 | 0.423 | 3.13× | 0.479 | 3.55× | ok |
| bg/mandelbrot/0 | 0.163 | 0.633 | 3.88× | 0.613 | 3.76× | ok |
| bg/mandelbrot/2 | 0.085 | 0.248 | 2.92× | 0.299 | 3.52× | ok |
| bg/mandelbrot/3 | 0.087 | 0.222 | 2.55× | 0.272 | 3.13× | ok |
| bg/mandelbrot/5 | 0.053 | 0.140 | 2.64× | 0.159 | 3.00× | ok |
| bg/mandelbrot/7 | 0.048 | 0.192 | 4.00× | 0.164 | 3.42× | ok |
| bg/mandelbrot/9 | 0.043 | 0.180 | 4.19× | 0.156 | 3.63× | ok |
| bg/nbody/1 | 0.037 | 0.153 | 4.14× | 0.157 | 4.24× | ok |
| bg/nbody/2 | 0.033 | 0.123 | 3.73× | 0.125 | 3.79× | ok |
| bg/nbody/3 | 0.030 | 0.111 | 3.70× | 0.101 | 3.37× | ok |
| bg/nbody/6 | 0.035 | 0.146 | 4.17× | 0.167 | 4.77× | ok |
| bg/pidigits/4 | 0.119 | 0.329 | 2.76× | 0.411 | 3.45× | ok |
| bg/pidigits/5 | 0.081 | 0.195 | 2.41× | 0.241 | 2.98× | ok |
| bg/revcomp/1 | 0.079 | 0.238 | 3.01× | 0.268 | 3.39× | ok |
| bg/revcomp/5 | 0.082 | 0.218 | 2.66× | 0.303 | 3.70× | ok |
| bg/spectralnorm/1 | 0.103 | 0.322 | 3.13× | 0.409 | 3.97× | ok |
| box2d | 1.706 | 6.538 | 3.83× | 5.950 | 3.49× | ok |
| fmt | 0.970 | 5.198 | 5.36× | 3.931 | 4.05× | ok |
| hexxagon | 0.278 | 1.020 | 3.67× | 0.948 | 3.41× | ok |
| lambda | 0.122 | 1.104 | 9.05× | 0.544 | 4.46× | ok |
| minisat | 0.143 | 0.891 | 6.23× | 0.635 | 4.44× | ok |
| nlohmann-json | 0.704 | 3.352 | 4.76× | 2.839 | 4.03× | ok |
| pugixml | 0.676 | 5.331 | 7.89× | 3.220 | 4.76× | ok |
| pugixml-tests | 4.872 | 33.299 | 6.83× | 23.065 | 4.73× | ok |
| rapidjson | 0.208 | 1.109 | 5.33× | 0.717 | 3.45× | ok |
| re2 | 2.866 | 17.102 | 5.97× | 9.451 | 3.30× | ok |
| re2-test-re2 | 5.528 | 25.714 | 4.65× | 21.756 | 3.94× | ok |
| re2-test-search | 5.783 | 23.650 | 4.09× | 20.524 | 3.55× | ok |
| tramp3d-v4 | 3.010 | 22.677 | 7.53× | 12.926 | 4.29× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.056 | 0.131 | 2.34× | 0.149 | 2.66× | ok |
| Adobe-C++/loop_unroll | 0.037 | 0.093 | 2.51× | 0.098 | 2.65× | ok |
| Adobe-C++/simple_types_constant_folding | 0.039 | 0.100 | 2.56× | 0.104 | 2.67× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.037 | 0.091 | 2.46× | 0.099 | 2.68× | ok |
| Adobe-C++/stepanov_abstraction | 0.030 | 0.065 | 2.17× | 0.086 | 2.87× | ok |
| Adobe-C++/stepanov_vector | 0.056 | 0.116 | 2.07× | 0.152 | 2.71× | ok |
| Bullet | 3.670 | 9.416 | 2.57× | 11.564 | 3.15× | ok |
| CLAMR | 2.009 | 4.282 | 2.13× | 6.914 | 3.44× | ok |
| CoyoteBench/almabench | 0.029 | 0.062 | 2.14× | 0.073 | 2.52× | ok |
| CoyoteBench/fftbench | 0.093 | 0.211 | 2.27× | 0.279 | 3.00× | ok |
| CoyoteBench/huffbench | 0.026 | 0.058 | 2.23× | 0.074 | 2.85× | ok |
| CoyoteBench/lpbench | 0.025 | 0.054 | 2.16× | 0.061 | 2.44× | ok |
| DOE/HACCKernels | 0.098 | 0.205 | 2.09× | 0.288 | 2.94× | ok |
| DOE/HPCCG | 0.632 | 1.478 | 2.34× | 1.702 | 2.69× | ok |
| DOE/PENNANT | 1.324 | 2.693 | 2.03× | 3.373 | 2.55× | ok |
| DOE/miniFE | 0.557 | 1.323 | 2.38× | 1.788 | 3.21× | ok |
| Misc-C++-EH/spirit | 0.266 | 0.823 | 3.09× | 1.033 | 3.88× | ok |
| Misc-C++-Large/ray | 0.097 | 0.212 | 2.19× | 0.302 | 3.11× | ok |
| Misc-C++-Large/sphereflake | 0.081 | 0.178 | 2.20× | 0.266 | 3.28× | ok |
| Misc-C++/bigfib | 0.102 | 0.250 | 2.45× | 0.350 | 3.43× | ok |
| Misc-C++/oopack_v1p8 | 0.029 | 0.057 | 1.97× | 0.083 | 2.86× | ok |
| Misc-C++/stepanov_container | 0.135 | 0.324 | 2.40× | 0.398 | 2.95× | ok |
| Misc-C++/stepanov_v1p2 | 0.027 | 0.057 | 2.11× | 0.073 | 2.70× | ok |
| PAQ8p | 0.041 | 0.112 | 2.73× | 0.122 | 2.98× | ok |
| Prolangs-C++/life | 0.003 | 0.010 | — | 0.021 | — | ok |
| Prolangs-C++/ocean | 0.008 | 0.021 | — | 0.031 | — | ok |
| Prolangs-C++/primes | 0.005 | 0.014 | — | 0.023 | — | ok |
| Shootout-C++-EH/except | 0.066 | 0.143 | 2.17× | 0.182 | 2.76× | ok |
| Shootout-C++/ackermann | 0.069 | 0.152 | 2.20× | 0.186 | 2.70× | ok |
| Shootout-C++/ary3 | 0.071 | 0.162 | 2.28× | 0.208 | 2.93× | ok |
| Shootout-C++/fibo | 0.063 | 0.143 | 2.27× | 0.198 | 3.14× | ok |
| Shootout-C++/hash | 0.090 | 0.200 | 2.22× | 0.256 | 2.84× | ok |
| Shootout-C++/hash2 | 0.102 | 0.217 | 2.13× | 0.249 | 2.44× | ok |
| Shootout-C++/heapsort | 0.093 | 0.175 | 1.88× | 0.266 | 2.86× | ok |
| Shootout-C++/lists | 0.068 | 0.154 | 2.26× | 0.193 | 2.84× | ok |
| Shootout-C++/lists1 | 0.074 | 0.168 | 2.27× | 0.225 | 3.04× | ok |
| Shootout-C++/matrix | 0.062 | 0.143 | 2.31× | 0.180 | 2.90× | ok |
| Shootout-C++/methcall | 0.065 | 0.139 | 2.14× | 0.182 | 2.80× | ok |
| Shootout-C++/moments | 0.082 | 0.182 | 2.22× | 0.217 | 2.65× | ok |
| Shootout-C++/random | 0.078 | 0.166 | 2.13× | 0.229 | 2.94× | ok |
| Shootout-C++/sieve | 0.085 | 0.173 | 2.04× | 0.248 | 2.92× | ok |
| SmallPT | 0.024 | 0.051 | 2.12× | 0.068 | 2.83× | ok |
| Stanford/Bubblesort | 0.009 | 0.022 | — | 0.028 | — | ok |
| Stanford/FloatMM | 0.009 | 0.020 | — | 0.030 | — | ok |
| Stanford/Puzzle | 0.010 | 0.022 | 2.20× | 0.031 | 3.10× | ok |
| Stanford/Treesort | 0.009 | 0.021 | — | 0.029 | — | ok |
| bg/binarytrees/2 | 0.062 | 0.141 | 2.27× | 0.189 | 3.05× | ok |
| bg/fannkuchredux/3 | 0.032 | 0.061 | 1.91× | 0.074 | 2.31× | ok |
| bg/fasta/1 | 0.045 | 0.096 | 2.13× | 0.113 | 2.51× | ok |
| bg/fasta/2 | 0.045 | 0.089 | 1.98× | 0.121 | 2.69× | ok |
| bg/fasta/3 | 0.072 | 0.169 | 2.35× | 0.208 | 2.89× | ok |
| bg/fasta/4 | 0.062 | 0.155 | 2.50× | 0.167 | 2.69× | ok |
| bg/fasta/6 | 0.134 | 0.290 | 2.16× | 0.364 | 2.72× | ok |
| bg/mandelbrot/0 | 0.124 | 0.327 | 2.64× | 0.354 | 2.85× | ok |
| bg/mandelbrot/2 | 0.081 | 0.207 | 2.56× | 0.232 | 2.86× | ok |
| bg/mandelbrot/3 | 0.079 | 0.191 | 2.42× | 0.237 | 3.00× | ok |
| bg/mandelbrot/5 | 0.038 | 0.078 | 2.05× | 0.103 | 2.71× | ok |
| bg/mandelbrot/7 | 0.038 | 0.083 | 2.18× | 0.112 | 2.95× | ok |
| bg/mandelbrot/9 | 0.040 | 0.078 | 1.95× | 0.102 | 2.55× | ok |
| bg/nbody/1 | 0.026 | 0.054 | 2.08× | 0.071 | 2.73× | ok |
| bg/nbody/2 | 0.022 | 0.052 | 2.36× | 0.069 | 3.14× | ok |
| bg/nbody/3 | 0.028 | 0.050 | 1.79× | 0.067 | 2.39× | ok |
| bg/nbody/6 | 0.025 | 0.053 | 2.12× | 0.074 | 2.96× | ok |
| bg/pidigits/4 | 0.102 | 0.249 | 2.44× | 0.322 | 3.16× | ok |
| bg/pidigits/5 | 0.078 | 0.158 | 2.03× | 0.190 | 2.44× | ok |
| bg/revcomp/1 | 0.070 | 0.162 | 2.31× | 0.209 | 2.99× | ok |
| bg/revcomp/5 | 0.072 | 0.150 | 2.08× | 0.201 | 2.79× | ok |
| bg/spectralnorm/1 | 0.099 | 0.223 | 2.25× | 0.325 | 3.28× | ok |
| box2d | 1.309 | 2.561 | 1.96× | 3.168 | 2.42× | ok |
| fmt | 0.398 | 1.023 | 2.57× | 1.448 | 3.64× | ok |
| hexxagon | 0.228 | 0.467 | 2.05× | 0.649 | 2.85× | ok |
| lambda | 0.038 | 0.118 | 3.11× | 0.153 | 4.03× | ok |
| minisat | 0.053 | 0.109 | 2.06× | 0.155 | 2.92× | ok |
| nlohmann-json | 0.293 | 0.878 | 3.00× | 1.231 | 4.20× | ok |
| pugixml | 0.192 | 0.493 | 2.57× | 0.610 | 3.18× | ok |
| pugixml-tests | 2.624 | 7.009 | 2.67× | 8.640 | 3.29× | ok |
| rapidjson | 0.083 | 0.219 | 2.64× | 0.283 | 3.41× | ok |
| re2 | 2.481 | 5.768 | 2.32× | 5.296 | 2.13× | ok |
| re2-test-re2 | 3.941 | 9.251 | 2.35× | 12.799 | 3.25× | ok |
| re2-test-search | 3.280 | 8.921 | 2.72× | 13.009 | 3.97× | ok |
| tramp3d-v4 | 0.591 | 1.861 | 3.15× | 1.399 | 2.37× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
