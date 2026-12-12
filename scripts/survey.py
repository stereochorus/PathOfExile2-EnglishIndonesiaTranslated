import sys, os, json; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import dat
base = r'D:\tmp\poe2-thai\extracted\data\balance'
res = {}
for fn in sorted(os.listdir(base+r'\thai')):
    if not fn.endswith('.datc64'): continue
    t = fn[:-7]; cols, _ = dat.col_layout(t)
    th = dat.Dat(base+'\\thai\\'+fn); en = dat.Dat(base+'\\'+fn)
    if th.rows != en.rows: print('ROWDIFF', t, th.rows, en.rows); continue
    for name, typ, off, w, arr in cols:
        if typ != 'string': continue
        diff = set(); 
        for r in range(en.rows):
            a = en.get_arr(r, off) if arr else [en.get(r, off)]
            b = th.get_arr(r, off) if arr else [th.get(r, off)]
            if a != b: diff.update(x for x in a if x)
        if diff:
            res[f'{t}.{name}'] = (len(diff), sum(len(x) for x in diff), list(diff)[:2])
for k, v in sorted(res.items(), key=lambda kv: -kv[1][1]):
    print(f'{v[1]:>9} chars {v[0]:>6} uniq  {k:55} {repr(v[2])[:110]}')
print('TOTAL chars', sum(v[1] for v in res.values()))
