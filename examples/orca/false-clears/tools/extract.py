import sqlite3, json, os, datetime
OUT='/tmp/fs_sessions'
con=sqlite3.connect('/home/dabajabaza/.zcode/cli/db/db.sqlite')
cur=con.cursor()
SESSIONS=['sess_263e5cbc-8a00-4ad8-afbb-5353c641a29b','sess_92326874-c2d5-4e40-a0ee-288da3d19352']
CAP=200000
def ts(t):
    try: return datetime.datetime.fromtimestamp(t/1000).strftime('%Y-%m-%d %H:%M:%S')
    except: return str(t)
for sid in SESSIONS:
    msgs=cur.execute("SELECT id,sequence,data FROM message WHERE session_id=? ORDER BY sequence",(sid,)).fetchall()
    parts=cur.execute("SELECT message_id,sequence,data FROM part WHERE session_id=? ORDER BY sequence",(sid,)).fetchall()
    pmap={}
    for mid,seq,data in parts: pmap.setdefault(mid,[]).append((seq,data))
    out=[]
    out.append(f"SESSION {sid}  messages={len(msgs)} parts={len(parts)}")
    for mid,mseq,mdata in msgs:
        try: md=json.loads(mdata)
        except: continue
        role=md.get('role','?')
        t=md.get('time',{}).get('created')
        vis=md.get('visibility') or md.get('semantics',{}).get('uiVisibility') or ''
        out.append(f"\n===== MSG {mseq:04d} id={mid} role={role} time={ts(t) if t else '?'} vis={vis} =====")
        for pseq,pdata in pmap.get(mid,[]):
            try: pd=json.loads(pdata)
            except: continue
            typ=pd.get('type')
            if typ=='text':
                txt=pd.get('text','')
                out.append(f"[TEXT p{pseq}] "+txt[:CAP]+ ('\n...[TRUNC]' if len(txt)>CAP else ''))
            elif typ=='reasoning':
                txt=pd.get('text') or pd.get('reasoning') or ''
                if isinstance(txt,list): txt=json.dumps(txt)
                out.append(f"[REASONING p{pseq}] "+str(txt)[:6000]+ ('\n...[TRUNC]' if len(str(txt))>6000 else ''))
            elif typ=='tool':
                st=pd.get('state') or {}
                inp=st.get('input'); op=st.get('output')
                istr=json.dumps(inp) if not isinstance(inp,str) else inp
                ostr=op if isinstance(op,str) else json.dumps(op)
                out.append(f"[TOOL p{pseq}] name={pd.get('tool')} callID={pd.get('callID')} status={st.get('status')}")
                out.append("--- INPUT ---\n"+(istr or '')[:CAP]+('\n...[TRUNC]' if istr and len(istr)>CAP else ''))
                out.append("--- OUTPUT ---\n"+(ostr or '')[:CAP]+('\n...[TRUNC]' if ostr and len(ostr)>CAP else ''))
            elif typ in ('step-start','step-finish'):
                pass
            else:
                out.append(f"[{typ} p{pseq}] "+json.dumps(pd)[:2000])
    path=os.path.join(OUT, sid+'.txt')
    open(path,'w').write('\n'.join(out))
    print(sid, 'written', os.path.getsize(path), 'bytes')
