# index-cpp benchmarks

Compiler checkout: `2b1a413ea592a60797be842811b3263e8b78e471` · CPU: Intel(R) Xeon(R) 6975P-C

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.089× | 1.086× |
| Compile CPU | 6.451× | 5.217× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 597,512 | 305,426 | 235,112 |
| gcc | 540,112 | 280,921 | 486,076 |
| clang | 513,720 | 264,561 | 319,476 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 0.839 | 0.734 | 0.841 | 0.871× | 1.004× | — |
| Base64::Encode | 0.950 | 1.003 | 0.792 | 1.060× | 0.824× | — |
| Binarytrees::Arena | 2.075 | 2.008 | 2.119 | 0.947× | 1.022× | — |
| Binarytrees::Obj | 0.987 | 0.913 | 1.220 | 0.917× | 1.237× | gcc |
| Brainfuck::Array | 1.567 | 1.655 | 1.712 | 1.056× | 1.092× | — |
| Brainfuck::Recursion | 1.143 | 1.204 | 1.425 | 1.054× | 1.247× | — |
| CLBG::Fannkuchredux | 0.862 | 0.966 | 0.833 | 1.123× | 0.976× | — |
| CLBG::Mandelbrot | 0.983 | 0.980 | 0.972 | 0.996× | 0.989× | — |
| CLBG::Nbody | 0.659 | 0.624 | 0.636 | 0.946× | 0.964× | — |
| CLBG::Spectralnorm | 0.901 | 0.940 | 1.320 | 1.043× | 1.463× | — |
| CSV::Parse | 0.797 | 0.780 | 0.925 | 0.978× | 1.160× | — |
| Calculator::Ast | 0.848 | 0.818 | 0.826 | 0.976× | 0.982× | — |
| Calculator::Interpreter | 1.236 | 1.198 | 1.208 | 0.969× | 1.009× | clang |
| Compress::ArithDecode | 0.926 | 1.014 | 1.495 | 1.094× | 1.613× | — |
| Compress::ArithEncode | 1.020 | 1.000 | 1.077 | 0.981× | 1.055× | — |
| Compress::BWTDecode | 1.308 | 1.308 | 1.312 | 0.998× | 1.002× | — |
| Compress::BWTEncode | 0.784 | 0.780 | 0.925 | 0.996× | 1.174× | — |
| Compress::HuffDecode | 0.480 | 0.726 | 0.383 | 1.534× | 0.808× | — |
| Compress::HuffEncode | 0.839 | 0.933 | 0.833 | 1.107× | 0.991× | — |
| Compress::LZWDecode | 0.562 | 0.574 | 0.556 | 1.020× | 0.991× | — |
| Compress::LZWEncode | 0.962 | 0.948 | 0.956 | 0.984× | 0.995× | — |
| Distance::Jaro | 1.146 | 1.192 | 1.207 | 1.039× | 1.054× | — |
| Distance::NGram | 1.175 | 1.190 | 1.135 | 1.014× | 0.966× | — |
| Etc::CacheSimulation | 0.810 | 0.790 | 0.805 | 0.975× | 0.992× | — |
| Etc::GameOfLife | 1.109 | 1.135 | 1.099 | 1.020× | 0.996× | — |
| Etc::LogParser | 0.459 | 1.215 | 0.441 | 2.663× | 0.956× | gcc |
| Etc::NeuralNet | 0.789 | 0.727 | 0.711 | 0.923× | 0.901× | — |
| Etc::Sieve | 2.425 | 3.139 | 2.417 | 1.287× | 0.996× | — |
| Etc::TextRaytracer | 0.635 | 0.635 | 0.830 | 1.000× | 1.305× | — |
| Etc::Words | 0.927 | 0.897 | 0.911 | 0.970× | 0.982× | — |
| Graph::AStar | 1.024 | 1.223 | 1.061 | 1.185× | 1.039× | — |
| Graph::BFS | 0.919 | 0.914 | 0.914 | 0.961× | 1.022× | clang |
| Graph::DFS | 1.057 | 1.013 | 1.026 | 0.953× | 0.980× | — |
| Hash::CRC32 | 0.214 | 0.717 | 1.008 | 3.355× | 4.721× | — |
| Hash::SHA256 | 0.336 | 0.915 | 0.782 | 2.732× | 2.324× | — |
| Json::Generate | 0.852 | 0.861 | 0.859 | 1.011× | 1.008× | — |
| Json::ParseDom | 1.013 | 0.978 | 0.980 | 0.965× | 0.968× | — |
| Json::ParseMapping | 0.964 | 0.931 | 0.933 | 0.966× | 0.968× | — |
| Matmul::Single | 0.768 | 0.764 | 0.762 | 0.995× | 0.999× | — |
| Matmul::T16 | 1.623 | 1.628 | 1.625 | 1.004× | 1.002× | — |
| Matmul::T4 | 0.784 | 0.783 | 0.783 | 1.001× | 0.998× | — |
| Matmul::T8 | 0.831 | 0.835 | 0.834 | 1.006× | 0.996× | — |
| Maze::AStar | 1.225 | 1.219 | 1.104 | 0.999× | 0.954× | gcc, clang |
| Maze::BFS | 0.736 | 0.722 | 0.751 | 0.979× | 1.028× | — |
| Maze::Generator | 1.317 | 1.761 | 1.611 | 1.223× | 1.219× | — |
| Sort::Merge | 0.736 | 1.060 | 0.851 | 1.436× | 1.158× | — |
| Sort::Quick | 1.102 | 1.148 | 1.127 | 1.041× | 1.023× | — |
| Sort::Self | 1.191 | 1.087 | 1.105 | 0.912× | 0.929× | — |
| Template::Parse | 1.122 | 1.080 | 1.111 | 0.895× | 0.990× | clang |
| Template::Regex | 0.978 | 0.960 | 1.102 | 0.971× | 1.127× | — |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 0.994×.
Compile clang A/A CPU ratio: 1.002×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.17.1 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/52015012447)
