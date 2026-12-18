"""Runs research/10_opponents/scenarios.py unchanged except that its output goes to after/verify/scn_py (executes its text)."""
import sys, os, time
sys.dont_write_bytecode = True
sys.path.insert(0, 'research/10_opponents')
src = open('research/10_opponents/scenarios.py', encoding='utf-8').read()
src = src.replace("os.path.join(HERE, 'scn_", "os.path.join('after/verify/scn_py', 'scn_")
assert src.count("after/verify/scn_py") == 2
sys.argv = ['scenarios.py'] + sys.argv[1:]
t = time.time()
exec(compile(src, 'scenarios.py', 'exec'), {'__name__': '__main__', '__file__': os.path.abspath('research/10_opponents/scenarios.py')})
print('python seconds', time.time() - t)
