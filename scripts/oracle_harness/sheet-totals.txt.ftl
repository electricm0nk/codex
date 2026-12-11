<#ftl encoding="UTF-8" strip_whitespace=true >
<#-- SD-35 AT-35-E2-005 (blockers.md B1) -- the sheet-totals BatchExporter template.
     Emits PCGen's own COMPUTED totals for one character as KEY=VALUE lines, one
     token per line, in the same machine-readable shape as SD-33's
     computed-values.txt.ftl, widened with the totals that template lacked and
     that the sheet-rule evaluator's Number lines feed: skills (total and the
     misc component the rules contribute to), initiative, speed, vision, DR,
     spell DCs / slots / known per class and level, per-weapon attack and
     damage, and every visible special ability and feat with its substituted
     DESCRIPTION (the words PCGen prints, numbers already filled in).
     Token names are the pcgen.io.exporttoken / plugin.exporttokens vocabulary
     the stock outputsheets/base.xml.ftl uses at the pinned oracle SHA. -->
NAME=${pcstring('NAME')}
RACE=${pcstring('RACE')}
TOTALLEVELS=${pcstring('TOTALLEVELS')}
CLASS.COUNT=${pcvar('COUNT[CLASSES]')?c}
<@loop from=0 to=pcvar('COUNT[CLASSES]-1') ; cls , cls_has_next>
CLASS.${cls}.NAME=${pcstring('CLASS.${cls}')}
CLASS.${cls}.LEVEL=${pcstring('CLASS.${cls}.LEVEL')}
</@loop>
<#list 0..5 as i>
STAT.${i}.NAME=${pcstring('STAT.${i}.NAME')}
STAT.${i}.SCORE=${pcstring('STAT.${i}')}
STAT.${i}.MOD=${pcstring('STAT.${i}.MOD')}
</#list>
HP=${pcstring('HP')}
AC.TOTAL=${pcstring('AC.Total')}
AC.TOUCH=${pcstring('AC.Touch')}
AC.FLATFOOTED=${pcstring('AC.Flatfooted')}
AC.BASE=${pcstring('AC.Base')}
AC.ARMOR=${pcstring('AC.Armor')}
AC.SHIELD=${pcstring('AC.Shield')}
AC.ABILITY=${pcstring('AC.Ability')}
AC.SIZE=${pcstring('AC.Size')}
AC.NATURALARMOR=${pcstring('AC.NaturalArmor')}
AC.DEFLECTION=${pcstring('AC.Deflection')}
AC.DODGE=${pcstring('AC.Dodge')}
AC.MISC=${pcstring('AC.Misc')}
ACCHECK=${pcstring('ACCHECK')}
BAB=${pcstring('ATTACK.MELEE.BASE')}
ATTACK.MELEE.TOTAL=${pcstring('ATTACK.MELEE.TOTAL')}
ATTACK.MELEE.MISC=${pcstring('ATTACK.MELEE.MISC')}
ATTACK.RANGED.TOTAL=${pcstring('ATTACK.RANGED.TOTAL')}
ATTACK.RANGED.MISC=${pcstring('ATTACK.RANGED.MISC')}
VAR.CMB=${pcstring('VAR.CMB.INTVAL')}
VAR.CMD=${pcstring('VAR.CMD.INTVAL')}
INITIATIVEMOD=${pcstring('INITIATIVEMOD')}
INITIATIVEMISC=${pcstring('INITIATIVEMISC')}
INITIATIVEBONUS=${pcstring('INITIATIVEBONUS')}
<#list pc.checks as check>
<#assign checknum = check?index />
CHECK.${checknum}.NAME=${pcstring('CHECK.${checknum}.NAME')}
CHECK.${checknum}.TOTAL=${pcstring('CHECK.${checknum}.TOTAL')}
CHECK.${checknum}.BASE=${pcstring('CHECK.${checknum}.BASE')}
CHECK.${checknum}.MISC=${pcstring('CHECK.${checknum}.MISC')}
</#list>
SKILL.COUNT=${pcvar('COUNT[SKILLS]')?c}
<@loop from=0 to=pcvar('COUNT[SKILLS]-1') ; skill , skill_has_next>
SKILL.${skill}.NAME=${pcstring('SKILL.${skill}')}
SKILL.${skill}.TOTAL=${pcstring('SKILL.${skill}.TOTAL')}
SKILL.${skill}.RANK=${pcstring('SKILL.${skill}.RANK')}
SKILL.${skill}.ABMOD=${pcstring('SKILL.${skill}.ABMOD')}
SKILL.${skill}.MISC=${pcstring('SKILL.${skill}.MISC')}
SKILL.${skill}.ACHECK=${pcstring('SKILL.${skill}.ACPNONE,YES,NONPROF,DOUBLE,WEIGHT')}
</@loop>
MOVE.COUNT=${pcvar('COUNT[MOVE]')?c}
<@loop from=0 to=pcvar('COUNT[MOVE]-1') ; move , move_has_next>
MOVE.${move}.NAME=${pcstring('MOVE.${move}.NAME')}
MOVE.${move}.RATE=${pcstring('MOVE.${move}.RATE')}
</@loop>
VISION=${pcstring('VISION')}
DR=${pcstring('DR')}
SR=${pcstring('SR')}
SPELLCLASS.COUNT=${pcvar('COUNT[SPELLCLASSES]')?c}
<@loop from=0 to=pcvar('COUNT[SPELLCLASSES]-1') ; sc , sc_has_next>
SPELLLISTCLASS.${sc}=${pcstring('SPELLLISTCLASS.${sc}')}
SPELLLISTCLASS.${sc}.LEVEL=${pcstring('SPELLLISTCLASS.${sc}.LEVEL')}
SPELLLISTCLASS.${sc}.CASTERLEVEL=${pcstring('SPELLLISTCLASS.${sc}.CASTERLEVEL')}
SPELLLISTCLASS.${sc}.CONCENTRATION=${pcstring('SPELLLISTCLASS.${sc}.CONCENTRATION')}
<#list 0..9 as lvl>
SPELLLISTCAST.${sc}.${lvl}=${pcstring('SPELLLISTCAST.${sc}.${lvl}')}
SPELLLISTKNOWN.${sc}.${lvl}=${pcstring('SPELLLISTKNOWN.${sc}.${lvl}')}
SPELLLISTDC.${sc}.${lvl}=${pcstring('SPELLLISTDC.${sc}.${lvl}')}
</#list>
</@loop>
WEAPON.COUNT=${pcvar('COUNT[EQTYPE.WEAPON]')?c}
<@loop from=0 to=pcvar('COUNT[EQTYPE.WEAPON]-1') ; weap , weap_has_next>
WEAPON.${weap}.NAME=${pcstring('WEAPON.${weap}.NAME')}
WEAPON.${weap}.TOTALHIT=${pcstring('WEAPON.${weap}.TOTALHIT')}
WEAPON.${weap}.DAMAGE=${pcstring('WEAPON.${weap}.DAMAGE')}
WEAPON.${weap}.CRIT=${pcstring('WEAPON.${weap}.CRIT')}
WEAPON.${weap}.MULT=${pcstring('WEAPON.${weap}.MULT')}
<#-- STC-45 E1.1: the printed weapon line's other values; TOTALHIT's full attack split one value per attack. -->
WEAPON.${weap}.CATEGORY=${pcstring('WEAPON.${weap}.CATEGORY')}
WEAPON.${weap}.RANGE=${pcstring('WEAPON.${weap}.RANGE')}
WEAPON.${weap}.BASEDAMAGE=${pcstring('WEAPON.${weap}.BASEDAMAGE')}
<#assign weap_attacks = pcstring('WEAPON.${weap}.TOTALHIT')?split('/') />
WEAPON.${weap}.ATTACK.COUNT=${weap_attacks?size?c}
<#list weap_attacks as weap_attack>
WEAPON.${weap}.ATTACK.${weap_attack?index}=${weap_attack?trim}
</#list>
</@loop>
<#-- STC-45 E1.1: a firearm's misfire (PCGen's fumble range) and capacity (the Capacity quality;
     a Pathfinder core firearm carries none, so the line is empty for it). -->
