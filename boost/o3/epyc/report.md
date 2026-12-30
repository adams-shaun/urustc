# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 41.890s | 3.159× | 3.235× | 2.124s | 1.076× | 0.951× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 128.409s | 5.015× | 4.472× | 0.243s | 1.042× | 0.978× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 93.378s | 5.680× | 4.137× | 1.904s | 0.847× | 0.832× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 7.331s | 2.711× | 2.813× | 0.069s | 0.974× | 0.946× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 50.593s | 2.620× | 2.972× | 0.321s | 1.014× | 0.951× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 55.078s | 6.679× | 4.875× | 1.670s | 0.931× | 1.079× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 34.694s | 5.366× | 3.447× | 0.311s | 1.075× | 1.098× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 11.921s | 2.435× | 2.784× | 0.014s | 1.049× | 1.089× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 7.769s | 2.910× | 3.003× | 0.060s | 1.040× | 1.021× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 11.219s | 2.932× | 2.940× | 0.065s | 1.021× | 0.969× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 28.814s | 2.841× | 3.091× | 0.232s | 1.032× | 0.950× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 11.883s | 3.934× | 3.795× | 0.012s | 1.065× | 1.027× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 27.497s | 5.476× | 4.459× | 0.125s | 0.979× | 0.956× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 28.825s | 3.176× | 5.114× | 0.284s | 1.024× | 1.008× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 13.594s | 3.573× | 3.252× | 0.529s | 1.006× | 0.993× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 31.517s | 3.033× | 4.008× | 0.087s | 1.043× | 0.949× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 57.018s | 4.811× | 4.030× | 0.138s | 1.097× | 0.982× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.008× | 1.009×, 1.007× | 1.005× |
| clang | 1.000× | 0.995×, 1.005× | 0.989× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52744780904).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/52744780904)
