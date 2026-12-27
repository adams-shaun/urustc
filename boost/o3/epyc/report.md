# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 69.619s | 3.121× | 3.960× | 3.258s | 1.085× | 0.943× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 207.371s | 4.833× | 5.452× | 0.281s | 1.059× | 1.055× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 142.593s | 5.845× | 4.772× | 2.571s | 0.976× | 1.000× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 11.985s | 2.820× | 3.660× | 0.080s | 1.036× | 1.041× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 87.776s | 2.615× | 3.598× | 0.384s | 1.041× | 1.015× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 89.346s | 6.431× | 5.341× | 3.152s | 0.842× | 1.179× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 60.305s | 5.152× | 4.028× | 0.388s | 1.044× | 1.111× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 21.482s | 2.355× | 3.325× | 0.018s | 1.047× | 1.150× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 13.877s | 2.816× | 3.586× | 0.077s | 1.006× | 1.005× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 19.387s | 2.903× | 3.526× | 0.084s | 0.990× | 1.012× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 50.606s | 2.791× | 4.009× | 0.323s | 0.961× | 0.931× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 19.943s | 3.735× | 4.384× | 0.016s | 0.972× | 0.945× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 46.158s | 5.058× | 4.902× | 0.172s | 0.917× | 0.931× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 53.902s | 3.190× | 6.553× | 0.349s | 1.030× | 1.055× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 23.890s | 3.524× | 4.044× | 0.180s | 1.017× | 1.018× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 55.108s | 2.926× | 4.870× | 0.105s | 1.038× | 1.024× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 92.233s | 4.796× | 4.714× | 0.189s | 1.117× | 1.014× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.028× | 1.028×, 1.029× | 1.014× |
| clang | 1.014× | 1.015×, 1.014× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52022797653).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/52022797653)
