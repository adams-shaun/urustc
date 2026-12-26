# index-cpp benchmarks

Compiler checkout: `bba7755388487c5b67c5098b65f56a3eace2b669` · CPU: INTEL(R) XEON(R) PLATINUM 8573C

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.094× | 1.087× |
| Compile CPU | 6.372× | 5.192× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 597,512 | 305,426 | 235,126 |
| gcc | 540,112 | 280,921 | 485,940 |
| clang | 513,720 | 264,561 | 319,234 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 1.172 | 0.997 | 1.117 | 0.853× | 0.933× | clang |
| Base64::Encode | 1.315 | 1.324 | 1.127 | 0.996× | 0.844× | gcc, clang |
| Binarytrees::Arena | 2.584 | 2.331 | 2.627 | 0.905× | 1.016× | — |
| Binarytrees::Obj | 1.254 | 1.198 | 1.704 | 0.956× | 1.348× | clang |
| Brainfuck::Array | 2.099 | 2.380 | 2.216 | 1.131× | 1.053× | — |
| Brainfuck::Recursion | 1.458 | 1.548 | 1.480 | 1.064× | 1.009× | — |
| CLBG::Fannkuchredux | 1.137 | 1.297 | 1.095 | 1.146× | 0.963× | — |
| CLBG::Mandelbrot | 1.329 | 1.347 | 1.335 | 1.012× | 1.003× | — |
| CLBG::Nbody | 0.869 | 0.835 | 0.854 | 0.955× | 0.983× | — |
| CLBG::Spectralnorm | 1.163 | 1.208 | 1.688 | 1.039× | 1.453× | — |
| CSV::Parse | 1.091 | 1.062 | 1.184 | 0.977× | 1.090× | — |
| Calculator::Ast | 1.119 | 1.123 | 1.116 | 0.999× | 0.995× | — |
| Calculator::Interpreter | 1.611 | 1.601 | 1.643 | 0.982× | 1.003× | gcc, clang |
| Compress::ArithDecode | 1.184 | 1.303 | 1.925 | 1.100× | 1.632× | — |
| Compress::ArithEncode | 1.327 | 1.297 | 1.397 | 0.979× | 1.058× | — |
| Compress::BWTDecode | 1.646 | 1.643 | 1.657 | 0.997× | 1.008× | — |
| Compress::BWTEncode | 1.039 | 1.010 | 1.191 | 0.969× | 1.142× | — |
| Compress::HuffDecode | 0.612 | 0.938 | 0.493 | 1.529× | 0.812× | clang |
| Compress::HuffEncode | 1.091 | 1.273 | 1.063 | 1.170× | 0.976× | — |
| Compress::LZWDecode | 0.763 | 0.772 | 0.750 | 1.014× | 0.987× | — |
| Compress::LZWEncode | 1.234 | 1.224 | 1.225 | 0.994× | 0.996× | — |
| Distance::Jaro | 1.593 | 1.583 | 1.725 | 0.992× | 1.082× | — |
| Distance::NGram | 1.531 | 1.561 | 1.473 | 1.019× | 0.964× | — |
| Etc::CacheSimulation | 1.060 | 1.034 | 1.066 | 0.975× | 1.004× | — |
| Etc::GameOfLife | 1.323 | 1.353 | 1.324 | 1.028× | 1.007× | — |
| Etc::LogParser | 0.641 | 1.510 | 0.623 | 2.334× | 0.977× | gcc |
| Etc::NeuralNet | 1.029 | 0.940 | 0.931 | 0.912× | 0.906× | gcc |
| Etc::Sieve | 2.717 | 3.606 | 2.685 | 1.326× | 0.987× | — |
| Etc::TextRaytracer | 0.839 | 0.839 | 1.095 | 1.001× | 1.309× | — |
| Etc::Words | 1.179 | 1.136 | 1.176 | 0.964× | 1.002× | — |
| Graph::AStar | 1.184 | 1.409 | 1.216 | 1.187× | 1.023× | — |
| Graph::BFS | 1.017 | 1.030 | 1.026 | 1.015× | 1.014× | — |
| Graph::DFS | 1.204 | 1.152 | 1.191 | 0.955× | 0.983× | — |
| Hash::CRC32 | 0.274 | 0.915 | 1.278 | 3.333× | 4.672× | — |
| Hash::SHA256 | 0.442 | 1.328 | 1.107 | 2.999× | 2.503× | — |
| Json::Generate | 1.152 | 1.168 | 1.161 | 1.012× | 1.009× | — |
| Json::ParseDom | 1.351 | 1.316 | 1.310 | 0.971× | 0.968× | clang |
| Json::ParseMapping | 1.288 | 1.252 | 1.256 | 0.970× | 0.971× | clang |
| Matmul::Single | 0.927 | 0.948 | 0.933 | 1.018× | 1.002× | — |
| Matmul::T16 | 1.893 | 1.923 | 1.928 | 1.016× | 1.011× | — |
| Matmul::T4 | 0.954 | 0.957 | 0.956 | 1.001× | 0.998× | — |
| Matmul::T8 | 0.996 | 1.000 | 1.003 | 0.999× | 1.002× | — |
| Maze::AStar | 1.685 | 1.825 | 1.922 | 1.088× | 1.134× | gcc, clang |
| Maze::BFS | 1.247 | 1.312 | 1.444 | 1.047× | 1.108× | gcc |
| Maze::Generator | 1.715 | 1.942 | 1.913 | 1.123× | 1.105× | — |
| Sort::Merge | 0.937 | 1.385 | 1.091 | 1.487× | 1.167× | — |
| Sort::Quick | 1.490 | 1.505 | 1.470 | 1.017× | 0.987× | — |
| Sort::Self | 1.559 | 1.420 | 1.450 | 0.909× | 0.931× | — |
| Template::Parse | 1.796 | 1.784 | 1.929 | 0.929× | 1.046× | gcc, clang |
| Template::Regex | 1.541 | 1.478 | 1.777 | 0.947× | 1.125× | gcc, clang |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 0.991×.
Compile clang A/A CPU ratio: 1.007×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.17.1 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52006526969)
