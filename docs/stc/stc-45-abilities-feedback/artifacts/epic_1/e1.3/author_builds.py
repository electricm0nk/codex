#!/usr/bin/env python3
"""Scratch authoring aid: writes builds.tsv from the table below (not committed; the TSV is the artifact)."""
import sys

R = "https://rpgbot.net/pathfinder/characters/classes/"
GA = "https://feeneygames.github.io/PFGuideArchive/archive/"

# Wondrous slot items by tier (low 3-6, mid 7-13, high 14-20), several per slot so the set varies.
TIER = {
    "low": {
        "Belt": ["Belt of tumbling", "Belt of giant strength +2", "Belt of incredible dexterity +2", "Belt of mighty constitution +2"],
        "Body": ["Corset of the vishkanya", "Robe of bones", "Corset of the vishkanya"],
        "Chest": ["Vest of surgery", "Bodywrap of mighty strikes +1", "Vest of surgery"],
        "Eyes": ["Eyes of the eagle", "Lenses of detection", "Eyes of the eagle"],
        "Feet": ["Boots of the cat", "Boots of friendly terrain", "Boots of elvenkind"],
        "Hands": ["Gloves of reconnaissance", "Gloves of arrow snaring", "Gloves of reconnaissance"],
        "Head": ["Hat of disguise", "Hat of disguise", "Helm of comprehend languages and read magic"],
        "Neck": ["Amulet of natural armor +1", "Amulet of natural armor +1", "Amulet of mighty fists +1"],
        "Ring": ["Ring of protection +1", "Ring of feather falling", "Ring of sustenance"],
        "Shoulders": ["Cloak of resistance +1", "Cloak of resistance +1", "Cloak of elvenkind"],
        "Wrist": ["Burglar's bracers", "Bracers of armor +1", "Bracers of falcon's aim"],
    },
    "mid": {
        "Belt": ["Belt of giant strength +4", "Belt of incredible dexterity +4", "Belt of physical might +2", "Belt of mighty constitution +4"],
        "Body": ["Cassock of the clergy", "Robe of bones", "Monk's robe"],
        "Chest": ["Vest of escape", "Sipping jacket", "Bodywrap of mighty strikes +2"],
        "Eyes": ["Goggles of night", "Lenses of detection", "Goggles of minute seeing"],
        "Feet": ["Boots of striding and springing", "Slippers of spider climbing", "Boots of levitation"],
        "Hands": ["Glove of storing", "Gloves of arrow snaring", "Gauntlet of rust"],
        "Head": ["Jingasa of the fortunate soldier", "Circlet of persuasion", "Helm of comprehend languages and read magic"],
        "Neck": ["Amulet of natural armor +2", "Amulet of mighty fists +2", "Amulet of proof against detection and location"],
        "Ring": ["Ring of protection +2", "Ring of protection +1;Ring of evasion", "Ring of freedom of movement"],
        "Shoulders": ["Cloak of resistance +3", "Cloak of displacement, minor", "Cloak of the manta ray"],
        "Wrist": ["Bracers of armor +2", "Bracers of archery, lesser", "Bracers of falcon's aim"],
    },
    "high": {
        "Belt": ["Belt of physical perfection +4", "Belt of physical might +4", "Belt of giant strength +6", "Belt of incredible dexterity +6"],
        "Body": ["Robe of arcane heritage", "Monk's robe", "Robe of the archmagi"],
        "Chest": ["Vest of escape", "Bodywrap of mighty strikes +4", "Sipping jacket"],
        "Eyes": ["Goggles of night", "Eyes of the eagle", "Lenses of detection"],
        "Feet": ["Boots of speed", "Winged boots", "Boots of striding and springing"],
        "Hands": ["Gloves of dueling", "Glove of storing", "Gauntlet of rust"],
        "Head": ["Helm of telepathy", "Jingasa of the fortunate soldier", "Circlet of persuasion"],
        "Neck": ["Amulet of natural armor +4", "Amulet of mighty fists +3", "Amulet of natural armor +3"],
        "Ring": ["Ring of protection +3;Ring of freedom of movement", "Ring of protection +4;Ring of evasion", "Ring of wizardry I;Ring of protection +2"],
        "Shoulders": ["Cloak of resistance +5", "Cloak of displacement, major", "Cloak of resistance +4"],
        "Wrist": ["Bracers of armor +4", "Bracers of archery, greater", "Bracers of falcon's aim"],
    },
}
HEADBAND = {"low": "+2", "mid": "+4", "high": "+6"}
HB = {"int": "Headband of vast intelligence", "wis": "Headband of inspired wisdom", "cha": "Headband of alluring charisma", "phys": "Headband of mental prowess"}

