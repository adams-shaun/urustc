# index-cpp benchmarks

Compiler checkout: `d0c3ed3a7c69c066fd3838a316a724471b4af2d5` · CPU: AMD EPYC 9V74 80-Core Processor

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.068× | 1.055× |
| Compile CPU | 6.575× | 5.479× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 597,512 | 304,530 | 234,292 |
| gcc | 540,112 | 280,921 | 486,130 |
| clang | 513,720 | 264,561 | 319,352 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 1.214 | 0.965 | 0.999 | 0.797× | 0.826× | — |
| Base64::Encode | 1.401 | 1.219 | 1.015 | 0.869× | 0.726× | — |
| Binarytrees::Arena | 2.143 | 2.186 | 2.140 | 1.019× | 1.004× | — |
| Binarytrees::Obj | 2.119 | 1.953 | 2.087 | 0.939× | 0.999× | clang |
| Brainfuck::Array | 2.123 | 2.142 | 1.528 | 0.973× | 0.711× | clang |
| Brainfuck::Recursion | 1.008 | 1.180 | 1.141 | 1.171× | 1.106× | clang |
| CLBG::Fannkuchredux | 0.919 | 0.980 | 0.908 | 1.070× | 0.989× | clang |
| CLBG::Mandelbrot | 1.233 | 1.171 | 1.116 | 0.950× | 0.906× | — |
| CLBG::Nbody | 0.891 | 0.891 | 0.895 | 1.001× | 1.004× | — |
| CLBG::Spectralnorm | 0.893 | 0.925 | 1.580 | 1.037× | 1.767× | — |
| CSV::Parse | 0.869 | 0.822 | 0.899 | 0.946× | 1.026× | — |
| Calculator::Ast | 0.796 | 0.754 | 0.795 | 0.957× | 0.993× | — |
| Calculator::Interpreter | 1.355 | 1.245 | 1.272 | 0.910× | 1.025× | gcc, clang |
| Compress::ArithDecode | 0.847 | 0.813 | 1.396 | 0.955× | 1.643× | — |
| Compress::ArithEncode | 0.885 | 0.854 | 0.952 | 0.966× | 1.076× | — |
| Compress::BWTDecode | 0.544 | 0.538 | 0.562 | 0.988× | 1.034× | — |
| Compress::BWTEncode | 0.905 | 0.857 | 0.984 | 0.947× | 1.088× | gcc |
| Compress::HuffDecode | 0.472 | 0.598 | 0.413 | 1.268× | 0.875× | clang |
| Compress::HuffEncode | 0.724 | 0.776 | 0.918 | 1.068× | 1.276× | — |
| Compress::LZWDecode | 0.597 | 0.624 | 0.564 | 1.045× | 0.944× | — |
| Compress::LZWEncode | 0.995 | 0.976 | 0.994 | 0.982× | 1.002× | — |
| Distance::Jaro | 1.065 | 1.052 | 0.978 | 0.991× | 0.919× | — |
| Distance::NGram | 1.100 | 1.072 | 1.052 | 0.974× | 0.955× | — |
| Etc::CacheSimulation | 0.885 | 0.881 | 0.889 | 0.996× | 1.006× | — |
| Etc::GameOfLife | 1.274 | 1.372 | 1.217 | 1.065× | 0.976× | gcc, clang |
| Etc::LogParser | 0.526 | 1.748 | 0.521 | 3.035× | 0.970× | gcc, clang |
| Etc::NeuralNet | 0.966 | 0.831 | 0.821 | 0.868× | 0.848× | clang |
| Etc::Sieve | 1.182 | 1.565 | 1.192 | 1.324× | 1.008× | — |
| Etc::TextRaytracer | 0.831 | 0.881 | 1.060 | 1.062× | 1.271× | — |
| Etc::Words | 1.007 | 0.967 | 1.004 | 0.959× | 0.997× | — |
| Graph::AStar | 1.055 | 1.267 | 1.036 | 1.197× | 0.994× | clang |
| Graph::BFS | 1.770 | 1.423 | 1.252 | 0.774× | 0.714× | gcc |
| Graph::DFS | 1.348 | 1.265 | 1.273 | 0.938× | 0.958× | — |
| Hash::CRC32 | 0.257 | 0.706 | 0.802 | 2.765× | 3.121× | — |
| Hash::SHA256 | 0.383 | 1.173 | 1.179 | 3.057× | 3.070× | — |
| Json::Generate | 0.779 | 0.774 | 0.788 | 0.986× | 1.016× | — |
| Json::ParseDom | 0.948 | 0.928 | 0.897 | 0.968× | 0.948× | gcc |
| Json::ParseMapping | 0.901 | 0.883 | 0.857 | 0.974× | 0.956× | — |
| Matmul::Single | 1.188 | 1.185 | 1.188 | 0.998× | 1.003× | — |
| Matmul::T16 | 2.316 | 2.327 | 2.321 | 1.007× | 0.997× | — |
| Matmul::T4 | 1.167 | 1.170 | 1.165 | 1.005× | 0.999× | — |
| Matmul::T8 | 1.204 | 1.208 | 1.200 | 1.002× | 0.995× | — |
| Maze::AStar | 1.406 | 1.384 | 1.583 | 0.976× | 1.143× | — |
| Maze::BFS | 1.348 | 1.350 | 1.263 | 0.984× | 1.036× | — |
| Maze::Generator | 1.379 | 1.466 | 1.369 | 1.023× | 1.018× | clang |
| Sort::Merge | 0.738 | 0.988 | 0.881 | 1.338× | 1.196× | — |
| Sort::Quick | 1.123 | 1.086 | 1.101 | 0.964× | 0.980× | — |
| Sort::Self | 1.065 | 1.042 | 1.058 | 0.975× | 0.995× | — |
| Template::Parse | 1.554 | 1.679 | 1.376 | 1.032× | 1.004× | gcc, clang |
| Template::Regex | 1.266 | 1.419 | 1.389 | 1.077× | 1.145× | gcc, clang |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 0.995×.
Compile clang A/A CPU ratio: 0.995×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.18.0 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52429661755)
