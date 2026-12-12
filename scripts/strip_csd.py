"""Remove `lang "Thai"` blocks from stat description files so mod text falls back to English.
Block layout:  \tlang "Thai"\r\n  \t<N>\r\n  then N or more lines starting with \t\t"""
import os
SRC = r'D:\tmp\poe2-thai\extracted\data\statdescriptions'; OUT = r'D:\tmp\poe2-thai\out\data\statdescriptions'
n_files = n_blocks = 0
for dp, _, fs in os.walk(SRC):
    for fn in fs:
        if not fn.endswith('.csd'): continue
        p = os.path.join(dp, fn); raw = open(p, 'rb').read()
        bom = raw[:2] == b'\xff\xfe'
        lines = raw.decode('utf-16').split('\n'); out = []; state = 0; removed = 0
        for ln in lines:
            if state == 0 and ln.strip() == 'lang "Thai"': state = 1; removed += 1; continue
            if state == 1:  # count line
                if ln.strip().isdigit(): state = 2; continue
                state = 0
            if state == 2:
                if ln.startswith('\t\t'): continue
                state = 0
            out.append(ln)
        if removed:
            o = os.path.join(OUT, os.path.relpath(p, SRC)); os.makedirs(os.path.dirname(o), exist_ok=True)
            data = '\n'.join(out).encode('utf-16-le'); open(o, 'wb').write((b'\xff\xfe' if bom else b'') + data)
            n_files += 1; n_blocks += removed
print('files', n_files, 'thai blocks removed', n_blocks)
