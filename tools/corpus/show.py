#!/usr/bin/env python3
"""show.py <run.json> <rule> [max]: print findings of a rule with the source line.
Recorded runs name files under their original root; paths.local maps them onto this repository."""
import json, sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import paths
d = json.load(open(sys.argv[1])); n = int(sys.argv[3]) if len(sys.argv) > 3 else 60
for g in [x for x in d['diagnostics'] if x['rule'] == sys.argv[2]][:n]:
    f = paths.local(g['file'])
    src = open(f, encoding='utf-8', errors='replace').read().split('\n')
    print('%s:%d [%s] %s\n    | %s' % ('/'.join(f.split('/')[-2:])[:60], g['line'], g['severity'], g['message'][:150], src[g['line'] - 1].strip()[:150]))
