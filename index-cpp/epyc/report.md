# index-cpp benchmarks

Compiler checkout: `42e8d622e1e56249f513ef5869c2fdfe64e2f1a9` · CPU: AMD EPYC 9V74 80-Core Processor

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.061× | 1.057× |
| Compile CPU | 6.654× | 5.641× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 597,512 | 304,530 | 235,174 |
| gcc | 540,112 | 280,921 | 485,984 |
| clang | 513,720 | 264,561 | 319,228 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 1.216 | 0.961 | 1.002 | 0.791× | 0.825× | — |
| Base64::Encode | 1.404 | 1.216 | 1.017 | 0.863× | 0.725× | — |
| Binarytrees::Arena | 2.130 | 2.179 | 2.159 | 1.023× | 1.014× | — |
| Binarytrees::Obj | 2.152 | 2.075 | 2.118 | 0.966× | 0.998× | — |
| Brainfuck::Array | 2.104 | 2.141 | 1.652 | 1.044× | 0.761× | gcc, clang |
| Brainfuck::Recursion | 1.011 | 1.176 | 1.148 | 1.166× | 1.150× | gcc, clang |
| CLBG::Fannkuchredux | 0.912 | 0.972 | 0.913 | 1.052× | 0.993× | — |
| CLBG::Mandelbrot | 1.232 | 1.171 | 1.115 | 0.950× | 0.905× | — |
| CLBG::Nbody | 0.890 | 0.891 | 0.895 | 1.002× | 1.005× | — |
| CLBG::Spectralnorm | 0.893 | 0.927 | 1.577 | 1.037× | 1.766× | — |
| CSV::Parse | 0.869 | 0.827 | 0.904 | 0.955× | 1.044× | — |
| Calculator::Ast | 0.789 | 0.750 | 0.790 | 0.952× | 1.006× | — |
| Calculator::Interpreter | 1.314 | 1.197 | 1.335 | 0.885× | 1.054× | gcc |
| Compress::ArithDecode | 0.846 | 0.812 | 1.396 | 0.960× | 1.651× | — |
| Compress::ArithEncode | 0.883 | 0.855 | 0.952 | 0.968× | 1.076× | — |
| Compress::BWTDecode | 0.548 | 0.543 | 0.562 | 0.990× | 1.031× | — |
| Compress::BWTEncode | 0.905 | 0.857 | 0.984 | 0.944× | 1.089× | — |
| Compress::HuffDecode | 0.473 | 0.598 | 0.413 | 1.256× | 0.873× | — |
| Compress::HuffEncode | 0.726 | 0.775 | 0.917 | 1.068× | 1.264× | — |
| Compress::LZWDecode | 0.596 | 0.627 | 0.566 | 1.048× | 0.955× | — |
| Compress::LZWEncode | 0.998 | 0.979 | 0.996 | 0.980× | 0.997× | — |
| Distance::Jaro | 1.064 | 1.050 | 0.978 | 0.987× | 0.919× | — |
| Distance::NGram | 1.102 | 1.073 | 1.052 | 0.975× | 0.956× | — |
| Etc::CacheSimulation | 0.889 | 0.877 | 0.895 | 0.987× | 1.001× | — |
| Etc::GameOfLife | 1.423 | 1.394 | 1.244 | 0.866× | 0.978× | gcc, clang |
| Etc::LogParser | 0.543 | 1.700 | 0.510 | 3.112× | 0.971× | clang |
| Etc::NeuralNet | 0.970 | 0.944 | 0.826 | 0.883× | 0.862× | gcc, clang |
| Etc::Sieve | 1.183 | 1.567 | 1.193 | 1.323× | 1.009× | — |
| Etc::TextRaytracer | 0.831 | 0.882 | 1.061 | 1.063× | 1.280× | — |
| Etc::Words | 1.008 | 0.972 | 1.014 | 0.958× | 1.007× | gcc |
| Graph::AStar | 1.040 | 1.250 | 1.031 | 1.204× | 0.987× | — |
| Graph::BFS | 1.722 | 1.372 | 1.249 | 0.795× | 0.729× | gcc |
| Graph::DFS | 1.317 | 1.236 | 1.261 | 0.938× | 0.959× | — |
| Hash::CRC32 | 0.257 | 0.706 | 0.802 | 2.747× | 3.121× | — |
| Hash::SHA256 | 0.383 | 1.171 | 1.176 | 3.054× | 3.070× | — |
| Json::Generate | 0.782 | 0.778 | 0.788 | 0.994× | 1.008× | — |
| Json::ParseDom | 0.955 | 0.927 | 0.902 | 0.966× | 0.953× | — |
| Json::ParseMapping | 0.911 | 0.889 | 0.865 | 0.974× | 0.958× | — |
| Matmul::Single | 1.188 | 1.185 | 1.186 | 0.998× | 0.998× | — |
| Matmul::T16 | 2.329 | 2.346 | 2.318 | 1.005× | 0.996× | — |
| Matmul::T4 | 1.164 | 1.168 | 1.163 | 1.004× | 0.999× | — |
| Matmul::T8 | 1.203 | 1.205 | 1.200 | 1.002× | 0.997× | — |
| Maze::AStar | 1.401 | 1.356 | 1.551 | 0.952× | 1.130× | clang |
| Maze::BFS | 1.335 | 1.329 | 1.335 | 0.986× | 1.015× | clang |
| Maze::Generator | 1.346 | 1.384 | 1.389 | 1.010× | 1.029× | — |
| Sort::Merge | 0.738 | 0.989 | 0.880 | 1.337× | 1.193× | — |
| Sort::Quick | 1.123 | 1.087 | 1.101 | 0.968× | 0.980× | — |
| Sort::Self | 1.064 | 1.042 | 1.058 | 0.979× | 0.994× | — |
| Template::Parse | 1.594 | 1.577 | 1.482 | 0.894× | 0.943× | gcc, clang |
| Template::Regex | 1.312 | 1.387 | 1.392 | 1.011× | 1.101× | gcc, clang |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 0.990×.
Compile clang A/A CPU ratio: 1.001×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.17.1 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52090319098)
