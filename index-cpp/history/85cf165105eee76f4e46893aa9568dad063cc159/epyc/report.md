# index-cpp benchmarks

Compiler checkout: `85cf165105eee76f4e46893aa9568dad063cc159` · CPU: AMD EPYC 9V74 80-Core Processor

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.070× | 1.066× |
| Compile CPU | 6.545× | 5.490× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 597,512 | 304,530 | 234,256 |
| gcc | 540,112 | 280,921 | 486,096 |
| clang | 513,720 | 264,561 | 319,318 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 1.214 | 0.957 | 1.000 | 0.788× | 0.824× | — |
| Base64::Encode | 1.397 | 1.205 | 1.020 | 0.864× | 0.735× | — |
| Binarytrees::Arena | 2.117 | 2.171 | 2.150 | 1.022× | 1.016× | — |
| Binarytrees::Obj | 2.063 | 1.938 | 2.073 | 0.938× | 1.039× | gcc, clang |
| Brainfuck::Array | 2.103 | 2.139 | 1.542 | 1.015× | 0.728× | — |
| Brainfuck::Recursion | 1.010 | 1.176 | 1.147 | 1.167× | 1.117× | — |
| CLBG::Fannkuchredux | 0.912 | 0.976 | 0.890 | 1.062× | 0.976× | — |
| CLBG::Mandelbrot | 1.233 | 1.171 | 1.115 | 0.949× | 0.905× | — |
| CLBG::Nbody | 0.890 | 0.891 | 0.895 | 1.002× | 1.006× | — |
| CLBG::Spectralnorm | 0.892 | 0.927 | 1.578 | 1.039× | 1.768× | — |
| CSV::Parse | 0.870 | 0.825 | 0.903 | 0.947× | 1.039× | — |
| Calculator::Ast | 0.792 | 0.750 | 0.800 | 0.941× | 1.009× | — |
| Calculator::Interpreter | 1.313 | 1.201 | 1.325 | 0.938× | 1.020× | gcc |
| Compress::ArithDecode | 0.847 | 0.814 | 1.396 | 0.962× | 1.649× | — |
| Compress::ArithEncode | 0.884 | 0.855 | 0.952 | 0.968× | 1.077× | — |
| Compress::BWTDecode | 0.545 | 0.542 | 0.560 | 0.992× | 1.032× | — |
| Compress::BWTEncode | 0.902 | 0.855 | 0.984 | 0.948× | 1.092× | — |
| Compress::HuffDecode | 0.474 | 0.597 | 0.413 | 1.260× | 0.874× | — |
| Compress::HuffEncode | 0.726 | 0.776 | 0.917 | 1.068× | 1.263× | — |
| Compress::LZWDecode | 0.594 | 0.637 | 0.568 | 1.075× | 0.956× | — |
| Compress::LZWEncode | 0.995 | 0.980 | 0.996 | 0.984× | 1.001× | — |
| Distance::Jaro | 1.063 | 1.051 | 0.978 | 0.988× | 0.920× | — |
| Distance::NGram | 1.101 | 1.075 | 1.051 | 0.975× | 0.957× | — |
| Etc::CacheSimulation | 0.885 | 0.877 | 0.891 | 0.996× | 1.004× | — |
| Etc::GameOfLife | 1.360 | 1.358 | 1.456 | 0.978× | 1.074× | clang |
| Etc::LogParser | 0.540 | 1.782 | 0.523 | 3.335× | 0.973× | clang |
| Etc::NeuralNet | 0.962 | 0.836 | 0.825 | 0.870× | 0.911× | — |
| Etc::Sieve | 1.179 | 1.562 | 1.190 | 1.326× | 1.009× | — |
| Etc::TextRaytracer | 0.831 | 0.881 | 1.059 | 1.059× | 1.275× | — |
| Etc::Words | 1.008 | 0.967 | 1.012 | 0.966× | 1.007× | — |
| Graph::AStar | 1.039 | 1.243 | 1.025 | 1.203× | 0.983× | gcc |
| Graph::BFS | 1.723 | 1.362 | 1.253 | 0.788× | 0.724× | gcc, clang |
| Graph::DFS | 1.312 | 1.236 | 1.261 | 0.945× | 0.954× | gcc |
| Hash::CRC32 | 0.257 | 0.706 | 0.802 | 2.747× | 3.121× | — |
| Hash::SHA256 | 0.384 | 1.169 | 1.177 | 3.051× | 3.074× | — |
| Json::Generate | 0.782 | 0.786 | 0.787 | 1.001× | 1.009× | — |
| Json::ParseDom | 0.951 | 0.934 | 0.909 | 0.980× | 0.955× | — |
| Json::ParseMapping | 0.907 | 0.881 | 0.863 | 0.971× | 0.963× | — |
| Matmul::Single | 1.184 | 1.188 | 1.187 | 1.002× | 1.002× | — |
| Matmul::T16 | 2.319 | 2.312 | 2.324 | 0.991× | 1.008× | — |
| Matmul::T4 | 1.164 | 1.168 | 1.163 | 1.004× | 1.000× | — |
| Matmul::T8 | 1.202 | 1.205 | 1.201 | 1.005× | 0.996× | — |
| Maze::AStar | 1.391 | 1.325 | 1.574 | 0.957× | 1.126× | gcc, clang |
| Maze::BFS | 1.296 | 1.317 | 1.341 | 1.008× | 1.027× | gcc |
| Maze::Generator | 1.337 | 1.388 | 1.378 | 1.032× | 1.022× | — |
| Sort::Merge | 0.738 | 0.988 | 0.879 | 1.344× | 1.192× | — |
| Sort::Quick | 1.123 | 1.087 | 1.100 | 0.968× | 0.980× | — |
| Sort::Self | 1.063 | 1.041 | 1.058 | 0.978× | 0.995× | — |
| Template::Parse | 1.389 | 1.453 | 1.599 | 0.973× | 1.180× | gcc, clang |
| Template::Regex | 1.212 | 1.344 | 1.472 | 1.061× | 1.213× | gcc, clang |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 1.005×.
Compile clang A/A CPU ratio: 0.995×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.18.0 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52360571449)