# slug, classes, level, race, mental stat, feats, Armor, Shield, WieldMain, WieldOff, containers, link
B = [
 ("aegis","aegis:5",5,"Dwarf","wis","Power Attack;Psionic Body;Cleave","+1 mithral chain shirt","+1 darkwood heavy wooden shield","+1 cold iron longsword","Cold iron dagger","",GA+"[PF] Armor of the Mind։ The Aegis/PFArmoroftheMindTheAegis.html"),
 ("alchemist","alchemist:2",2,"Tiefling","int","Throw Anything;Point-Blank Shot","+1 studded leather","","+1 light crossbow","Cold iron dagger","Backpack{Alchemist's fire x5;Acid x3;Trail rations x4}|Belt pouch{Chalk x2;Flint and steel}",R+"alchemist/"),
 ("antipaladin","antipaladin:6",6,"Half-Orc","cha","Power Attack;Furious Focus;Improved Initiative","+1 mithral breastplate","+1 darkwood buckler","+1 cold iron greatsword","Spiked gauntlet","",R+"antipaladin/"),
 ("arcanist","arcanist:10",10,"Elf","int","Spell Focus (Evocation);Spell Penetration;Improved Initiative;Toughness;Extend Spell","+2 haramaki","+1 mithral buckler","+1 quarterstaff","Wand of magic missile","",R+"arcanist/"),
 ("barbarian","barbarian:7/fighter:2",9,"Half-Orc","wis","Power Attack;Furious Focus;Cleave;Extra Rage Power;Weapon Focus (Greataxe);Improved Critical (Greataxe)","+2 mithral breastplate","+1 darkwood buckler","+2 adamantine greataxe","Spiked gauntlet","",R+"barbarian/"),
 ("bard","bard:10",10,"Half-Elf","cha","Lingering Performance;Spell Focus (Enchantment);Improved Initiative;Weapon Finesse;Skill Focus (Perform (Sing))","+2 glamered mithral chain shirt","+1 mithral buckler","+1 keen rapier","Cold iron dagger","",R+"bard/"),
 ("bloodrager","bloodrager:3",3,"Human","wis","Power Attack;Furious Focus;Toughness","+1 breastplate","Darkwood buckler","+1 greatsword","Spiked gauntlet","",R+"bloodrager/"),
 ("brawler","brawler:18",18,"Human","wis","Improved Unarmed Strike;Power Attack;Dodge;Combat Reflexes;Improved Critical (Unarmed Strike);Weapon Focus (Unarmed Strike);Improved Trip;Greater Trip;Improved Initiative;Snap Shot","+4 mithral chain shirt","+3 mithral buckler","+3 adamantine cestus","+3 adamantine cestus","Bag of holding (type II){Silk rope (50 ft.);Potion of cure serious wounds x3;Explorer's outfit}",R+"brawler/"),
 ("cavalier","cavalier:12",12,"Human","cha","Mounted Combat;Ride-By Attack;Spirited Charge;Power Attack;Furious Focus;Improved Initiative;Mounted Skirmisher","+3 mithral full plate","+2 darkwood heavy wooden shield","+2 flaming lance","+1 cold iron longsword","",R+"cavalier/"),
 ("cleric","cleric:5",5,"Dwarf","wis","Selective Channeling;Extra Channel;Improved Channel","+1 breastplate","+1 heavy steel shield","+1 heavy mace","Wand of cure light wounds","",R+"cleric/"),
 ("cryptic","cryptic:3",3,"Human","int","Point-Blank Shot;Precise Shot","+1 haramaki","Darkwood buckler","+1 light crossbow","Cold iron dagger","",GA+"Seeing the Writing in the Wall։ A Cryptic Guide/SeeingtheWritingintheWallACrypticGuide.html"),
 ("dread","dread:18",18,"Tiefling","cha","Psionic Talent;Improved Initiative;Weapon Finesse;Combat Reflexes;Dazzling Display;Shatter Defenses;Weapon Focus (Kukri);Improved Critical (Kukri);Persuasive;Iron Will","+4 shadow mithral chain shirt","+3 mithral buckler","+3 keen kukri","+2 cold iron kukri","",GA+"Dread Guide/DreadGuide.html"),
 ("druid","druid:14",14,"Gnome","wis","Natural Spell;Augment Summoning;Spell Focus (Conjuration);Superior Summoning;Toughness;Improved Initiative;Wild Speech","+3 dragonhide breastplate","+2 darkwood heavy wooden shield","+3 scimitar","Wand of cure moderate wounds","Handy haversack{Holly and mistletoe;Healer's kit;Trail rations x7}",R+"druid/"),
 ("fighter","fighter:15",15,"Human","wis","Power Attack;Furious Focus;Weapon Focus (Glaive);Weapon Specialization (Glaive);Combat Reflexes;Lunge;Improved Critical (Glaive);Greater Weapon Focus (Glaive);Greater Weapon Specialization (Glaive);Critical Focus;Bleeding Critical;Step Up;Improved Initiative;Iron Will;Dazzling Display","+4 adamantine full plate","+3 darkwood buckler","+3 keen glaive","Spiked gauntlet","",R+"fighter/"),
 ("gunslinger","gunslinger:5",5,"Halfling","wis","Rapid Reload (Pistol);Point-Blank Shot;Precise Shot;Deadly Aim","+1 mithral chain shirt","Darkwood buckler","+1 pistol","Masterwork pistol","Backpack{Black powder x10;Firearm bullet x20;Silk rope (50 ft.)}|Powder horn{Black powder x20}",R+"gunslinger/"),
 ("hunter","hunter:14",14,"Elf","wis","Point-Blank Shot;Precise Shot;Rapid Shot;Manyshot;Deadly Aim;Outflank;Precise Strike;Improved Precise Shot","+3 mithral chain shirt","+2 mithral buckler","+3 composite longbow (+2 Str)","+1 cold iron short sword","",R+"hunter/"),
 ("inquisitor","inquisitor:10",10,"Human","wis","Power Attack;Furious Focus;Outflank;Precise Strike;Improved Initiative;Weapon Focus (Longspear)","+2 mithral breastplate","+1 darkwood buckler","+2 bane longspear","Cold iron dagger","",R+"inquisitor/"),
 ("investigator","investigator:6",6,"Half-Elf","int","Weapon Finesse;Combat Expertise;Extra Investigator Talent;Improved Initiative","+1 mithral chain shirt","Darkwood buckler","+1 rapier","Cold iron dagger","Backpack{Alchemist's kit;Magnifying glass;Thieves' tools}|Belt pouch{Chalk x2}",R+"investigator/"),
 ("kineticist","kineticist:18",18,"Ifrit","phys","Point-Blank Shot;Precise Shot;Weapon Focus (Ray);Extra Wild Talent;Improved Initiative;Toughness;Weapon Focus (Kinetic Blast);Iron Will;Lightning Reflexes;Kinetic Leap","+4 mithral breastplate","+3 mithral buckler","+2 cold iron dagger","Wand of cure moderate wounds","",R+"kineticist/"),
 ("magus","magus:9",9,"Elf","int","Weapon Finesse;Arcane Strike;Intensified Spell;Improved Initiative;Weapon Focus (Scimitar);Dervish Dance","+2 mithral chain shirt","+1 mithral buckler","+2 keen scimitar","Wand of shocking grasp","",R+"magus/"),
 ("marksman","marksman:18",18,"Human","wis","Point-Blank Shot;Precise Shot;Rapid Shot;Manyshot;Deadly Aim;Improved Precise Shot;Clustered Shots;Psionic Shot;Improved Critical (Composite longbow);Weapon Focus (Composite longbow);Pinpoint Targeting","+4 mithral breastplate","+3 mithral buckler","+4 composite longbow (+4 Str)","+2 cold iron short sword","",GA+"Marksman Mastery։ You Only Get One Shot/MarksmanMasteryYouOnlyGetOneShot.html"),
 ("medium","medium:15",15,"Human","cha","Power Attack;Furious Focus;Extra Spirit Surge;Improved Initiative;Toughness;Weapon Focus (Greatsword);Iron Will;Combat Reflexes","+3 mithral breastplate","+2 darkwood buckler","+3 greatsword","Spiked gauntlet","",R+"medium/"),
 ("mesmerist","mesmerist:17",17,"Half-Elf","cha","Psychic Maestro;Improved Initiative;Spell Focus (Enchantment);Greater Spell Focus (Enchantment);Toughness;Extra Mesmerist Tricks;Combat Casting;Persuasive;Iron Will","+4 glamered mithral chain shirt","+3 mithral buckler","+3 cold iron rapier","+1 cold iron dagger","",R+"mesmerist/"),
 ("monk","monk:5",5,"Human","wis","Improved Unarmed Strike;Stunning Fist;Dodge;Weapon Focus (Unarmed Strike);Improved Grapple;Combat Reflexes","+1 haramaki","Darkwood buckler","+1 cold iron kama","Cold iron kama","",R+"monk/"),
 ("ninja","ninja:13",13,"Human","cha","Weapon Finesse;Two-Weapon Fighting;Improved Two-Weapon Fighting;Point-Blank Shot;Rapid Shot;Weapon Focus (Shuriken);Precise Shot","+3 mithral chain shirt","+2 mithral buckler","+2 wakizashi","+1 cold iron wakizashi","Backpack{Shuriken x20;Smoke pellet x5;Silk rope (50 ft.)}",R+"ninja/"),
 ("occultist","occultist:2",2,"Human","int","Power Attack;Furious Focus","+1 studded leather","Darkwood buckler","Cold iron longsword","Cold iron dagger","",R+"occultist/"),
 ("oracle","oracle:4/sorcerer:4/mystic_theurge:5",13,"Aasimar","cha","Eschew Materials;Improved Initiative;Spell Focus (Evocation);Combat Casting;Toughness;Spell Penetration;Extend Spell","+3 celestial armor","+2 mithral buckler","+2 quarterstaff","Wand of cure moderate wounds","",R+"oracle/"),
 ("paladin","paladin:2/sorcerer:15",17,"Aasimar","cha","Eschew Materials;Improved Initiative;Spell Focus (Evocation);Greater Spell Focus (Evocation);Spell Penetration;Greater Spell Penetration;Combat Casting;Toughness;Extend Spell","+4 mithral breastplate","+3 mithral buckler","+3 holy longsword","+1 cold iron dagger","",R+"paladin/"),
 ("psion","psion:15",15,"Human","int","Psionic Talent;Psionic Meditation;Empower Power;Improved Initiative;Toughness;Expanded Knowledge;Overchannel;Quicken Power;Iron Will","+3 haramaki","+2 mithral buckler","+2 quarterstaff","Cold iron dagger","",GA+"Mind Over Everything։ A Pathfinder Psion Handbook/MindOverEverythingAPathfinderPsionHandbook.html"),
 ("psychic","psychic:2",2,"Human","int","Improved Initiative;Psychic Sensitivity","+1 haramaki","","Cold iron quarterstaff","Cold iron dagger","",R+"psychic/"),
 ("psychic_warrior","psychic_warrior:15",15,"Dwarf","wis","Power Attack;Furious Focus;Psionic Weapon;Deep Impact;Psionic Meditation;Weapon Focus (Bastard sword);Exotic Weapon Proficiency (Bastard sword);Improved Critical (Bastard sword);Improved Initiative;Iron Will","+4 mithral full plate","+3 darkwood heavy wooden shield","+3 adamantine bastard sword","Cold iron dagger","",GA+"Memory Muscle։ The Psychic Warrior Handbook/MemoryMuscleThePsychicWarriorHandbook.html"),
 ("ranger","ranger:1",1,"Elf","wis","Point-Blank Shot","+1 leather armor","","Cold iron longsword","+1 composite longbow","",R+"ranger/"),
 ("rogue","rogue:12/shadowdancer:7",19,"Drow","cha","Weapon Finesse;Two-Weapon Fighting;Improved Two-Weapon Fighting;Greater Two-Weapon Fighting;Combat Reflexes;Dodge;Mobility;Combat Expertise;Stealthy;Improved Initiative","+4 shadow mithral chain shirt","+3 mithral buckler","+4 keen rapier","+3 cold iron short sword","Bag of holding (type I){Thieves' tools, masterwork;Silk rope (50 ft.);Grappling hook}|Belt pouch{Chalk x2;Drow poison x3}",R+"rogue/"),
 ("samurai","samurai:15",15,"Human","cha","Mounted Combat;Power Attack;Furious Focus;Exotic Weapon Proficiency (Katana);Weapon Focus (Katana);Improved Critical (Katana);Critical Focus;Improved Initiative;Iron Will;Dazzling Display","+4 o-yoroi","+3 darkwood buckler","+3 keen katana","+1 cold iron wakizashi","",R+"samurai/"),
 ("shaman","shaman:6",6,"Half-Elf","wis","Extra Hex;Spell Focus (Necromancy);Improved Initiative","+1 haramaki","Darkwood buckler","+1 quarterstaff","Wand of cure light wounds","",R+"shaman/"),
 ("shifter","shifter:10",10,"Half-Orc","wis","Power Attack;Improved Natural Attack (Bite);Weapon Focus (Bite);Toughness;Improved Initiative;Iron Will","+2 dragonhide breastplate","+1 darkwood buckler","+2 cold iron kukri","Spiked gauntlet","",GA+"Archmage Variel's Guide to the Shifter/ArchmageVarielsGuidetotheShifter.html"),
 ("skald","skald:6/shifter:4",10,"Human","cha","Power Attack;Furious Focus;Extra Rage Power;Lingering Performance;Improved Initiative","+2 mithral breastplate","+1 darkwood buckler","+2 cold iron greataxe","Spiked gauntlet","Backpack{Bedroll;Trail rations x5;Explorer's outfit}|Belt pouch{Flint and steel}",R+"skald/"),
 ("slayer","slayer:19",19,"Half-Orc","wis","Power Attack;Furious Focus;Combat Reflexes;Improved Critical (Falchion);Weapon Focus (Falchion);Critical Focus;Staggering Critical;Improved Initiative;Iron Will;Toughness","+4 adamantine breastplate","+3 darkwood buckler","+4 keen falchion","Spiked gauntlet","",R+"slayer/"),
 ("sorcerer","sorcerer:5/dragon_disciple:4",9,"Half-Orc","cha","Eschew Materials;Power Attack;Improved Initiative;Arcane Strike;Toughness","+2 mithral chain shirt","+1 mithral buckler","+2 greatsword","Spiked gauntlet","",R+"sorcerer/"),
 ("soulknife","soulknife:9",9,"Human","wis","Weapon Finesse;Two-Weapon Fighting;Improved Two-Weapon Fighting;Psionic Meditation;Weapon Focus (Mind blade);Improved Initiative","+2 mithral chain shirt","+1 mithral buckler","+2 cold iron short sword","+1 cold iron short sword","","https://forums.giantitp.com/showthread.php?p=23310672"),
 ("spiritualist","spiritualist:11",11,"Half-Elf","wis","Improved Initiative;Extra Phantom Ability;Toughness;Combat Casting;Spell Focus (Enchantment);Iron Will","+2 haramaki","+1 mithral buckler","+2 cold iron spear","Wand of cure light wounds","",R+"spiritualist/"),
 ("summoner","summoner:9",9,"Gnome","cha","Augment Summoning;Spell Focus (Conjuration);Superior Summoning;Improved Initiative;Toughness","+2 mithral chain shirt","+1 mithral buckler","+1 cold iron morningstar","Wand of cure light wounds","",R+"summoner/"),
 ("swashbuckler","swashbuckler:14",14,"Half-Elf","cha","Weapon Finesse;Slashing Grace;Dodge;Combat Reflexes;Improved Critical (Rapier);Critical Focus;Combat Expertise;Mobility;Improved Initiative;Weapon Focus (Rapier)","+3 mithral chain shirt","+2 mithral buckler","+3 keen rapier","+1 cold iron dagger","",R+"swashbuckler/"),
 ("tactician","tactician:3",3,"Human","int","Psionic Meditation;Improved Initiative","+1 haramaki","Darkwood buckler","+1 light crossbow","Cold iron dagger","","https://forums.giantitp.com/archive/index.php/t-228324.html"),
 ("unchained_barbarian","unchained_barbarian:4",4,"Half-Orc","wis","Power Attack;Furious Focus;Extra Rage Power","+1 breastplate","Darkwood buckler","+1 greataxe","Spiked gauntlet","",R+"unchained_barbarian/"),
 ("unchained_monk","unchained_monk:14",14,"Human","wis","Improved Unarmed Strike;Stunning Fist;Dragon Style;Dragon Ferocity;Dodge;Combat Reflexes;Improved Critical (Unarmed Strike);Weapon Focus (Unarmed Strike);Power Attack;Improved Initiative;Iron Will","+3 haramaki","+2 darkwood buckler","+3 cold iron kama","+1 cold iron kama","",R+"unchained_monk/"),
 ("unchained_rogue","unchained_rogue:6",6,"Halfling","cha","Weapon Finesse;Two-Weapon Fighting;Combat Reflexes","+1 mithral chain shirt","Darkwood buckler","+1 short sword","Cold iron short sword","",R+"unchained_rogue/"),
 ("unchained_summoner","unchained_summoner:4",4,"Gnome","cha","Augment Summoning;Spell Focus (Conjuration)","+1 haramaki","Darkwood buckler","+1 light crossbow","Cold iron dagger","",R+"unchained_summoner/"),
 ("vigilante","vigilante:10",10,"Human","cha","Weapon Finesse;Combat Expertise;Improved Initiative;Dodge;Mobility;Weapon Focus (Rapier)","+2 glamered mithral chain shirt","+1 mithral buckler","+2 rapier","Cold iron dagger","",R+"vigilante/"),
 ("vitalist","vitalist:3",3,"Human","wis","Psionic Meditation;Toughness","+1 haramaki","Darkwood buckler","+1 quarterstaff","Cold iron dagger","","https://forums.giantitp.com/archive/index.php/t-540623.html"),
 ("warpriest","warpriest:20",20,"Dwarf","wis","Power Attack;Furious Focus;Weapon Focus (Dwarven waraxe);Improved Critical (Dwarven waraxe);Critical Focus;Improved Initiative;Shield Focus;Toughness;Iron Will;Improved Shield Bash;Shield Slam;Combat Reflexes;Cleave","+5 adamantine full plate","+4 heavy steel shield","+5 holy dwarven waraxe","+1 cold iron dagger","",R+"warpriest/"),
 ("wilder","wilder:11",11,"Human","cha","Psionic Talent;Empower Power;Improved Initiative;Toughness;Psionic Meditation;Overchannel","+2 haramaki","+1 mithral buckler","+1 cold iron quarterstaff","Cold iron dagger","",GA+"[PF] Where the Wilder Things Are։ The Pathfinder Wilder/PFWheretheWilderThingsAreThePathfinderWilder.html"),
 ("witch","witch:6",6,"Drow","int","Extra Hex;Spell Focus (Enchantment);Improved Initiative;Accursed Hex","+1 haramaki","Darkwood buckler","+1 quarterstaff","Wand of cure light wounds","Backpack{Spell component pouch;Trail rations x3;Ink and pen}|Belt pouch{Chalk x2}",R+"witch/"),
 ("wizard","wizard:5/fighter:1/eldritch_knight:4",10,"Elf","int","Arcane Strike;Combat Casting;Power Attack;Improved Initiative;Weapon Focus (Longsword);Toughness;Scribe Scroll","+2 mithral chain shirt","+1 mithral buckler","+2 keen longsword","Wand of shocking grasp","",R+"wizard/"),
]

