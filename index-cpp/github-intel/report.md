# index-cpp benchmarks

Compiler checkout: `a39549a7aade6387ab8cecca346ec5859ebbf656` · CPU: Intel(R) Xeon(R) 6975P-C

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.098× | 1.088× |
| Compile CPU | 6.623× | 5.373× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 593,296 | 301,394 | 234,438 |
| gcc | 540,112 | 280,921 | 486,044 |
| clang | 513,720 | 264,561 | 319,312 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 0.837 | 0.732 | 0.835 | 0.875× | 1.001× | — |
| Base64::Encode | 0.946 | 1.000 | 0.787 | 1.061× | 0.819× | — |
| Binarytrees::Arena | 2.028 | 2.069 | 2.035 | 0.984× | 1.056× | gcc |
| Binarytrees::Obj | 0.935 | 0.939 | 1.177 | 0.961× | 1.338× | clang |
| Brainfuck::Array | 1.567 | 1.656 | 1.705 | 1.058× | 1.085× | — |
| Brainfuck::Recursion | 1.181 | 1.200 | 1.422 | 1.021× | 1.203× | — |
| CLBG::Fannkuchredux | 0.862 | 0.984 | 0.832 | 1.128× | 0.965× | — |
| CLBG::Mandelbrot | 0.974 | 0.980 | 0.972 | 1.008× | 0.998× | — |
| CLBG::Nbody | 0.659 | 0.624 | 0.636 | 0.945× | 0.964× | — |
| CLBG::Spectralnorm | 0.904 | 0.939 | 1.318 | 1.038× | 1.460× | — |
| CSV::Parse | 0.855 | 0.782 | 0.923 | 0.916× | 1.097× | — |
| Calculator::Ast | 0.804 | 0.834 | 0.782 | 0.990× | 0.977× | clang |
| Calculator::Interpreter | 1.153 | 1.232 | 1.139 | 0.992× | 1.021× | gcc, clang |
| Compress::ArithDecode | 0.927 | 1.014 | 1.493 | 1.093× | 1.614× | — |
| Compress::ArithEncode | 1.019 | 0.998 | 1.075 | 0.980× | 1.052× | — |
| Compress::BWTDecode | 1.303 | 1.303 | 1.305 | 0.999× | 1.002× | — |
| Compress::BWTEncode | 0.788 | 0.778 | 0.921 | 0.987× | 1.170× | — |
| Compress::HuffDecode | 0.385 | 0.728 | 0.387 | 1.889× | 1.003× | — |
| Compress::HuffEncode | 0.796 | 0.933 | 0.831 | 1.171× | 1.057× | — |
| Compress::LZWDecode | 0.560 | 0.569 | 0.548 | 1.010× | 0.976× | — |
| Compress::LZWEncode | 0.959 | 0.946 | 0.954 | 0.985× | 0.998× | — |
| Distance::Jaro | 1.132 | 1.191 | 1.206 | 1.051× | 1.064× | — |
| Distance::NGram | 1.172 | 1.189 | 1.131 | 1.015× | 0.965× | — |
| Etc::CacheSimulation | 0.811 | 0.790 | 0.806 | 0.975× | 0.995× | — |
| Etc::GameOfLife | 1.112 | 1.150 | 1.099 | 1.037× | 0.990× | — |
| Etc::LogParser | 0.464 | 1.202 | 0.441 | 2.533× | 0.951× | clang |
| Etc::NeuralNet | 0.803 | 0.728 | 0.710 | 0.905× | 0.884× | — |
| Etc::Sieve | 2.421 | 3.128 | 2.387 | 1.294× | 0.990× | — |
| Etc::TextRaytracer | 0.635 | 0.637 | 0.829 | 1.002× | 1.304× | — |
| Etc::Words | 0.919 | 0.895 | 0.909 | 0.976× | 0.991× | — |
| Graph::AStar | 1.012 | 1.222 | 1.025 | 1.202× | 1.018× | — |
| Graph::BFS | 0.746 | 0.921 | 0.678 | 1.019× | 1.040× | clang |
| Graph::DFS | 1.004 | 1.012 | 0.981 | 0.977× | 1.016× | clang |
| Hash::CRC32 | 0.213 | 0.717 | 1.006 | 3.358× | 4.721× | — |
| Hash::SHA256 | 0.360 | 0.917 | 0.780 | 2.540× | 2.162× | — |
| Json::Generate | 0.855 | 0.860 | 0.854 | 1.004× | 0.999× | clang |
| Json::ParseDom | 1.004 | 0.974 | 0.975 | 0.972× | 0.971× | — |
| Json::ParseMapping | 0.957 | 0.926 | 0.929 | 0.969× | 0.971× | — |
| Matmul::Single | 0.762 | 0.756 | 0.759 | 0.991× | 1.008× | — |
| Matmul::T16 | 1.615 | 1.629 | 1.611 | 1.011× | 0.996× | — |
| Matmul::T4 | 0.780 | 0.778 | 0.778 | 0.997× | 0.999× | — |
| Matmul::T8 | 0.837 | 0.831 | 0.837 | 0.995× | 1.013× | — |
| Maze::AStar | 1.196 | 1.277 | 0.823 | 0.906× | 0.728× | gcc, clang |
| Maze::BFS | 0.717 | 0.720 | 0.739 | 1.056× | 1.037× | gcc, clang |
| Maze::Generator | 1.272 | 1.808 | 1.264 | 1.270× | 1.308× | gcc, clang |
| Sort::Merge | 0.735 | 1.056 | 0.849 | 1.438× | 1.155× | — |
| Sort::Quick | 1.101 | 1.148 | 1.123 | 1.043× | 1.021× | — |
| Sort::Self | 1.152 | 1.086 | 1.101 | 0.941× | 0.956× | — |
| Template::Parse | 1.101 | 1.076 | 1.081 | 0.940× | 0.996× | gcc |
| Template::Regex | 0.946 | 0.956 | 1.091 | 0.999× | 1.149× | — |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 0.996×.
Compile clang A/A CPU ratio: 0.991×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.18.1 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52452491253)