FIREARM.COUNT=${pcvar('COUNT[EQTYPE.Firearm]')?c}
<@loop from=0 to=pcvar('COUNT[EQTYPE.Firearm]-1') ; fa , fa_has_next>
FIREARM.${fa}.NAME=${pcstring('EQTYPE.Firearm.${fa}.NAME')}
FIREARM.${fa}.MISFIRE=${pcstring('EQTYPE.Firearm.${fa}.FUMBLERANGE')}
FIREARM.${fa}.CAPACITY=${pcstring('EQTYPE.Firearm.${fa}.QUALITY.Capacity')}
</@loop>
<#-- STC-45 E1.1: the Defense block's worn armour and shields, and the Encumbrance block. -->
MAXDEX=${pcstring('MAXDEX')}
SPELLFAILURE=${pcstring('SPELLFAILURE')}
ARMOR.COUNT=${pcvar('COUNT[EQTYPE.Armor]')?c}
<@loop from=0 to=pcvar('COUNT[EQTYPE.Armor]-1') ; arm , arm_has_next>
ARMOR.${arm}.NAME=${pcstring('ARMOR.Armor.ALL.${arm}.NAME')}
ARMOR.${arm}.TOTALAC=${pcstring('ARMOR.Armor.ALL.${arm}.TOTALAC')}
ARMOR.${arm}.MAXDEX=${pcstring('ARMOR.Armor.ALL.${arm}.MAXDEX')}
ARMOR.${arm}.ACCHECK=${pcstring('ARMOR.Armor.ALL.${arm}.ACCHECK')}
ARMOR.${arm}.SPELLFAIL=${pcstring('ARMOR.Armor.ALL.${arm}.SPELLFAIL')}
</@loop>
SHIELD.COUNT=${pcvar('COUNT[EQTYPE.Shield]')?c}
<@loop from=0 to=pcvar('COUNT[EQTYPE.Shield]-1') ; shd , shd_has_next>
SHIELD.${shd}.NAME=${pcstring('ARMOR.SHIELD.ALL.${shd}.NAME')}
SHIELD.${shd}.TOTALAC=${pcstring('ARMOR.SHIELD.ALL.${shd}.TOTALAC')}
SHIELD.${shd}.ACCHECK=${pcstring('ARMOR.SHIELD.ALL.${shd}.ACCHECK')}
SHIELD.${shd}.SPELLFAIL=${pcstring('ARMOR.SHIELD.ALL.${shd}.SPELLFAIL')}
</@loop>
TOTAL.WEIGHT=${pcstring('TOTAL.WEIGHT')}
TOTAL.LOAD=${pcstring('TOTAL.LOAD')}
WEIGHT.LIGHT=${pcstring('WEIGHT.LIGHT')}
WEIGHT.MEDIUM=${pcstring('WEIGHT.MEDIUM')}
WEIGHT.HEAVY=${pcstring('WEIGHT.HEAVY')}
<#-- Ability-category pools (cycle 3): PCGen has no export token for a category's pool, so
     the JEP `charbonusto("ABILITYPOOL", <category>)` total is emitted for every category the
     pinned Core Rulebook chain declares. `sheet_parity.py export` fills the list below from
     the data (`ABILITYCATEGORY:` rows) into a generated copy of this template; the marker
     line must stay exactly as written. -->
