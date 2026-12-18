# Glue: add --adn-fix to pipe.py's conversion (one-off edit; the switch changes only Ad Nauseam positions)
p = 'research/21_exploration/pipe.py'
s = open(p, encoding='utf-8').read()
if '--adn-fix' not in s:
    s = s.replace("'--with-necro', '--goryo-exile',", "'--with-necro', '--goryo-exile', '--adn-fix',")
    open(p, 'w', encoding='utf-8', newline='').write(s)
print('--adn-fix' in s)
