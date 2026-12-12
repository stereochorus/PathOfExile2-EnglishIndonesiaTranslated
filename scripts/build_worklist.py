"""Collect unique English strings for the configured columns -> worklist/<category>.jsonl"""
import sys, os, json, hashlib; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import dat, config
EN = r'D:\tmp\poe2-thai\extracted\data\balance'
OUT = r'D:\tmp\poe2-thai\worklist'; os.makedirs(OUT, exist_ok=True)
def sid(s): return hashlib.sha1(s.encode('utf-8')).hexdigest()[:12]
def wanted(text):
    t = text.strip()
    return bool(t) and any(c.isalpha() for c in t) and not t.startswith('[DNT')
for cat, tables in (('dialogue', config.DIALOGUE), ('ui', config.UI)):
    seen = {}; 
    for t, colnames in tables.items():
        cols, _ = dat.col_layout(t); off = {c[0]: c for c in cols}
        d = dat.Dat(os.path.join(EN, t + '.datc64'))
        idoff = off['Id'][2] if 'Id' in off and off['Id'][1] == 'string' else None
        for r in range(d.rows):
            if t == 'clientstrings' and config.CLIENTSTRINGS_KEEP.match(d.get(r, idoff)): continue
            for cn in colnames:
                s = d.get(r, off[cn][2])
                if wanted(s):
                    k = sid(s)
                    if k not in seen: seen[k] = {'id': k, 'src': f'{t}.{cn}', 'key': d.get(r, idoff) if idoff is not None else '', 'en': s}
    with open(os.path.join(OUT, cat + '.jsonl'), 'w', encoding='utf-8') as f:
        for v in seen.values(): f.write(json.dumps(v, ensure_ascii=False) + '\n')
    print(cat, len(seen), 'strings', sum(len(v['en']) for v in seen.values()), 'chars')
