"""python add_chunk.py N  : reads scratchpad/chunks/cN_out.tsv ('line<TAB>translation'), maps via cN_ids.json, runs add.py dialogue"""
import sys, json, subprocess, os
SP = r'C:\Users\sabaw\AppData\Local\Temp\claude\s\431564105661\scratchpad\chunks'
n = sys.argv[1]
ids = json.load(open(f'{SP}\\c{n}_ids.json'))
out = []; seen = set()
p = f'{SP}\\c{n}_out.tsv'
if not os.path.exists(p): print(f'c{n}: NO OUTPUT FILE'); sys.exit(1)
for line in open(p, encoding='utf-8'):
    line = line.rstrip('\n')
    if not line.strip(): continue
    a, _, tr = line.partition('\t')
    try: a = int(a)
    except ValueError: continue
    if not (1 <= a <= len(ids)) or not tr.strip(): continue
    seen.add(a); out.append(ids[a - 1] + '\t' + tr)
missing = [i for i in range(1, len(ids) + 1) if i not in seen]
print(f'c{n}: {len(seen)}/{len(ids)} lines mapped; missing {len(missing)}: {missing[:40]}')
tmp = f'{SP}\\c{n}_mapped.tsv'
open(tmp, 'w', encoding='utf-8').write('\n'.join(out) + '\n')
subprocess.run([sys.executable, '-I', '-X', 'utf8', os.path.join(os.path.dirname(os.path.abspath(__file__)), 'add.py'), 'dialogue', tmp])
