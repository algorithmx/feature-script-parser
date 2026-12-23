#!/usr/bin/env python3
"""Run one command where it can be watched. usage: step.py [--name NAME] [--timeout SECONDS]
[--heartbeat SECONDS] [--log FILE] [--] COMMAND...

The command's output (stdout and stderr together) is written as it comes, not at the end. Every
`--heartbeat` seconds (20) a line reports the step: how long it has run, the CPU time of its
processes, and the last line it wrote. At `--timeout` seconds (FS_STEP_TIMEOUT, or two hours; 0
is no limit) the command's whole process group is stopped, the end of its output is repeated, and
the exit code is 124. A step that hangs is seen within minutes and ends within the limit.

    [14:03:01] start tests (debug) (pid 4121): cargo test --workspace --locked
    [14:03:21] ... tests (debug): 20 s elapsed, cpu 39.5 s in 14 processes, 118 lines, last: "test result: ok."
    [14:09:40] end tests (debug): exit 0 after 399 s, cpu 1301.2 s, 9412 lines

With `--log FILE` everything printed here is appended to the file as well. The command runs in a
session of its own, so that all it starts is stopped with it, and it ends when this runner ends,
however that happens. The exit code is the command's own (128 + a signal's number if a signal
ended it), 124 after a time limit, 127 if the command cannot be started, 130 if this runner was
interrupted. A Python command is run unbuffered; Rust's and node's stdout is line-buffered on
its own."""
import argparse
import ctypes
import os
import re
import resource
import select
import signal
import subprocess
import sys
import time

PR_SET_PDEATHSIG = 1


def clock():
    return time.strftime('%H:%M:%S')


def own_session():
    """In the child, before its command runs: a session of its own (its process group is its
    pid, and it is stopped as one), and an end with this runner, even if this runner is killed."""
    os.setsid()
    try:
        ctypes.CDLL(None, use_errno=True).prctl(PR_SET_PDEATHSIG, signal.SIGKILL, 0, 0, 0)
    except AttributeError:          # not Linux: the command is stopped by the runner's own ends only
        pass


class Output:
    """Writes the command's output to stdout (and the log) as it comes; remembers its tail."""

    def __init__(self, log):
        self.log, self.tail, self.lines, self.wrote = log, '', 0, False

    def say(self, text):
        """A line of this runner's own: to stdout and the log, never to the tail."""
        text += '\n'
        sys.stdout.write(text)
        sys.stdout.flush()
        if self.log:
            self.log.write(text)
            self.log.flush()

    def __call__(self, chunk):
        text = chunk.decode('utf-8', 'replace')
        sys.stdout.write(text)
        sys.stdout.flush()
        if self.log:
            self.log.write(text)
            self.log.flush()
        self.tail = (self.tail + text)[-8192:]
        self.lines += text.count('\n')
        self.wrote = True

    def last_line(self, width=110):
        """The last line written, or the last frame of a progress bar (it overwrites with \\r)."""
        if not self.wrote:
            return None
        line = re.split(r'[\r\n]', self.tail.rstrip())[-1]
        return line if len(line) <= width else '...' + line[-width:]


def session_cpu(sid):
    """(CPU seconds, processes) of the processes of session `sid`: the command and all it
    started, as long as they live, counting the children each has already waited for (a step
    made of many short commands is measured too). Linux only; elsewhere (0.0, 0)."""
    if not os.path.isdir('/proc'):
        return 0.0, 0
    total, count = 0.0, 0
    ticks = os.sysconf('SC_CLK_TCK')
    for entry in os.listdir('/proc'):
        if not entry.isdigit():
            continue
        try:
            with open('/proc/' + entry + '/stat', 'rb') as fh:
                data = fh.read()
            # The second field, the command's name, is parenthesized and may hold spaces: read
            # after the last ')'. Fields from there: state, ppid, pgrp, session, flags, seven
            # fault counts, utime, stime, cutime, cstime.
            fields = data[data.rindex(b')') + 2:].split()
            if int(fields[3]) == sid:
                total += sum(int(x) for x in fields[11:15]) / ticks
                count += 1
        except (OSError, ValueError, IndexError):
            continue
    return total, count


def stop(proc):
    """Stop the command's process group: TERM, five seconds, then KILL to whatever is left.
    Returns what was sent, in a few words."""
    try:
        os.killpg(proc.pid, signal.SIGTERM)
    except ProcessLookupError:
        return 'nothing was left to stop'
    limit = time.monotonic() + 5
    while proc.poll() is None and time.monotonic() < limit:
        time.sleep(0.1)
    try:
        os.killpg(proc.pid, signal.SIGKILL)
        return 'SIGTERM, then SIGKILL to what was left'
    except ProcessLookupError:
        return 'SIGTERM'


