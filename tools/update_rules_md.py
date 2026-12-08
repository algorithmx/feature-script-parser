#!/usr/bin/env python3
"""Replace the rule table in docs/RULES.md with the one the registry generates
(`fscript rules --markdown`); the prose above the table is kept.

usage: update_rules_md.py [path/to/fscript] [docs/RULES.md]
"""
import os, subprocess, sys

here = os.path.dirname(os.path.abspath(__file__))
root = os.path.abspath(os.path.join(here, '..'))
binary = sys.argv[1] if len(sys.argv) > 1 else os.path.join(root, 'target', 'release', 'fscript')
doc = sys.argv[2] if len(sys.argv) > 2 else os.path.join(root, 'docs', 'RULES.md')

table = subprocess.run([binary, 'rules', '--markdown'], capture_output=True, text=True, check=True).stdout
if not table.startswith('| id |'):
    sys.exit('unexpected output of `fscript rules --markdown`: ' + table[:120])
md = open(doc).read()
head, sep, old = md.partition('| id | default |')
if not sep:
    sys.exit('no rule table found in ' + doc)
new = head + table
if new != md:
    open(doc, 'w').write(new)
    print('updated %s (%d rules)' % (doc, table.count('\n| `')))
else:
    print('%s is up to date' % doc)
