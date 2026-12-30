# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 58.012s | 3.363× | 3.585× | 3.122s | 1.077× | 0.931× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 180.980s | 5.185× | 4.790× | 0.233s | 1.091× | 1.044× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 140.529s | 5.659× | 4.129× | 2.439s | 0.938× | 0.996× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 10.001s | 2.982× | 3.130× | 0.069s | 1.015× | 0.995× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 72.425s | 2.803× | 3.194× | 0.333s | 1.024× | 0.993× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 82.635s | 6.781× | 4.682× | 2.841s | 0.881× | 1.122× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 51.852s | 5.522× | 3.477× | 0.340s | 1.019× | 1.065× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 17.611s | 2.505× | 2.875× | 0.016s | 1.012× | 1.073× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 11.635s | 2.956× | 2.977× | 0.066s | 1.015× | 0.988× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 16.145s | 3.121× | 3.126× | 0.062s | 1.065× | 1.031× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 40.838s | 3.036× | 3.429× | 0.256s | 1.036× | 1.022× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 17.482s | 3.946× | 4.023× | 0.014s | 1.030× | 0.973× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 40.534s | 5.363× | 4.432× | 0.117s | 0.966× | 0.938× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 42.207s | 3.309× | 5.617× | 0.296s | 1.033× | 1.036× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 19.998s | 3.774× | 3.403× | 0.165s | 1.012× | 0.969× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 45.328s | 3.115× | 4.296× | 0.090s | 1.027× | 0.982× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 83.610s | 5.006× | 4.178× | 0.154s | 1.092× | 0.971× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.009× | 1.008×, 1.009× | 1.006× |
| clang | 1.025× | 1.025×, 1.024× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52760970501).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/52760970501)