ROLE = {'aegis': 'str', 'alchemist': 'ranged', 'antipaladin': 'str', 'arcanist': 'arcane', 'barbarian': 'str', 'bard': 'arcane', 'bloodrager': 'str', 'brawler': 'unarmed', 'cavalier': 'str', 'cleric': 'divine', 'cryptic': 'ranged', 'dread': 'dex', 'druid': 'divine', 'fighter': 'str', 'gunslinger': 'ranged', 'hunter': 'ranged', 'inquisitor': 'str', 'investigator': 'dex', 'kineticist': 'ranged', 'magus': 'dex', 'marksman': 'ranged', 'medium': 'str', 'mesmerist': 'psi', 'monk': 'unarmed', 'ninja': 'dex', 'occultist': 'str', 'oracle': 'divine', 'paladin': 'sorc', 'psion': 'psi', 'psychic': 'psi', 'psychic_warrior': 'str', 'ranger': 'ranged', 'rogue': 'dex', 'samurai': 'str', 'shaman': 'divine', 'shifter': 'str', 'skald': 'str', 'slayer': 'str', 'sorcerer': 'sorc', 'soulknife': 'dex', 'spiritualist': 'psi', 'summoner': 'arcane', 'swashbuckler': 'dex', 'tactician': 'psi', 'unchained_barbarian': 'str', 'unchained_monk': 'unarmed', 'unchained_rogue': 'dex', 'unchained_summoner': 'arcane', 'vigilante': 'dex', 'vitalist': 'psi', 'warpriest': 'str', 'wilder': 'psi', 'witch': 'arcane', 'wizard': 'arcane'}

