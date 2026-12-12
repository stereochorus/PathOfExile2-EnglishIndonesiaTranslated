"""Print next N untranslated dialogue lines, groups (NPC first-word of key) ordered by smallest remaining first.
   python next_small.py 250  -> id<TAB>escaped text ; stderr: group summary"""
import sys, json, glob, re, collections
ROOT = r'D:\tmp\poe2-thai'
n = int(sys.argv[1])
done = set()
for f in glob.glob(ROOT + r'\translations\*.jsonl'):
    for l in open(f, encoding='utf-8'):
        if l.strip(): done.add(json.loads(l)['id'])
rows = [json.loads(l) for l in open(ROOT + r'\worklist\dialogue.jsonl', encoding='utf-8')]
def grp(r):
    k = r['key'] or '_'
    if r['src'].startswith('character'): return 'CHAR:' + (re.match(r'[A-Z][a-z]*|[a-z]+', k) or [k])[0] if re.match(r'[A-Z][a-z]*|[a-z]+', k) else 'CHAR:_'
    m = re.match(r'[A-Z]?[a-z]+', k)
    return m.group(0) if m else '_'
todo = [r for r in rows if r['id'] not in done]
g = collections.defaultdict(list)
for r in todo: g[grp(r)].append(r)
order = sorted(g, key=lambda k: (len(g[k]), k))
esc = lambda s: s.replace('\\','\\\\').replace('\r','\\r').replace('\n','\\n').replace('\t','\\t')
out = []; used = []
for k in order:
    if out and len(out) + len(g[k]) > n: break
    out += g[k]; used.append(f'{k}:{len(g[k])}')
print(f'# remaining {len(todo)} lines in {len(g)} groups; this batch {len(out)} lines: ' + ' '.join(used), file=sys.stderr)
json.dump([r['id'] for r in out], open(r'C:\Users\sabaw\AppData\Local\Temp\claude\s\431564105661\scratchpad\batch_ids.json','w'))
for i, r in enumerate(out, 1): print(f"{i}\t{esc(r['en'])}")
