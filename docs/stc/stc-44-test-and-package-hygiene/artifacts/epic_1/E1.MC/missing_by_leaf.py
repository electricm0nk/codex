import gzip, sys, collections, subprocess, re
# usage: missing.py <ws> <before.tsv.gz> <after.tsv> <slow-tier.tsv> <archived dir>
ws, before, after, slow, arch = sys.argv[1:6]
def leaves(rows): return collections.Counter(r[1].split('::')[-1] for r in rows if len(r) > 2 and r[2] == 'ok')
b = leaves([l.rstrip('\n').split('\t') for l in gzip.open(before, 'rt')])
a = leaves([l.rstrip('\n').split('\t') for l in open(after)])
slowset = collections.Counter(l.split('\t')[2].split('::')[-1] for l in list(open(slow))[1:] if l.split('\t')[0] == ws)
archtext = subprocess.run(['git', 'grep', '-h', '-E', r'fn [a-z0-9_]+', '--', arch], capture_output=True, text=True).stdout
archfns = set(re.findall(r'fn ([a-z0-9_]+)', archtext))
missing = b - a
added = a - b
out = collections.Counter()
for name, n in sorted(missing.items()):
    take_slow = min(n, slowset.get(name, 0)); 
    cause = 'slow' if take_slow == n else ('archived' if name in archfns else ('slow+other' if take_slow else 'merged_or_renamed'))
    out[cause] += n
    print(f"{ws}\t{name}\t{n}\t{cause}")
print(f"#{ws} before={sum(b.values())} after={sum(a.values())} missing={sum(missing.values())} added={sum(added.values())} by_cause={dict(out)}", file=sys.stderr)
for name, n in sorted(added.items()): print(f"{ws}\t{name}\t-{n}\tadded_in_after", file=sys.stderr)
