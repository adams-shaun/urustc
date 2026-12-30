"""Runs a program for Windows with Wine, at another address than the linker chose.

    python3 run.py WINE… PROGRAM.exe ARGUMENT…

Windows moves a program at each start, and changes every place that the program's table of base
relocations lists. Wine leaves it where it is, so a wrong table would go unnoticed. The program is
rewritten once, as Windows would load it.

Programs share a server of Wine, which ends soon after the last of them. One that starts at that
moment may still reach it, and loses it at once. It is started again.
"""
import os
from pathlib import Path
import signal
import struct
import subprocess
import sys

START = 0x7ff6_1234_0000
# The kinds of an entry: padding, and an address of 32 or 64 bits.
FORMATS = {3: '<I', 10: '<Q'}
# What Wine says if it loses its server. A program that has not started yet has the thread 0.
NOT_STARTED = b'wine client error:0:'
STARTS = 5


def moved(image):
    """The program `image` at START, or None if it has no table, as one that was moved before."""
    data = bytearray(image)

    def number(form, at):
        return struct.unpack_from(form, data, at)[0]

    header = number('<I', 0x3c) + 24
    count, size = number('<H', header - 18), number('<H', header - 4)
    sections = [struct.unpack_from('<IIII', data, header + size + 40 * at + 8) for at in range(count)]

    def place(address):
        return next(start + address - first for _, first, stored, start in sections
                    if first <= address < first + stored)

    directory = header + 112 + 5 * 8
    table, length = struct.unpack_from('<II', data, directory)
    if not length:
        return None
    distance = START - number('<Q', header + 24)
    at = place(table)
    end = at + length
    while at < end:
        page, block = struct.unpack_from('<II', data, at)
        for entry in range(at + 8, at + block, 2):
            kind, offset = divmod(number('<H', entry), 4096)
            if kind:
                form, target = FORMATS[kind], place(page + offset)
                mask = (1 << 8 * struct.calcsize(form)) - 1
                struct.pack_into(form, data, target, number(form, target) + distance & mask)
        at += block
    struct.pack_into('<Q', data, header + 24, START)
    struct.pack_into('<II', data, directory, 0, 0)
    # It says that it can no longer be moved.
    struct.pack_into('<H', data, header - 2, number('<H', header - 2) | 1)
    struct.pack_into('<H', data, header + 70, number('<H', header + 70) & ~0x40)
    return data


def main():
    command = sys.argv[1:]
    program = Path(next(word for word in command if word.endswith('.exe')))
    if image := moved(program.read_bytes()):
        written = program.with_name(f'{program.name}.{os.getpid()}')
        written.write_bytes(image)
        written.chmod(0o755)
        written.replace(program)
    for _ in range(STARTS):
        result = subprocess.run(command, stderr=subprocess.PIPE)
        if not result.stderr.startswith(NOT_STARTED):
            break
    sys.stderr.buffer.write(result.stderr)
    sys.stderr.flush()
    if result.returncode < 0:
        # Whoever waits for this process sees the signal that ended the program.
        ended = -result.returncode
        if ended != signal.SIGKILL:
            signal.signal(ended, signal.SIG_DFL)
        os.kill(os.getpid(), ended)
    sys.exit(result.returncode)


if __name__ == '__main__':
    main()
