"""python add_n.py <tsv>  : tsv lines 'N<TAB>translation' where N = line number from next_small.py output.
   Maps N -> id via scratchpad batch_ids.json, then runs add.py dialogue."""
import sys, json, subprocess, os
SP = r'C:\Users\sabaw\AppData\Local\Temp\claude\s\431564105661\scratchpad'
ids = json.load(open(SP + r'\batch_ids.json'))
out = []; seen = set()
for line in open(sys.argv[1], encoding='utf-8'):
    line = line.rstrip('\n')
    if not line.strip(): continue
    n, _, tr = line.partition('\t')
    n = int(n); seen.add(n)
    out.append(ids[n - 1] + '\t' + tr)
missing = [i for i in range(1, len(ids) + 1) if i not in seen]
if missing: print('MISSING line numbers:', missing[:30], len(missing))
tmp = SP + r'\_mapped.tsv'
open(tmp, 'w', encoding='utf-8').write('\n'.join(out) + '\n')
subprocess.run([sys.executable, '-I', '-X', 'utf8', os.path.join(os.path.dirname(os.path.abspath(__file__)), 'add.py'), 'dialogue', tmp])
