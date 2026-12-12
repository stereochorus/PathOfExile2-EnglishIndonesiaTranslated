"""READ-ONLY self-check: python -I -X utf8 check_chunk.py N  -> validates cN_out.tsv against cN.txt, prints problems. Writes nothing."""
import sys, os, re
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import validate
SP = r'C:\Users\sabaw\AppData\Local\Temp\claude\s\431564105661\scratchpad\chunks'
n = sys.argv[1]
def unesc(s): return re.sub(r'\\(\\|r|n|t)', lambda m: {'\\':'\\','r':'\r','n':'\n','t':'\t'}[m.group(1)], s)
en = {}
for l in open(f'{SP}\\c{n}.txt', encoding='utf-8'):
    a, _, t = l.rstrip('\n').partition('\t'); en[int(a)] = unesc(t)
tr = {}
p = f'{SP}\\c{n}_out.tsv'
if not os.path.exists(p): print('NO OUTPUT FILE', p); sys.exit(1)
for l in open(p, encoding='utf-8'):
    l = l.rstrip('\n')
    if '\t' not in l: continue
    a, _, t = l.partition('\t')
    try: tr[int(a)] = unesc(t)
    except ValueError: pass
bad = 0
for k in sorted(tr):
    if k not in en: print('UNKNOWN LINE', k); bad += 1; continue
    w = validate.check(en[k], tr[k])
    if w: print('REJECT', k, w, '|', en[k][:70]); bad += 1
miss = [k for k in en if k not in tr]
print(f'chunk {n}: {len(tr)}/{len(en)} translated, {bad} rejects, missing {len(miss)}: {miss[:40]}')
