# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 69.257s | 3.090× | 3.890× | 3.245s | 1.083× | 0.943× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 202.973s | 4.836× | 5.447× | 0.282s | 1.034× | 1.020× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 134.282s | 6.060× | 4.994× | 2.656s | 0.917× | 0.976× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 11.915s | 2.806× | 3.635× | 0.082s | 0.996× | 0.972× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 87.060s | 2.608× | 3.566× | 0.386s | 1.030× | 0.994× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 86.253s | 6.495× | 5.481× | 3.083s | 0.946× | 1.200× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 60.097s | 5.094× | 4.035× | 0.387s | 1.030× | 1.122× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 21.446s | 2.310× | 3.329× | 0.018s | 1.039× | 1.179× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 13.620s | 2.829× | 3.659× | 0.076s | 0.996× | 1.053× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 19.248s | 2.872× | 3.543× | 0.081s | 1.011× | 1.038× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 50.019s | 2.775× | 4.038× | 0.314s | 0.963× | 0.983× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 19.630s | 3.694× | 4.428× | 0.016s | 1.028× | 0.938× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 45.436s | 4.964× | 4.901× | 0.165s | 0.939× | 0.988× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 53.062s | 3.192× | 6.535× | 0.343s | 1.041× | 1.063× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 23.441s | 3.535× | 4.036× | 0.178s | 1.006× | 1.007× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 54.681s | 2.896× | 4.779× | 0.106s | 0.983× | 0.989× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 91.578s | 4.734× | 4.608× | 0.189s | 1.123× | 0.997× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.016× | 1.019×, 1.013× | 1.008× |
| clang | 1.008× | 1.009×, 1.007× | 0.996× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52090319098).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/52090319098)
