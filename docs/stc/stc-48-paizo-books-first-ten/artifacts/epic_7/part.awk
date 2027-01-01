# Rows of packet P:  awk -v P=R1 -f part.awk <table>     Counts:  awk -f part.awk <table>
BEGIN{FS="\t"}
FNR==1{next}
{m=$5; b=$1; f=$2; p=""
 if(m~/^(creature-race-not-on-the-sheet|natural-attack-as-a-gear-line)$/) p="R7"
 else if(b=="oracle" && m~/^(armour-check-penalty|armour-and-shield-lines-no-engine-row|skill-parts-no-engine-row)$/) p="R2"
 else if(m=="gear-weight-not-read") p=(b~/^sf_/)?"R4":"R2"
 else if(m=="weapon-with-no-codex-row") p=(b=="skald")?"R4":"R1"
 else if(b~/^(cryptic|gunslinger)$/ && f~/^skill\.perception/) p="R4"
 else if(m=="skill-parts-no-engine-row" && f~/^skill\.knowledge/) p="R6"
 else if(b=="pf_Rogue" && f~/^skill\.disabledevice/) p="R1"
 else if(m~/^(weapon-attack-total|weapon-damage-ability|armour-or-shield-bonus-of-an-item|natural-armour-bonus|thrown-weapon-line)$/) p="R1"
 else if(m~/^(special-ability-no-engine-row|class-granted-bonus-feats|load-and-carried-weight-no-engine-row|class-spell-not-imported)$/) p="R2"
 else if(m~/^(drone-values-not-on-the-import|feat-target-not-resolved|feat-target-only-codex-holds|feat-only-codex-holds|spell-only-codex-holds)$/ || m~/-(ability-names|bulk-and-credits)$/) p="R3"
 else if(m~/^(casting-total-unattributed|casting-no-engine-row|psionic-manifesting-numbers|per-spell-numbers-no-engine-row)$/) p="R5"
 else if(m~/^(class-speed-bonus|armour-or-load-slows-speed|item-granted-skill-ranks)$/) p="R6"
 else p="UNASSIGNED"
 if(P!=""){ if(p==P) print; next }
 n[p]++; t++}
END{if(P=="") {for(k in n) print k"\t"n[k]; print "total\t"t}}
