"""Keep hosted Intel measurements separate from the dedicated Intel runner."""
import json
import subprocess


# What the badges call each host. EPYC and hosted Intel are both CI runners.
HOSTS = {'epyc': 'EPYC', 'intel': 'Intel', 'github-intel': 'Intel'}
# The host of the suites that run on Arm64.
ARM_HOSTS = {'github-arm': 'Arm64'}
# A table can hold both Intel hosts.
HOST_NAMES = {'epyc': 'EPYC', 'github-intel': 'Intel', 'intel': 'Intel (dedicated)', **ARM_HOSTS}
BACKEND_CAPTIONS = {'x86_64-linux-gnu': 'x86-64', 'wasm32-wasip1': 'WASI', 'aarch64-linux-gnu': 'Arm64'}


def suite_hosts(suite):
    """The hosts that a suite has badges for."""
    return ARM_HOSTS if suite.endswith('-arm') else HOSTS


def hosted_platform(cpu):
    normalized = cpu.casefold()
    if 'amd epyc' in normalized:
        return 'epyc'
    if 'intel' in normalized:
        return 'github-intel'
    if 'neoverse' in normalized:
        return 'github-arm'
    raise ValueError(f'unrecognized hosted benchmark CPU: {cpu!r}')


def publication_platform(cpu, requested='github'):
    if requested == 'intel':
        if 'intel' not in cpu.casefold():
            raise ValueError('dedicated Intel publication requires Intel hardware')
        return 'intel'
    if requested != 'github':
        raise ValueError('unknown benchmark platform: ' + requested)
    return hosted_platform(cpu)


def environment(platform):
    host = 'Dedicated Intel' if platform == 'intel' else 'GitHub hosted'
    return host + '; Ubuntu 26.04 container'


def source_metadata(repo_root):
    return dict(revision=subprocess.check_output(['git', '-C', str(repo_root), 'rev-parse', 'HEAD'], text=True).strip(),
                dirty=bool(subprocess.check_output(['git', '-C', str(repo_root), 'status', '--porcelain'])))


def library_index(directory, title, metadata_name='metadata.json', report_name='report.md', index_name='report.md'):
    rows = []
    for platform, label in HOST_NAMES.items():
        metadata = directory / platform / metadata_name
        if not metadata.is_file():
            continue
        data = json.loads(metadata.read_text())
        cpu = data['cpu'].replace('|', '\\|').replace('\n', ' ')
        rows.append(f"| {label} | {cpu} | `{data['revision'][:9]}` | [Results]({platform}/{report_name}) |")
    text = (f'# {title}\n\nEach host retains its last measurement. Compare the CPU model and measured commit.\n\n'
            '| Host | CPU | Measured compiler | Report |\n|---|---|---|---|\n')
    (directory / index_name).write_text(text + '\n'.join(rows) + '\n')
