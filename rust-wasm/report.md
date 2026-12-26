# Compiling and running programs of well-known crates for WASI: hosts

Each host retains its last measurement. Compare the CPU model and measured commit.

| Host | CPU | Measured compiler | Report |
|---|---|---|---|
| EPYC (CI) | AMD EPYC 7763 64-Core Processor | `bba775538` | [Results](epyc/report.md) |
| Intel (CI) | INTEL(R) XEON(R) PLATINUM 8573C | `2b1a413ea` | [Results](github-intel/report.md) |
