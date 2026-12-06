"""Move three census sites from choice-sites.json to choice-sites-left-out.json, each with its proof."""
import json, sys
root = sys.argv[1]
src = f"{root}/tests/fixtures/abilities/choice-sites.json"
out = f"{root}/tests/fixtures/abilities/choice-sites-left-out.json"
PROOF = {
    "advanced_class_guide:class_feature:special_bloodline_feat": {
        "reason": "no class grants it in PCGen",
        "proof": "Its row (acg_abilities_class.lst:479, CATEGORY:FEAT) is named only by the ABILITYLIST: of twelve ability categories (acg_abilitycategories.lst:59-63, :65-69; pos_abilitycategories.lst:12; egkc_abilitycategories.lst:23), and no line of the pinned tree grants any of them: each category's name appears only on its own ABILITYCATEGORY: line. A bloodrager's bloodline feats come from `Bloodrager Bloodline Feat` (acg_abilitycategories.lst:212, CATEGORY:Internal; BONUS:ABILITYPOOL at acg_abilities_class.lst:374), whose members are the BloodLineAdditional records themselves. The record is a general feat (the FEAT category carries no TYPE filter): the Feats sub-tab's, not a class-granted site.",
    },
    "inner_sea_world_guide:class_feature:pentamic_faith_hk": {
        "reason": "a superseded printing",
        "proof": "ag_abilities_class.lst:209 declares the same CATEGORY and KEY (`Special Ability`, `Pentamic Faith ~ HK`) as iswg_abilities_class.lst:80; PCGen holds one object per key, and under the supersession ruling (newest printing wins, operator 2026-08-16; the converter's reprint resolver) both orders' `ABILITY:Special Ability|AUTOMATIC|Pentamic Faith ~ HK|PREVARGTEQ:HKDiscipline,1` (iswg_abilities_class.lst:68, ag_abilities_class.lst:249) grant the newest printing. Its site stays in the population.",
        "newest_printing": "adventurers_guide:class_feature:pentamic_faith_hk",
    },
    "occult_adventures:class_feature:gifted_adept_psychic": {
        "reason": "nothing grants it in PCGen",
        "proof": "Its key `Gifted Adept ~ Psychic` appears on its own row only (oa_abilities_class.lst:2076). The trait that chose a Gifted Adept spell is commented out (uca_abilities_traits.lst:111 `#Gifted Adept`); the live trait (apg_abilities.lst:44) has no CHOOSE: or ABILITY:, and no line selects TYPE=Gifted Adept.",
    },
}
sites = json.load(open(src))
kept, left = [], []
for site in sites:
    hit = [r for r in site["rules"] if r in PROOF]
    if hit:
        left.append({"site": site, **PROOF[hit[0]]})
    else:
        kept.append(site)
assert len(left) == 3, left
raw = open(src).read()
indent = 0
open(src, "w").write(json.dumps(kept, indent=indent) + "\n")

json.dump(left, open(out, "w"), indent=2, ensure_ascii=False)
open(out, "a").write("\n")
print(len(sites), "->", len(kept), "kept,", len(left), "left out")
