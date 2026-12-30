# index-cpp benchmarks

Compiler checkout: `67b440b2930d9ee9b43ea74ee46c555391854029` · CPU: Intel(R) Xeon(R) 6975P-C

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.096× | 1.082× |
| Compile CPU | 6.403× | 5.185× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 584,288 | 301,330 | 234,974 |
| gcc | 540,112 | 280,921 | 486,034 |
| clang | 513,720 | 264,561 | 319,282 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 0.835 | 0.732 | 0.836 | 0.876× | 1.002× | — |
| Base64::Encode | 0.962 | 1.002 | 0.788 | 1.042× | 0.835× | — |
| Binarytrees::Arena | 1.968 | 1.910 | 2.084 | 0.995× | 1.026× | gcc, clang |
| Binarytrees::Obj | 0.917 | 0.861 | 1.203 | 0.950× | 1.286× | gcc, clang |
| Brainfuck::Array | 1.569 | 1.661 | 1.708 | 1.057× | 1.085× | — |
| Brainfuck::Recursion | 1.180 | 1.202 | 1.422 | 1.018× | 1.204× | — |
| CLBG::Fannkuchredux | 0.863 | 0.965 | 0.834 | 1.108× | 0.967× | — |
| CLBG::Mandelbrot | 0.974 | 0.980 | 0.973 | 1.007× | 0.999× | — |
| CLBG::Nbody | 0.659 | 0.625 | 0.635 | 0.946× | 0.964× | — |
| CLBG::Spectralnorm | 0.903 | 0.939 | 1.319 | 1.040× | 1.461× | — |
| CSV::Parse | 0.840 | 0.782 | 0.923 | 0.932× | 1.098× | — |
| Calculator::Ast | 0.823 | 0.810 | 0.818 | 0.971× | 0.967× | clang |
| Calculator::Interpreter | 1.189 | 1.148 | 1.202 | 0.985× | 1.026× | gcc |
| Compress::ArithDecode | 0.931 | 1.014 | 1.492 | 1.089× | 1.604× | — |
| Compress::ArithEncode | 1.054 | 0.999 | 1.075 | 0.947× | 1.027× | — |
| Compress::BWTDecode | 1.305 | 1.304 | 1.308 | 1.000× | 1.001× | — |
| Compress::BWTEncode | 0.790 | 0.782 | 0.922 | 0.988× | 1.171× | — |
| Compress::HuffDecode | 0.393 | 0.730 | 0.389 | 1.885× | 0.985× | — |
| Compress::HuffEncode | 0.772 | 0.931 | 0.832 | 1.208× | 1.080× | — |
| Compress::LZWDecode | 0.565 | 0.574 | 0.550 | 1.014× | 0.980× | — |
| Compress::LZWEncode | 0.958 | 0.948 | 0.953 | 0.990× | 0.996× | — |
| Distance::Jaro | 1.163 | 1.192 | 1.207 | 1.024× | 1.038× | — |
| Distance::NGram | 1.167 | 1.189 | 1.129 | 1.018× | 0.967× | — |
| Etc::CacheSimulation | 0.810 | 0.790 | 0.806 | 0.975× | 0.994× | — |
| Etc::GameOfLife | 1.113 | 1.138 | 1.099 | 1.025× | 0.986× | — |
| Etc::LogParser | 0.458 | 1.173 | 0.440 | 2.514× | 0.960× | — |
| Etc::NeuralNet | 0.810 | 0.728 | 0.710 | 0.897× | 0.873× | — |
| Etc::Sieve | 2.431 | 3.134 | 2.411 | 1.292× | 0.987× | — |
| Etc::TextRaytracer | 0.633 | 0.633 | 0.828 | 1.001× | 1.309× | — |
| Etc::Words | 0.919 | 0.893 | 0.909 | 0.972× | 0.986× | gcc |
| Graph::AStar | 1.002 | 1.208 | 0.986 | 1.174× | 0.982× | gcc, clang |
| Graph::BFS | 0.734 | 0.871 | 0.711 | 1.123× | 0.920× | gcc, clang |
| Graph::DFS | 1.023 | 1.001 | 0.969 | 0.958× | 0.950× | gcc, clang |
| Hash::CRC32 | 0.213 | 0.717 | 1.006 | 3.366× | 4.710× | — |
| Hash::SHA256 | 0.360 | 0.915 | 0.780 | 2.540× | 2.162× | — |
| Json::Generate | 0.851 | 0.860 | 0.857 | 1.012× | 1.004× | — |
| Json::ParseDom | 1.017 | 0.974 | 0.977 | 0.956× | 0.962× | — |
| Json::ParseMapping | 0.968 | 0.928 | 0.931 | 0.956× | 0.964× | — |
| Matmul::Single | 0.766 | 0.758 | 0.754 | 1.001× | 0.990× | — |
| Matmul::T16 | 1.643 | 1.642 | 1.648 | 1.006× | 1.005× | — |
| Matmul::T4 | 0.782 | 0.784 | 0.780 | 0.999× | 0.998× | — |
| Matmul::T8 | 0.839 | 0.843 | 0.846 | 1.013× | 1.007× | gcc |
| Maze::AStar | 1.034 | 0.905 | 1.054 | 0.913× | 0.898× | gcc, clang |
| Maze::BFS | 0.718 | 0.714 | 0.769 | 1.004× | 1.060× | gcc |
| Maze::Generator | 1.153 | 1.620 | 1.443 | 1.231× | 1.140× | clang |
| Sort::Merge | 0.735 | 1.058 | 0.849 | 1.439× | 1.154× | — |
| Sort::Quick | 1.100 | 1.147 | 1.124 | 1.043× | 1.022× | — |
| Sort::Self | 1.155 | 1.086 | 1.101 | 0.941× | 0.954× | — |
| Template::Parse | 1.155 | 1.067 | 1.104 | 0.940× | 0.952× | gcc |
| Template::Regex | 0.923 | 0.954 | 1.108 | 1.038× | 1.182× | — |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 0.998×.
Compile clang A/A CPU ratio: 1.001×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.18.3 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52654266994)
