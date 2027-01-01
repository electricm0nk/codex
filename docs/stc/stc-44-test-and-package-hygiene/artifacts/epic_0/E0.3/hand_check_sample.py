"""Draw the E0.3 hand-check sample: 30 counted hits and 30 comment hits, seeded."""
import csv, random, sys
hits, seed = sys.argv[1], int(sys.argv[2])
rows = list(csv.DictReader(open(hits), delimiter="\t"))
rng = random.Random(seed)
for label, pop in (("COUNTED", [r for r in rows if r["class"] != "comment"]),
                   ("COMMENT", [r for r in rows if r["class"] == "comment"])):
    for n, r in enumerate(rng.sample(pop, 30), 1):
        src = ""
        if r["line"] != "0":
            with open(r["path"], errors="replace") as f:
                for i, l in enumerate(f, 1):
                    if i == int(r["line"]):
                        src = l.strip()[:140]
                        break
        print(f'{label}-{n:02d}\t{r["class"]}\t{r["path"]}:{r["line"]}\t{r["match"]}\t{src}')
