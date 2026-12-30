# Public benchmarks: Intel (GitHub)

Measured compiler: [`67b440b29`](https://github.com/urustc/urustc/commit/67b440b2930d9ee9b43ea74ee46c555391854029) · [CI run](https://github.com/urustc/urustc/actions/runs/52654266994) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: Intel(R) Xeon(R) 6975P-C.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.27× | 74 | 2.91× | 74 |
| Compile CPU, `-O0` | 3.17× | 75 | 3.12× | 75 |
| Compile CPU, `-O3` | 4.34× | 80 | 3.85× | 80 |
| Compile peak RSS, `-O0` | 1.37× | 81 | 2.07× | 81 |
| Compile peak RSS, `-O3` | 1.63× | 81 | 2.19× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 1.00× | 81 | 0.95× | 81 |
| Run CPU, `-O0` | 1.12× | 81 | 1.07× | 81 |
| Run CPU, `-O3` | 1.03× | 81 | 1.03× | 80 |
| Run instructions, `-O3` | 1.05× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.825 to 1.023; raw observations and block ratios are retained in the artifact.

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
| Adobe-C++/functionobjects | 0.064 | 0.255 | 3.98× | 0.174 | 2.72× | ok |
| Adobe-C++/loop_unroll | 0.054 | 0.563 | 10.43× | 0.166 | 3.07× | ok |
| Adobe-C++/simple_types_constant_folding | 0.059 | 0.633 | 10.73× | 0.209 | 3.54× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.046 | 0.484 | 10.52× | 0.188 | 4.09× | ok |
| Adobe-C++/stepanov_abstraction | 0.039 | 0.170 | 4.36× | 0.110 | 2.82× | ok |
| Adobe-C++/stepanov_vector | 0.063 | 0.269 | 4.27× | 0.200 | 3.17× | ok |
| Bullet | 4.306 | 17.513 | 4.07× | 14.751 | 3.43× | ok |
| CLAMR | 2.547 | 9.748 | 3.83× | 8.814 | 3.46× | ok |
| CoyoteBench/almabench | 0.029 | 0.067 | 2.31× | 0.081 | 2.79× | ok |
| CoyoteBench/fftbench | 0.098 | 0.245 | 2.50× | 0.361 | 3.68× | ok |
| CoyoteBench/huffbench | 0.026 | 0.066 | 2.54× | 0.083 | 3.19× | ok |
| CoyoteBench/lpbench | 0.030 | 0.069 | 2.30× | 0.074 | 2.47× | ok |
| DOE/HACCKernels | 0.098 | 0.258 | 2.63× | 0.309 | 3.15× | ok |
| DOE/HPCCG | 0.709 | 1.591 | 2.24× | 2.275 | 3.21× | ok |
| DOE/PENNANT | 1.303 | 3.909 | 3.00× | 3.887 | 2.98× | ok |
| DOE/miniFE | 0.601 | 2.244 | 3.73× | 2.030 | 3.38× | ok |
| Misc-C++-EH/spirit | 0.495 | 2.362 | 4.77× | 1.905 | 3.85× | ok |
| Misc-C++-Large/ray | 0.095 | 0.269 | 2.83× | 0.345 | 3.63× | ok |
| Misc-C++-Large/sphereflake | 0.084 | 0.211 | 2.51× | 0.295 | 3.51× | ok |
| Misc-C++/bigfib | 0.123 | 0.388 | 3.15× | 0.395 | 3.21× | ok |
| Misc-C++/oopack_v1p8 | 0.030 | 0.091 | 3.03× | 0.094 | 3.13× | ok |
| Misc-C++/stepanov_container | 0.159 | 0.580 | 3.65× | 0.441 | 2.77× | ok |
| Misc-C++/stepanov_v1p2 | 0.031 | 0.117 | 3.77× | 0.106 | 3.42× | ok |
| PAQ8p | 0.063 | 0.458 | 7.27× | 0.218 | 3.46× | ok |
| Prolangs-C++/life | 0.004 | 0.031 | — | 0.029 | — | ok |
| Prolangs-C++/ocean | 0.011 | 0.068 | 6.18× | 0.047 | 4.27× | ok |
| Prolangs-C++/primes | 0.005 | 0.025 | — | 0.027 | — | ok |
| Shootout-C++-EH/except | 0.065 | 0.146 | 2.25× | 0.197 | 3.03× | ok |
| Shootout-C++/ackermann | 0.072 | 0.161 | 2.24× | 0.229 | 3.18× | ok |
| Shootout-C++/ary3 | 0.075 | 0.183 | 2.44× | 0.262 | 3.49× | ok |
| Shootout-C++/fibo | 0.075 | 0.165 | 2.20× | 0.240 | 3.20× | ok |
| Shootout-C++/hash | 0.110 | 0.307 | 2.79× | 0.310 | 2.82× | ok |
| Shootout-C++/hash2 | 0.094 | 0.269 | 2.86× | 0.284 | 3.02× | ok |
| Shootout-C++/heapsort | 0.094 | 0.181 | 1.93× | 0.222 | 2.36× | ok |
| Shootout-C++/lists | 0.072 | 0.190 | 2.64× | 0.226 | 3.14× | ok |
| Shootout-C++/lists1 | 0.083 | 0.256 | 3.08× | 0.249 | 3.00× | ok |
| Shootout-C++/matrix | 0.079 | 0.145 | 1.84× | 0.204 | 2.58× | ok |
| Shootout-C++/methcall | 0.063 | 0.155 | 2.46× | 0.196 | 3.11× | ok |
| Shootout-C++/moments | 0.091 | 0.238 | 2.62× | 0.250 | 2.75× | ok |
| Shootout-C++/random | 0.077 | 0.171 | 2.22× | 0.232 | 3.01× | ok |
| Shootout-C++/sieve | 0.087 | 0.224 | 2.57× | 0.254 | 2.92× | ok |
| SmallPT | 0.028 | 0.082 | 2.93× | 0.084 | 3.00× | ok |
| Stanford/Bubblesort | 0.008 | 0.026 | — | 0.029 | — | ok |
| Stanford/FloatMM | 0.009 | 0.025 | — | 0.029 | — | ok |
| Stanford/Puzzle | 0.009 | 0.033 | — | 0.032 | — | ok |
| Stanford/Treesort | 0.008 | 0.027 | — | 0.030 | — | ok |
| bg/binarytrees/2 | 0.062 | 0.150 | 2.42× | 0.207 | 3.34× | ok |
| bg/fannkuchredux/3 | 0.031 | 0.067 | 2.16× | 0.080 | 2.58× | ok |
| bg/fasta/1 | 0.048 | 0.116 | 2.42× | 0.137 | 2.85× | ok |
| bg/fasta/2 | 0.054 | 0.125 | 2.31× | 0.127 | 2.35× | ok |
| bg/fasta/3 | 0.073 | 0.170 | 2.33× | 0.224 | 3.07× | ok |
| bg/fasta/4 | 0.070 | 0.157 | 2.24× | 0.181 | 2.59× | ok |
| bg/fasta/6 | 0.121 | 0.425 | 3.51× | 0.435 | 3.60× | ok |
| bg/mandelbrot/0 | 0.147 | 0.430 | 2.93× | 0.418 | 2.84× | ok |
| bg/mandelbrot/2 | 0.098 | 0.202 | 2.06× | 0.315 | 3.21× | ok |
| bg/mandelbrot/3 | 0.089 | 0.180 | 2.02× | 0.261 | 2.93× | ok |
| bg/mandelbrot/5 | 0.048 | 0.102 | 2.12× | 0.118 | 2.46× | ok |
| bg/mandelbrot/7 | 0.046 | 0.118 | 2.57× | 0.124 | 2.70× | ok |
| bg/mandelbrot/9 | 0.047 | 0.113 | 2.40× | 0.121 | 2.57× | ok |
| bg/nbody/1 | 0.029 | 0.099 | 3.41× | 0.093 | 3.21× | ok |
| bg/nbody/2 | 0.025 | 0.065 | 2.60× | 0.076 | 3.04× | ok |
| bg/nbody/3 | 0.026 | 0.063 | 2.42× | 0.074 | 2.85× | ok |
| bg/nbody/6 | 0.028 | 0.098 | 3.50× | 0.090 | 3.21× | ok |
| bg/pidigits/4 | 0.114 | 0.296 | 2.60× | 0.368 | 3.23× | ok |
| bg/pidigits/5 | 0.070 | 0.166 | 2.37× | 0.216 | 3.09× | ok |
| bg/revcomp/1 | 0.093 | 0.212 | 2.28× | 0.227 | 2.44× | ok |
| bg/revcomp/5 | 0.077 | 0.193 | 2.51× | 0.210 | 2.73× | ok |
| bg/spectralnorm/1 | 0.112 | 0.273 | 2.44× | 0.374 | 3.34× | ok |
| box2d | 1.347 | 4.181 | 3.10× | 3.613 | 2.68× | ok |
| fmt | 0.460 | 2.500 | 5.43× | 1.787 | 3.88× | ok |
| hexxagon | 0.253 | 0.658 | 2.60× | 0.858 | 3.39× | ok |
| lambda | 0.050 | 0.299 | 5.98× | 0.241 | 4.82× | ok |
| minisat | 0.062 | 0.300 | 4.84× | 0.238 | 3.84× | ok |
| nlohmann-json | 0.423 | 1.968 | 4.65× | 1.801 | 4.26× | ok |
| pugixml | 0.283 | 1.255 | 4.43× | 1.041 | 3.68× | ok |
| pugixml-tests | 3.592 | 14.954 | 4.16× | 10.921 | 3.04× | ok |
| rapidjson | 0.118 | 0.473 | 4.01× | 0.384 | 3.25× | ok |
| re2 | 2.957 | 10.332 | 3.49× | 6.706 | 2.27× | ok |
| re2-test-re2 | 4.541 | 15.511 | 3.42× | 14.788 | 3.26× | ok |
| re2-test-search | 4.688 | 14.353 | 3.06× | 15.264 | 3.26× | ok |
| tramp3d-v4 | 0.761 | 8.787 | 11.55× | 2.657 | 3.49× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.115 | 0.820 | 7.13× | 0.518 | 4.50× | ok |
| Adobe-C++/loop_unroll | 0.511 | 5.467 | 10.70× | 4.197 | 8.21× | ok |
| Adobe-C++/simple_types_constant_folding | 0.255 | 3.188 | 12.50× | 2.546 | 9.98× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.246 | 2.156 | 8.76× | 1.807 | 7.35× | ok |
| Adobe-C++/stepanov_abstraction | 0.109 | 1.096 | 10.06× | 0.440 | 4.04× | ok |
| Adobe-C++/stepanov_vector | 0.130 | 1.190 | 9.15× | 0.514 | 3.95× | ok |
| Bullet | 6.480 | 37.328 | 5.76× | 26.936 | 4.16× | ok |
| CLAMR | 4.010 | 22.757 | 5.68× | 17.191 | 4.29× | ok |
| CoyoteBench/almabench | 0.037 | 0.168 | 4.54× | 0.120 | 3.24× | ok |
| CoyoteBench/fftbench | 0.113 | 0.404 | 3.58× | 0.452 | 4.00× | ok |
| CoyoteBench/huffbench | 0.039 | 0.199 | 5.10× | 0.140 | 3.59× | ok |
| CoyoteBench/lpbench | 0.036 | 0.192 | 5.33× | 0.182 | 5.06× | ok |
| DOE/HACCKernels | 0.114 | 0.350 | 3.07× | 0.450 | 3.95× | ok |
| DOE/HPCCG | 0.778 | 2.502 | 3.22× | 2.730 | 3.51× | ok |
| DOE/PENNANT | 1.689 | 5.819 | 3.45× | 5.758 | 3.41× | ok |
| DOE/miniFE | 0.862 | 4.092 | 4.75× | 3.746 | 4.35× | ok |
| Misc-C++-EH/spirit | 0.653 | 4.133 | 6.33× | 3.469 | 5.31× | ok |
| Misc-C++-Large/ray | 0.117 | 0.483 | 4.13× | 0.345 | 2.95× | ok |
| Misc-C++-Large/sphereflake | 0.116 | 0.718 | 6.19× | 0.397 | 3.42× | ok |
| Misc-C++/bigfib | 0.152 | 0.554 | 3.64× | 0.536 | 3.53× | ok |
| Misc-C++/oopack_v1p8 | 0.040 | 0.185 | 4.62× | 0.174 | 4.35× | ok |
| Misc-C++/stepanov_container | 0.194 | 0.902 | 4.65× | 0.958 | 4.94× | ok |
| Misc-C++/stepanov_v1p2 | 0.040 | 0.199 | 4.98× | 0.176 | 4.40× | ok |
| PAQ8p | 0.339 | 3.938 | 11.62× | 1.684 | 4.97× | ok |
| Prolangs-C++/life | 0.011 | 0.103 | 9.36× | 0.072 | 6.55× | ok |
| Prolangs-C++/ocean | 0.023 | 0.215 | 9.35× | 0.114 | 4.96× | ok |
| Prolangs-C++/primes | 0.008 | 0.034 | — | 0.036 | — | ok |
| Shootout-C++-EH/except | 0.068 | 0.175 | 2.57× | 0.209 | 3.07× | ok |
| Shootout-C++/ackermann | 0.073 | 0.207 | 2.84× | 0.240 | 3.29× | ok |
| Shootout-C++/ary3 | 0.078 | 0.222 | 2.85× | 0.252 | 3.23× | ok |
| Shootout-C++/fibo | 0.075 | 0.206 | 2.75× | 0.259 | 3.45× | ok |
| Shootout-C++/hash | 0.125 | 0.406 | 3.25× | 0.399 | 3.19× | ok |
| Shootout-C++/hash2 | 0.115 | 0.397 | 3.45× | 0.411 | 3.57× | ok |
| Shootout-C++/heapsort | 0.084 | 0.214 | 2.55× | 0.254 | 3.02× | ok |
| Shootout-C++/lists | 0.079 | 0.220 | 2.78× | 0.282 | 3.57× | ok |
| Shootout-C++/lists1 | 0.092 | 0.296 | 3.22× | 0.290 | 3.15× | ok |
| Shootout-C++/matrix | 0.072 | 0.223 | 3.10× | 0.282 | 3.92× | ok |
| Shootout-C++/methcall | 0.068 | 0.194 | 2.85× | 0.222 | 3.26× | ok |
| Shootout-C++/moments | 0.105 | 0.296 | 2.82× | 0.311 | 2.96× | ok |
| Shootout-C++/random | 0.083 | 0.194 | 2.34× | 0.244 | 2.94× | ok |
| Shootout-C++/sieve | 0.089 | 0.245 | 2.75× | 0.286 | 3.21× | ok |
| SmallPT | 0.038 | 0.290 | 7.63× | 0.151 | 3.97× | ok |
| Stanford/Bubblesort | 0.011 | 0.054 | 4.91× | 0.047 | 4.27× | ok |
| Stanford/FloatMM | 0.013 | 0.058 | 4.46× | 0.065 | 5.00× | ok |
| Stanford/Puzzle | 0.021 | 0.117 | 5.57× | 0.109 | 5.19× | ok |
| Stanford/Treesort | 0.013 | 0.080 | 6.15× | 0.052 | 4.00× | ok |
| bg/binarytrees/2 | 0.068 | 0.416 | 6.12× | 0.225 | 3.31× | ok |
| bg/fannkuchredux/3 | 0.037 | 0.116 | 3.14× | 0.110 | 2.97× | ok |
| bg/fasta/1 | 0.056 | 0.153 | 2.73× | 0.176 | 3.14× | ok |
| bg/fasta/2 | 0.058 | 0.164 | 2.83× | 0.165 | 2.84× | ok |
| bg/fasta/3 | 0.080 | 0.210 | 2.62× | 0.321 | 4.01× | ok |
| bg/fasta/4 | 0.081 | 0.175 | 2.16× | 0.221 | 2.73× | ok |
| bg/fasta/6 | 0.149 | 0.427 | 2.87× | 0.504 | 3.38× | ok |
| bg/mandelbrot/0 | 0.176 | 0.635 | 3.61× | 0.670 | 3.81× | ok |
| bg/mandelbrot/2 | 0.087 | 0.252 | 2.90× | 0.295 | 3.39× | ok |
| bg/mandelbrot/3 | 0.092 | 0.242 | 2.63× | 0.287 | 3.12× | ok |
| bg/mandelbrot/5 | 0.047 | 0.143 | 3.04× | 0.169 | 3.60× | ok |
| bg/mandelbrot/7 | 0.056 | 0.182 | 3.25× | 0.168 | 3.00× | ok |
| bg/mandelbrot/9 | 0.047 | 0.182 | 3.87× | 0.161 | 3.43× | ok |
| bg/nbody/1 | 0.039 | 0.158 | 4.05× | 0.164 | 4.21× | ok |
| bg/nbody/2 | 0.034 | 0.118 | 3.47× | 0.121 | 3.56× | ok |
| bg/nbody/3 | 0.031 | 0.113 | 3.65× | 0.104 | 3.35× | ok |
| bg/nbody/6 | 0.038 | 0.159 | 4.18× | 0.170 | 4.47× | ok |
| bg/pidigits/4 | 0.121 | 0.333 | 2.75× | 0.406 | 3.36× | ok |
| bg/pidigits/5 | 0.079 | 0.199 | 2.52× | 0.237 | 3.00× | ok |
| bg/revcomp/1 | 0.081 | 0.278 | 3.43× | 0.298 | 3.68× | ok |
| bg/revcomp/5 | 0.086 | 0.230 | 2.67× | 0.244 | 2.84× | ok |
| bg/spectralnorm/1 | 0.130 | 0.338 | 2.60× | 0.417 | 3.21× | ok |
| box2d | 1.736 | 7.544 | 4.35× | 4.666 | 2.69× | ok |
| fmt | 0.941 | 5.137 | 5.46× | 3.700 | 3.93× | ok |
| hexxagon | 0.305 | 1.070 | 3.51× | 1.140 | 3.74× | ok |
| lambda | 0.128 | 1.153 | 9.01× | 0.577 | 4.51× | ok |
| minisat | 0.151 | 1.030 | 6.82× | 0.620 | 4.11× | ok |
| nlohmann-json | 0.767 | 3.604 | 4.70× | 3.043 | 3.97× | ok |
| pugixml | 0.700 | 5.273 | 7.53× | 3.864 | 5.52× | ok |
| pugixml-tests | 5.365 | 35.380 | 6.59× | 25.142 | 4.69× | ok |
| rapidjson | 0.217 | 1.184 | 5.46× | 0.691 | 3.18× | ok |
| re2 | 3.023 | 17.973 | 5.95× | 10.008 | 3.31× | ok |
| re2-test-re2 | 5.854 | 26.338 | 4.50× | 21.835 | 3.73× | ok |
| re2-test-search | 5.795 | 24.079 | 4.16× | 21.516 | 3.71× | ok |
| tramp3d-v4 | 2.476 | 24.057 | 9.72× | 14.416 | 5.82× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.059 | 0.133 | 2.25× | 0.148 | 2.51× | ok |
| Adobe-C++/loop_unroll | 0.038 | 0.095 | 2.50× | 0.105 | 2.76× | ok |
| Adobe-C++/simple_types_constant_folding | 0.041 | 0.105 | 2.56× | 0.107 | 2.61× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.033 | 0.092 | 2.79× | 0.100 | 3.03× | ok |
| Adobe-C++/stepanov_abstraction | 0.033 | 0.066 | 2.00× | 0.087 | 2.64× | ok |
| Adobe-C++/stepanov_vector | 0.054 | 0.119 | 2.20× | 0.161 | 2.98× | ok |
| Bullet | 3.954 | 11.314 | 2.86× | 14.032 | 3.55× | ok |
| CLAMR | 2.137 | 5.301 | 2.48× | 5.647 | 2.64× | ok |
| CoyoteBench/almabench | 0.029 | 0.054 | 1.86× | 0.072 | 2.48× | ok |
| CoyoteBench/fftbench | 0.096 | 0.219 | 2.28× | 0.333 | 3.47× | ok |
| CoyoteBench/huffbench | 0.026 | 0.055 | 2.12× | 0.082 | 3.15× | ok |
| CoyoteBench/lpbench | 0.030 | 0.058 | 1.93× | 0.070 | 2.33× | ok |
| DOE/HACCKernels | 0.095 | 0.228 | 2.40× | 0.286 | 3.01× | ok |
| DOE/HPCCG | 0.684 | 1.375 | 2.01× | 2.142 | 3.13× | ok |
| DOE/PENNANT | 1.247 | 3.088 | 2.48× | 3.782 | 3.03× | ok |
| DOE/miniFE | 0.549 | 1.413 | 2.57× | 1.983 | 3.61× | ok |
| Misc-C++-EH/spirit | 0.284 | 0.826 | 2.91× | 1.245 | 4.38× | ok |
| Misc-C++-Large/ray | 0.091 | 0.217 | 2.38× | 0.315 | 3.46× | ok |
| Misc-C++-Large/sphereflake | 0.084 | 0.185 | 2.20× | 0.277 | 3.30× | ok |
| Misc-C++/bigfib | 0.109 | 0.258 | 2.37× | 0.343 | 3.15× | ok |
| Misc-C++/oopack_v1p8 | 0.029 | 0.063 | 2.17× | 0.083 | 2.86× | ok |
| Misc-C++/stepanov_container | 0.146 | 0.328 | 2.25× | 0.368 | 2.52× | ok |
| Misc-C++/stepanov_v1p2 | 0.031 | 0.061 | 1.97× | 0.077 | 2.48× | ok |
| PAQ8p | 0.042 | 0.118 | 2.81× | 0.133 | 3.17× | ok |
| Prolangs-C++/life | 0.003 | 0.010 | — | 0.021 | — | ok |
| Prolangs-C++/ocean | 0.009 | 0.024 | — | 0.030 | — | ok |
| Prolangs-C++/primes | 0.006 | 0.016 | — | 0.025 | — | ok |
| Shootout-C++-EH/except | 0.065 | 0.144 | 2.22× | 0.187 | 2.88× | ok |
| Shootout-C++/ackermann | 0.074 | 0.166 | 2.24× | 0.219 | 2.96× | ok |
| Shootout-C++/ary3 | 0.072 | 0.167 | 2.32× | 0.216 | 3.00× | ok |
| Shootout-C++/fibo | 0.072 | 0.166 | 2.31× | 0.231 | 3.21× | ok |
| Shootout-C++/hash | 0.104 | 0.231 | 2.22× | 0.276 | 2.65× | ok |
| Shootout-C++/hash2 | 0.089 | 0.198 | 2.22× | 0.250 | 2.81× | ok |
| Shootout-C++/heapsort | 0.096 | 0.182 | 1.90× | 0.216 | 2.25× | ok |
| Shootout-C++/lists | 0.068 | 0.158 | 2.32× | 0.204 | 3.00× | ok |
| Shootout-C++/lists1 | 0.079 | 0.205 | 2.59× | 0.225 | 2.85× | ok |
| Shootout-C++/matrix | 0.078 | 0.143 | 1.83× | 0.184 | 2.36× | ok |
| Shootout-C++/methcall | 0.063 | 0.153 | 2.43× | 0.188 | 2.98× | ok |
| Shootout-C++/moments | 0.086 | 0.189 | 2.20× | 0.226 | 2.63× | ok |
| Shootout-C++/random | 0.079 | 0.171 | 2.16× | 0.222 | 2.81× | ok |
| Shootout-C++/sieve | 0.082 | 0.182 | 2.22× | 0.230 | 2.80× | ok |
| SmallPT | 0.029 | 0.053 | 1.83× | 0.075 | 2.59× | ok |
| Stanford/Bubblesort | 0.009 | 0.023 | — | 0.029 | — | ok |
| Stanford/FloatMM | 0.009 | 0.021 | — | 0.029 | — | ok |
| Stanford/Puzzle | 0.009 | 0.023 | — | 0.029 | — | ok |
| Stanford/Treesort | 0.009 | 0.021 | — | 0.029 | — | ok |
| bg/binarytrees/2 | 0.063 | 0.147 | 2.33× | 0.199 | 3.16× | ok |
| bg/fannkuchredux/3 | 0.031 | 0.058 | 1.87× | 0.077 | 2.48× | ok |
| bg/fasta/1 | 0.046 | 0.093 | 2.02× | 0.124 | 2.70× | ok |
| bg/fasta/2 | 0.056 | 0.099 | 1.77× | 0.118 | 2.11× | ok |
| bg/fasta/3 | 0.072 | 0.159 | 2.21× | 0.209 | 2.90× | ok |
| bg/fasta/4 | 0.070 | 0.151 | 2.16× | 0.176 | 2.51× | ok |
| bg/fasta/6 | 0.109 | 0.262 | 2.40× | 0.359 | 3.29× | ok |
| bg/mandelbrot/0 | 0.132 | 0.280 | 2.12× | 0.430 | 3.26× | ok |
| bg/mandelbrot/2 | 0.095 | 0.197 | 2.07× | 0.253 | 2.66× | ok |
| bg/mandelbrot/3 | 0.088 | 0.185 | 2.10× | 0.250 | 2.84× | ok |
| bg/mandelbrot/5 | 0.040 | 0.081 | 2.02× | 0.109 | 2.72× | ok |
| bg/mandelbrot/7 | 0.044 | 0.094 | 2.14× | 0.110 | 2.50× | ok |
| bg/mandelbrot/9 | 0.042 | 0.082 | 1.95× | 0.106 | 2.52× | ok |
| bg/nbody/1 | 0.027 | 0.057 | 2.11× | 0.070 | 2.59× | ok |
| bg/nbody/2 | 0.026 | 0.051 | 1.96× | 0.072 | 2.77× | ok |
| bg/nbody/3 | 0.026 | 0.056 | 2.15× | 0.069 | 2.65× | ok |
| bg/nbody/6 | 0.027 | 0.057 | 2.11× | 0.076 | 2.81× | ok |
| bg/pidigits/4 | 0.111 | 0.267 | 2.41× | 0.386 | 3.48× | ok |
| bg/pidigits/5 | 0.069 | 0.160 | 2.32× | 0.203 | 2.94× | ok |
| bg/revcomp/1 | 0.086 | 0.171 | 1.99× | 0.206 | 2.40× | ok |
| bg/revcomp/5 | 0.075 | 0.155 | 2.07× | 0.191 | 2.55× | ok |
| bg/spectralnorm/1 | 0.098 | 0.223 | 2.28× | 0.351 | 3.58× | ok |
| box2d | 1.355 | 2.902 | 2.14× | 3.618 | 2.67× | ok |
| fmt | 0.384 | 1.074 | 2.80× | 1.636 | 4.26× | ok |
| hexxagon | 0.242 | 0.531 | 2.19× | 0.799 | 3.30× | ok |
| lambda | 0.041 | 0.123 | 3.00× | 0.169 | 4.12× | ok |
| minisat | 0.051 | 0.134 | 2.63× | 0.170 | 3.33× | ok |
| nlohmann-json | 0.344 | 0.898 | 2.61× | 1.304 | 3.79× | ok |
| pugixml | 0.210 | 0.469 | 2.23× | 0.759 | 3.61× | ok |
| pugixml-tests | 3.045 | 7.104 | 2.33× | 9.409 | 3.09× | ok |
| rapidjson | 0.094 | 0.244 | 2.60× | 0.298 | 3.17× | ok |
| re2 | 2.857 | 6.543 | 2.29× | 5.715 | 2.00× | ok |
| re2-test-re2 | 4.092 | 9.893 | 2.42× | 12.683 | 3.10× | ok |
| re2-test-search | 4.209 | 9.214 | 2.19× | 13.067 | 3.10× | ok |
| tramp3d-v4 | 0.615 | 2.423 | 3.94× | 1.537 | 2.50× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
