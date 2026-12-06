#!/usr/bin/env python3
"""show.py <run.json> <rule> [max]: print findings of a rule with the source line."""
import json,sys
d=json.load(open(sys.argv[1])); n=int(sys.argv[3]) if len(sys.argv)>3 else 60
for g in [x for x in d['diagnostics'] if x['rule']==sys.argv[2]][:n]:
    src=open(g['file'],encoding='utf-8',errors='replace').read().split('\n')
    print('%s:%d [%s] %s\n    | %s'%(g['file'].split('/')[-2][:30]+'/'+g['file'].split('/')[-1],g['line'],g['severity'],g['message'][:150],src[g['line']-1].strip()[:150]))
