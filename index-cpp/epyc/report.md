# index-cpp benchmarks

Compiler checkout: `dd2aa5ce8f70f5ab30d7f8468790314a39af1058` · CPU: AMD EPYC 9V45 96-Core Processor

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.055× | 1.057× |
| Compile CPU | 6.540× | 5.445× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 597,512 | 304,530 | 235,134 |
| gcc | 540,112 | 280,921 | 486,046 |
| clang | 513,720 | 264,561 | 319,308 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 0.913 | 0.724 | 0.774 | 0.797× | 0.852× | gcc, clang |
| Base64::Encode | 0.982 | 0.937 | 0.722 | 0.947× | 0.720× | — |
| Binarytrees::Arena | 1.740 | 1.753 | 1.782 | 1.011× | 1.040× | — |
| Binarytrees::Obj | 0.736 | 0.673 | 0.792 | 0.929× | 1.082× | — |
| Brainfuck::Array | 1.074 | 1.490 | 1.331 | 1.397× | 1.201× | gcc, clang |
| Brainfuck::Recursion | 0.917 | 0.786 | 0.909 | 0.849× | 0.990× | gcc |
| CLBG::Fannkuchredux | 0.834 | 0.825 | 0.862 | 1.001× | 1.019× | — |
| CLBG::Mandelbrot | 0.923 | 0.901 | 0.937 | 0.987× | 1.021× | — |
| CLBG::Nbody | 0.671 | 0.674 | 0.679 | 1.018× | 1.021× | clang |
| CLBG::Spectralnorm | 0.702 | 0.759 | 1.099 | 1.089× | 1.550× | — |
| CSV::Parse | 0.647 | 0.635 | 0.684 | 0.982× | 1.032× | — |
| Calculator::Ast | 0.639 | 0.663 | 0.634 | 1.034× | 0.986× | gcc |
| Calculator::Interpreter | 0.976 | 1.002 | 1.010 | 0.962× | 1.059× | gcc, clang |
| Compress::ArithDecode | 0.725 | 0.706 | 1.304 | 0.984× | 1.775× | — |
| Compress::ArithEncode | 0.834 | 0.810 | 0.839 | 0.964× | 1.002× | clang |
| Compress::BWTDecode | 0.448 | 0.441 | 0.445 | 0.961× | 1.008× | — |
| Compress::BWTEncode | 0.662 | 0.649 | 0.777 | 0.976× | 1.159× | clang |
| Compress::HuffDecode | 0.315 | 0.405 | 0.280 | 1.293× | 0.890× | clang |
| Compress::HuffEncode | 0.532 | 0.541 | 0.742 | 1.028× | 1.380× | — |
| Compress::LZWDecode | 0.430 | 0.440 | 0.426 | 1.019× | 0.988× | clang |
| Compress::LZWEncode | 0.800 | 0.772 | 0.790 | 0.967× | 0.990× | clang |
| Distance::Jaro | 0.968 | 0.957 | 0.948 | 0.993× | 0.984× | — |
| Distance::NGram | 0.960 | 0.934 | 0.932 | 0.980× | 0.975× | clang |
| Etc::CacheSimulation | 0.682 | 0.624 | 0.677 | 0.923× | 0.992× | gcc |
| Etc::GameOfLife | 1.350 | 1.006 | 0.782 | 0.616× | 0.743× | gcc, clang |
| Etc::LogParser | 0.324 | 0.911 | 0.302 | 2.751× | 0.938× | clang |
| Etc::NeuralNet | 0.737 | 0.643 | 0.649 | 0.887× | 0.876× | clang |
| Etc::Sieve | 0.964 | 1.345 | 0.911 | 1.387× | 0.941× | — |
| Etc::TextRaytracer | 0.635 | 0.621 | 0.784 | 0.982× | 1.232× | gcc |
| Etc::Words | 0.783 | 0.744 | 0.790 | 0.959× | 1.021× | — |
| Graph::AStar | 1.002 | 1.158 | 1.005 | 1.162× | 1.002× | — |
| Graph::BFS | 1.382 | 1.483 | 1.247 | 1.007× | 0.891× | gcc, clang |
| Graph::DFS | 1.282 | 1.185 | 1.202 | 0.914× | 0.942× | clang |
| Hash::CRC32 | 0.225 | 0.613 | 0.705 | 2.750× | 3.099× | — |
| Hash::SHA256 | 0.498 | 0.962 | 0.999 | 1.943× | 2.001× | gcc |
| Json::Generate | 0.720 | 0.714 | 0.705 | 0.975× | 0.995× | clang |
| Json::ParseDom | 0.815 | 0.852 | 0.810 | 1.034× | 0.987× | — |
| Json::ParseMapping | 0.782 | 0.802 | 0.770 | 1.033× | 0.960× | gcc |
| Matmul::Single | 0.673 | 0.668 | 0.669 | 1.010× | 1.009× | clang |
| Matmul::T16 | 1.365 | 1.369 | 1.411 | 0.999× | 1.034× | gcc |
| Matmul::T4 | 0.673 | 0.670 | 0.670 | 1.003× | 0.993× | — |
| Matmul::T8 | 0.705 | 0.716 | 0.742 | 1.014× | 1.052× | gcc |
| Maze::AStar | 1.389 | 1.388 | 1.353 | 0.979× | 0.974× | gcc, clang |
| Maze::BFS | 1.238 | 1.247 | 1.109 | 0.970× | 0.928× | clang |
| Maze::Generator | 1.408 | 1.505 | 1.330 | 1.021× | 0.977× | gcc, clang |
| Sort::Merge | 0.680 | 0.984 | 0.728 | 1.446× | 1.082× | — |
| Sort::Quick | 1.173 | 1.123 | 1.138 | 0.941× | 0.973× | clang |
| Sort::Self | 1.123 | 1.084 | 1.101 | 0.961× | 0.972× | gcc, clang |
| Template::Parse | 1.137 | 1.542 | 1.028 | 1.040× | 1.161× | gcc, clang |
| Template::Regex | 1.079 | 1.247 | 1.075 | 0.998× | 1.149× | gcc, clang |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 1.001×.
Compile clang A/A CPU ratio: 0.972×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.17.1 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52069929121)
