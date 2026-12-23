"""`tools/step.py`: a watched step writes its command's output as it comes, reports itself while
it runs, and ends when it must, command and all."""
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import time
import unittest

STEP = Path(__file__).resolve().parents[1] / 'step.py'
SLEEPER = "import time; print('%s', flush=True); time.sleep(%s); print('last', flush=True)"
TICK = 0.4          # the heartbeat the tests ask for


def watched(*argv):
    """Run step.py; return (exit code, [(seconds since its start, line)]) as its lines came."""
    begin, seen = time.monotonic(), []
    proc = subprocess.Popen([sys.executable, str(STEP)] + list(argv), stdout=subprocess.PIPE,
                            stderr=subprocess.STDOUT, text=True)
    for line in proc.stdout:
        seen.append((time.monotonic() - begin, line.rstrip('\n')))
    proc.stdout.close()
    return proc.wait(), seen


def at(seen, text):
    """When the first line holding `text` came."""
    return next(t for t, line in seen if text in line)


def gone(pid):
    """True once no live process has this pid (a killed orphan is reaped within moments)."""
    for _ in range(60):
        try:
            os.kill(pid, 0)
        except ProcessLookupError:
            return True
        time.sleep(0.05)
    return False


class StepTests(unittest.TestCase):
    def test_the_output_is_written_as_it_comes(self):
        code, seen = watched('--name', 'trickle', '--heartbeat', str(TICK), '--',
                             sys.executable, '-c', SLEEPER % ('first', 1.2))
        self.assertEqual(code, 0)
        self.assertGreaterEqual(at(seen, 'end trickle') - at(seen, 'first'), 1.0)
        self.assertRegex(seen[0][1], r'^\[\d\d:\d\d:\d\d\] start trickle \(pid \d+\): ')
        beats = [line for t, line in seen if ' ... trickle: ' in line]
        self.assertGreaterEqual(len(beats), 2)
        self.assertRegex(beats[0], r'cpu \d+\.\d s in \d+ process(es)?, 1 lines, last: "first"')
        self.assertRegex(seen[-1][1], r'^\[\d\d:\d\d:\d\d\] end trickle: exit 0 after \d+ s, cpu \d+\.\d s, 2 lines$')

    def test_a_step_that_does_nothing_is_said_to(self):
        code, seen = watched('--heartbeat', str(TICK), '--', sys.executable, '-c', SLEEPER % ('first', 1.2))
        self.assertEqual(code, 0)
        self.assertTrue(any('NO OUTPUT AND NO CPU SINCE THE LAST HEARTBEAT' in line for _, line in seen))

    def test_the_time_limit_stops_the_command_and_what_it_started(self):
        code, seen = watched('--name', 'stuck', '--timeout', '1', '--heartbeat', str(TICK), '--',
                             'bash', '-c', 'sleep 30 & echo "grandchild $!"; sleep 30')
        self.assertEqual(code, 124)
        limit = [i for i, (_, line) in enumerate(seen) if 'TIME LIMIT stuck: stopped at 1 s (the limit is 1 s' in line]
        self.assertEqual(len(limit), 1)
        self.assertIn('    grandchild ', [line for _, line in seen][limit[0] + 1])
        self.assertIn('TIMEOUT, exit 124', seen[-1][1])
        self.assertLess(seen[-1][0], 8)                            # not the 30 s the command asked for
        pid = int(re.search(r'grandchild (\d+)', '\n'.join(line for _, line in seen)).group(1))
        self.assertTrue(gone(pid))

    def test_the_exit_code_is_the_command_s_own(self):
        code, seen = watched('--', sys.executable, '-c', 'import sys; sys.exit(3)')
        self.assertEqual(code, 3)
        self.assertIn('exit 3 after', seen[-1][1])
        code, seen = watched('--', 'bash', '-c', 'kill -TERM $$')
        self.assertEqual(code, 143)
        self.assertIn('ended by SIGTERM, exit 143', seen[-1][1])

    def test_a_command_that_cannot_start_is_127(self):
        code, seen = watched('--name', 'missing', '--', 'no-such-command-for-the-step-test')
        self.assertEqual(code, 127)
        self.assertIn('cannot start missing: ', seen[-1][1])

    def test_the_log_holds_what_was_printed(self):
        with tempfile.TemporaryDirectory() as temp:
            log = Path(temp) / 'step.log'
            code, _ = watched('--name', 'logged', '--log', str(log), '--', sys.executable, '-c', "print('hello')")
            self.assertEqual(code, 0)
            text = log.read_text()
            self.assertRegex(text.splitlines()[0], r'^\[\d\d:\d\d:\d\d\] start logged ')
            self.assertIn('\nhello\n', text)
            self.assertRegex(text.splitlines()[-1], r'end logged: exit 0 ')

    def test_the_runner_s_end_is_its_command_s(self):
        proc = subprocess.Popen([sys.executable, str(STEP), '--name', 'killed', '--', 'sleep', '30'],
                                stdout=subprocess.PIPE, text=True)
        pid = int(re.search(r'\(pid (\d+)\)', proc.stdout.readline()).group(1))
        proc.kill()
        proc.wait()
        self.assertTrue(gone(pid))


if __name__ == '__main__':
    unittest.main()
