"""python make_chunks.py K SIZE -> writes K chunk files (smallest NPC groups first, groups kept whole)
   scratchpad/chunks/cN.txt  (N<TAB>escaped en)   and cN_ids.json"""
import sys, json, glob, re, collections, os
ROOT = r'D:\tmp\poe2-thai'
SP = r'C:\Users\sabaw\AppData\Local\Temp\claude\s\431564105661\scratchpad\chunks'
os.makedirs(SP, exist_ok=True)
K, SIZE = int(sys.argv[1]), int(sys.argv[2])
done = set()
for f in glob.glob(ROOT + r'\translations\*.jsonl'):
    for l in open(f, encoding='utf-8'):
        if l.strip(): done.add(json.loads(l)['id'])
rows = [json.loads(l) for l in open(ROOT + r'\worklist\dialogue.jsonl', encoding='utf-8')]
def grp(r):
    k = r['key'] or '_'
    if r['src'].startswith('character'):
        m = re.match(r'[A-Z][a-z]*|[a-z]+', k); return 'CHAR:' + (m.group(0) if m else '_')
    m = re.match(r'[A-Z]?[a-z]+', k); return m.group(0) if m else '_'
g = collections.defaultdict(list)
for r in rows:
    if r['id'] not in done: g[grp(r)].append(r)
order = sorted(g, key=lambda k: (len(g[k]), k))
esc = lambda s: s.replace('\\','\\\\').replace('\r','\\r').replace('\n','\\n').replace('\t','\\t')
chunks = [[] for _ in range(K)]; names = [[] for _ in range(K)]
ci = 0
pieces = []
for k in order:
    L = g[k]
    if len(L) <= SIZE: pieces.append((k, L))
    else:
        parts = -(-len(L) // SIZE); ps = -(-len(L) // parts)
        for j in range(0, len(L), ps): pieces.append((f'{k}[{j//ps+1}]', L[j:j+ps]))
for k, L in pieces:
    if ci >= K: break
    if chunks[ci] and len(chunks[ci]) + len(L) > SIZE:
        ci += 1
        if ci >= K: break
    chunks[ci] += L; names[ci].append(f'{k}:{len(L)}')
for i, c in enumerate(chunks, 1):
    json.dump([r['id'] for r in c], open(f'{SP}\\c{i}_ids.json', 'w'))
    with open(f'{SP}\\c{i}.txt', 'w', encoding='utf-8') as f:
        for n, r in enumerate(c, 1): f.write(f"{n}\t{esc(r['en'])}\n")
    print(f'c{i}: {len(c)} lines; ' + ' '.join(names[i-1]))
