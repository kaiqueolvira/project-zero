import re
s = open('docs/more/novo/blocos/index.html', encoding='utf-8').read()
m = re.search(r'<script type="module">(.*)</script>', s, re.S)
open('docs/more/novo/v.mjs', 'w', encoding='utf-8').write(m.group(1))
print('modulo', len(m.group(1)))
