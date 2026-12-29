# Public benchmarks: AMD EPYC

Measured compiler: [`d0c3ed3a7`](https://github.com/urustc/urustc/commit/d0c3ed3a7c69c066fd3838a316a724471b4af2d5) · [CI run](https://github.com/urustc/urustc/actions/runs/52429661755) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: AMD EPYC 9V74 80-Core Processor.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.22× | 79 | 2.97× | 79 |
| Compile CPU, `-O0` | 2.96× | 79 | 3.13× | 79 |
| Compile CPU, `-O3` | 4.19× | 80 | 3.86× | 80 |
| Compile peak RSS, `-O0` | 1.44× | 81 | 2.32× | 81 |
| Compile peak RSS, `-O3` | 1.71× | 81 | 2.44× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 0.99× | 81 | 0.95× | 81 |
| Run CPU, `-O0` | 1.20× | 81 | 1.25× | 81 |
| Run CPU, `-O3` | 1.02× | 80 | 1.03× | 80 |
| Run instructions, `-O3` | 1.04× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.874 to 1.056; raw observations and block ratios are retained in the artifact.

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
| Adobe-C++/functionobjects | 0.095 | 0.315 | 3.32× | 0.260 | 2.74× | ok |
| Adobe-C++/loop_unroll | 0.091 | 0.621 | 6.82× | 0.246 | 2.70× | ok |
| Adobe-C++/simple_types_constant_folding | 0.087 | 0.735 | 8.45× | 0.315 | 3.62× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.067 | 0.538 | 8.03× | 0.257 | 3.84× | ok |
| Adobe-C++/stepanov_abstraction | 0.049 | 0.237 | 4.84× | 0.139 | 2.84× | ok |
| Adobe-C++/stepanov_vector | 0.102 | 0.386 | 3.78× | 0.329 | 3.23× | ok |
| Bullet | 6.426 | 21.774 | 3.39× | 20.259 | 3.15× | ok |
| CLAMR | 3.008 | 11.185 | 3.72× | 10.092 | 3.36× | ok |
| CoyoteBench/almabench | 0.035 | 0.106 | 3.03× | 0.100 | 2.86× | ok |
| CoyoteBench/fftbench | 0.129 | 0.298 | 2.31× | 0.398 | 3.09× | ok |
| CoyoteBench/huffbench | 0.034 | 0.094 | 2.76× | 0.103 | 3.03× | ok |
| CoyoteBench/lpbench | 0.034 | 0.085 | 2.50× | 0.128 | 3.76× | ok |
| DOE/HACCKernels | 0.130 | 0.350 | 2.69× | 0.385 | 2.96× | ok |
| DOE/HPCCG | 0.743 | 1.819 | 2.45× | 2.387 | 3.21× | ok |
| DOE/PENNANT | 1.756 | 4.309 | 2.45× | 5.326 | 3.03× | ok |
| DOE/miniFE | 0.753 | 2.196 | 2.92× | 2.579 | 3.42× | ok |
| Misc-C++-EH/spirit | 0.485 | 2.857 | 5.89× | 2.150 | 4.43× | ok |
| Misc-C++-Large/ray | 0.141 | 0.330 | 2.34× | 0.420 | 2.98× | ok |
| Misc-C++-Large/sphereflake | 0.123 | 0.258 | 2.10× | 0.373 | 3.03× | ok |
| Misc-C++/bigfib | 0.142 | 0.426 | 3.00× | 0.478 | 3.37× | ok |
| Misc-C++/oopack_v1p8 | 0.040 | 0.108 | 2.70× | 0.148 | 3.70× | ok |
| Misc-C++/stepanov_container | 0.211 | 0.664 | 3.15× | 0.725 | 3.44× | ok |
| Misc-C++/stepanov_v1p2 | 0.047 | 0.142 | 3.02× | 0.120 | 2.55× | ok |
| PAQ8p | 0.080 | 0.532 | 6.65× | 0.274 | 3.43× | ok |
| Prolangs-C++/life | 0.004 | 0.034 | — | 0.030 | — | ok |
| Prolangs-C++/ocean | 0.012 | 0.071 | 5.92× | 0.056 | 4.67× | ok |
| Prolangs-C++/primes | 0.006 | 0.028 | — | 0.032 | — | ok |
| Shootout-C++-EH/except | 0.085 | 0.186 | 2.19× | 0.297 | 3.49× | ok |
| Shootout-C++/ackermann | 0.087 | 0.179 | 2.06× | 0.273 | 3.14× | ok |
| Shootout-C++/ary3 | 0.099 | 0.264 | 2.67× | 0.304 | 3.07× | ok |
| Shootout-C++/fibo | 0.087 | 0.195 | 2.24× | 0.271 | 3.11× | ok |
| Shootout-C++/hash | 0.132 | 0.343 | 2.60× | 0.373 | 2.83× | ok |
| Shootout-C++/hash2 | 0.146 | 0.361 | 2.47× | 0.376 | 2.58× | ok |
| Shootout-C++/heapsort | 0.112 | 0.232 | 2.07× | 0.321 | 2.87× | ok |
| Shootout-C++/lists | 0.097 | 0.235 | 2.42× | 0.331 | 3.41× | ok |
| Shootout-C++/lists1 | 0.109 | 0.258 | 2.37× | 0.350 | 3.21× | ok |
| Shootout-C++/matrix | 0.086 | 0.195 | 2.27× | 0.271 | 3.15× | ok |
| Shootout-C++/methcall | 0.087 | 0.194 | 2.23× | 0.273 | 3.14× | ok |
| Shootout-C++/moments | 0.122 | 0.307 | 2.52× | 0.347 | 2.84× | ok |
| Shootout-C++/random | 0.108 | 0.230 | 2.13× | 0.318 | 2.94× | ok |
| Shootout-C++/sieve | 0.119 | 0.246 | 2.07× | 0.342 | 2.87× | ok |
| SmallPT | 0.035 | 0.104 | 2.97× | 0.100 | 2.86× | ok |
| Stanford/Bubblesort | 0.012 | 0.038 | 3.17× | 0.041 | 3.42× | ok |
| Stanford/FloatMM | 0.011 | 0.035 | 3.18× | 0.041 | 3.73× | ok |
| Stanford/Puzzle | 0.013 | 0.040 | 3.08× | 0.044 | 3.38× | ok |
| Stanford/Treesort | 0.012 | 0.038 | 3.17× | 0.041 | 3.42× | ok |
| bg/binarytrees/2 | 0.083 | 0.191 | 2.30× | 0.276 | 3.33× | ok |
| bg/fannkuchredux/3 | 0.041 | 0.091 | 2.22× | 0.104 | 2.54× | ok |
| bg/fasta/1 | 0.064 | 0.150 | 2.34× | 0.187 | 2.92× | ok |
| bg/fasta/2 | 0.062 | 0.161 | 2.60× | 0.183 | 2.95× | ok |
| bg/fasta/3 | 0.101 | 0.214 | 2.12× | 0.328 | 3.25× | ok |
| bg/fasta/4 | 0.098 | 0.178 | 1.82× | 0.233 | 2.38× | ok |
| bg/fasta/6 | 0.170 | 0.465 | 2.74× | 0.504 | 2.96× | ok |
| bg/mandelbrot/0 | 0.182 | 0.554 | 3.04× | 0.599 | 3.29× | ok |
| bg/mandelbrot/2 | 0.130 | 0.247 | 1.90× | 0.373 | 2.87× | ok |
| bg/mandelbrot/3 | 0.145 | 0.238 | 1.64× | 0.321 | 2.21× | ok |
| bg/mandelbrot/5 | 0.058 | 0.128 | 2.21× | 0.148 | 2.55× | ok |
| bg/mandelbrot/7 | 0.054 | 0.144 | 2.67× | 0.154 | 2.85× | ok |
| bg/mandelbrot/9 | 0.050 | 0.130 | 2.60× | 0.142 | 2.84× | ok |
| bg/nbody/1 | 0.035 | 0.113 | 3.23× | 0.114 | 3.26× | ok |
| bg/nbody/2 | 0.037 | 0.080 | 2.16× | 0.088 | 2.38× | ok |
| bg/nbody/3 | 0.032 | 0.079 | 2.47× | 0.090 | 2.81× | ok |
| bg/nbody/6 | 0.035 | 0.115 | 3.29× | 0.114 | 3.26× | ok |
| bg/pidigits/4 | 0.147 | 0.351 | 2.39× | 0.463 | 3.15× | ok |
| bg/pidigits/5 | 0.096 | 0.193 | 2.01× | 0.262 | 2.73× | ok |
| bg/revcomp/1 | 0.098 | 0.260 | 2.65× | 0.315 | 3.21× | ok |
| bg/revcomp/5 | 0.098 | 0.240 | 2.45× | 0.339 | 3.46× | ok |
| bg/spectralnorm/1 | 0.138 | 0.290 | 2.10× | 0.370 | 2.68× | ok |
| box2d | 1.945 | 4.865 | 2.50× | 6.972 | 3.58× | ok |
| fmt | 0.665 | 2.583 | 3.88× | 1.971 | 2.96× | ok |
| hexxagon | 0.295 | 0.686 | 2.33× | 0.897 | 3.04× | ok |
| lambda | 0.059 | 0.336 | 5.69× | 0.247 | 4.19× | ok |
| minisat | 0.082 | 0.330 | 4.02× | 0.280 | 3.41× | ok |
| nlohmann-json | 0.430 | 2.047 | 4.76× | 1.817 | 4.23× | ok |
| pugixml | 0.353 | 1.300 | 3.68× | 1.195 | 3.39× | ok |
| pugixml-tests | 4.495 | 17.056 | 3.79× | 15.932 | 3.54× | ok |
| rapidjson | 0.136 | 0.528 | 3.88× | 0.468 | 3.44× | ok |
| re2 | 3.802 | 12.042 | 3.17× | 8.196 | 2.16× | ok |
| re2-test-re2 | 5.823 | 17.735 | 3.05× | 19.687 | 3.38× | ok |
| re2-test-search | 5.853 | 16.784 | 2.87× | 17.104 | 2.92× | ok |
| tramp3d-v4 | 0.804 | 9.392 | 11.68× | 3.120 | 3.88× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.151 | 1.141 | 7.56× | 0.689 | 4.56× | ok |
| Adobe-C++/loop_unroll | 0.577 | 6.926 | 12.00× | 5.212 | 9.03× | ok |
| Adobe-C++/simple_types_constant_folding | 0.314 | 3.478 | 11.08× | 2.834 | 9.03× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.267 | 2.884 | 10.80× | 2.509 | 9.40× | ok |
| Adobe-C++/stepanov_abstraction | 0.130 | 1.420 | 10.92× | 0.617 | 4.75× | ok |
| Adobe-C++/stepanov_vector | 0.157 | 1.544 | 9.83× | 0.785 | 5.00× | ok |
| Bullet | 7.878 | 44.536 | 5.65× | 29.840 | 3.79× | ok |
| CLAMR | 5.178 | 27.889 | 5.39× | 21.860 | 4.22× | ok |
| CoyoteBench/almabench | 0.040 | 0.205 | 5.12× | 0.145 | 3.62× | ok |
| CoyoteBench/fftbench | 0.153 | 0.475 | 3.10× | 0.515 | 3.37× | ok |
| CoyoteBench/huffbench | 0.049 | 0.259 | 5.29× | 0.144 | 2.94× | ok |
| CoyoteBench/lpbench | 0.042 | 0.197 | 4.69× | 0.251 | 5.98× | ok |
| DOE/HACCKernels | 0.141 | 0.433 | 3.07× | 0.457 | 3.24× | ok |
| DOE/HPCCG | 0.830 | 2.538 | 3.06× | 2.722 | 3.28× | ok |
| DOE/PENNANT | 2.041 | 6.871 | 3.37× | 7.349 | 3.60× | ok |
| DOE/miniFE | 1.021 | 4.526 | 4.43× | 4.006 | 3.92× | ok |
| Misc-C++-EH/spirit | 0.696 | 3.906 | 5.61× | 4.047 | 5.81× | ok |
| Misc-C++-Large/ray | 0.146 | 0.593 | 4.06× | 0.452 | 3.10× | ok |
| Misc-C++-Large/sphereflake | 0.140 | 0.856 | 6.11× | 0.423 | 3.02× | ok |
| Misc-C++/bigfib | 0.172 | 0.597 | 3.47× | 0.619 | 3.60× | ok |
| Misc-C++/oopack_v1p8 | 0.051 | 0.198 | 3.88× | 0.230 | 4.51× | ok |
| Misc-C++/stepanov_container | 0.251 | 0.959 | 3.82× | 1.109 | 4.42× | ok |
| Misc-C++/stepanov_v1p2 | 0.051 | 0.245 | 4.80× | 0.203 | 3.98× | ok |
| PAQ8p | 0.335 | 4.146 | 12.38× | 1.743 | 5.20× | ok |
| Prolangs-C++/life | 0.010 | 0.105 | 10.50× | 0.071 | 7.10× | ok |
| Prolangs-C++/ocean | 0.025 | 0.210 | 8.40× | 0.129 | 5.16× | ok |
| Prolangs-C++/primes | 0.008 | 0.039 | — | 0.039 | — | ok |
| Shootout-C++-EH/except | 0.087 | 0.217 | 2.49× | 0.332 | 3.82× | ok |
| Shootout-C++/ackermann | 0.091 | 0.223 | 2.45× | 0.267 | 2.93× | ok |
| Shootout-C++/ary3 | 0.106 | 0.282 | 2.66× | 0.336 | 3.17× | ok |
| Shootout-C++/fibo | 0.091 | 0.238 | 2.62× | 0.278 | 3.05× | ok |
| Shootout-C++/hash | 0.172 | 0.460 | 2.67× | 0.457 | 2.66× | ok |
| Shootout-C++/hash2 | 0.154 | 0.521 | 3.38× | 0.523 | 3.40× | ok |
| Shootout-C++/heapsort | 0.122 | 0.295 | 2.42× | 0.326 | 2.67× | ok |
| Shootout-C++/lists | 0.107 | 0.299 | 2.79× | 0.403 | 3.77× | ok |
| Shootout-C++/lists1 | 0.115 | 0.286 | 2.49× | 0.395 | 3.43× | ok |
| Shootout-C++/matrix | 0.097 | 0.242 | 2.49× | 0.363 | 3.74× | ok |
| Shootout-C++/methcall | 0.089 | 0.237 | 2.66× | 0.263 | 2.96× | ok |
| Shootout-C++/moments | 0.136 | 0.376 | 2.76× | 0.465 | 3.42× | ok |
| Shootout-C++/random | 0.110 | 0.259 | 2.35× | 0.313 | 2.85× | ok |
| Shootout-C++/sieve | 0.115 | 0.280 | 2.43× | 0.353 | 3.07× | ok |
| SmallPT | 0.047 | 0.326 | 6.94× | 0.187 | 3.98× | ok |
| Stanford/Bubblesort | 0.014 | 0.064 | 4.57× | 0.057 | 4.07× | ok |
| Stanford/FloatMM | 0.016 | 0.072 | 4.50× | 0.074 | 4.62× | ok |
| Stanford/Puzzle | 0.025 | 0.130 | 5.20× | 0.136 | 5.44× | ok |
| Stanford/Treesort | 0.017 | 0.100 | 5.88× | 0.065 | 3.82× | ok |
| bg/binarytrees/2 | 0.091 | 0.498 | 5.47× | 0.279 | 3.07× | ok |
| bg/fannkuchredux/3 | 0.045 | 0.142 | 3.16× | 0.135 | 3.00× | ok |
| bg/fasta/1 | 0.068 | 0.182 | 2.68× | 0.226 | 3.32× | ok |
| bg/fasta/2 | 0.070 | 0.201 | 2.87× | 0.272 | 3.89× | ok |
| bg/fasta/3 | 0.107 | 0.263 | 2.46× | 0.349 | 3.26× | ok |
| bg/fasta/4 | 0.105 | 0.213 | 2.03× | 0.267 | 2.54× | ok |
| bg/fasta/6 | 0.184 | 0.576 | 3.13× | 0.626 | 3.40× | ok |
| bg/mandelbrot/0 | 0.210 | 0.799 | 3.80× | 0.823 | 3.92× | ok |
| bg/mandelbrot/2 | 0.121 | 0.335 | 2.77× | 0.387 | 3.20× | ok |
| bg/mandelbrot/3 | 0.113 | 0.297 | 2.63× | 0.356 | 3.15× | ok |
| bg/mandelbrot/5 | 0.045 | 0.170 | 3.78× | 0.177 | 3.93× | ok |
| bg/mandelbrot/7 | 0.063 | 0.234 | 3.71× | 0.196 | 3.11× | ok |
| bg/mandelbrot/9 | 0.057 | 0.200 | 3.51× | 0.187 | 3.28× | ok |
| bg/nbody/1 | 0.044 | 0.172 | 3.91× | 0.205 | 4.66× | ok |
| bg/nbody/2 | 0.037 | 0.148 | 4.00× | 0.142 | 3.84× | ok |
| bg/nbody/3 | 0.037 | 0.131 | 3.54× | 0.122 | 3.30× | ok |
| bg/nbody/6 | 0.048 | 0.182 | 3.79× | 0.196 | 4.08× | ok |
| bg/pidigits/4 | 0.156 | 0.394 | 2.53× | 0.491 | 3.15× | ok |
| bg/pidigits/5 | 0.092 | 0.227 | 2.47× | 0.370 | 4.02× | ok |
| bg/revcomp/1 | 0.104 | 0.300 | 2.88× | 0.331 | 3.18× | ok |
| bg/revcomp/5 | 0.111 | 0.268 | 2.41× | 0.350 | 3.15× | ok |
| bg/spectralnorm/1 | 0.144 | 0.371 | 2.58× | 0.425 | 2.95× | ok |
| box2d | 2.289 | 8.316 | 3.63× | 8.988 | 3.93× | ok |
| fmt | 1.108 | 5.978 | 5.40× | 3.834 | 3.46× | ok |
| hexxagon | 0.365 | 1.205 | 3.30× | 1.162 | 3.18× | ok |
| lambda | 0.123 | 1.220 | 9.92× | 0.567 | 4.61× | ok |
| minisat | 0.165 | 1.005 | 6.09× | 0.740 | 4.48× | ok |
| nlohmann-json | 0.725 | 3.885 | 5.36× | 3.066 | 4.23× | ok |
| pugixml | 0.796 | 6.059 | 7.61× | 4.406 | 5.54× | ok |
| pugixml-tests | 6.335 | 38.386 | 6.06× | 28.408 | 4.48× | ok |
| rapidjson | 0.248 | 1.417 | 5.71× | 0.839 | 3.38× | ok |
| re2 | 3.826 | 19.714 | 5.15× | 11.779 | 3.08× | ok |
| re2-test-re2 | 6.913 | 30.470 | 4.41× | 26.358 | 3.81× | ok |
| re2-test-search | 6.846 | 27.583 | 4.03× | 25.039 | 3.66× | ok |
| tramp3d-v4 | 2.373 | 19.238 | 8.11× | 14.875 | 6.27× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.087 | 0.176 | 2.02× | 0.228 | 2.62× | ok |
| Adobe-C++/loop_unroll | 0.053 | 0.133 | 2.51× | 0.144 | 2.72× | ok |
| Adobe-C++/simple_types_constant_folding | 0.060 | 0.130 | 2.17× | 0.152 | 2.53× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.050 | 0.118 | 2.36× | 0.139 | 2.78× | ok |
| Adobe-C++/stepanov_abstraction | 0.040 | 0.096 | 2.40× | 0.106 | 2.65× | ok |
| Adobe-C++/stepanov_vector | 0.077 | 0.164 | 2.13× | 0.270 | 3.51× | ok |
| Bullet | 5.439 | 13.335 | 2.45× | 16.428 | 3.02× | ok |
| CLAMR | 2.588 | 6.358 | 2.46× | 8.795 | 3.40× | ok |
| CoyoteBench/almabench | 0.033 | 0.091 | 2.76× | 0.092 | 2.79× | ok |
| CoyoteBench/fftbench | 0.126 | 0.270 | 2.14× | 0.366 | 2.90× | ok |
| CoyoteBench/huffbench | 0.033 | 0.082 | 2.48× | 0.098 | 2.97× | ok |
| CoyoteBench/lpbench | 0.034 | 0.072 | 2.12× | 0.112 | 3.29× | ok |
| DOE/HACCKernels | 0.123 | 0.332 | 2.70× | 0.360 | 2.93× | ok |
| DOE/HPCCG | 0.725 | 1.611 | 2.22× | 2.212 | 3.05× | ok |
| DOE/PENNANT | 1.651 | 3.297 | 2.00× | 4.780 | 2.90× | ok |
| DOE/miniFE | 0.686 | 1.447 | 2.11× | 2.220 | 3.24× | ok |
| Misc-C++-EH/spirit | 0.352 | 0.970 | 2.76× | 1.326 | 3.77× | ok |
| Misc-C++-Large/ray | 0.131 | 0.276 | 2.11× | 0.404 | 3.08× | ok |
| Misc-C++-Large/sphereflake | 0.124 | 0.232 | 1.87× | 0.348 | 2.81× | ok |
| Misc-C++/bigfib | 0.131 | 0.291 | 2.22× | 0.417 | 3.18× | ok |
| Misc-C++/oopack_v1p8 | 0.037 | 0.080 | 2.16× | 0.138 | 3.73× | ok |
| Misc-C++/stepanov_container | 0.191 | 0.396 | 2.07× | 0.583 | 3.05× | ok |
| Misc-C++/stepanov_v1p2 | 0.044 | 0.081 | 1.84× | 0.107 | 2.43× | ok |
| PAQ8p | 0.055 | 0.155 | 2.82× | 0.166 | 3.02× | ok |
| Prolangs-C++/life | 0.003 | 0.011 | — | 0.023 | — | ok |
| Prolangs-C++/ocean | 0.011 | 0.027 | 2.45× | 0.038 | 3.45× | ok |
| Prolangs-C++/primes | 0.007 | 0.020 | — | 0.028 | — | ok |
| Shootout-C++-EH/except | 0.084 | 0.186 | 2.21× | 0.279 | 3.32× | ok |
| Shootout-C++/ackermann | 0.086 | 0.182 | 2.12× | 0.260 | 3.02× | ok |
| Shootout-C++/ary3 | 0.096 | 0.244 | 2.54× | 0.286 | 2.98× | ok |
| Shootout-C++/fibo | 0.087 | 0.224 | 2.57× | 0.260 | 2.99× | ok |
| Shootout-C++/hash | 0.124 | 0.263 | 2.12× | 0.353 | 2.85× | ok |
| Shootout-C++/hash2 | 0.143 | 0.285 | 1.99× | 0.320 | 2.24× | ok |
| Shootout-C++/heapsort | 0.109 | 0.232 | 2.13× | 0.310 | 2.84× | ok |
| Shootout-C++/lists | 0.093 | 0.199 | 2.14× | 0.303 | 3.26× | ok |
| Shootout-C++/lists1 | 0.106 | 0.208 | 1.96× | 0.313 | 2.95× | ok |
| Shootout-C++/matrix | 0.085 | 0.195 | 2.29× | 0.261 | 3.07× | ok |
| Shootout-C++/methcall | 0.084 | 0.199 | 2.37× | 0.263 | 3.13× | ok |
| Shootout-C++/moments | 0.116 | 0.240 | 2.07× | 0.313 | 2.70× | ok |
| Shootout-C++/random | 0.109 | 0.235 | 2.16× | 0.294 | 2.70× | ok |
| Shootout-C++/sieve | 0.112 | 0.209 | 1.87× | 0.336 | 3.00× | ok |
| SmallPT | 0.034 | 0.073 | 2.15× | 0.090 | 2.65× | ok |
| Stanford/Bubblesort | 0.011 | 0.037 | 3.36× | 0.037 | 3.36× | ok |
| Stanford/FloatMM | 0.011 | 0.030 | 2.73× | 0.038 | 3.45× | ok |
| Stanford/Puzzle | 0.012 | 0.029 | 2.42× | 0.040 | 3.33× | ok |
| Stanford/Treesort | 0.012 | 0.030 | 2.50× | 0.039 | 3.25× | ok |
| bg/binarytrees/2 | 0.081 | 0.191 | 2.36× | 0.282 | 3.48× | ok |
| bg/fannkuchredux/3 | 0.041 | 0.078 | 1.90× | 0.099 | 2.41× | ok |
| bg/fasta/1 | 0.061 | 0.122 | 2.00× | 0.168 | 2.75× | ok |
| bg/fasta/2 | 0.058 | 0.125 | 2.16× | 0.164 | 2.83× | ok |
| bg/fasta/3 | 0.099 | 0.215 | 2.17× | 0.312 | 3.15× | ok |
| bg/fasta/4 | 0.093 | 0.178 | 1.91× | 0.277 | 2.98× | ok |
| bg/fasta/6 | 0.160 | 0.339 | 2.12× | 0.441 | 2.76× | ok |
| bg/mandelbrot/0 | 0.172 | 0.374 | 2.17× | 0.543 | 3.16× | ok |
| bg/mandelbrot/2 | 0.131 | 0.222 | 1.69× | 0.341 | 2.60× | ok |
| bg/mandelbrot/3 | 0.137 | 0.243 | 1.77× | 0.331 | 2.42× | ok |
| bg/mandelbrot/5 | 0.056 | 0.105 | 1.88× | 0.136 | 2.43× | ok |
| bg/mandelbrot/7 | 0.051 | 0.112 | 2.20× | 0.137 | 2.69× | ok |
| bg/mandelbrot/9 | 0.048 | 0.099 | 2.06× | 0.125 | 2.60× | ok |
| bg/nbody/1 | 0.034 | 0.068 | 2.00× | 0.097 | 2.85× | ok |
| bg/nbody/2 | 0.035 | 0.068 | 1.94× | 0.090 | 2.57× | ok |
| bg/nbody/3 | 0.032 | 0.065 | 2.03× | 0.084 | 2.62× | ok |
| bg/nbody/6 | 0.034 | 0.070 | 2.06× | 0.095 | 2.79× | ok |
| bg/pidigits/4 | 0.157 | 0.316 | 2.01× | 0.445 | 2.83× | ok |
| bg/pidigits/5 | 0.110 | 0.189 | 1.72× | 0.248 | 2.25× | ok |
| bg/revcomp/1 | 0.095 | 0.201 | 2.12× | 0.338 | 3.56× | ok |
| bg/revcomp/5 | 0.100 | 0.193 | 1.93× | 0.302 | 3.02× | ok |
| bg/spectralnorm/1 | 0.128 | 0.292 | 2.28× | 0.346 | 2.70× | ok |
| box2d | 1.803 | 3.394 | 1.88× | 6.077 | 3.37× | ok |
| fmt | 0.588 | 1.260 | 2.14× | 2.060 | 3.50× | ok |
| hexxagon | 0.291 | 0.630 | 2.16× | 0.845 | 2.90× | ok |
| lambda | 0.049 | 0.151 | 3.08× | 0.186 | 3.80× | ok |
| minisat | 0.069 | 0.165 | 2.39× | 0.209 | 3.03× | ok |
| nlohmann-json | 0.427 | 0.928 | 2.17× | 1.394 | 3.26× | ok |
| pugixml | 0.264 | 0.521 | 1.97× | 0.904 | 3.42× | ok |
| pugixml-tests | 3.779 | 8.372 | 2.22× | 12.518 | 3.31× | ok |
| rapidjson | 0.115 | 0.284 | 2.47× | 0.377 | 3.28× | ok |
| re2 | 3.638 | 7.690 | 2.11× | 7.169 | 1.97× | ok |
| re2-test-re2 | 5.068 | 11.570 | 2.28× | 16.645 | 3.28× | ok |
| re2-test-search | 5.227 | 11.459 | 2.19× | 16.941 | 3.24× | ok |
| tramp3d-v4 | 0.492 | 2.713 | 5.51× | 1.856 | 3.77× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
