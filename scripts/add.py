"""Append translations from a TSV file (id<TAB>escaped text) to translations/<cat>.jsonl, validating each.
   python add.py ui batch.tsv"""
import sys, os, json, re; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import validate
ROOT = r'D:\tmp\poe2-thai'
cat, src = sys.argv[1], sys.argv[2]
en = {}
for l in open(ROOT + rf'\worklist\{cat}.jsonl', encoding='utf-8'):
    v = json.loads(l); en[v['id']] = v['en']
def unesc(s): return re.sub(r'\\(\\|r|n|t)', lambda m: {'\\':'\\','r':'\r','n':'\n','t':'\t'}[m.group(1)], s)
ok = bad = 0
with open(ROOT + rf'\translations\{cat}.jsonl', 'a', encoding='utf-8') as out:
    for line in open(src, encoding='utf-8'):
        line = line.rstrip('\n')
        if not line.strip() or '\t' not in line: continue
        k, t = line.split('\t', 1); t = unesc(t)
        if k not in en: print('UNKNOWN', k); bad += 1; continue
        why = validate.check(en[k], t)
        if why: print('REJECT', k, why, '|', repr(en[k])[:80]); bad += 1; continue
        out.write(json.dumps({'id': k, 'tr': t}, ensure_ascii=False) + '\n'); ok += 1
print(f'added {ok}, rejected {bad}')
