"""Minimal PoE2 .datc64 / .datcl64 reader+writer (string columns only)."""
import json, struct, os
MARK = b'\xbb' * 8
SCHEMA = os.path.join(os.path.dirname(__file__), '..', 'schema', 'schema.min.json')
W = {'bool':1,'i16':2,'u16':2,'i32':4,'u32':4,'f32':4,'enumrow':4,'string':8,'row':8,'foreignrow':16}

_schema = None
def schema():
    global _schema
    if _schema is None:
        s = json.load(open(SCHEMA, encoding='utf-8'))
        _schema = {}
        for t in s['tables']:
            if t['validFor'] & 2:
                _schema[t['name'].lower()] = t
    return _schema

def col_layout(table):
    """list of (name, type, offset, width, array)"""
    out, off = [], 0
    for i, c in enumerate(schema()[table]['columns']):
        if c['array']: w = 16
        else: w = W[c['type']] * (2 if c.get('interval') else 1)
        out.append((c['name'] or f'_{i}', c['type'], off, w, c['array']))
        off += w
    return out, off

class Dat:
    def __init__(self, path):
        self.path = path
        self.wide = path.endswith('.datcl64')   # UTF-32 strings
        b = open(path, 'rb').read()
        self.rows = struct.unpack_from('<I', b)[0]
        m = b.find(MARK)
        self.fixed = bytearray(b[4:m])
        self.data = bytearray(b[m:])
        self.width = len(self.fixed) // self.rows if self.rows else 0
    def read_str(self, off):
        if self.wide:
            end = off
            while self.data[end:end+4] != b'\0\0\0\0': end += 4
            return self.data[off:end].decode('utf-32-le')
        end = off
        while self.data[end:end+4] != b'\0\0\0\0' or (end - off) % 2: end += 2
        return self.data[off:end].decode('utf-16-le')
    def get(self, row, coloff):
        return self.read_str(struct.unpack_from('<Q', self.fixed, row*self.width+coloff)[0])
    def get_arr(self, row, coloff):
        n, o = struct.unpack_from('<QQ', self.fixed, row*self.width+coloff)
        return [self.read_str(struct.unpack_from('<Q', self.data, o+8*i)[0]) for i in range(n)]
    def put(self, row, coloff, text):
        off = len(self.data)
        enc = text.encode('utf-32-le' if self.wide else 'utf-16-le') + b'\0\0\0\0'
        self.data += enc
        struct.pack_into('<Q', self.fixed, row*self.width+coloff, off)
    def save(self, path):
        with open(path, 'wb') as f:
            f.write(struct.pack('<I', self.rows)); f.write(self.fixed); f.write(self.data)