<#assign pool_categories = [] />
POOL.COUNT=${pool_categories?size?c}
<#list pool_categories as cat>
POOL.${cat?index}.NAME=${cat}
POOL.${cat?index}.SIZE=${pcvar("charbonusto(\"ABILITYPOOL\",\"${cat}\")")?c}
</#list>
<#-- Spell-like abilities (cycle 3): a `SPELLS:` token's spells sit in the spellbook the token
     names (Racial, Class, ...) under a class index the stock sheet walks from 0 to
     COUNT[SPELLRACE]+COUNT[CLASSES]-1; every book, class index and level is walked so the
     export is generic. -->
SPELLBOOK.COUNT=${pcvar('COUNT[SPELLBOOKS]')?c}
<@loop from=0 to=pcvar('COUNT[SPELLBOOKS]-1') ; book , book_has_next>
SPELLBOOK.${book}.NAME=${pcstring('SPELLBOOKNAME.${book}')}
<@loop from=0 to=pcvar('COUNT[SPELLRACE]+COUNT[CLASSES]-1') ; sc , sc_has_next>
<#list 0..9 as lvl>
<#assign nsp = pcvar('COUNT[SPELLSINBOOK.${sc}.${book}.${lvl}]')?number>
<#if (nsp > 0)>
<#list 0..(nsp-1) as sp>
SPELLMEM.${sc}.${book}.${lvl}.${sp}.NAME=${pcstring('SPELLMEM.${sc}.${book}.${lvl}.${sp}.NAME')}
SPELLMEM.${sc}.${book}.${lvl}.${sp}.TIMES=${pcstring('SPELLMEM.${sc}.${book}.${lvl}.${sp}.TIMES')}
SPELLMEM.${sc}.${book}.${lvl}.${sp}.TIMEUNIT=${pcstring('SPELLMEM.${sc}.${book}.${lvl}.${sp}.TIMEUNIT')}
SPELLMEM.${sc}.${book}.${lvl}.${sp}.CASTERLEVEL=${pcstring('SPELLMEM.${sc}.${book}.${lvl}.${sp}.CASTERLEVEL')}
SPELLMEM.${sc}.${book}.${lvl}.${sp}.DC=${pcstring('SPELLMEM.${sc}.${book}.${lvl}.${sp}.DC')}
</#list>
</#if>
</#list>
</@loop>
</@loop>
<#assign sacount = pcvar('countdistinct("ABILITIES","CATEGORY=Special Ability","VISIBILITY=DEFAULT[or]VISIBILITY=OUTPUT_ONLY")')?number>
SA.COUNT=${sacount?c}
<#list 0..(sacount-1) as sa>
SA.${sa}.NAME=${pcstring('ABILITYALL.Special Ability.VISIBLE.${sa}')}
SA.${sa}.DESC=${pcstring('ABILITYALL.Special Ability.VISIBLE.${sa}.DESC')}
</#list>
<#assign featcount = pcvar('countdistinct("ABILITIES","CATEGORY=FEAT","VISIBILITY=DEFAULT[or]VISIBILITY=OUTPUT_ONLY")')?number>
FEAT.COUNT=${featcount?c}
<#list 0..(featcount-1) as ft>
FEAT.${ft}.NAME=${pcstring('ABILITYALL.FEAT.VISIBLE.${ft}')}
FEAT.${ft}.DESC=${pcstring('ABILITYALL.FEAT.VISIBLE.${ft}.DESC')}
</#list>
