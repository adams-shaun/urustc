# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 40.454s | 3.272× | 3.301× | 2.035s | 1.083× | 0.977× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 120.005s | 5.441× | 4.390× | 0.232s | 1.096× | 0.940× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 87.635s | 6.122× | 4.117× | 1.805s | 0.902× | 0.813× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 7.215s | 2.831× | 2.654× | 0.068s | 1.044× | 0.931× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 52.312s | 2.593× | 2.681× | 0.329s | 1.050× | 0.871× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 54.777s | 6.486× | 4.610× | 1.648s | 0.868× | 1.122× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 35.763s | 4.850× | 3.185× | 0.326s | 0.953× | 0.990× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 12.943s | 2.168× | 2.483× | 0.016s | 0.916× | 0.972× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 8.361s | 2.522× | 2.626× | 0.065s | 0.913× | 0.927× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 11.926s | 2.610× | 2.617× | 0.066s | 0.984× | 0.908× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 30.867s | 2.437× | 2.822× | 0.246s | 0.900× | 0.896× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 12.359s | 3.396× | 3.637× | 0.014s | 0.878× | 0.881× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 27.303s | 5.132× | 4.094× | 0.118s | 1.016× | 0.950× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 28.599s | 3.112× | 4.835× | 0.285s | 0.995× | 0.953× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 13.549s | 3.533× | 3.079× | 0.533s | 1.000× | 0.986× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 31.637s | 2.884× | 3.769× | 0.087s | 0.993× | 0.884× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 55.851s | 4.994× | 3.924× | 0.136s | 1.122× | 0.945× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.023× | 1.020×, 1.026× | 1.001× |
| clang | 0.998× | 0.995×, 1.002× | 0.989× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52160933178).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/52160933178)
