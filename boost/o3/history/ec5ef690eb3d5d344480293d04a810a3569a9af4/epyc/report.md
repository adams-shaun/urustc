# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 40.864s | 3.110× | 3.296× | 2.108s | 1.094× | 0.953× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 116.983s | 5.542× | 4.971× | 0.221s | 1.135× | 1.091× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 89.334s | 6.049× | 4.481× | 1.691s | 0.970× | 0.959× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 6.898s | 2.958× | 3.095× | 0.065s | 1.044× | 1.080× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 51.893s | 2.599× | 2.907× | 0.329s | 1.004× | 0.934× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 56.159s | 7.304× | 5.047× | 1.676s | 0.957× | 1.067× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 34.745s | 5.565× | 3.434× | 0.320s | 1.101× | 1.065× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 12.596s | 2.345× | 2.645× | 0.015s | 0.987× | 1.021× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 8.357s | 2.737× | 2.809× | 0.064s | 0.978× | 0.978× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 12.030s | 2.734× | 2.912× | 0.067s | 0.940× | 1.002× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 30.329s | 2.685× | 3.137× | 0.248s | 0.969× | 0.973× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 12.553s | 3.806× | 3.989× | 0.013s | 1.013× | 1.027× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 27.242s | 5.921× | 4.397× | 0.123s | 1.028× | 0.975× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 28.247s | 3.430× | 5.118× | 0.277s | 1.111× | 0.990× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 13.346s | 3.879× | 3.365× | 0.532s | 1.027× | 0.989× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 31.675s | 3.271× | 4.110× | 0.087s | 1.110× | 1.022× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 55.811s | 5.109× | 4.260× | 0.135s | 1.164× | 1.043× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.019× | 1.026×, 1.012× | 1.015× |
| clang | 0.999× | 1.004×, 0.994× | 1.015× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52746381823).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/52746381823)
