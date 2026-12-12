import re
from collections import Counter
TOK = re.compile(r'\[[^\[\]]*\]|<<[^<>]+>>|<[^<>{}]+>|\{\d+[^{}]*\}|%\d+%|\$\w+')
def tokens(s): return Counter(TOK.findall(s))
def check(en, tr):
    """Return None if ok, else reason. Markup/placeholders/keywords must survive unchanged."""
    if not tr or not tr.strip(): return 'empty'
    if tokens(en) != tokens(tr): return f'tokens {sorted((tokens(en)-tokens(tr)).elements())} vs {sorted((tokens(tr)-tokens(en)).elements())}'
    for ch in '{}':
        if en.count(ch) != tr.count(ch): return f'brace {ch}'
    if len(tr) > max(40, 3 * len(en)): return 'too long'
    return None
