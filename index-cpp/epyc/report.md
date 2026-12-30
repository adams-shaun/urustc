# index-cpp benchmarks

Compiler checkout: `ec5ef690eb3d5d344480293d04a810a3569a9af4` · CPU: AMD EPYC 7763 64-Core Processor

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.069× | 1.067× |
| Compile CPU | 6.284× | 5.854× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 584,288 | 301,330 | 235,020 |
| gcc | 540,112 | 280,921 | 486,062 |
| clang | 513,720 | 264,561 | 319,032 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 1.421 | 1.210 | 1.215 | 0.851× | 0.854× | — |
| Base64::Encode | 1.776 | 1.476 | 1.302 | 0.823× | 0.741× | — |
| Binarytrees::Arena | 2.445 | 2.434 | 2.505 | 0.996× | 1.025× | — |
| Binarytrees::Obj | 1.403 | 1.381 | 1.578 | 0.995× | 1.150× | gcc |
| Brainfuck::Array | 2.644 | 2.808 | 2.766 | 1.086× | 1.048× | gcc |
| Brainfuck::Recursion | 1.927 | 1.750 | 1.706 | 0.907× | 0.888× | clang |
| CLBG::Fannkuchredux | 0.994 | 1.143 | 0.975 | 1.157× | 0.985× | — |
| CLBG::Mandelbrot | 1.365 | 1.349 | 1.334 | 0.990× | 0.978× | — |
| CLBG::Nbody | 1.034 | 1.056 | 1.056 | 1.020× | 1.022× | — |
| CLBG::Spectralnorm | 1.095 | 1.148 | 1.735 | 1.048× | 1.585× | — |
| CSV::Parse | 1.140 | 1.074 | 1.156 | 0.944× | 1.010× | — |
| Calculator::Ast | 1.018 | 0.972 | 0.984 | 0.958× | 0.964× | — |
| Calculator::Interpreter | 1.377 | 1.403 | 1.425 | 0.975× | 1.073× | gcc, clang |
| Compress::ArithDecode | 0.950 | 0.947 | 1.600 | 0.993× | 1.686× | — |
| Compress::ArithEncode | 1.010 | 0.980 | 1.107 | 0.969× | 1.097× | — |
| Compress::BWTDecode | 0.646 | 0.660 | 0.661 | 1.020× | 1.025× | gcc |
| Compress::BWTEncode | 1.186 | 1.131 | 1.359 | 0.945× | 1.150× | gcc |
| Compress::HuffDecode | 0.613 | 0.778 | 0.516 | 1.263× | 0.847× | — |
| Compress::HuffEncode | 1.005 | 1.231 | 1.034 | 1.229× | 1.027× | — |
| Compress::LZWDecode | 0.734 | 0.734 | 0.704 | 1.005× | 0.957× | — |
| Compress::LZWEncode | 1.339 | 1.277 | 1.295 | 0.956× | 0.968× | — |
| Distance::Jaro | 1.227 | 1.169 | 1.147 | 0.953× | 0.937× | — |
| Distance::NGram | 1.347 | 1.319 | 1.284 | 0.978× | 0.953× | — |
| Etc::CacheSimulation | 1.159 | 1.099 | 1.123 | 0.942× | 0.971× | clang |
| Etc::GameOfLife | 1.329 | 1.335 | 1.261 | 1.006× | 1.043× | gcc, clang |
| Etc::LogParser | 0.677 | 1.972 | 0.665 | 2.914× | 0.989× | gcc |
| Etc::NeuralNet | 1.288 | 1.099 | 1.140 | 0.853× | 0.923× | — |
| Etc::Sieve | 1.530 | 1.871 | 1.466 | 1.338× | 0.986× | gcc |
| Etc::TextRaytracer | 0.981 | 1.022 | 1.337 | 1.041× | 1.363× | gcc |
| Etc::Words | 1.310 | 1.282 | 1.320 | 0.963× | 1.006× | — |
| Graph::AStar | 1.101 | 1.331 | 1.080 | 1.206× | 0.992× | — |
| Graph::BFS | 1.474 | 1.290 | 1.166 | 0.861× | 0.806× | gcc |
| Graph::DFS | 1.292 | 1.204 | 1.250 | 0.927× | 0.979× | gcc |
| Hash::CRC32 | 0.293 | 0.805 | 0.914 | 2.746× | 3.119× | — |
| Hash::SHA256 | 0.452 | 1.473 | 1.379 | 3.259× | 3.055× | — |
| Json::Generate | 1.144 | 1.158 | 1.137 | 1.010× | 0.995× | — |
| Json::ParseDom | 1.246 | 1.187 | 1.185 | 0.953× | 0.946× | — |
| Json::ParseMapping | 1.190 | 1.136 | 1.127 | 0.961× | 0.947× | — |
| Matmul::Single | 1.386 | 1.386 | 1.385 | 1.001× | 0.999× | — |
| Matmul::T16 | 2.639 | 2.639 | 2.632 | 0.999× | 0.993× | — |
| Matmul::T4 | 1.353 | 1.353 | 1.354 | 1.000× | 1.001× | — |
| Matmul::T8 | 1.377 | 1.369 | 1.375 | 0.993× | 1.000× | — |
| Maze::AStar | 1.466 | 1.311 | 1.409 | 0.885× | 1.011× | gcc |
| Maze::BFS | 1.611 | 1.677 | 1.640 | 1.000× | 1.121× | gcc, clang |
| Maze::Generator | 1.296 | 1.369 | 1.308 | 1.051× | 1.038× | gcc |
| Sort::Merge | 0.855 | 1.127 | 1.025 | 1.314× | 1.203× | — |
| Sort::Quick | 1.312 | 1.232 | 1.250 | 0.939× | 0.955× | — |
| Sort::Self | 1.243 | 1.208 | 1.228 | 0.971× | 0.990× | — |
| Template::Parse | 1.406 | 1.640 | 1.409 | 1.054× | 1.115× | gcc, clang |
| Template::Regex | 1.458 | 1.546 | 1.583 | 0.989× | 1.167× | gcc |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 0.997×.
Compile clang A/A CPU ratio: 1.001×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.18.3 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52742335248)
