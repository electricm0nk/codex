"""Edit a converted sheet-rule package in place from a committed map, never by regenerating it.

  make  <before-dump> <after-dump> <package-dir> <map.tsv>   write the map: every file the converter change adds,
        changes or removes (before vs after, two `sheet_rule_convert --dump` runs: pre-change and post-change
        converter), with the sha256 the package file has now and the one it must have after
  apply <after-dump> <package-dir> <map.tsv>                  copy exactly the mapped files, each checked against
        its before sha first and its after sha last; any mismatch stops the run before a write
"""
import hashlib, os, shutil, sys

def sha(path):
    return hashlib.sha256(open(path, 'rb').read()).hexdigest() if os.path.exists(path) else '-'

def files(root):
    for dp, _, fn in os.walk(root):
        for f in fn:
            yield os.path.relpath(os.path.join(dp, f), root)

def make(before, after, package, out):
    rows = []
    for rel in sorted(set(files(before)) | set(files(after))):
        b, a = sha(os.path.join(before, rel)), sha(os.path.join(after, rel))
        if b == a:
            continue
        if not os.path.exists(os.path.join(package, rel)) and b != '-':
            continue  # tool-side output the package does not carry (var_names.json)
        if sha(os.path.join(package, rel)) != b:
            sys.exit(f'{rel}: the package differs from the pre-change dump; refusing')
        rows.append((rel, 'add' if b == '-' else 'delete' if a == '-' else 'replace', b, a))
    with open(out, 'w') as fh:
        fh.write('path\taction\tsha256_before\tsha256_after\n')
        fh.writelines('\t'.join(r) + '\n' for r in rows)
    print(f'{out}: {len(rows)} rows')

def apply(after, package, mapfile):
    rows = [l.rstrip('\n').split('\t') for l in open(mapfile)][1:]
    for rel, _, b, a in rows:
        if sha(os.path.join(package, rel)) != b:
            sys.exit(f'{rel}: before sha differs; nothing written')
        if a != '-' and sha(os.path.join(after, rel)) != a:
            sys.exit(f'{rel}: the dump differs from the map; nothing written')
    for rel, action, _, a in rows:
        dst = os.path.join(package, rel)
        if action == 'delete':
            os.remove(dst)
        else:
            os.makedirs(os.path.dirname(dst), exist_ok=True)
            shutil.copyfile(os.path.join(after, rel), dst)
        assert sha(dst) == a, rel
    print(f'applied {len(rows)} rows to {package}')

if __name__ == '__main__':
    {'make': make, 'apply': apply}[sys.argv[1]](*sys.argv[2:])
