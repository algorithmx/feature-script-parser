import sqlite3, json, os, re, datetime
OUT='/home/dabajabaza/Documents/Workspace/feature-script-parser/examples/orca/false-clears/sessions/extracted'
con=sqlite3.connect('/home/dabajabaza/.zcode/cli/db/db.sqlite')
cur=con.cursor()
sid='sess_92326874-c2d5-4e40-a0ee-288da3d19352'
msgs=cur.execute("SELECT id,sequence,data FROM message WHERE session_id=? ORDER BY sequence",(sid,)).fetchall()
parts=cur.execute("SELECT message_id,sequence,data FROM part WHERE session_id=? ORDER BY sequence",(sid,)).fetchall()
pmap={}
for mid,seq,data in parts: pmap.setdefault(mid,[]).append((seq,data))
mseq={mid:seq for mid,seq,_ in msgs}
mtime={}
for mid,seq,data in msgs:
    try: mtime[mid]=json.loads(data).get('time',{}).get('created')
    except: pass
def flat(x):
    out=[]
    if isinstance(x,str): out.append(x)
    elif isinstance(x,dict):
        for k in ('loftErrors','trapRows','notices'):
            if k in x:
                out.append(f'[{k}] '+json.dumps(x[k]))
        for k,v in x.items():
            if k in ('loftErrors','trapRows','notices'): continue
            if isinstance(v,str): out.append(v)
    return out
count=0
for mid,seq,data in parts:
    try: pd=json.loads(data)
    except: continue
    if pd.get('type')!='tool': continue
    st=pd.get('state') or {}
    op=st.get('output'); ist=st.get('input')
    texts=[]
    objs=[]
    if isinstance(op,str):
        s=op.strip()
        if s.startswith('{') or s.startswith('['):
            try: objs.append(json.loads(s))
            except: pass
        if not objs: texts.append(op)
    elif op is not None:
        try: objs.append(json.loads(json.dumps(op)))
        except: pass
    lines=[]
    for o in objs: lines.extend(flat(o))
    blob='\n'.join(lines+texts)
    if not re.search(r'@opLoft|@opBoolean|Can not add number|FeatureScript notices', blob): continue
    # keep only notice-relevant portion
    slug=re.sub(r'[^a-z0-9]+','-', (pd.get('tool') or 'tool').lower())[:20]
    ms=mseq.get(mid,'?'); t=mtime.get(mid)
    ts=datetime.datetime.fromtimestamp(t/1000).strftime('%Y-%m-%d %H:%M:%S') if t else '?'
    safe=re.sub(r'[^A-Za-z0-9_.-]','_',pd.get('callID') or 'nocall')
    path=os.path.join(OUT,f'MSG-{int(ms):04d}-{safe}.txt')
    with open(path,'w') as f:
        f.write(f'message_seq: {ms}\ntime: {ts}\ntool: {pd.get("tool")}\ncallID: {pd.get("callID")}\nstatus: {st.get("status")}\n')
        f.write('--- INPUT ---\n'+(ist if isinstance(ist,str) else json.dumps(ist))[:4000]+'\n')
        f.write('--- OUTPUT (notice-bearing) ---\n'+blob+'\n')
    count+=1
    print(os.path.basename(path), len(blob))
print('total',count)
