"""Clean builds by rustc in parallel, compared with urustc's by CPU time and by elapsed time.

urustc compiles a crate as one unit with several threads. rustc splits a crate into units, which it optimizes side by
side, and from there on its code differs from that of one unit. Its frontend can use threads as well, which is still an
unstable option. Which setting ends first depends on the computer and on the level, so a comparison takes the fastest one
and says what the others need. The same builds give both times.
"""
import math
from pathlib import Path
import shlex

# What Cargo's release profile gives rustc where a workspace says nothing: 16 codegen units, and ThinLTO between
# those of a crate when it optimizes.
UNITS = {'CODEGEN_UNITS': '16', 'LTO': 'false'}
SETTINGS = {'units': '16 units', 'frontend': '16 units and the parallel frontend'}
TIMES = {'cpu': 'CPU time', 'elapsed': 'Elapsed time'}


def profile():
    """The environment that gives Cargo's release profile the units."""
    return {f'CARGO_PROFILE_RELEASE_{name}': value for name, value in UNITS.items()}


def compiler(setting, rustc, jobs, folder):
    """The compiler that Cargo calls for `setting`: `rustc`, or a script in `folder` that adds the frontend's threads.

    A build script may try unstable features with the same compiler. It must find what it finds without the option, or
    it would choose other code. Cargo sets NUM_JOBS for build scripts alone.
    """
    if setting != 'frontend':
        return rustc
    script, command = Path(folder) / 'rustc-parallel-frontend', shlex.quote(str(rustc))
    script.write_text('#!/bin/sh\n'
                      f'[ -n "$NUM_JOBS" ] && exec {command} "$@"\n'
                      f'RUSTC_BOOTSTRAP=1 exec {command} -Zunstable-options --jobs-frontend={jobs} "$@"\n')
    script.chmod(0o755)
    return script


def geomean(values):
    values = list(values)
    if not values or any(not math.isfinite(value) or value <= 0 for value in values):
        raise ValueError('a parallel build has no time')
    return math.exp(sum(map(math.log, values)) / len(values))


def compare(rows):
    """How many times urustc's cost rustc needs with each setting, and which setting ends first.

    A row has the name of what was built, and the CPU and elapsed seconds of `urustc` and of each setting. Each row
    counts once, whatever its size.
    """
    speeds = {setting: {time: geomean(row[setting][time] / row['urustc'][time] for row in rows) for time in TIMES}
              for setting in SETTINGS}
    return dict(rows=rows, settings=speeds, fastest=min(speeds, key=lambda setting: speeds[setting]['elapsed']))


def crates(rows, level):
    """The rows of `compare` for the crates that urustc and every setting of rustc build at `level`.

    The parallel frontend is unstable, so a crate that rustc fails to build with it is no failure of urustc.
    """
    return [dict(row['parallel'], name=row['name']) for row in rows
            if row['level'] == level and row['status'] == 'ok' and {'urustc', *SETTINGS} <= row.get('parallel', {}).keys()]


def speeds(parallel):
    """The speeds of urustc against rustc's fastest setting, by the names of their badges."""
    return {f'parallel-{time}-O{level}': found['settings'][found['fastest']][time]
            for level, found in parallel.items() for time in TIMES}
