# index-cpp benchmarks

Compiler checkout: `1329681d97b5db6abc7da14bed50c66a36cc2519` · CPU: AMD EPYC 7763 64-Core Processor

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.077× | 1.048× |
| Compile CPU | 6.391× | 5.840× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 593,296 | 301,394 | 234,972 |
| gcc | 540,112 | 280,921 | 485,974 |
| clang | 513,720 | 264,561 | 319,218 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 1.421 | 1.210 | 1.204 | 0.851× | 0.846× | — |
| Base64::Encode | 1.777 | 1.473 | 1.284 | 0.825× | 0.732× | — |
| Binarytrees::Arena | 2.454 | 2.434 | 2.505 | 0.986× | 1.022× | — |
| Binarytrees::Obj | 1.428 | 1.426 | 1.662 | 0.997× | 1.196× | gcc, clang |
| Brainfuck::Array | 2.646 | 2.806 | 2.832 | 1.058× | 1.055× | clang |
| Brainfuck::Recursion | 1.928 | 1.743 | 1.704 | 0.915× | 0.883× | — |
| CLBG::Fannkuchredux | 0.980 | 1.141 | 0.980 | 1.159× | 0.999× | gcc |
| CLBG::Mandelbrot | 1.365 | 1.349 | 1.334 | 0.989× | 0.978× | — |
| CLBG::Nbody | 1.033 | 1.053 | 1.056 | 1.017× | 1.022× | — |
| CLBG::Spectralnorm | 1.094 | 1.139 | 1.736 | 1.040× | 1.587× | — |
| CSV::Parse | 1.143 | 1.073 | 1.149 | 0.934× | 1.006× | — |
| Calculator::Ast | 1.008 | 0.974 | 0.986 | 0.969× | 0.981× | — |
| Calculator::Interpreter | 1.404 | 1.429 | 1.378 | 0.997× | 1.000× | — |
| Compress::ArithDecode | 0.970 | 0.945 | 1.601 | 0.974× | 1.649× | — |
| Compress::ArithEncode | 1.020 | 0.980 | 1.109 | 0.960× | 1.088× | — |
| Compress::BWTDecode | 0.648 | 0.657 | 0.659 | 1.006× | 1.019× | — |
| Compress::BWTEncode | 1.199 | 1.147 | 1.361 | 0.948× | 1.141× | — |
| Compress::HuffDecode | 0.613 | 0.782 | 0.518 | 1.278× | 0.846× | — |
| Compress::HuffEncode | 0.905 | 1.228 | 1.034 | 1.355× | 1.144× | — |
| Compress::LZWDecode | 0.742 | 0.736 | 0.707 | 0.989× | 0.957× | — |
| Compress::LZWEncode | 1.341 | 1.280 | 1.304 | 0.953× | 0.972× | — |
| Distance::Jaro | 1.179 | 1.168 | 1.147 | 0.990× | 0.973× | — |
| Distance::NGram | 1.348 | 1.319 | 1.285 | 0.977× | 0.955× | — |
| Etc::CacheSimulation | 1.119 | 1.095 | 1.123 | 0.968× | 1.007× | — |
| Etc::GameOfLife | 1.308 | 1.389 | 1.199 | 1.040× | 0.954× | gcc, clang |
| Etc::LogParser | 0.686 | 1.963 | 0.662 | 2.873× | 0.975× | gcc |
| Etc::NeuralNet | 1.228 | 1.137 | 1.145 | 0.914× | 0.887× | gcc |
| Etc::Sieve | 1.545 | 2.010 | 1.539 | 1.288× | 0.998× | clang |
| Etc::TextRaytracer | 0.976 | 1.017 | 1.337 | 1.042× | 1.371× | — |
| Etc::Words | 1.324 | 1.288 | 1.337 | 0.971× | 1.011× | — |
| Graph::AStar | 1.106 | 1.339 | 1.062 | 1.203× | 0.964× | — |
| Graph::BFS | 1.486 | 1.315 | 1.140 | 0.877× | 0.807× | — |
| Graph::DFS | 1.294 | 1.216 | 1.219 | 0.933× | 0.955× | — |
| Hash::CRC32 | 0.293 | 0.805 | 0.914 | 2.749× | 3.119× | — |
| Hash::SHA256 | 0.453 | 1.473 | 1.379 | 3.254× | 3.044× | — |
| Json::Generate | 1.139 | 1.156 | 1.131 | 1.013× | 0.993× | — |
| Json::ParseDom | 1.255 | 1.192 | 1.181 | 0.949× | 0.950× | — |
| Json::ParseMapping | 1.192 | 1.145 | 1.127 | 0.961× | 0.953× | — |
| Matmul::Single | 1.387 | 1.390 | 1.387 | 1.002× | 1.000× | — |
| Matmul::T16 | 2.636 | 2.620 | 2.639 | 0.997× | 0.997× | — |
| Matmul::T4 | 1.359 | 1.356 | 1.357 | 0.996× | 0.999× | — |
| Matmul::T8 | 1.375 | 1.375 | 1.381 | 0.999× | 1.006× | — |
| Maze::AStar | 1.474 | 1.373 | 1.296 | 0.909× | 0.894× | gcc |
| Maze::BFS | 1.629 | 1.758 | 1.441 | 1.064× | 0.897× | gcc, clang |
| Maze::Generator | 1.300 | 1.368 | 1.277 | 1.040× | 0.999× | — |
| Sort::Merge | 0.855 | 1.135 | 1.025 | 1.328× | 1.199× | — |
| Sort::Quick | 1.314 | 1.234 | 1.252 | 0.939× | 0.952× | — |
| Sort::Self | 1.245 | 1.208 | 1.228 | 0.970× | 0.986× | — |
| Template::Parse | 1.672 | 1.817 | 1.405 | 1.143× | 0.814× | gcc, clang |
| Template::Regex | 1.559 | 1.672 | 1.583 | 1.033× | 1.029× | clang |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 0.983×.
Compile clang A/A CPU ratio: 1.001×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.18.2 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52540867917)
