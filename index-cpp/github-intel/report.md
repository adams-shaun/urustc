# index-cpp benchmarks

Compiler checkout: `b694319b623e849b9a72ef08e038bd536638455e` · CPU: Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.091× | 1.075× |
| Compile CPU | 6.447× | 5.379× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 584,288 | 301,330 | 235,090 |
| gcc | 540,112 | 280,921 | 486,012 |
| clang | 513,720 | 264,561 | 319,296 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 1.159 | 1.009 | 1.126 | 0.870× | 0.975× | — |
| Base64::Encode | 1.353 | 1.393 | 1.126 | 1.022× | 0.835× | — |
| Binarytrees::Arena | 2.099 | 2.144 | 2.188 | 1.019× | 1.051× | — |
| Binarytrees::Obj | 1.494 | 1.381 | 1.659 | 0.928× | 1.114× | — |
| Brainfuck::Array | 1.896 | 2.075 | 1.978 | 1.095× | 1.043× | — |
| Brainfuck::Recursion | 1.470 | 1.617 | 1.347 | 1.097× | 0.918× | — |
| CLBG::Fannkuchredux | 0.933 | 1.080 | 0.946 | 1.160× | 1.016× | — |
| CLBG::Mandelbrot | 1.636 | 1.643 | 1.654 | 1.005× | 1.011× | — |
| CLBG::Nbody | 0.933 | 0.882 | 0.903 | 0.945× | 0.967× | — |
| CLBG::Spectralnorm | 1.276 | 1.339 | 1.783 | 1.049× | 1.396× | — |
| CSV::Parse | 1.030 | 0.984 | 1.081 | 0.958× | 1.050× | clang |
| Calculator::Ast | 1.117 | 1.077 | 1.081 | 0.964× | 0.971× | clang |
| Calculator::Interpreter | 1.502 | 1.426 | 1.524 | 0.963× | 1.012× | gcc, clang |
| Compress::ArithDecode | 1.057 | 1.139 | 1.645 | 1.077× | 1.556× | — |
| Compress::ArithEncode | 1.211 | 1.189 | 1.253 | 0.980× | 1.035× | — |
| Compress::BWTDecode | 1.296 | 1.317 | 1.372 | 1.021× | 1.062× | — |
| Compress::BWTEncode | 1.093 | 1.056 | 1.172 | 0.962× | 1.074× | gcc |
| Compress::HuffDecode | 0.530 | 0.890 | 0.498 | 1.679× | 0.939× | gcc |
| Compress::HuffEncode | 0.903 | 0.996 | 1.082 | 1.101× | 1.199× | — |
| Compress::LZWDecode | 0.731 | 0.729 | 0.708 | 0.998× | 0.969× | clang |
| Compress::LZWEncode | 1.109 | 1.102 | 1.123 | 0.995× | 1.013× | — |
| Distance::Jaro | 1.276 | 1.288 | 1.290 | 1.009× | 1.010× | — |
| Distance::NGram | 1.406 | 1.407 | 1.361 | 1.000× | 0.968× | — |
| Etc::CacheSimulation | 1.018 | 0.984 | 1.022 | 0.965× | 1.004× | gcc |
| Etc::GameOfLife | 1.417 | 1.324 | 1.284 | 0.933× | 0.905× | gcc |
| Etc::LogParser | 0.599 | 1.384 | 0.567 | 2.318× | 0.948× | — |
| Etc::NeuralNet | 1.179 | 1.034 | 1.037 | 0.875× | 0.887× | — |
| Etc::Sieve | 2.476 | 3.163 | 2.498 | 1.277× | 1.010× | — |
| Etc::TextRaytracer | 0.996 | 0.994 | 1.206 | 0.999× | 1.210× | — |
| Etc::Words | 1.171 | 1.130 | 1.180 | 0.954× | 1.015× | — |
| Graph::AStar | 0.944 | 1.113 | 0.980 | 1.177× | 1.038× | — |
| Graph::BFS | 0.859 | 0.877 | 0.863 | 1.021× | 1.006× | — |
| Graph::DFS | 1.050 | 1.010 | 1.014 | 0.963× | 0.964× | — |
| Hash::CRC32 | 0.245 | 0.865 | 0.957 | 3.531× | 3.906× | — |
| Hash::SHA256 | 0.414 | 1.357 | 1.250 | 3.275× | 3.022× | — |
| Json::Generate | 1.130 | 1.128 | 1.127 | 1.003× | 0.996× | — |
| Json::ParseDom | 1.293 | 1.262 | 1.253 | 0.981× | 0.979× | gcc, clang |
| Json::ParseMapping | 1.230 | 1.204 | 1.196 | 0.984× | 0.974× | gcc, clang |
| Matmul::Single | 1.642 | 1.650 | 1.637 | 1.005× | 0.998× | — |
| Matmul::T16 | 3.191 | 3.183 | 3.204 | 0.994× | 1.005× | — |
| Matmul::T4 | 1.644 | 1.637 | 1.637 | 0.997× | 0.996× | — |
| Matmul::T8 | 1.675 | 1.675 | 1.680 | 1.001× | 1.003× | — |
| Maze::AStar | 1.433 | 1.300 | 1.353 | 0.929× | 0.952× | gcc, clang |
| Maze::BFS | 1.036 | 0.992 | 1.049 | 1.019× | 1.041× | gcc, clang |
| Maze::Generator | 1.268 | 1.293 | 1.292 | 1.021× | 1.020× | clang |
| Sort::Merge | 0.848 | 1.192 | 0.974 | 1.405× | 1.147× | — |
| Sort::Quick | 1.311 | 1.324 | 1.308 | 1.011× | 0.998× | — |
| Sort::Self | 1.345 | 1.288 | 1.281 | 0.958× | 0.953× | — |
| Template::Parse | 1.282 | 1.349 | 1.323 | 1.034× | 1.048× | gcc, clang |
| Template::Regex | 1.246 | 1.250 | 1.425 | 1.008× | 1.137× | gcc |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 0.996×.
Compile clang A/A CPU ratio: 0.995×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.18.5 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52804612523)
