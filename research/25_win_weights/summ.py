"""Throwaway tally (glue): attempt turns, protection at the attempt and kept sizes from each run's summary.txt (run.exe, 100k games)."""
import re, sys
R = 'research/21_exploration/runs/full'
for lab in sys.argv[1:]:
    t = open('%s/%s/summary.txt' % (R, lab)).read()
    ei = re.findall(r'(on turn 1|by turn 2|by turn 3)\s+[\d.]+%\s+[\d.]+%\s+([\d.]+)%\s+\|\s+([\d.]+)%\s+([\d.]+)%', t)
    kept = re.search(r'kept hand:\s+(.*)', t).group(1)
    avg = re.search(r'average cards kept:\s+([\d.]+)', t).group(1)
    sh = re.search(r'share of attempts that had free backup:\s+(.*?)\s+\(', t).group(1)
    print('%-8s attempts T1/byT2/byT3 %s | with backup (free / any) by T3 %s / %s | free-backup share by turn %s | kept %s | avg kept %s' % (
        lab, ' / '.join(e[1] for e in ei), ei[2][2], ei[2][3], sh, kept, avg))
