# Public benchmarks: AMD EPYC

Measured compiler: [`1329681d9`](https://github.com/urustc/urustc/commit/1329681d97b5db6abc7da14bed50c66a36cc2519) · [CI run](https://github.com/urustc/urustc/actions/runs/52540867917) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: AMD EPYC 9V45 96-Core Processor.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.23× | 74 | 2.73× | 74 |
| Compile CPU, `-O0` | 3.07× | 76 | 2.97× | 76 |
| Compile CPU, `-O3` | 4.12× | 80 | 3.62× | 80 |
| Compile peak RSS, `-O0` | 1.39× | 81 | 2.11× | 81 |
| Compile peak RSS, `-O3` | 1.65× | 81 | 2.22× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 1.00× | 81 | 0.95× | 81 |
| Run CPU, `-O0` | 1.12× | 81 | 1.11× | 81 |
| Run CPU, `-O3` | 1.04× | 80 | 1.06× | 80 |
| Run instructions, `-O3` | 1.05× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.924 to 1.223; raw observations and block ratios are retained in the artifact.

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
| Adobe-C++/functionobjects | 0.064 | 0.228 | 3.56× | 0.212 | 3.31× | ok |
| Adobe-C++/loop_unroll | 0.045 | 0.477 | 10.60× | 0.162 | 3.60× | ok |
| Adobe-C++/simple_types_constant_folding | 0.051 | 0.562 | 11.02× | 0.205 | 4.02× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.045 | 0.408 | 9.07× | 0.157 | 3.49× | ok |
| Adobe-C++/stepanov_abstraction | 0.039 | 0.157 | 4.03× | 0.098 | 2.51× | ok |
| Adobe-C++/stepanov_vector | 0.068 | 0.257 | 3.78× | 0.168 | 2.47× | ok |
| Bullet | 4.321 | 16.756 | 3.88× | 14.264 | 3.30× | ok |
| CLAMR | 2.300 | 8.776 | 3.82× | 7.672 | 3.34× | ok |
| CoyoteBench/almabench | 0.030 | 0.082 | 2.73× | 0.081 | 2.70× | ok |
| CoyoteBench/fftbench | 0.100 | 0.238 | 2.38× | 0.261 | 2.61× | ok |
| CoyoteBench/huffbench | 0.026 | 0.070 | 2.69× | 0.081 | 3.12× | ok |
| CoyoteBench/lpbench | 0.026 | 0.070 | 2.69× | 0.069 | 2.65× | ok |
| DOE/HACCKernels | 0.100 | 0.232 | 2.32× | 0.299 | 2.99× | ok |
| DOE/HPCCG | 0.595 | 1.417 | 2.38× | 1.976 | 3.32× | ok |
| DOE/PENNANT | 1.282 | 3.863 | 3.01× | 3.554 | 2.77× | ok |
| DOE/miniFE | 0.620 | 1.886 | 3.04× | 1.930 | 3.11× | ok |
| Misc-C++-EH/spirit | 0.364 | 2.205 | 6.06× | 1.430 | 3.93× | ok |
| Misc-C++-Large/ray | 0.104 | 0.259 | 2.49× | 0.338 | 3.25× | ok |
| Misc-C++-Large/sphereflake | 0.083 | 0.196 | 2.36× | 0.222 | 2.67× | ok |
| Misc-C++/bigfib | 0.108 | 0.320 | 2.96× | 0.294 | 2.72× | ok |
| Misc-C++/oopack_v1p8 | 0.028 | 0.077 | 2.75× | 0.076 | 2.71× | ok |
| Misc-C++/stepanov_container | 0.151 | 0.468 | 3.10× | 0.457 | 3.03× | ok |
| Misc-C++/stepanov_v1p2 | 0.032 | 0.118 | 3.69× | 0.079 | 2.47× | ok |
| PAQ8p | 0.056 | 0.374 | 6.68× | 0.211 | 3.77× | ok |
| Prolangs-C++/life | 0.004 | 0.031 | — | 0.026 | — | ok |
| Prolangs-C++/ocean | 0.010 | 0.060 | 6.00× | 0.048 | 4.80× | ok |
| Prolangs-C++/primes | 0.005 | 0.022 | — | 0.028 | — | ok |
| Shootout-C++-EH/except | 0.064 | 0.145 | 2.27× | 0.187 | 2.92× | ok |
| Shootout-C++/ackermann | 0.070 | 0.141 | 2.01× | 0.254 | 3.63× | ok |
| Shootout-C++/ary3 | 0.076 | 0.172 | 2.26× | 0.208 | 2.74× | ok |
| Shootout-C++/fibo | 0.066 | 0.160 | 2.42× | 0.176 | 2.67× | ok |
| Shootout-C++/hash | 0.113 | 0.266 | 2.35× | 0.320 | 2.83× | ok |
| Shootout-C++/hash2 | 0.103 | 0.261 | 2.53× | 0.285 | 2.77× | ok |
| Shootout-C++/heapsort | 0.078 | 0.171 | 2.19× | 0.219 | 2.81× | ok |
| Shootout-C++/lists | 0.079 | 0.184 | 2.33× | 0.214 | 2.71× | ok |
| Shootout-C++/lists1 | 0.078 | 0.200 | 2.56× | 0.220 | 2.82× | ok |
| Shootout-C++/matrix | 0.066 | 0.136 | 2.06× | 0.185 | 2.80× | ok |
| Shootout-C++/methcall | 0.068 | 0.144 | 2.12× | 0.216 | 3.18× | ok |
| Shootout-C++/moments | 0.085 | 0.231 | 2.72× | 0.229 | 2.69× | ok |
| Shootout-C++/random | 0.075 | 0.156 | 2.08× | 0.195 | 2.60× | ok |
| Shootout-C++/sieve | 0.083 | 0.205 | 2.47× | 0.222 | 2.67× | ok |
| SmallPT | 0.025 | 0.080 | 3.20× | 0.078 | 3.12× | ok |
| Stanford/Bubblesort | 0.009 | 0.028 | — | 0.031 | — | ok |
| Stanford/FloatMM | 0.009 | 0.029 | — | 0.031 | — | ok |
| Stanford/Puzzle | 0.010 | 0.033 | 3.30× | 0.032 | 3.20× | ok |
| Stanford/Treesort | 0.009 | 0.030 | — | 0.031 | — | ok |
| bg/binarytrees/2 | 0.066 | 0.131 | 1.98× | 0.177 | 2.68× | ok |
| bg/fannkuchredux/3 | 0.032 | 0.068 | 2.12× | 0.077 | 2.41× | ok |
| bg/fasta/1 | 0.049 | 0.113 | 2.31× | 0.117 | 2.39× | ok |
| bg/fasta/2 | 0.047 | 0.113 | 2.40× | 0.134 | 2.85× | ok |
| bg/fasta/3 | 0.078 | 0.163 | 2.09× | 0.218 | 2.79× | ok |
| bg/fasta/4 | 0.072 | 0.139 | 1.93× | 0.173 | 2.40× | ok |
| bg/fasta/6 | 0.136 | 0.383 | 2.82× | 0.350 | 2.57× | ok |
| bg/mandelbrot/0 | 0.134 | 0.415 | 3.10× | 0.390 | 2.91× | ok |
| bg/mandelbrot/2 | 0.085 | 0.194 | 2.28× | 0.234 | 2.75× | ok |
| bg/mandelbrot/3 | 0.082 | 0.183 | 2.23× | 0.233 | 2.84× | ok |
| bg/mandelbrot/5 | 0.039 | 0.095 | 2.44× | 0.098 | 2.51× | ok |
| bg/mandelbrot/7 | 0.041 | 0.106 | 2.59× | 0.113 | 2.76× | ok |
| bg/mandelbrot/9 | 0.040 | 0.093 | 2.33× | 0.103 | 2.57× | ok |
| bg/nbody/1 | 0.025 | 0.091 | 3.64× | 0.068 | 2.72× | ok |
| bg/nbody/2 | 0.024 | 0.062 | 2.58× | 0.065 | 2.71× | ok |
| bg/nbody/3 | 0.024 | 0.064 | 2.67× | 0.067 | 2.79× | ok |
| bg/nbody/6 | 0.026 | 0.089 | 3.42× | 0.080 | 3.08× | ok |
| bg/pidigits/4 | 0.104 | 0.268 | 2.58× | 0.361 | 3.47× | ok |
| bg/pidigits/5 | 0.072 | 0.153 | 2.12× | 0.226 | 3.14× | ok |
| bg/revcomp/1 | 0.077 | 0.188 | 2.44× | 0.200 | 2.60× | ok |
| bg/revcomp/5 | 0.066 | 0.172 | 2.61× | 0.232 | 3.52× | ok |
| bg/spectralnorm/1 | 0.101 | 0.228 | 2.26× | 0.295 | 2.92× | ok |
| box2d | 1.343 | 4.008 | 2.98× | 4.511 | 3.36× | ok |
| fmt | 0.431 | 2.061 | 4.78× | 1.363 | 3.16× | ok |
| hexxagon | 0.236 | 0.581 | 2.46× | 0.858 | 3.64× | ok |
| lambda | 0.049 | 0.281 | 5.73× | 0.211 | 4.31× | ok |
| minisat | 0.057 | 0.251 | 4.40× | 0.182 | 3.19× | ok |
| nlohmann-json | 0.406 | 1.597 | 3.93× | 1.485 | 3.66× | ok |
| pugixml | 0.255 | 1.224 | 4.80× | 0.831 | 3.26× | ok |
| pugixml-tests | 3.225 | 12.604 | 3.91× | 11.116 | 3.45× | ok |
| rapidjson | 0.110 | 0.414 | 3.76× | 0.308 | 2.80× | ok |
| re2 | 3.242 | 8.900 | 2.75× | 5.344 | 1.65× | ok |
| re2-test-re2 | 4.356 | 12.944 | 2.97× | 14.154 | 3.25× | ok |
| re2-test-search | 4.468 | 12.542 | 2.81× | 13.494 | 3.02× | ok |
| tramp3d-v4 | 0.633 | 8.072 | 12.75× | 2.077 | 3.28× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.105 | 0.753 | 7.17× | 0.408 | 3.89× | ok |
| Adobe-C++/loop_unroll | 0.426 | 4.760 | 11.17× | 4.153 | 9.75× | ok |
| Adobe-C++/simple_types_constant_folding | 0.225 | 2.621 | 11.65× | 1.974 | 8.77× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.185 | 2.000 | 10.81× | 1.641 | 8.87× | ok |
| Adobe-C++/stepanov_abstraction | 0.091 | 0.891 | 9.79× | 0.436 | 4.79× | ok |
| Adobe-C++/stepanov_vector | 0.121 | 1.354 | 11.19× | 0.460 | 3.80× | ok |
| Bullet | 5.925 | 34.077 | 5.75× | 23.432 | 3.95× | ok |
| CLAMR | 3.985 | 20.022 | 5.02× | 15.375 | 3.86× | ok |
| CoyoteBench/almabench | 0.061 | 0.157 | 2.57× | 0.109 | 1.79× | ok |
| CoyoteBench/fftbench | 0.110 | 0.349 | 3.17× | 0.371 | 3.37× | ok |
| CoyoteBench/huffbench | 0.038 | 0.208 | 5.47× | 0.121 | 3.18× | ok |
| CoyoteBench/lpbench | 0.035 | 0.153 | 4.37× | 0.156 | 4.46× | ok |
| DOE/HACCKernels | 0.116 | 0.329 | 2.84× | 0.333 | 2.87× | ok |
| DOE/HPCCG | 0.658 | 1.955 | 2.97× | 2.364 | 3.59× | ok |
| DOE/PENNANT | 1.599 | 5.267 | 3.29× | 4.882 | 3.05× | ok |
| DOE/miniFE | 0.804 | 3.648 | 4.54× | 3.134 | 3.90× | ok |
| Misc-C++-EH/spirit | 0.526 | 2.924 | 5.56× | 2.576 | 4.90× | ok |
| Misc-C++-Large/ray | 0.114 | 0.403 | 3.54× | 0.316 | 2.77× | ok |
| Misc-C++-Large/sphereflake | 0.093 | 0.598 | 6.43× | 0.343 | 3.69× | ok |
| Misc-C++/bigfib | 0.131 | 0.457 | 3.49× | 0.383 | 2.92× | ok |
| Misc-C++/oopack_v1p8 | 0.035 | 0.151 | 4.31× | 0.136 | 3.89× | ok |
| Misc-C++/stepanov_container | 0.204 | 0.781 | 3.83× | 0.753 | 3.69× | ok |
| Misc-C++/stepanov_v1p2 | 0.038 | 0.204 | 5.37× | 0.158 | 4.16× | ok |
| PAQ8p | 0.268 | 3.078 | 11.49× | 1.487 | 5.55× | ok |
| Prolangs-C++/life | 0.010 | 0.095 | 9.50× | 0.063 | 6.30× | ok |
| Prolangs-C++/ocean | 0.021 | 0.180 | 8.57× | 0.103 | 4.90× | ok |
| Prolangs-C++/primes | 0.007 | 0.031 | — | 0.034 | — | ok |
| Shootout-C++-EH/except | 0.067 | 0.162 | 2.42× | 0.195 | 2.91× | ok |
| Shootout-C++/ackermann | 0.076 | 0.184 | 2.42× | 0.242 | 3.18× | ok |
| Shootout-C++/ary3 | 0.082 | 0.215 | 2.62× | 0.247 | 3.01× | ok |
| Shootout-C++/fibo | 0.071 | 0.173 | 2.44× | 0.196 | 2.76× | ok |
| Shootout-C++/hash | 0.112 | 0.341 | 3.04× | 0.359 | 3.21× | ok |
| Shootout-C++/hash2 | 0.123 | 0.406 | 3.30× | 0.410 | 3.33× | ok |
| Shootout-C++/heapsort | 0.084 | 0.218 | 2.60× | 0.231 | 2.75× | ok |
| Shootout-C++/lists | 0.077 | 0.208 | 2.70× | 0.217 | 2.82× | ok |
| Shootout-C++/lists1 | 0.087 | 0.235 | 2.70× | 0.253 | 2.91× | ok |
| Shootout-C++/matrix | 0.071 | 0.191 | 2.69× | 0.252 | 3.55× | ok |
| Shootout-C++/methcall | 0.067 | 0.171 | 2.55× | 0.204 | 3.04× | ok |
| Shootout-C++/moments | 0.096 | 0.275 | 2.86× | 0.281 | 2.93× | ok |
| Shootout-C++/random | 0.078 | 0.171 | 2.19× | 0.217 | 2.78× | ok |
| Shootout-C++/sieve | 0.085 | 0.257 | 3.02× | 0.267 | 3.14× | ok |
| SmallPT | 0.035 | 0.247 | 7.06× | 0.144 | 4.11× | ok |
| Stanford/Bubblesort | 0.011 | 0.052 | 4.73× | 0.047 | 4.27× | ok |
| Stanford/FloatMM | 0.013 | 0.057 | 4.38× | 0.061 | 4.69× | ok |
| Stanford/Puzzle | 0.020 | 0.105 | 5.25× | 0.101 | 5.05× | ok |
| Stanford/Treesort | 0.013 | 0.076 | 5.85× | 0.047 | 3.62× | ok |
| bg/binarytrees/2 | 0.078 | 0.327 | 4.19× | 0.196 | 2.51× | ok |
| bg/fannkuchredux/3 | 0.037 | 0.111 | 3.00× | 0.102 | 2.76× | ok |
| bg/fasta/1 | 0.057 | 0.156 | 2.74× | 0.153 | 2.68× | ok |
| bg/fasta/2 | 0.057 | 0.150 | 2.63× | 0.163 | 2.86× | ok |
| bg/fasta/3 | 0.082 | 0.198 | 2.41× | 0.236 | 2.88× | ok |
| bg/fasta/4 | 0.077 | 0.173 | 2.25× | 0.227 | 2.95× | ok |
| bg/fasta/6 | 0.132 | 0.449 | 3.40× | 0.431 | 3.27× | ok |
| bg/mandelbrot/0 | 0.153 | 0.538 | 3.52× | 0.558 | 3.65× | ok |
| bg/mandelbrot/2 | 0.083 | 0.249 | 3.00× | 0.255 | 3.07× | ok |
| bg/mandelbrot/3 | 0.085 | 0.205 | 2.41× | 0.252 | 2.96× | ok |
| bg/mandelbrot/5 | 0.045 | 0.132 | 2.93× | 0.123 | 2.73× | ok |
| bg/mandelbrot/7 | 0.050 | 0.159 | 3.18× | 0.144 | 2.88× | ok |
| bg/mandelbrot/9 | 0.045 | 0.149 | 3.31× | 0.142 | 3.16× | ok |
| bg/nbody/1 | 0.032 | 0.132 | 4.12× | 0.147 | 4.59× | ok |
| bg/nbody/2 | 0.032 | 0.120 | 3.75× | 0.112 | 3.50× | ok |
| bg/nbody/3 | 0.029 | 0.107 | 3.69× | 0.097 | 3.34× | ok |
| bg/nbody/6 | 0.033 | 0.141 | 4.27× | 0.141 | 4.27× | ok |
| bg/pidigits/4 | 0.118 | 0.302 | 2.56× | 0.377 | 3.19× | ok |
| bg/pidigits/5 | 0.073 | 0.186 | 2.55× | 0.225 | 3.08× | ok |
| bg/revcomp/1 | 0.078 | 0.211 | 2.71× | 0.238 | 3.05× | ok |
| bg/revcomp/5 | 0.072 | 0.200 | 2.78× | 0.260 | 3.61× | ok |
| bg/spectralnorm/1 | 0.111 | 0.305 | 2.75× | 0.354 | 3.19× | ok |
| box2d | 1.713 | 6.508 | 3.80× | 6.230 | 3.64× | ok |
| fmt | 0.797 | 4.214 | 5.29× | 3.277 | 4.11× | ok |
| hexxagon | 0.260 | 0.911 | 3.50× | 0.931 | 3.58× | ok |
| lambda | 0.114 | 0.981 | 8.61× | 0.496 | 4.35× | ok |
| minisat | 0.140 | 0.906 | 6.47× | 0.514 | 3.67× | ok |
| nlohmann-json | 0.603 | 2.831 | 4.69× | 2.487 | 4.12× | ok |
| pugixml | 0.624 | 4.826 | 7.73× | 3.206 | 5.14× | ok |
| pugixml-tests | 4.665 | 28.698 | 6.15× | 20.879 | 4.48× | ok |
| rapidjson | 0.190 | 1.044 | 5.49× | 0.617 | 3.25× | ok |
| re2 | 2.906 | 15.156 | 5.22× | 8.133 | 2.80× | ok |
| re2-test-re2 | 5.404 | 22.964 | 4.25× | 19.610 | 3.63× | ok |
| re2-test-search | 5.325 | 20.449 | 3.84× | 17.172 | 3.22× | ok |
| tramp3d-v4 | 1.995 | 14.677 | 7.36× | 11.178 | 5.60× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.060 | 0.126 | 2.10× | 0.159 | 2.65× | ok |
| Adobe-C++/loop_unroll | 0.034 | 0.090 | 2.65× | 0.095 | 2.79× | ok |
| Adobe-C++/simple_types_constant_folding | 0.037 | 0.097 | 2.62× | 0.106 | 2.86× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.034 | 0.087 | 2.56× | 0.087 | 2.56× | ok |
| Adobe-C++/stepanov_abstraction | 0.030 | 0.063 | 2.10× | 0.080 | 2.67× | ok |
| Adobe-C++/stepanov_vector | 0.061 | 0.118 | 1.93× | 0.137 | 2.25× | ok |
| Bullet | 4.216 | 10.443 | 2.48× | 11.715 | 2.78× | ok |
| CLAMR | 2.107 | 4.593 | 2.18× | 6.040 | 2.87× | ok |
| CoyoteBench/almabench | 0.030 | 0.065 | 2.17× | 0.074 | 2.47× | ok |
| CoyoteBench/fftbench | 0.095 | 0.203 | 2.14× | 0.241 | 2.54× | ok |
| CoyoteBench/huffbench | 0.026 | 0.060 | 2.31× | 0.075 | 2.88× | ok |
| CoyoteBench/lpbench | 0.026 | 0.057 | 2.19× | 0.065 | 2.50× | ok |
| DOE/HACCKernels | 0.096 | 0.206 | 2.15× | 0.274 | 2.85× | ok |
| DOE/HPCCG | 0.583 | 1.252 | 2.15× | 1.643 | 2.82× | ok |
| DOE/PENNANT | 1.256 | 2.953 | 2.35× | 3.170 | 2.52× | ok |
| DOE/miniFE | 0.561 | 1.260 | 2.25× | 1.713 | 3.05× | ok |
| Misc-C++-EH/spirit | 0.278 | 0.848 | 3.05× | 0.948 | 3.41× | ok |
| Misc-C++-Large/ray | 0.096 | 0.215 | 2.24× | 0.293 | 3.05× | ok |
| Misc-C++-Large/sphereflake | 0.078 | 0.177 | 2.27× | 0.210 | 2.69× | ok |
| Misc-C++/bigfib | 0.094 | 0.211 | 2.24× | 0.244 | 2.60× | ok |
| Misc-C++/oopack_v1p8 | 0.026 | 0.054 | 2.08× | 0.069 | 2.65× | ok |
| Misc-C++/stepanov_container | 0.144 | 0.266 | 1.85× | 0.448 | 3.11× | ok |
| Misc-C++/stepanov_v1p2 | 0.029 | 0.064 | 2.21× | 0.072 | 2.48× | ok |
| PAQ8p | 0.039 | 0.104 | 2.67× | 0.120 | 3.08× | ok |
| Prolangs-C++/life | 0.003 | 0.011 | — | 0.020 | — | ok |
| Prolangs-C++/ocean | 0.009 | 0.024 | — | 0.033 | — | ok |
| Prolangs-C++/primes | 0.005 | 0.015 | — | 0.026 | — | ok |
| Shootout-C++-EH/except | 0.064 | 0.143 | 2.23× | 0.176 | 2.75× | ok |
| Shootout-C++/ackermann | 0.071 | 0.143 | 2.01× | 0.242 | 3.41× | ok |
| Shootout-C++/ary3 | 0.070 | 0.160 | 2.29× | 0.190 | 2.71× | ok |
| Shootout-C++/fibo | 0.066 | 0.168 | 2.55× | 0.163 | 2.47× | ok |
| Shootout-C++/hash | 0.100 | 0.199 | 1.99× | 0.242 | 2.42× | ok |
| Shootout-C++/hash2 | 0.100 | 0.191 | 1.91× | 0.288 | 2.88× | ok |
| Shootout-C++/heapsort | 0.082 | 0.172 | 2.10× | 0.200 | 2.44× | ok |
| Shootout-C++/lists | 0.075 | 0.160 | 2.13× | 0.192 | 2.56× | ok |
| Shootout-C++/lists1 | 0.078 | 0.176 | 2.26× | 0.197 | 2.53× | ok |
| Shootout-C++/matrix | 0.065 | 0.134 | 2.06× | 0.175 | 2.69× | ok |
| Shootout-C++/methcall | 0.066 | 0.138 | 2.09× | 0.172 | 2.61× | ok |
| Shootout-C++/moments | 0.084 | 0.179 | 2.13× | 0.207 | 2.46× | ok |
| Shootout-C++/random | 0.075 | 0.158 | 2.11× | 0.189 | 2.52× | ok |
| Shootout-C++/sieve | 0.079 | 0.171 | 2.16× | 0.202 | 2.56× | ok |
| SmallPT | 0.025 | 0.053 | 2.12× | 0.069 | 2.76× | ok |
| Stanford/Bubblesort | 0.009 | 0.024 | — | 0.030 | — | ok |
| Stanford/FloatMM | 0.009 | 0.024 | — | 0.029 | — | ok |
| Stanford/Puzzle | 0.009 | 0.024 | — | 0.029 | — | ok |
| Stanford/Treesort | 0.009 | 0.024 | — | 0.028 | — | ok |
| bg/binarytrees/2 | 0.068 | 0.128 | 1.88× | 0.174 | 2.56× | ok |
| bg/fannkuchredux/3 | 0.032 | 0.057 | 1.78× | 0.070 | 2.19× | ok |
| bg/fasta/1 | 0.047 | 0.089 | 1.89× | 0.107 | 2.28× | ok |
| bg/fasta/2 | 0.045 | 0.088 | 1.96× | 0.121 | 2.69× | ok |
| bg/fasta/3 | 0.075 | 0.155 | 2.07× | 0.218 | 2.91× | ok |
| bg/fasta/4 | 0.070 | 0.135 | 1.93× | 0.163 | 2.33× | ok |
| bg/fasta/6 | 0.120 | 0.264 | 2.20× | 0.305 | 2.54× | ok |
| bg/mandelbrot/0 | 0.121 | 0.302 | 2.50× | 0.394 | 3.26× | ok |
| bg/mandelbrot/2 | 0.080 | 0.173 | 2.16× | 0.222 | 2.77× | ok |
| bg/mandelbrot/3 | 0.079 | 0.179 | 2.27× | 0.219 | 2.77× | ok |
| bg/mandelbrot/5 | 0.038 | 0.078 | 2.05× | 0.091 | 2.39× | ok |
| bg/mandelbrot/7 | 0.039 | 0.079 | 2.03× | 0.098 | 2.51× | ok |
| bg/mandelbrot/9 | 0.038 | 0.073 | 1.92× | 0.092 | 2.42× | ok |
| bg/nbody/1 | 0.024 | 0.054 | 2.25× | 0.072 | 3.00× | ok |
| bg/nbody/2 | 0.024 | 0.052 | 2.17× | 0.067 | 2.79× | ok |
| bg/nbody/3 | 0.025 | 0.052 | 2.08× | 0.064 | 2.56× | ok |
| bg/nbody/6 | 0.025 | 0.054 | 2.16× | 0.066 | 2.64× | ok |
| bg/pidigits/4 | 0.105 | 0.236 | 2.25× | 0.325 | 3.10× | ok |
| bg/pidigits/5 | 0.072 | 0.151 | 2.10× | 0.217 | 3.01× | ok |
| bg/revcomp/1 | 0.072 | 0.150 | 2.08× | 0.185 | 2.57× | ok |
| bg/revcomp/5 | 0.063 | 0.141 | 2.24× | 0.198 | 3.14× | ok |
| bg/spectralnorm/1 | 0.102 | 0.221 | 2.17× | 0.277 | 2.72× | ok |
| box2d | 1.280 | 2.632 | 2.06× | 3.899 | 3.05× | ok |
| fmt | 0.384 | 0.912 | 2.38× | 1.072 | 2.79× | ok |
| hexxagon | 0.224 | 0.532 | 2.38× | 0.670 | 2.99× | ok |
| lambda | 0.040 | 0.128 | 3.20× | 0.151 | 3.77× | ok |
| minisat | 0.048 | 0.120 | 2.50× | 0.129 | 2.69× | ok |
| nlohmann-json | 0.321 | 0.721 | 2.25× | 1.137 | 3.54× | ok |
| pugixml | 0.196 | 0.487 | 2.48× | 0.612 | 3.12× | ok |
| pugixml-tests | 2.791 | 6.453 | 2.31× | 8.145 | 2.92× | ok |
| rapidjson | 0.094 | 0.210 | 2.23× | 0.246 | 2.62× | ok |
| re2 | 2.708 | 5.654 | 2.09× | 4.707 | 1.74× | ok |
| re2-test-re2 | 3.850 | 8.752 | 2.27× | 11.678 | 3.03× | ok |
| re2-test-search | 3.920 | 8.540 | 2.18× | 11.183 | 2.85× | ok |
| tramp3d-v4 | 0.420 | 2.186 | 5.20× | 1.268 | 3.02× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
