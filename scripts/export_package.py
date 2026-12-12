r"""Build installer package: D:\tmp\poe2-thai\dist\PoE2-Bahasa-Indonesia\translations.json"""
import sys, os, json, glob, datetime; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import dat, config, validate
ROOT = r'D:\tmp\poe2-thai'
OUT = ROOT + r'\dist\PoE2-Bahasa-Indonesia'; os.makedirs(OUT, exist_ok=True)
en_of = {}
for f in glob.glob(ROOT + r'\worklist\*.jsonl'):
    for l in open(f, encoding='utf-8'): v = json.loads(l); en_of[v['id']] = v['en']
strings, bad = {}, 0
for f in sorted(glob.glob(ROOT + r'\translations\*.jsonl')):
    for l in open(f, encoding='utf-8'):
        if not l.strip(): continue
        v = json.loads(l); en = en_of.get(v['id'])
        if en is None or validate.check(en, v['tr']): bad += 1; continue
        if v['tr'] != en: strings[en] = v['tr']
tables = {}
for t, cols in {**config.DIALOGUE, **config.UI}.items():
    layout, width = dat.col_layout(t); off = {c[0]: c[2] for c in layout}
    e = {'width': width, 'columns': [off[c] for c in cols], 'id_column': off.get('Id'), 'keep_id': None}
    if t == 'clientstrings': e['keep_id'] = config.CLIENTSTRINGS_KEEP.pattern
    tables[t] = e
pkg = {'name': 'PoE2 Bahasa Indonesia', 'version': datetime.date.today().strftime('%Y.%m.%d'), 'slot': 'thai',
       'stat_lang': 'Thai', 'tables': tables, 'strings': strings}
json.dump(pkg, open(OUT + r'\translations.json', 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
print('strings', len(strings), 'skipped', bad, 'tables', len(tables))