COLUMNS = ["slug", "classes", "level", "race", "feats", "Armor", "Shield", "Belt", "Body", "Chest", "Eyes", "Feet", "Hands", "Head",
           "Headband", "Neck", "Ring", "Shoulders", "Wrist", "WieldMain", "WieldOff", "containers", "link"]


MARTIAL = {"str", "dex", "ranged", "unarmed"}
ARCANE = {"arcane", "sorc"}


def slot_items(role, t, i):
    lo, mid, hi = t == "low", t == "mid", t == "high"
    pick = lambda low, m, h: low if lo else m if mid else h
    s = {}
    if role == "str":
        s["Belt"] = pick("Belt of giant strength +2", "Belt of giant strength +4", ["Belt of physical might +4", "Belt of giant strength +6"][i % 2])
    elif role in ("dex", "ranged", "unarmed"):
        s["Belt"] = pick("Belt of incredible dexterity +2", ["Belt of incredible dexterity +4", "Belt of physical might +2"][i % 2], "Belt of physical perfection +4")
    else:
        s["Belt"] = pick("Belt of mighty constitution +2", "Belt of mighty constitution +4", "Belt of mighty constitution +6")
    if role == "unarmed":
        s["Body"] = pick("Corset of the vishkanya", "Monk's robe", "Monk's robe")
    elif role == "divine":
        s["Body"] = pick("Corset of the vishkanya", "Cassock of the clergy", "Cassock of the clergy")
    elif role == "sorc":
        s["Body"] = pick("Corset of the vishkanya", "Robe of arcane heritage", "Robe of arcane heritage")
    elif role == "arcane":
        s["Body"] = pick("Corset of the vishkanya", "Robe of bones", "Robe of the archmagi")
    else:
        s["Body"] = "Corset of the vishkanya"
    if role == "unarmed":
        s["Chest"] = pick("Bodywrap of mighty strikes +1", "Bodywrap of mighty strikes +2", "Bodywrap of mighty strikes +4")
    elif role in ("dex", "ranged"):
        s["Chest"] = pick("Vest of surgery", "Vest of escape", "Vest of escape")
    else:
        s["Chest"] = pick("Vest of surgery", "Sipping jacket", ["Sipping jacket", "Vest of escape"][i % 2])
    if role == "ranged":
        s["Eyes"] = pick("Eyes of the eagle", "Goggles of night", "Eyes of the eagle")
    elif role in MARTIAL:
        s["Eyes"] = pick("Eyes of the eagle", "Goggles of night", "Goggles of night")
    else:
        s["Eyes"] = pick("Lenses of detection", ["Lenses of detection", "Goggles of minute seeing"][i % 2], "Goggles of night")
    if role in ("dex", "unarmed"):
        s["Feet"] = pick("Boots of elvenkind", "Boots of striding and springing", "Boots of speed")
    elif role in MARTIAL:
        s["Feet"] = pick("Boots of the cat", "Boots of striding and springing", "Boots of speed")
    else:
        s["Feet"] = pick("Boots of friendly terrain", ["Slippers of spider climbing", "Boots of levitation"][i % 2], "Winged boots")
    if role in ("str", "dex"):
        s["Hands"] = pick("Gloves of reconnaissance", "Glove of storing", "Gloves of dueling")
    elif role in ("ranged", "unarmed"):
        s["Hands"] = pick("Gloves of reconnaissance", "Gloves of arrow snaring", "Gloves of arrow snaring")
    else:
        s["Hands"] = pick("Gloves of reconnaissance", "Glove of storing", "Glove of storing")
    if role in MARTIAL:
        s["Head"] = pick("Hat of disguise", "Jingasa of the fortunate soldier", "Jingasa of the fortunate soldier")
    elif role in ("sorc", "psi"):
        s["Head"] = pick("Hat of disguise", "Circlet of persuasion", "Helm of telepathy")
    else:
        s["Head"] = pick("Hat of disguise", "Helm of comprehend languages and read magic", "Helm of telepathy")
    if role == "unarmed":
        s["Neck"] = pick("Amulet of mighty fists +1", "Amulet of mighty fists +2", "Amulet of mighty fists +3")
    else:
        s["Neck"] = pick("Amulet of natural armor +1", "Amulet of natural armor +2", ["Amulet of natural armor +3", "Amulet of natural armor +4"][i % 2])
    if role in ARCANE:
        s["Ring"] = pick("Ring of protection +1", "Ring of protection +2;Ring of wizardry I", "Ring of protection +3;Ring of wizardry II")
    elif role in ("dex", "ranged", "unarmed"):
        s["Ring"] = pick("Ring of feather falling", "Ring of protection +1;Ring of evasion", "Ring of protection +4;Ring of evasion")
    else:
        s["Ring"] = pick(["Ring of protection +1", "Ring of sustenance"][i % 2], "Ring of protection +2", "Ring of protection +3;Ring of freedom of movement")
    if role == "dex":
        s["Shoulders"] = pick("Cloak of elvenkind", "Cloak of displacement, minor", "Cloak of displacement, major")
    else:
        s["Shoulders"] = pick("Cloak of resistance +1", ["Cloak of resistance +3", "Cloak of the manta ray"][i % 2], ["Cloak of resistance +5", "Cloak of resistance +4"][i % 2])
    if role == "ranged":
        s["Wrist"] = pick("Bracers of falcon's aim", "Bracers of archery, lesser", "Bracers of archery, greater")
    elif role in ("dex", "unarmed"):
        s["Wrist"] = pick("Burglar's bracers", "Burglar's bracers", "Bracers of falcon's aim")
    elif role in MARTIAL:
        s["Wrist"] = pick("Burglar's bracers", "Bracers of falcon's aim", "Bracers of falcon's aim")
    else:
        s["Wrist"] = pick("Burglar's bracers", "Burglar's bracers", "Bracers of falcon's aim")
    return s