def ended(code):
    if code is None:
        return 'no exit code'
    return 'exit %d' % code if code >= 0 else 'ended by %s, exit %d' % (signal.Signals(-code).name, 128 - code)


def run(ns):
    out = Output(open(ns.log, 'a', encoding='utf-8') if ns.log else None)
    env = dict(os.environ, PYTHONUNBUFFERED='1')
    try:
        proc = subprocess.Popen(
            ns.command, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL,
            preexec_fn=own_session, env=env)
    except OSError as error:
        out.say('[%s] cannot start %s: %s' % (clock(), ns.name, error))
        return 127
    out.say('[%s] start %s (pid %d): %s' % (clock(), ns.name, proc.pid, ' '.join(ns.command)))
    begin = time.monotonic()
    beat, cpu, lines = begin, 0.0, 0
    fd, timed_out, code = proc.stdout.fileno(), False, None
    try:
        while True:
            now = time.monotonic()
            if ns.timeout and now - begin >= ns.timeout:
                timed_out = True
                break
            wait = ns.heartbeat - (now - beat) if ns.heartbeat else None
            if ns.timeout:
                left = ns.timeout - (now - begin)
                wait = left if wait is None else min(wait, left)
            ready, _, _ = select.select([fd], [], [], max(0.0, wait) if wait is not None else None)
            if ready:
                chunk = os.read(fd, 65536)
                if chunk:
                    out(chunk)
                    continue
                break                       # the pipe is closed: nothing holds it open any more
            if not ns.heartbeat:
                continue
            now = time.monotonic()
            new_cpu, count = session_cpu(proc.pid)
            still = ' -- NO OUTPUT AND NO CPU SINCE THE LAST HEARTBEAT' if out.lines == lines and new_cpu <= cpu else ''
            out.say('[%s] ... %s: %d s elapsed, cpu %.1f s in %s, %d lines%s, last: %s'
                    % (clock(), ns.name, now - begin, new_cpu, plural(count, 'process'), out.lines, still,
                       quoted(out.last_line())))
            beat, cpu, lines = now, new_cpu, out.lines
        left = ns.timeout - (time.monotonic() - begin) if ns.timeout else None
        try:
            code = proc.wait(timeout=max(0.0, left) if left is not None else None)
        except subprocess.TimeoutExpired:
            timed_out = True
    except KeyboardInterrupt:                # Ctrl-C, or a TERM to this runner (below): its command goes too
        out.say('[%s] %s: interrupted; %s.' % (clock(), ns.name, stop(proc)))
        proc.wait()
        return 130
    if timed_out:
        out.say('[%s] TIME LIMIT %s: stopped at %d s (the limit is %d s; %s, to its process group). Its last lines:'
                % (clock(), ns.name, time.monotonic() - begin, ns.timeout, stop(proc)))
        for line in out.tail.splitlines()[-15:]:
            out.say('    ' + line)
        proc.wait()
    used = resource.getrusage(resource.RUSAGE_CHILDREN)
    out.say('[%s] end %s: %s after %d s, cpu %.1f s, %d lines'
            % (clock(), ns.name, 'TIMEOUT, exit 124' if timed_out else ended(proc.returncode),
               time.monotonic() - begin, used.ru_utime + used.ru_stime, out.lines))
    if ns.log:
        out.log.close()
    code = proc.returncode
    return 124 if timed_out else 128 - code if code < 0 else code


def plural(n, noun):
    return '%d %s%s' % (n, noun, '' if n == 1 else 'es')


def quoted(text):
    return '"%s"' % text if text is not None else '(nothing yet)'


def parse(argv=None):
    ap = argparse.ArgumentParser(prog='step.py', description=__doc__.split('\n\n')[0])
    ap.add_argument('--name', default='step', help="the step's name, in every line of this runner (default: step)")
    ap.add_argument('--timeout', type=int, default=int(os.environ.get('FS_STEP_TIMEOUT', 7200)),
                    help='seconds a step may run before it is stopped (FS_STEP_TIMEOUT; default 7200; 0: no limit)')
    ap.add_argument('--heartbeat', type=float, default=20, help='seconds between two reports of a running step (default 20; 0: none)')
    ap.add_argument('--log', help='a file everything printed here is appended to as well')
    ap.add_argument('command', nargs=argparse.REMAINDER, help='the command and its arguments, after --')
    ns = ap.parse_args(argv)
    ns.command = ns.command[1:] if ns.command[:1] == ['--'] else ns.command
    if not ns.command:
        ap.error('no command given')
    return ns


def interrupted(signum, frame):
    raise KeyboardInterrupt


if __name__ == '__main__':
    signal.signal(signal.SIGTERM, interrupted)
    sys.exit(run(parse()))
