"""Print next N untranslated strings:  python next.py ui 150   -> id<TAB>escaped text"""
import sys, os, json, glob
ROOT = r'D:\tmp\poe2-thai'
cat, n = sys.argv[1], int(sys.argv[2])
PRI = ['clientstrings.Text','clientstrings2.Text','queststates.Text','queststates.Message','queststates.MapPinsText',
       'tips.Text','notifications.Message','completionnotifications.Title','completionnotifications.Description',
       'backenderrors.Text','characterpaneltabs.Text','commands.Description','gamepadbuttonbindaction.Name',
       'gamepadbuttonbindaction.Description','uitalktext.Text','npctextaudio.Text','npctalkdialoguetextaudio.Text','charactertextaudio.Text']
done = set()
for f in glob.glob(ROOT + r'\translations\*.jsonl'):
    for l in open(f, encoding='utf-8'):
        if l.strip(): done.add(json.loads(l)['id'])
rows = [json.loads(l) for l in open(ROOT + rf'\worklist\{cat}.jsonl', encoding='utf-8')]
rows.sort(key=lambda r: PRI.index(r['src']) if r['src'] in PRI else 99)  # stable: keeps file order within a column
import re
kre = re.compile(sys.argv[4]) if len(sys.argv) > 4 else None
todo = [r for r in rows if r['id'] not in done and (len(sys.argv) < 4 or r['src'].startswith(sys.argv[3])) and (kre is None or kre.match(r['key'] or ''))]
esc = lambda s: s.replace('\\','\\\\').replace('\r','\\r').replace('\n','\\n').replace('\t','\\t')
print(f'# {cat}: {len(rows)-len(todo)}/{len(rows)} done', file=sys.stderr)
for r in todo[:n]: print(f"{r['id']}\t{esc(r['en'])}")