def tier(level):
    return "low" if level <= 6 else "mid" if level <= 13 else "high"


out = ["# seed: 20261203",
       "# Our own Pathfinder 1e import test set: one row per base class (rule and gate: scripts/oracle_harness/check_builds.py).",
       "# level = check_builds.py --draw --seed 20261203; a multiclass row lists its first class first. Slot columns are the",
       "# 16 BodySlot names; `;` separates two items in one slot; containers are Container{item;item}|Container{...}.",
       "\t".join(COLUMNS)]
for i, (slug, classes, level, race, stat, feats, armor, shield, main, off, cont, link) in enumerate(B):
    row = {"slug": slug, "classes": classes, "level": str(level), "race": race, "feats": feats, "Armor": armor,
           "Shield": shield, "WieldMain": main, "WieldOff": off, "containers": cont, "link": link}
    if level >= 3:
        row.update(slot_items(ROLE[slug], tier(level), i))
        row["Headband"] = f"{HB[stat]} {HEADBAND[tier(level)]}"
        if stat == "phys":
            row["Headband"] = f"Headband of mental prowess {HEADBAND[tier(level)]} (Wis, Cha)"
    else:
        for s in COLUMNS:
            row.setdefault(s, "")
    for v in row.values():
        assert "\t" not in v and "\n" not in v
    out.append("\t".join(row[c] for c in COLUMNS))
sys.stdout.write("\n".join(out) + "\n")
