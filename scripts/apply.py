r"""Build Thai-named files: English base + Indonesian translations for configured columns.
Output: D:\tmp\poe2-thai\out\data\balance\thai\*.datc64|*.datcl64 (all 237 tables, both formats)"""
import sys, os, json, glob, hashlib; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import dat, config, validate
ROOT = r'D:\tmp\poe2-thai'
EN = ROOT + r'\extracted\data\balance'; TH = EN + r'\thai'
OUT = ROOT + r'\out\data\balance\thai'; os.makedirs(OUT, exist_ok=True)
tr, rejected = {}, []
en_of = {}
for f in glob.glob(ROOT + r'\worklist\*.jsonl'):
    for l in open(f, encoding='utf-8'): v = json.loads(l); en_of[v['id']] = v['en']
for f in glob.glob(ROOT + r'\translations\*.jsonl'):
    for l in open(f, encoding='utf-8'):
        if not l.strip(): continue
        v = json.loads(l); en = en_of.get(v['id'])
        if en is None: continue
        why = validate.check(en, v['tr'])
        if why: rejected.append({'id': v['id'], 'en': en, 'tr': v['tr'], 'why': why})
        else: tr[v['id']] = v['tr']
targets = {**config.DIALOGUE, **config.UI}
applied = 0
for fn in sorted(os.listdir(TH)):
    t, ext = fn.rsplit('.', 1)
    src = os.path.join(EN, fn)
    d = dat.Dat(src)
    if t in targets and tr:
        cols, _ = dat.col_layout(t); off = {c[0]: c[2] for c in cols}
        for r in range(d.rows):
            if t == 'clientstrings' and config.CLIENTSTRINGS_KEEP.match(d.get(r, off['Id'])): continue
            for cn in targets[t]:
                s = d.get(r, off[cn]); k = hashlib.sha1(s.encode('utf-8')).hexdigest()[:12]
                if k in tr: d.put(r, off[cn], tr[k]); applied += 1
    d.save(os.path.join(OUT, fn))
with open(ROOT + r'\rejected.jsonl', 'w', encoding='utf-8') as f:
    for v in rejected: f.write(json.dumps(v, ensure_ascii=False) + '\n')
print(f'translations ok={len(tr)} rejected={len(rejected)} cells applied={applied} files={len(os.listdir(OUT))}')
