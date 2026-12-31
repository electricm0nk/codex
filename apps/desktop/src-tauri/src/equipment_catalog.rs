//! SD-19 equipment catalog browser — Tauri command adapter over the full
//! equipment table store of **every ingested PF1 book**: `crb`, `apg`,
//! `acg`, `beastiary1`, `advanced_race_guide` (ARG) and
//! `pathfinder_unchained` (PU).
//!
//! **This adapter served CRB alone until now.** The other five books'
//! equipment tables were fully ingested — with category, cost and (for
//! most) weight and description — but reached no user-facing surface at
//! all: not this catalog browser, not the Character Sheet's Add Equipment
//! picker (which calls `list_equipment`), and so not a character's own
//! gear list either. `reach_gate.rs`'s `OPEN_FINDINGS` recorded that gap
//! for `apg`/`acg`/`beastiary1`/`advanced_race_guide` equipment, and
//! named the remedy verbatim: "widen `build_equipment_catalog` across all
//! books and tag each DTO with its book, exactly the way
//! `spell_catalog.rs` and `feat_catalog.rs` were already widened for this
//! same defect." That is what this module now does.
//!
//! **Per-book types, one shared DTO.** Each book defines its own
//! structurally-similar-but-distinct `EquipmentTableEntry` (and its own
//! `EquipmentCategory`), so this module follows `spell_catalog.rs`'s
//! established precedent: one `map_<book>_entry` function per book,
//! feeding a single DTO that carries a `book` tag.
//!
//! **Two per-book shapes are worth stating plainly, because they are real
//! corpus facts rather than adapter shortcuts:**
//!
//! - `beastiary1` and `apg` expose their tables as a `EQUIPMENT_TABLE`
//!   const rather than an `equipment_tables()` accessor; `acg`, `arg`,
//!   `pu` and `crb` expose the accessor. Both are read here as-is.
//! - `pathfinder_unchained` has **no `EquipmentCategory` at all**. Its
//!   only ingested equipment content is `pu_equipmods.lst` — 42 Automatic
//!   Bonus Progression equipment *modifiers* — so every PU row is mapped
//!   to the `"Equipmods"` category. That is the literal truth of the
//!   source file (see `pathfinder_unchained::equipment_tables`'s own doc
//!   comment), not a placeholder.
//!
//! **Key uniqueness, derived rather than assumed.** An earlier draft of
//! this module asserted that equipment keys collide across books the way
//! item names might be expected to. Derived from the live tables, that is
//! false: there are **zero** cross-book key collisions across all six
//! books. What does exist is 316 keys duplicated *within CRB alone* (e.g.
//! `Holy Symbol (Silver)` twice, and a long run of
//! `Intelligent Item ~ Ability Score / …` rows), a pre-existing property
//! of `crb::equipment_tables` that this widening neither creates nor
//! fixes. Both figures are pinned by tests below so neither can drift
//! silently, and `key` is left untouched rather than book-prefixed
//! because existing callers (`equipment_resolver`, the sheet's Add
//! Equipment flow) resolve by the bare corpus key.
//!
//! Distinct from `character_hub`'s per-character Gear tab: this is a
//! standalone catalog view of every real equipment record the engine
//! knows about, not what one character happens to have equipped.

use serde::{Deserialize, Serialize};

use codex::rules_core::body_slots::{enhanceable_tags, is_magic_marked, worn_slot, BodySlot, Enhanceable};
use codex::rules_core::damage_total::resolve_base_damage_dice;
use codex::rules_core::equipment_resolver::{equipment_catalog_rows, equipment_converted_resolve};
use codex::rules_core::rules_catalog::{
    acg, advanced_race_guide as arg, apg, beastiary1, crb, pathfinder_unchained as pu,
    ultimate_combat as uc, ultimate_equipment as ue, ultimate_intrigue as ui,
    equipment_gap_tables, ultimate_magic as um, ultimate_psionics as upsi,
};

/// Which ingested book a catalog entry came from. Short codes are the wire
/// form; the frontend maps them to display labels, exactly as
/// `spell_catalog.rs`'s own `BOOK_*` codes do.
const BOOK_CRB: &str = "CRB";
const BOOK_APG: &str = "APG";
const BOOK_ACG: &str = "ACG";
const BOOK_B1: &str = "B1";
const BOOK_ARG: &str = "ARG";
const BOOK_PU: &str = "PU";
const BOOK_UI: &str = "UI";
const BOOK_UE: &str = "UE";
const BOOK_UM: &str = "UM";
const BOOK_UPSI: &str = "UPSI";
const BOOK_UC: &str = "UC";

/// Every book code this catalog can emit, in the order
/// `build_equipment_catalog` emits them.
///
/// **Derived, not restated.** This used to be a hand-maintained literal
/// array — the exact shape that let UE (then UM, then UPsi) go on
/// serving real, priced rows through `equipment_resolver`'s
/// `equipment_catalog_rows()` while remaining invisible to the picker,
/// three separate times, because nobody remembered to append the new
/// code to this second, independent list. Deriving it from the
/// resolver's own row set — the identical structural fix `646aea2b`
/// applied to `v06_work_inventory.rs`'s `equipment_keys` — makes a
/// fourth divergence impossible rather than merely caught by a test:
/// a book landing in the resolver chain appears here automatically, with
/// no second edit to remember. Order is first-appearance in the
/// resolver's own row order, which is the same book order
/// `build_equipment_catalog` below chains in.
pub fn equipment_catalog_books() -> Vec<&'static str> {
    let mut seen = std::collections::BTreeSet::new();
    let mut books = Vec::new();
    for row in equipment_catalog_rows() {
        if seen.insert(row.book) {
            books.push(row.book);
        }
    }
    books
}

/// The category name used for every `pathfinder_unchained` record — see
/// this module's doc comment.
const PU_CATEGORY: &str = "Equipmods";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EquipmentCatalogEntryDto {
    /// The record's corpus identity — its `KEY:` token when the row
    /// carries one, else its display name. **Not unique across books**;
    /// see this module's doc comment.
    pub key: String,
    /// The `EquipmentCategory` variant name verbatim (e.g. "ArmsArmor").
    /// Always `"Equipmods"` for `PU`, which has no category enum of its
    /// own.
    pub category: String,
    pub name: String,
    pub cost_gp: Option<f64>,
    /// v0.8 B-8: the record's weight in pounds, from the compiled table's
    /// own `weight_lbs` (a transcription of the corpus `WT:` token -- the
    /// same token `encumbrance` reads for the carried-weight total, proven
    /// to agree by `catalog_weight_agrees_with_the_encumbrance_corpus_read_
    /// for_every_resolvable_crb_row`). `None` is a genuine absence -- a
    /// `(Base)` template row, a formula-weighted modifier, or a book whose
    /// table carries no weight (PU) -- never a fabricated 0, so a caller
    /// can render nothing rather than a misleading "0 lb".
    pub weight_lbs: Option<f64>,
    /// Which ingested book this record came from: one of
    /// [`equipment_catalog_books`]. Additive field — a consumer that does
    /// not read it is unaffected, and one that does can label or filter
    /// by book the way the Spell Catalog screen already does.
    pub book: String,
    /// PCGen `TYPE:` tags for this record (`["Magic", "Wand", "Combat Gear"]`), joined by key from
    /// `data/equipment_types.json`. Empty when the record has no entry there: shown as
    /// uncategorized by the picker, never guessed.
    #[serde(default)]
    pub types: Vec<String>,
    /// The record's own words, from [`row_description`]. `None` where the record
    /// genuinely states none — a real and documented gap for template and bookkeeping
    /// rows, never a fabricated stand-in.
    pub description: Option<String>,    /// The body slot a copy of this row takes (`body_slot_of_item` on the key, the held list's
    /// read); `none` for the slotless. The Market's Slot column (SD-41 `decisions.md §26` (e)).
    pub slot: BodySlot,
}

/// The description one catalog row serves.
///
/// # What changed, and why
///
/// SD-35 `decisions.md §11` — nothing on the live side reads the ingest format. Until
/// `AT-35-E6-003` cycle 7 this module took the compiled table's stored description string and
/// re-parsed it at run time, because a handful of those strings still carried the source
/// format's own literal-percent escape and positional markers. That run-time parse is the
/// ingest-format reader the ruling removes.
///
/// So: **the converted record's own words first** — the substitution that parse performed
/// already happens at ingest (`src/pcgen_import/sheet_rule/`), and
/// `sheet_rule_catalog::catalog_description` renders the result with no character in hand (a
/// final number where the term is settled, the rule's words where it is not,
/// `decisions.md §1`). A row the converted package holds under no rule at all keeps the words
/// the compiled table states, **but only when that string is already the record's plain
/// words**: a stored string still carrying a `%` marker is refused rather than shown, because
/// the rewriter that used to clean it up is precisely what left the live side. Refusing is the
/// same disposition the rest of this crate takes for a description it cannot serve whole —
/// never a partial or half-rendered sentence.
fn row_description(book: &str, key: &str, table_text: Option<&str>) -> Option<String> {
    if let Some(text) = converted_description(book, key) {
        return Some(text);
    }
    table_text.filter(|text| !text.contains('%')).map(str::to_owned)
}

/// The `data/corpus/<dir>/` directory each equipment book code names.
///
/// Panics on an unmapped code for the same reason `spell_catalog::corpus_book_dir` does: a
/// silently-unmapped book would serve no prose at all for every one of its records, and a
/// screen that shows nothing looks exactly like a book with nothing to show.
fn corpus_book_dir(short_code: &str) -> &'static str {
    corpus_book_dir_opt(short_code).unwrap_or_else(|| {
        panic!(
            "equipment_catalog carries an unmapped book code {short_code:?} -- add it to \
             corpus_book_dir so the catalog does not silently serve no prose"
        )
    })
}

/// [`corpus_book_dir`] without the panic, so the census test below can *report* an unmapped
/// code rather than abort on the first one.
fn corpus_book_dir_opt(short_code: &str) -> Option<&'static str> {
    Some(match short_code {
        BOOK_CRB => "core_rulebook",
        BOOK_APG => "advanced_players_guide",
        BOOK_ACG => "advanced_class_guide",
        BOOK_B1 => "beastiary",
        BOOK_ARG => "advanced_race_guide",
        BOOK_PU => "pathfinder_unchained",
        BOOK_UI => "ultimate_intrigue",
        BOOK_UE => "ultimate_equipment",
        BOOK_UM => "ultimate_magic",
        BOOK_UPSI => "ultimate_psionics",
        BOOK_UC => "ultimate_combat",
        // The corpus-gap lane's rows carry books the compiled tables never did.
        // BEGIN GENERATED book_registry equipment_catalog_book (scripts/book_registry.py --write; rows from data/corpus/*/book.json)
        "AA" => "adventurers_armory",
        "AA2" => "adventurers_armory_2",
        "AG" => "adventurers_guide",
        "B2" => "bestiary_2",
        "B3" => "bestiary_3",
        "B4" => "bestiary_4",
        "BB" => "beginner_box",
        "BOTD2" => "book_of_the_damned_volume_2",
        "HA" => "horror_adventures",
        "ISC" => "inner_sea_combat",
        "ISG" => "inner_sea_gods",
        "ISI" => "inner_sea_intrigue",
        "ISM" => "inner_sea_magic",
        "ISR" => "inner_sea_races",
        "ISTEM" => "inner_sea_temples",
        "ISWG" => "inner_sea_world_guide",
        "MC" => "monster_codex",
        "MTT" => "melee_tactics_toolbox",
        "TG" => "technology_guide",
        "MHH" => "monster_hunters_handbook",
        "ANAR" => "animal_archive",
        "MAH" => "martial_arts_handbook",
        "ACO" => "advanced_class_origins",
        "OO" => "occult_origins",
        "HHH" => "haunted_heroes_handbook",
        "HEOG" => "heroes_of_golarion",
        "BOTB" => "blood_of_the_beast",
        "MYTHIC" => "mythic_adventures",
        "OA" => "occult_adventures",
        "UW" => "ultimate_wilderness",
        "AquA" => "aquatic_adventures",
        "AandL" => "artifacts_and_legends",
        "CotR" => "chronicle_of_the_righteous",
        "CoG" => "cities_of_golarion",
        "CoS" => "city_of_strangers",
        "CTR" => "classic_treasures_revisited",
        "DW" => "distant_worlds",
        "PFSFG" => "pathfinder_society_field_guide",
        "DM" => "dark_markets",
        "ASoL" => "andoran_spirit_of_liberty",
        "BOG" => "bastards_of_golarion",
        "PCFG" => "faction_guide",
        "CEOD" => "cheliax_empire_of_devils",
        "GTTRK" => "guide_to_the_river_kingdoms",
        "DUNG" => "dungeons_of_golarion",
        "HOTJ" => "heart_of_the_jungle",
        "AP10" => "curse_of_the_crimson_throne_ap10",
        "RG" => "rival_guide",
        "AP11" => "curse_of_the_crimson_throne_ap11",
        "SOS" => "seekers_of_secrets",
        "AoE" => "agents_of_evil",
        "AP12" => "curse_of_the_crimson_throne_ap12",
        "AM" => "alchemy_manual",
        "AP8" => "curse_of_the_crimson_throne_ap8",
        "ArcA" => "arcane_anthology",
        "AP9" => "curse_of_the_crimson_throne_ap9",
        "AMH" => "armor_masters_handbook",
        "COTCTPG" => "curse_of_the_crimson_throne_players_guide",
        "BM" => "black_markets",
        "LOFPG" => "legacy_of_fire_players_guide",
        "BOS" => "blood_of_shadows",
        "AP67" => "reign_of_winter_ap67",
        "BOTE" => "blood_of_the_elements",
        "ROWPG" => "reign_of_winter_players_guide",
        "BotM" => "blood_of_the_moon",
        "RotR" => "rise_of_the_runelords_rise_of_the_runelords_ae",
        "BOTN" => "blood_of_the_night",
        "AP13" => "second_darkness_ap13",
        "COB" => "champions_of_balance",
        "AP14" => "second_darkness_ap14",
        "COC" => "champions_of_corruption",
        "AP15" => "second_darkness_ap15",
        "COP" => "champions_of_purity",
        "AP16" => "second_darkness_ap16",
        "CAC" => "cohorts_and_companions",
        "AP17" => "second_darkness_ap17",
        "DHH" => "demon_hunters_handbook",
        "AP18" => "second_darkness_ap18",
        "DTT" => "dirty_tactics_toolbox",
        "SDPG" => "second_darkness_players_guide",
        "DD" => "disciples_doctrine",
        "SSPG" => "serpents_skull_players_guide",
        "DA" => "divine_anthology",
        "AP115" => "ironfang_invasion_ap115",
        "AP116" => "ironfang_invasion_ap116",
        "AP117" => "ironfang_invasion_ap117",
        "AP118" => "ironfang_invasion_ap118",
        "AP61" => "shattered_star_ap61",
        "AP55" => "skull_and_shackles_ap55",
        "AP73" => "wrath_of_the_righteous_ap73",
        "DSH" => "dragonslayers_handbook",
        "DH" => "dungeoneers_handbook",
        "DOG" => "dwarves_of_golarion",
        "EMH" => "elemental_masters_handbook",
        "EOG" => "elves_of_golarion",
        "FAP" => "faiths_and_philosophies",
        "FOB" => "faiths_of_balance",
        "FF" => "familiar_folio",
        "GHH" => "giant_hunters_handbook",
        "GNOG" => "gnomes_of_golarion",
        "GOOG" => "goblins_of_golarion",
        "HAOG" => "halflings_of_golarion",
        "HH" => "harrow_handbook",
        "HHB" => "healers_handbook",
        "HOTHC" => "heroes_of_the_high_court",
        "HOTS" => "heroes_of_the_street",
        "HOTW" => "heroes_of_the_wild",
        "ISP" => "inner_sea_primer",
        "KOTIS" => "knights_of_the_inner_sea",
        "KOG" => "kobolds_of_golarion",
        "LOTFW" => "legacy_of_the_first_world",
        "MagTT" => "magic_tactics_toolbox",
        "MM" => "magical_marketplace",
        "MMF" => "merchants_manifest",
        "MSH" => "monster_summoners_handbook",
        "MO" => "mythic_origins",
        "PFSP" => "pathfinder_society_primer",
        "PATHR" => "paths_of_the_righteous",
        "POTN" => "people_of_the_north",
        "PotS" => "people_of_the_stars",
        "POTIS" => "pirates_of_the_inner_sea",
        "QGTTE" => "qadira_gateway_to_the_east",
        "QAC" => "quests_and_campaigns",
        "RTT" => "ranged_tactics_toolbox",
        "PotR" => "people_of_the_river",
        "PSand" => "people_of_the_sands",
        "STLC" => "sargava_the_lost_colony",
        "SMH" => "spymasters_handbook",
        "TEOG" => "taldor_echoes_of_glory",
        "USH" => "undead_slayers_handbook",
        "VBOL" => "varisia_birthplace_of_legends",
        "WMH" => "weapon_masters_handbook",
        // END GENERATED book_registry equipment_catalog_book
        _ => return None,
    })
}

/// The two converted kinds an equipment catalog row can be: a piece of equipment, or an
/// equipment modifier. `build_equipment_catalog` chains `equipment_tables()` and
/// `equipmod_tables()` through the same mapper for most books, so a row's kind is not known
/// from the mapper it came through — both are asked, equipment first.
const EQUIPMENT_KINDS: [&str; 2] = ["equipment", "equipment_modifier"];

/// The prose this catalog serves for one record: **the converted record's own words**, never
/// the compiled table's stored description string.
///
/// SD-35 `decisions.md §11` — nothing on the live side reads the ingest format. The
/// substitution this call site used to perform at run time already happens at ingest
/// (`src/pcgen_import/sheet_rule/`), and `sheet_rule_catalog::catalog_description` renders the
/// converted record with no character in hand: a final number where the term is settled, the
/// rule's own words where it is not (`decisions.md §1`'s three printed forms).
fn converted_description(book: &str, key: &str) -> Option<String> {
    let dir = corpus_book_dir(book);
    EQUIPMENT_KINDS.iter().find_map(|kind| crate::converted_prose::description_for(dir, kind, key))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EquipmentCatalogResponse {
    pub entries: Vec<EquipmentCatalogEntryDto>,
    /// Why the type sidecar could not be read, when it could not. Rows are then untyped (the
    /// picker says so) rather than silently uncategorized.
    #[serde(default)]
    pub types_error: Option<String>,
}

/// The body slot `item_id` fills, read off its converted record. `None` when no record holds the
/// id, which has no slot for the check to enforce. `Err` when the data itself cannot be read: that
/// must not read as "this item has no slot" (`body_slots::slot_of`).
pub(crate) fn body_slot_of_item(item_id: &str) -> Result<BodySlot, String> {
    let package = codex::rules_core::corpus_loader::live_sheet_rules()
        .ok_or_else(|| "the equipment records could not be read, so the body slots cannot be checked".to_owned())?;
    let needle = item_id.strip_prefix("item:").unwrap_or(item_id);
    let Some(record) = package
        .find("equipment", &codex::rules_core::sheet_rule::slug(needle))
        .and_then(|id| package.rule(id))
    else {
        return Ok(BodySlot::None);
    };
    let types = codex::rules_core::equipment_types::equipment_types()
        .as_ref()
        .map_err(Clone::clone)?
        .get(needle)
        .map_or(&[][..], Vec::as_slice);
    worn_slot(record, types, settled_wield_category(item_id))
}

/// A weapon's settled wield category, off its own record or the record it names as its stand-in
/// (`Battleaxe` states none, and names `Battleaxe (Base)`). Off `full_corpus_bundle`, where a name
/// answers by its own book's record and not by the fixture's.
fn settled_wield_category(item_id: &str) -> Option<codex::rules_core::damage_total::WieldCategory> {
    let corpus = crate::corpus_full::full_corpus_bundle();
    let record = equipment_converted_resolve(item_id, corpus)?;
    record.wield_category.or_else(|| {
        let base = record.base_item.as_deref()?;
        equipment_converted_resolve(base, corpus)?.wield_category
    })
}

/// A catalog row's slot. When the data [`body_slot_of_item`] reads cannot be read, the catalog
/// already says so (`types_error` for the type sidecar; no prose for the sheet rules), and the
/// row shows no slot.
///
/// Read once per key: the read walks the whole corpus for a weapon's wield category, every
/// catalog build asks for all 8,119 rows, and nothing it reads changes while the app runs.
fn body_slot_or_none(key: &str) -> BodySlot {
    static SLOTS: std::sync::OnceLock<std::sync::Mutex<std::collections::HashMap<String, BodySlot>>> = std::sync::OnceLock::new();
    let mut slots = SLOTS.get_or_init(Default::default).lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    *slots.entry(key.to_owned()).or_insert_with(|| body_slot_of_item(key).unwrap_or(BodySlot::None))
}

fn map_crb_entry(entry: &crb::equipment_tables::EquipmentTableEntry) -> EquipmentCatalogEntryDto {
    EquipmentCatalogEntryDto {
        types: Vec::new(),
        key: entry.key.to_string(),
        category: format!("{:?}", entry.category),
        name: entry.name.to_string(),
        cost_gp: entry.cost_gp,
        weight_lbs: entry.weight_lbs,
        book: BOOK_CRB.to_string(),
        description: row_description(BOOK_CRB, entry.key, entry.description),
        slot: body_slot_or_none(entry.key),
    }
}

fn map_apg_entry(entry: &apg::equipment_tables::EquipmentTableEntry) -> EquipmentCatalogEntryDto {
    EquipmentCatalogEntryDto {
        types: Vec::new(),
        key: entry.key.to_string(),
        category: format!("{:?}", entry.category),
        name: entry.name.to_string(),
        cost_gp: entry.cost_gp,
        weight_lbs: entry.weight,
        book: BOOK_APG.to_string(),
        description: row_description(BOOK_APG, entry.key, entry.description),
        slot: body_slot_or_none(entry.key),
    }
}

fn map_acg_entry(entry: &acg::equipment_tables::EquipmentTableEntry) -> EquipmentCatalogEntryDto {
    EquipmentCatalogEntryDto {
        types: Vec::new(),
        key: entry.key.to_string(),
        category: format!("{:?}", entry.category),
        name: entry.name.to_string(),
        cost_gp: entry.cost_gp,
        weight_lbs: entry.weight_lbs,
        book: BOOK_ACG.to_string(),
        description: row_description(BOOK_ACG, entry.key, entry.description),
        slot: body_slot_or_none(entry.key),
    }
}

fn map_beastiary1_entry(
    entry: &beastiary1::equipment_tables::EquipmentTableEntry,
) -> EquipmentCatalogEntryDto {
    EquipmentCatalogEntryDto {
        types: Vec::new(),
        key: entry.key.to_string(),
        category: format!("{:?}", entry.category),
        name: entry.name.to_string(),
        cost_gp: entry.cost_gp,
        weight_lbs: entry.weight_lbs,
        book: BOOK_B1.to_string(),
        description: row_description(BOOK_B1, entry.key, entry.description),
        slot: body_slot_or_none(entry.key),
    }
}

fn map_arg_entry(entry: &arg::equipment_tables::EquipmentTableEntry) -> EquipmentCatalogEntryDto {
    EquipmentCatalogEntryDto {
        types: Vec::new(),
        key: entry.key.to_string(),
        category: format!("{:?}", entry.category),
        name: entry.name.to_string(),
        cost_gp: entry.cost_gp,
        weight_lbs: entry.weight_lbs,
        book: BOOK_ARG.to_string(),
        description: row_description(BOOK_ARG, entry.key, entry.description),
        slot: body_slot_or_none(entry.key),
    }
}

/// PU's entry type carries no `EquipmentCategory` and no `cost_gp` field
/// at all: `pu_equipmods.lst` has zero `COST:` tokens anywhere (its real
/// cost signal is a crafting-cost formula rather than a flat gp number),
/// so `cost_gp` is honestly `None` for all 42 records rather than a
/// fabricated `Some(0.0)`.
fn map_pu_entry(entry: &pu::equipment_tables::EquipmentTableEntry) -> EquipmentCatalogEntryDto {
    EquipmentCatalogEntryDto {
        types: Vec::new(),
        key: entry.key.to_string(),
        category: PU_CATEGORY.to_string(),
        name: entry.name.to_string(),
        cost_gp: None,
        weight_lbs: None,
        book: BOOK_PU.to_string(),
        description: row_description(BOOK_PU, entry.key, entry.description),
        slot: body_slot_or_none(entry.key),
    }
}

/// UI's entry type reuses ARG's own shape exactly (own `EquipmentCategory`
/// enum, `description` sourced from `SPROP:` -- see
/// `ultimate_intrigue::equipment_tables`'s own doc comment). Both
/// `equipment_tables()` (91 records) and `equipmod_tables()` (7 records,
/// the honest count after excluding `ui_equipmods.lst`'s `VISIBLE:NO`
/// alias rows -- see that function's own doc comment) are served under
/// the same `BOOK_UI` code, mirroring how CRB/APG/ACG/ARG/PU each serve
/// their own equipment-modifier records alongside their regular equipment
/// under one book code rather than a separate one.
fn map_ui_entry(entry: &ui::equipment_tables::EquipmentTableEntry) -> EquipmentCatalogEntryDto {
    EquipmentCatalogEntryDto {
        types: Vec::new(),
        key: entry.key.to_string(),
        category: format!("{:?}", entry.category),
        name: entry.name.to_string(),
        cost_gp: entry.cost_gp,
        weight_lbs: entry.weight_lbs,
        book: BOOK_UI.to_string(),
        description: row_description(BOOK_UI, entry.key, entry.description),
        slot: body_slot_or_none(entry.key),
    }
}

/// UE's entry type reuses UI's own shape exactly (own `EquipmentCategory`
/// enum, description joining the record's descriptive and special-property text -- see
/// `ultimate_equipment::equipment_tables`'s own doc comment). Both
/// `equipment_tables()` (1,380 records) and `equipmod_tables()` (180
/// records) are served under the same `BOOK_UE` code.
fn map_ue_entry(entry: &ue::equipment_tables::EquipmentTableEntry) -> EquipmentCatalogEntryDto {
    EquipmentCatalogEntryDto {
        types: Vec::new(),
        key: entry.key.to_string(),
        category: format!("{:?}", entry.category),
        name: entry.name.to_string(),
        cost_gp: entry.cost_gp,
        weight_lbs: entry.weight_lbs,
        book: BOOK_UE.to_string(),
        description: row_description(BOOK_UE, entry.key, entry.description),
        slot: body_slot_or_none(entry.key),
    }
}

/// UM's entry type reuses UE/UI's own shape exactly (own `EquipmentCategory`
/// enum, `description` sourced the same way). `equipment_tables()` (24
/// General pregenerated spellbooks + 2 ArmsArmor Scrollmaster Gear rows =
/// 26 records) and `equipmod_tables()` (a real, permanently-empty slice --
/// no equipment-modifier file exists for this book, see that module's own
/// doc comment) are both chained under `BOOK_UM`, mirroring UI/UE's own
/// choice to serve equipment and equipmods under one book code. Structural
/// gap this closes: `equipment_resolver.rs`'s headless pricing/recognition
/// chain (`§55`, extended in the UM/UPsi landing decisions) already carried
/// this book; the picker's own independent, hand-maintained book chain had
/// not, so a genuinely purchasable-by-price item was still absent from the
/// Add Equipment / Equipment Catalog screens.
fn map_um_entry(entry: &um::equipment_tables::EquipmentTableEntry) -> EquipmentCatalogEntryDto {
    EquipmentCatalogEntryDto {
        types: Vec::new(),
        key: entry.key.to_string(),
        category: format!("{:?}", entry.category),
        name: entry.name.to_string(),
        cost_gp: entry.cost_gp,
        weight_lbs: entry.weight_lbs,
        book: BOOK_UM.to_string(),
        description: row_description(BOOK_UM, entry.key, entry.description),
        slot: body_slot_or_none(entry.key),
    }
}

/// UPsi's entry type reuses UE/UI's own shape exactly. `equipment_tables()`
/// (326 records) and `equipmod_tables()` (113 records -- the correct,
/// `VISIBLE:NO` `.COPY=` legacy-alias-excluded count; see
/// `ultimate_psionics::equipment_tables`'s own doc comment for the
/// reconciliation) are both chained under `BOOK_UPSI`, same reasoning as
/// UM above.
fn map_upsi_entry(entry: &upsi::equipment_tables::EquipmentTableEntry) -> EquipmentCatalogEntryDto {
    EquipmentCatalogEntryDto {
        types: Vec::new(),
        key: entry.key.to_string(),
        category: format!("{:?}", entry.category),
        name: entry.name.to_string(),
        cost_gp: entry.cost_gp,
        weight_lbs: entry.weight_lbs,
        book: BOOK_UPSI.to_string(),
        description: row_description(BOOK_UPSI, entry.key, entry.description),
        slot: body_slot_or_none(entry.key),
    }
}

/// UC's entry type reuses UE/UI/UM/UPsi's own shape exactly.
/// `equipment_tables()` (185 records: General + MagicItems + ArmsArmor)
/// and `equipmod_tables()` (19 records -- the correct, `VISIBLE:NO`
/// `.COPY=` legacy-alias-excluded count, the same reconciliation UPsi's
/// own table required; see `ultimate_combat::equipment_tables`'s own doc
/// comment) are both chained under `BOOK_UC`.
fn map_uc_entry(entry: &uc::equipment_tables::EquipmentTableEntry) -> EquipmentCatalogEntryDto {
    EquipmentCatalogEntryDto {
        types: Vec::new(),
        key: entry.key.to_string(),
        category: format!("{:?}", entry.category),
        name: entry.name.to_string(),
        cost_gp: entry.cost_gp,
        weight_lbs: entry.weight_lbs,
        book: BOOK_UC.to_string(),
        description: row_description(BOOK_UC, entry.key, entry.description),
        slot: body_slot_or_none(entry.key),
    }
}

/// One corpus-recovered gap row. Unlike the per-book maps above, this row
/// already carries its own `book` code and category string — the generated
/// table is one flat shape across every book, so there is one mapper rather
/// than nine.
fn map_gap_entry(
    row: &equipment_gap_tables::EquipmentGapRow,
) -> EquipmentCatalogEntryDto {
    EquipmentCatalogEntryDto {
        types: Vec::new(),
        key: row.key.to_string(),
        category: row.category.to_string(),
        name: row.name.to_string(),
        cost_gp: row.cost_gp,
        weight_lbs: row.weight_lbs,
        book: row.book.to_string(),
        description: row_description(row.book, row.key, row.description),
        slot: body_slot_or_none(row.key),
    }
}

/// Build the full catalog response across every ingested book. A thin,
/// testable wrapper behind the Tauri command below (mirroring this
/// codebase's other command/pure-fn split, e.g.
/// `authoring_workbench::build_authoring_workbench_snapshot`).
pub fn build_equipment_catalog() -> EquipmentCatalogResponse {
    let mut entries = crb::equipment_tables::equipment_tables()
        .iter()
        .map(map_crb_entry)
        .chain(apg::equipment_tables::EQUIPMENT_TABLE.iter().map(map_apg_entry))
        .chain(acg::equipment_tables::equipment_tables().iter().map(map_acg_entry))
        .chain(
            beastiary1::equipment_tables::EQUIPMENT_TABLE
                .iter()
                .map(map_beastiary1_entry),
        )
        .chain(arg::equipment_tables::equipment_tables().iter().map(map_arg_entry))
        .chain(pu::equipment_tables::equipment_tables().iter().map(map_pu_entry))
        .chain(ui::equipment_tables::equipment_tables().iter().map(map_ui_entry))
        .chain(ui::equipment_tables::equipmod_tables().iter().map(map_ui_entry))
        .chain(ue::equipment_tables::equipment_tables().iter().map(map_ue_entry))
        .chain(ue::equipment_tables::equipmod_tables().iter().map(map_ue_entry))
        .chain(um::equipment_tables::equipment_tables().iter().map(map_um_entry))
        .chain(um::equipment_tables::equipmod_tables().iter().map(map_um_entry))
        .chain(upsi::equipment_tables::equipment_tables().iter().map(map_upsi_entry))
        .chain(upsi::equipment_tables::equipmod_tables().iter().map(map_upsi_entry))
        .chain(uc::equipment_tables::equipment_tables().iter().map(map_uc_entry))
        .chain(uc::equipment_tables::equipmod_tables().iter().map(map_uc_entry))
        // The corpus gap lane (`epic-4-proven-equip-mod`): every equipment /
        // equipment-modifier record that belongs to one of these already-
        // compiled books and that no hand-authored table holds. These reach
        // the player through exactly this chain — the picker, the catalog
        // screen and `list_equipment` all read this one response — so the
        // rows are surfaced, not merely resolvable.
        .chain(equipment_gap_tables::equipment_gap_rows().map(map_gap_entry))
        .collect::<Vec<_>>();

    // The approved name for a record whose own name is an unfilled template; a `(Base)` row keeps its
    // name, which `market_name` reads.
    for entry in &mut entries {
        if !entry.name.ends_with(" (Base)") {
            entry.name = codex::rules_core::display_name::display_name(&entry.key, &entry.name);
        }
    }

    let mut types_error = None;
    match codex::rules_core::equipment_types::equipment_types() {
        Ok(types) => {
            for entry in &mut entries {
                if let Some(tags) = types.get(&entry.key) {
                    entry.types.clone_from(tags);
                }
            }
        }
        Err(reason) => types_error = Some(reason.clone()),
    }

    EquipmentCatalogResponse { entries, types_error }
}

/// The catalog, from the one build of the app run ([`built_catalog`]): nothing it reads changes while the app runs.
#[tauri::command(async)]
pub fn list_equipment_catalog() -> EquipmentCatalogResponse {
    built_catalog().clone()
}

/// Filter criteria for `list_equipment`. Every field is optional and
/// `None`/empty matches everything — an all-`None` filter is equivalent to
/// the unfiltered `list_equipment_catalog` response. Kept deliberately
/// narrow (substring name match, exact category match, exact book match)
/// rather than an exhaustive query DSL; widen only if a real caller needs
/// more.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EquipmentCatalogFilter {
    /// Case-insensitive substring match against `name`.
    pub name_contains: Option<String>,
    /// Exact match against the `EquipmentCategory` variant name verbatim
    /// (e.g. "ArmsArmor"), as projected onto `EquipmentCatalogEntryDto::category`.
    pub category: Option<String>,
    /// Exact match against a book code in [`equipment_catalog_books`]
    /// (e.g. "APG"). Omitted/`None` spans every book, so an existing
    /// caller that never sends this field is unaffected — the same
    /// additive shape `SpellCatalogFilter::book` already uses.
    pub book: Option<String>,
}

/// Narrows the full catalog to the entries matching `filter`. A thin,
/// testable wrapper behind the `list_equipment` Tauri command below,
/// mirroring `build_equipment_catalog`'s own command/pure-fn split.
pub fn filter_equipment_catalog(filter: &EquipmentCatalogFilter) -> EquipmentCatalogResponse {
    let name_needle = filter
        .name_contains
        .as_ref()
        .filter(|needle| !needle.is_empty())
        .map(|needle| needle.to_lowercase());

    let full = build_equipment_catalog();
    let types_error = full.types_error;
    let entries = full
        .entries
        .into_iter()
        .filter(|entry| match &name_needle {
            Some(needle) => entry.name.to_lowercase().contains(needle.as_str()),
            None => true,
        })
        .filter(|entry| match &filter.category {
            Some(category) => &entry.category == category,
            None => true,
        })
        .filter(|entry| match &filter.book {
            Some(book) => &entry.book == book,
            None => true,
        })
        .collect();

    EquipmentCatalogResponse { entries, types_error }
}

/// Returns the full cross-book equipment catalog narrowed by `filter` —
/// see `EquipmentCatalogFilter`'s own doc comment for the supported
/// fields. Distinct from `list_equipment_catalog` (kept unfiltered so the
/// existing `loadEquipmentCatalog` desktop boundary caller is untouched);
/// this command is the filtered surface Criterion 19 asks for.
#[tauri::command]
pub fn list_equipment(filter: EquipmentCatalogFilter) -> EquipmentCatalogResponse {
    filter_equipment_catalog(&filter)
}

/// One Market list. Each catalog item belongs to exactly one, derived from its type tags
/// ([`market_category_of`]). Equipment modifiers are in none: they are attached, not bought.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MarketCategory {
    Weapon,
    Armor,
    Shield,
    Gear,
    MagicItem,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MarketFilter {
    pub category: MarketCategory,
    /// Case-insensitive substring match against the row's shown name.
    #[serde(default)]
    pub name_contains: Option<String>,
    /// Exact match against a book code in [`equipment_catalog_books`].
    #[serde(default)]
    pub book: Option<String>,
}

/// One `+N` a Market row can be bought at.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MarketVariantDto {
    pub bonus: u8,
    pub name: String,
    /// The whole price: base + masterwork + the enhancement.
    pub price_gp: f64,
    /// The catalog key of the equipment modifier that carries the bonus, for
    /// `attach_equipment_modifier`'s path. It has no price of its own.
    pub modifier_key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MarketEntryDto {
    #[serde(flatten)]
    pub entry: EquipmentCatalogEntryDto,
    /// Empty when the row takes no `+N`.
    pub variants: Vec<MarketVariantDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MarketResponse {
    pub entries: Vec<MarketEntryDto>,
    /// Why the type sidecar could not be read. `entries` is then empty: a category read from no
    /// tags would be a guess.
    #[serde(default)]
    pub types_error: Option<String>,
}

/// Type tags that make a record a magic item even with no magic marker, and even when it is also
/// tagged `Weapon` (a rod or a staff).
const MAGIC_KIND_TAGS: &[&str] = &["Rod", "Staff", "Wand", "Scroll", "Potion", "Wondrous"];
/// Type tags of what is fired rather than wielded. `Stack` is the packs (`Arrows (20)`).
const AMMUNITION_TAGS: &[&str] = &["Ammunition", "Ammo", "Stack"];

/// Which list a catalog row belongs in, first hit wins. The magic checks come first: a magic rod
/// tagged `Weapon` is a magic item, so the mundane lists hold only mundane goods and a magic sword
/// is on one list. A shield outranks a weapon (a shield with a bash stays a shield), as in
/// [`codex::rules_core::body_slots`]. A row whose tags name no kind, including an arms row with no
/// tags at all, is `Gear`: it stays buyable and never lands in a list it may not belong in.
pub(crate) fn market_category_of(entry: &EquipmentCatalogEntryDto) -> Option<MarketCategory> {
    if entry.category == "Equipmods" {
        return None;
    }
    let tags: Vec<&str> = entry.types.iter().map(String::as_str).collect();
    let has_any = |wanted: &[&str]| tags.iter().any(|tag| wanted.contains(tag));
    Some(if entry.category == "MagicItems" || is_magic_marked(&tags) || has_any(MAGIC_KIND_TAGS) {
        MarketCategory::MagicItem
    } else if has_any(&["Barding"]) {
        MarketCategory::Gear
    } else if has_any(AMMUNITION_TAGS) {
        MarketCategory::Weapon
    } else if has_any(&["Shield"]) {
        MarketCategory::Shield
    } else if has_any(&["Armor"]) {
        MarketCategory::Armor
    } else if has_any(&["Weapon"]) {
        MarketCategory::Weapon
    } else {
        MarketCategory::Gear
    })
}

/// A row the Market does not offer. A template (key `Longsword`, no price) has a priced twin on
/// the shelf, keyed `Longsword (Base)`; a `Codex-Named Unit` has no name a buyer could recognize.
/// The name does not make a template: every row carries its own name, and `Holy Avenger`, cut
/// from `Longsword (Base)`, is an item of its own.
fn hidden_from_market(entry: &EquipmentCatalogEntryDto) -> bool {
    // A removal directive, not an item: no price any source can give.
    if entry.key.ends_with(".FORGET") {
        return true;
    }
    is_template(entry) || entry.name.starts_with("Codex-Named Unit")
}

/// A row with no price whose priced twin `<key> (Base)` the catalog holds.
pub(crate) fn is_template(entry: &EquipmentCatalogEntryDto) -> bool {
    // The catalog's keys, once: the Market asks this of every unpriced row on every listing.
    static KEYS: std::sync::OnceLock<std::collections::HashSet<&'static str>> = std::sync::OnceLock::new();
    let keys = KEYS.get_or_init(|| codex::rules_core::equipment_resolver::equipment_catalog_rows().iter().map(|row| row.key).collect());
    entry.cost_gp.is_none() && keys.contains(format!("{} (Base)", entry.key).as_str())
}

/// The name a Market row shows. On a derived row the catalog's `name` is its base (`Arrows (20)`
/// reads `Arrow (Base)`), which would describe another item.
fn market_name(entry: &EquipmentCatalogEntryDto) -> String {
    if entry.name.ends_with(" (Base)") { entry.key.clone() } else { codex::rules_core::display_name::display_name(&entry.key, &entry.name) }
}

/// The `+1`…`+5` a row is offered at. Only arms and armor with a price take one, and never a named
/// magic item, which already carries its bonus. No price means no offer, never an invented base. A free item takes one only as a base record (`Club (Base)`,
/// `Quarterstaff (Base)`): the other free rows are attacks and summoned arms, not goods
/// (`Touch Attack (Ray)`, `Mind Blade (…)`), and a negative price is a record's cost correction.
fn market_variants(entry: &EquipmentCatalogEntryDto, name: &str) -> Vec<MarketVariantDto> {
    let Some(base_gp) = entry.cost_gp else { return Vec::new() };
    let is_good = base_gp > 0.0 || (base_gp == 0.0 && entry.key.ends_with(" (Base)"));
    if entry.category != "ArmsArmor" || !is_good {
        return Vec::new();
    }
    let tags: Vec<&str> = entry.types.iter().map(String::as_str).collect();
    let Some(kind) = enhanceable_tags(&tags) else { return Vec::new() };
    if !bonus_reaches_the_sheet(&entry.key, kind) || is_named_magic_item(&entry.book, &entry.key) {
        return Vec::new();
    }
    (1..=5)
        .map(|bonus| MarketVariantDto {
            bonus,
            name: format!("+{bonus} {name}"),
            price_gp: kind.price_gp(base_gp, bonus),
            modifier_key: kind.modifier_key(bonus),
        })
        .collect()
}

/// Whether a `+N` on this item would move a number the sheet reads: armor and shields need an AC
/// value on the sheet's corpus, weapons a damage die to add to. A Net has none, and neither does a
/// named magic weapon the corpus cannot hold, so selling either a `+N` would charge for a bonus that
/// never arrives.
fn bonus_reaches_the_sheet(key: &str, kind: Enhanceable) -> bool {
    let corpus = crate::corpus_fixtures::corpus_fixture_bundle();
    match kind {
        Enhanceable::Armor | Enhanceable::Shield => equipment_converted_resolve(key, corpus)
            .is_some_and(|record| record.stat_effect.armor_class_bonus.is_some()),
        Enhanceable::Weapon => resolve_base_damage_dice(key, corpus).is_some(),
    }
}

/// Whether the row is a named magic item (`Holy Avenger`, `Flame Tongue`): its converted record
/// states a magic item's `Aura:` line. Its type tags are its base weapon's, so they cannot say so,
/// and a masterwork or special-material copy (`Longsword (Cold Iron/Masterwork)`) states no aura.
fn is_named_magic_item(book: &str, key: &str) -> bool {
    use codex::rules_core::sheet_rule::ProsePiece;
    let (Some(dir), Some(package)) = (corpus_book_dir_opt(book), crate::converted_prose::package()) else {
        return false;
    };
    EQUIPMENT_KINDS
        .iter()
        .filter_map(|kind| crate::converted_prose::rule_id_for(dir, kind, key))
        .filter_map(|id| package.rule(&id))
        .flat_map(|rule| rule.prose.iter().flat_map(|segment| &segment.pieces))
        .any(|piece| matches!(piece, ProsePiece::Text(text) if text.starts_with("Aura:")))
}

/// Narrows a built catalog to one Market list. The first row of a key decides that key, as it does
/// for `purchase_equipment`, so the price shown is the price charged.
fn market_from_catalog(catalog: &EquipmentCatalogResponse, filter: &MarketFilter) -> MarketResponse {
    if catalog.types_error.is_some() {
        return MarketResponse { entries: Vec::new(), types_error: catalog.types_error.clone() };
    }
    let needle = filter.name_contains.as_ref().filter(|n| !n.is_empty()).map(|n| n.to_lowercase());
    let mut seen = std::collections::HashSet::new();
    let entries = catalog
        .entries
        .iter()
        .filter(|entry| seen.insert(entry.key.as_str()))
        .filter(|entry| !hidden_from_market(entry) && market_category_of(entry) == Some(filter.category))
        .filter(|entry| filter.book.as_ref().is_none_or(|book| &entry.book == book))
        .map(market_row)
        .filter(|row| needle.as_ref().is_none_or(|n| row.entry.name.to_lowercase().contains(n.as_str())))
        .collect();
    MarketResponse { entries, types_error: None }
}

/// A catalog row as the Market shows it: its shown name and the `+N` it is sold at.
fn market_row(entry: &EquipmentCatalogEntryDto) -> MarketEntryDto {
    let mut entry = entry.clone();
    entry.name = market_name(&entry);
    let variants = market_variants(&entry, &entry.name);
    MarketEntryDto { entry, variants }
}

/// The Market row `key` names (the first of that key, as the lists and the buy read it); `None`
/// when the Market does not offer it.
pub(crate) fn market_entry(key: &str) -> Option<MarketEntryDto> {
    catalog_row(key).filter(|entry| !hidden_from_market(entry) && market_category_of(entry).is_some()).map(market_row)
}

/// The catalog, built once: a Market dialog asks again on every tab and every search, the build
/// reads every converted record, and nothing it reads changes while the app runs.
pub(crate) fn built_catalog() -> &'static EquipmentCatalogResponse {
    static BUILT: std::sync::OnceLock<EquipmentCatalogResponse> = std::sync::OnceLock::new();
    BUILT.get_or_init(build_equipment_catalog)
}

/// One Market list: only the requested category, with the `+N` each row can be bought at.
#[tauri::command]
pub fn list_market(filter: MarketFilter) -> MarketResponse {
    market_from_catalog(built_catalog(), &filter)
}

/// The catalog row `key` names, the first of that key (as `market_from_catalog` reads it).
pub(crate) fn catalog_row(key: &str) -> Option<&'static EquipmentCatalogEntryDto> {
    built_catalog().entries.iter().find(|entry| entry.key == key)
}

/// Which part of a Buy Custom a modifier is, by its catalog key's family (`decisions.md §24`):
/// the `+N` and the bonus-cost helpers are the enhancement field, not abilities, and of the
/// special qualities only the `Wield Size` ones are offered, as abilities: they change how the
/// weapon is wielded, not the size it is made in (E2.12; that is the build's `size`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CustomPart {
    Ability,
    Material,
}

pub(crate) fn custom_part(key: &str) -> Option<CustomPart> {
    if let Some(rest) = key.strip_prefix("Special Ability ~ ") {
        let enhancement = rest.starts_with('+') || rest.starts_with("ABP") || rest.starts_with("Enhancement Cost");
        (!enhancement).then_some(CustomPart::Ability)
    } else if key.starts_with("Material ~ ") {
        Some(CustomPart::Material)
    } else {
        (key.starts_with("Special Quality ~ ") && key.contains("Size")).then_some(CustomPart::Ability)
    }
}

/// One modifier Buy Custom offers on a base item.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomOptionDto {
    pub key: String,
    pub name: String,
    pub description: Option<String>,
    /// The enhancement it counts as (`Flaming` is +1); 0 for a material or a quality.
    pub plus: i16,
    /// Its price cannot be read from the record: a purchase holding it is priced by Negotiate.
    pub unpriced: bool,
    /// What the item must also be, in the record's words, when the base's own types do not show
    /// it (`Metal`; `WeaponEnhancement`, which a `+1` gives).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prerequisite: Option<String>,
}

/// What Buy Custom offers on one base: every ability and material whose types name one of the
/// base's (an eqmod's `TYPE` lists the items it goes on), and the wielder sizes it can be made
/// for: Small and Large on the types the size rule prices (`size::RESIZED_ITEM_TYPES`), else none.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomOptionsDto {
    pub abilities: Vec<CustomOptionDto>,
    pub materials: Vec<CustomOptionDto>,
    pub sizes: Vec<codex::rules_core::size::SizeCategory>,
}

/// [`CustomOptionsDto`] for the catalog row `base_key`; empty when no row holds the key.
pub(crate) fn custom_equipment_options(base_key: &str) -> CustomOptionsDto {
    let mut options = CustomOptionsDto::default();
    let Some(base) = catalog_row(base_key) else { return options };
    use codex::rules_core::size::{SizeCategory, RESIZED_ITEM_TYPES};
    // shortcut: Small and Large only (one damage step); a Tiny or Huge copy needs the multi-step die progression.
    if base.types.iter().any(|t| RESIZED_ITEM_TYPES.iter().any(|r| r.eq_ignore_ascii_case(t))) {
        options.sizes = vec![SizeCategory::Small, SizeCategory::Large];
    }
    let corpus = crate::corpus_fixtures::corpus_fixture_bundle();
    let rules = codex::rules_core::corpus_loader::live_sheet_rules();
    let mut seen = std::collections::HashSet::new();
    for entry in built_catalog().entries.iter().filter(|entry| entry.category == "Equipmods") {
        let Some(part) = custom_part(&entry.key) else { continue };
        let fits = entry.types.iter().any(|t| base.types.iter().any(|b| b.eq_ignore_ascii_case(t)));
        if !fits || !seen.insert(entry.key.as_str()) {
            continue;
        }
        let Some(record) = equipment_converted_resolve(&entry.key, corpus) else { continue };
        let price = record.modifier_price.as_ref();
        let applies = rules
            .and_then(|package| package.rule(package.find("equipment_modifier", &codex::rules_core::sheet_rule::slug(&entry.key))?))
            .map(|rule| &rule.applies);
        let option = CustomOptionDto {
            key: entry.key.clone(),
            // The corpus keeps PCGen's leading `|` on some names (`|Spell Effect (Command Word)`); the key keeps it.
            name: entry.name.trim_start_matches('|').to_owned(),
            description: entry.description.clone(),
            plus: price.map_or(0, |p| p.plus),
            unpriced: price.is_some_and(|p| p.unpriced),
            prerequisite: applies.and_then(|gate| unmet_item_gate(gate, &base.types)),
        };
        match part {
            CustomPart::Ability => options.abilities.push(option),
            CustomPart::Material => options.materials.push(option),
        }
    }
    options
}

/// What a modifier's gate still needs of the base, in player words (`metal`, `an enhancement
/// bonus`); `None` when the base's types meet it. A gate on anything but the item cannot be checked
/// here, and reads as such.
fn unmet_item_gate(gate: &codex::rules_core::sheet_rule::Applies, types: &[String]) -> Option<String> {
    (item_gate_met(gate, types) != Some(true)).then(|| missing_words(gate, types))
}

/// A gate tag is held when the base has every `.`-joined part of it (`WeaponEnhancement.Weapon`).
fn tag_held(tag: &str, types: &[String]) -> bool {
    tag.split('.').all(|part| types.iter().any(|t| t.eq_ignore_ascii_case(part)))
}

fn item_gate_met(gate: &codex::rules_core::sheet_rule::Applies, types: &[String]) -> Option<bool> {
    use codex::rules_core::sheet_rule::Applies;
    Some(match gate {
        Applies::Always => true,
        Applies::Never => false,
        Applies::ItemHas { tags, n } => tags.iter().filter(|tag| tag_held(tag, types)).count() >= usize::from(*n),
        Applies::All(parts) => parts.iter().map(|part| item_gate_met(part, types)).collect::<Option<Vec<bool>>>()?.into_iter().all(|met| met),
        Applies::AtLeast { n, of } => {
            of.iter().map(|part| item_gate_met(part, types)).collect::<Option<Vec<bool>>>()?.into_iter().filter(|met| *met).count() >= usize::from(*n)
        }
        Applies::Not(inner) => !item_gate_met(inner, types)?,
        _ => return None,
    })
}

/// One gate tag as a player reads it: every `…Enhancement` is an enhancement bonus, an `EQMOD`
/// tag names the ability, and a run-together tag splits into lower-case words (`ColdIron`).
fn tag_words(tag: &str) -> String {
    if let Some(eqmod) = tag.strip_prefix("EQMOD ") {
        return format!("the {} ability", eqmod.split(" ~ ").nth(1).unwrap_or(eqmod).trim());
    }
    let words: Vec<String> = tag.split('.').map(|part| {
        if part.ends_with("Enhancement") {
            return "an enhancement bonus".to_owned();
        }
        let mut out = String::new();
        for (i, c) in part.chars().enumerate() {
            if i > 0 && c.is_uppercase() && part.chars().nth(i - 1).is_some_and(char::is_lowercase) {
                out.push(' ');
            }
            out.extend(c.to_lowercase());
        }
        out
    }).collect();
    words.join(" and ")
}

/// The words for the tags in `tags` (deduplicated, in order), joined by `sep`.
fn tags_words<'a>(tags: impl Iterator<Item = &'a String>, sep: &str) -> String {
    let mut words: Vec<String> = Vec::new();
    for word in tags.map(|tag| tag_words(tag)) {
        if !words.contains(&word) {
            words.push(word);
        }
    }
    words.join(sep)
}

/// What `gate` still needs of a base with `types`: only its unmet parts, and of alternatives the
/// one needing least (a weapon's Spell Effect needs `an enhancement bonus`, not a list of slots).
fn missing_words(gate: &codex::rules_core::sheet_rule::Applies, types: &[String]) -> String {
    use codex::rules_core::sheet_rule::Applies;
    let unmet = |part: &&Applies| item_gate_met(part, types) != Some(true);
    match gate {
        Applies::Never => "nothing it can be made on".to_owned(),
        Applies::ItemHas { tags, n } => {
            // Of a `.`-joined tag only the parts the base lacks are missing.
            let missing: Vec<String> = tags.iter().filter(|tag| !tag_held(tag, types))
                .map(|tag| tag.split('.').filter(|part| !tag_held(part, types)).collect::<Vec<_>>().join(".")).collect();
            let still = usize::from(*n).saturating_sub(tags.len() - missing.len());
            if still <= 1 {
                tags_words(missing.iter(), " or ")
            } else if still >= missing.len() {
                tags_words(missing.iter(), " and ")
            } else {
                format!("{still} of {}", tags_words(missing.iter(), ", "))
            }
        }
        Applies::All(parts) => parts.iter().filter(unmet).map(|part| missing_words(part, types)).collect::<Vec<_>>().join(" and "),
        Applies::AtLeast { n, of } if usize::from(*n) >= of.len() => of.iter().filter(unmet).map(|part| missing_words(part, types)).collect::<Vec<_>>().join(" and "),
        Applies::AtLeast { of, .. } => of.iter().filter(unmet).map(|part| missing_words(part, types)).min_by_key(String::len).unwrap_or_default(),
        Applies::Not(inner) => match inner.as_ref() {
            Applies::ItemHas { tags, .. } => format!("not {}", tags_words(tags.iter().filter(|tag| tag_held(tag, types)), " or ")),
            other => format!("not {}", missing_words(other, types)),
        },
        _ => "a condition this screen cannot check".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use codex::rules_core::equipment_resolver::equipment_catalog_row_by_key;
    use std::collections::{BTreeMap, BTreeSet};

    /// SD-41 E3.12: Buy Custom's option names drop the corpus's leading `|` (the key keeps it), and a
    /// prerequisite reads as player words: no run-together tag (`WeaponEnhancement`), no `of:` list.
    #[test]
    #[ignore = "slow"]
    fn custom_options_names_read_as_words() {
        let options = custom_equipment_options("Dagger");
        let all: Vec<&CustomOptionDto> = options.abilities.iter().chain(&options.materials).collect();
        let needs = |name: &str| all.iter().find(|o| o.name == name).unwrap_or_else(|| panic!("{name} is offered")).prerequisite.clone();
        assert_eq!(needs("Spell Effect (Command Word)").as_deref(), Some("an enhancement bonus"), "the weapon route, not the slot list");
        assert_eq!(needs("Mithral").as_deref(), Some("metal"));
        assert_eq!(needs("Bleed").as_deref(), Some("an enhancement bonus"), "WeaponEnhancement.Weapon: the dagger is a weapon");
        assert_eq!(needs("Catalytic").as_deref(), Some("the Corrosive ability or the Corrosive Burst ability"));
        let longsword = custom_equipment_options("Longsword (Base)");
        let breastplate = custom_equipment_options("Breastplate (Base)");
        let wider: Vec<&CustomOptionDto> = [&longsword, &breastplate].into_iter().flat_map(|o| o.abilities.iter().chain(&o.materials)).collect();
        assert!(!wider.is_empty());
        for option in all.iter().chain(&wider) {
            assert!(!option.name.starts_with('|'), "{}", option.name);
            if let Some(words) = &option.prerequisite {
                let tag = words.split(|c: char| !c.is_alphanumeric()).find(|w| w.chars().skip(1).any(char::is_uppercase));
                assert!(tag.is_none() && !words.contains("of:"), "{}: {words}", option.name);
            }
        }
    }

    /// A PCGen removal directive (`Dust Knuckles.FORGET`) is not an item: the Market never lists one.
    #[test]
    fn market_hides_retirement_rows() {
        let mut rows = 0;
        for category in [MarketCategory::Weapon, MarketCategory::Armor, MarketCategory::Shield, MarketCategory::Gear, MarketCategory::MagicItem] {
            for row in list_market(MarketFilter { category, name_contains: None, book: None }).entries {
                rows += 1;
                assert!(!row.entry.key.ends_with(".FORGET"), "{}", row.entry.key);
            }
        }
        assert!(rows > 5000, "the whole shelf, not an empty filter: {rows}");
    }

    /// SD-41 E2.5 (`decisions.md §26` (e)): every catalog row carries the slot a copy of it takes,
    /// the read the held list makes of a copy ([`body_slot_of_item`] on the row's key), and the
    /// Market's Slot column serializes it.
    #[test]
    #[ignore = "slow"]
    fn catalog_slot_is_set_on_every_entry() {
        use codex::rules_core::body_slots::BodySlot;
        let entries = &built_catalog().entries;
        let mut by_slot: BTreeMap<BodySlot, usize> = BTreeMap::new();
        for entry in entries {
            assert_eq!(Ok(entry.slot), body_slot_of_item(&entry.key), "{}", entry.key);
            *by_slot.entry(entry.slot).or_default() += 1;
        }
        println!("catalog rows={} by slot: {by_slot:?}", entries.len());
        let slot_of = |key: &str| entries.iter().find(|entry| entry.key == key).map(|entry| entry.slot);
        assert_eq!(slot_of("Ring of Protection +1"), Some(BodySlot::Ring));
        assert_eq!(slot_of("Chain Shirt"), Some(BodySlot::Armor));
        assert_eq!(slot_of("Longbow"), Some(BodySlot::WieldTwoHanded));
        assert_eq!(slot_of("Rope (Hemp/50 ft)"), Some(BodySlot::None));
        let market = list_market(MarketFilter { category: MarketCategory::Armor, name_contains: Some("Chain Shirt".to_owned()), book: None });
        let row = serde_json::to_value(&market.entries[0]).unwrap();
        assert_eq!(row["slot"], serde_json::json!("armor"), "{row}");
    }

    /// **The corpus-wide floor under the equipment catalog's prose.**
    ///
    /// SD-35 `AT-35-E6-003` cycle 7 swapped this catalog's description source from the
    /// compiled tables' stored strings (re-parsed at run time) to the converted package
    /// (`row_description`). A ratchet over the whole live corpus, never a fixture with a
    /// hand-derived value (`decisions.md §4`): if a converter change or a package
    /// regeneration takes prose away from this screen, this fails.
    ///
    /// Counts stated here were derived by running this test, not assumed.
    #[test]
    #[ignore = "slow"]
    fn converted_equipment_prose_population() {
        let entries = build_equipment_catalog().entries;
        let described = entries.iter().filter(|e| e.description.is_some()).count();
        println!("equipment rows served={} with a description={described}", entries.len());
        let mut by_book: BTreeMap<String, usize> = BTreeMap::new();
        for entry in entries.iter().filter(|e| e.description.is_some()) {
            *by_book.entry(entry.book.clone()).or_default() += 1;
        }
        println!("described by book: {by_book:?}");
        assert_eq!(
            entries.len(),
            // 8119 + 349 gap rows of the two Player Companion books (258 + 91).
            // 8468 -> 9414: the books added to the book table since, less ACG's two `.FORGET` rows
            // (the per-book rows `catalog_spans_every_ingested_book_with_their_real_counts` pins).
            // 9414 -> 9775: the first book lane batch's 361 equipment gap rows (gap table 3268 -> 3629).
            // 9775 -> 10556: the book lane batches 2 to 4, 781 equipment gap rows (gap table 3629 -> 4410).
            // 10556 -> 11603: the big join's books; 7094 rows described, over the floor below (the assertion's own `left`, fix round 4 of the big join).
            11603,
            "the equipment catalog's served-row count moved; re-derive the floor below before \
             changing it"
        );
        assert!(
            described >= 5389,
            "the equipment catalog serves {described} descriptions, below the floor of 5389"
        );
        for entry in &entries {
            assert!(
                corpus_book_dir_opt(&entry.book).is_some(),
                "{}: book code {:?} is not mapped to a corpus directory, so every one of its \
                 rows silently serves no converted prose",
                entry.key,
                entry.book
            );
        }
    }

    /// **One guard over every catalog, rather than one guard per catalog.**
    ///
    /// `spell_catalog.rs` already carried a per-catalog version of this test,
    /// and it caught nothing outside spells — which is exactly how equipment
    /// descriptions kept 54 raw `%%` escapes and the Add Feat picker kept 16
    /// leaking feat descriptions. Five per-catalog guards leave the sixth
    /// catalog unguarded; this one fails the moment *any* description-bearing
    /// surface serves PCGen syntax, so a new catalog is covered by existing
    /// code rather than by someone remembering to add a test.
    ///
    /// **Every description-bearing catalog surface in the desktop app is
    /// enumerated here.** Derived by reading each `*_catalog.rs`/picker DTO,
    /// not assumed:
    ///
    /// | module | prose field(s) | covered |
    /// |---|---|---|
    /// | `spell_catalog` | `description` | yes |
    /// | `feat_catalog` | `description` | yes |
    /// | `equipment_catalog` | `description` | yes |
    /// | `race_catalog` | `detail` (the trait's own words), `trait_name` | yes |
    /// | `race_trait_picker` | alternates' + standard traits' `description` | yes |
    /// | `class_catalog` | none — the DTO is `classId` plus five integers | n/a |
    /// | `monster_catalog` | none — no description field on the DTO | n/a |
    ///
    /// **Two monster-catalog strings are deliberately out of this guard's
    /// scope, and neither is a description:**
    ///
    /// * `NaturalAttackDto::grounding_note` quotes real corpus tokens inside
    ///   backticks on purpose (``ABILITY:Internal|AUTOMATIC|Bite``) — it is
    ///   provenance for a reader re-checking a transcription, and rendering
    ///   the quoted token would destroy the thing it exists to show. 14 notes.
    /// * `MonsterCatalogEntryDto::race_subtype` serves the `RACESUBTYPE:`
    ///   token verbatim, and 2 rows are multi-valued: Vargouille
    ///   `"Evil|Extraplanar"` and Hell Hound `"Evil|Extraplanar|Fire|Lawful"`.
    ///   That **is** a raw PCGen separator reaching a player, but it is a
    ///   structured field rather than a rendered description, its fix is to join the
    ///   values for display, and `monster_catalog.rs` is outside this change's
    ///   write scope. Recorded here so it is a known open finding rather than
    ///   a silent omission.
    #[test]
    fn no_catalog_serves_a_description_carrying_raw_pcgen_syntax() {
        use codex_ingest::pcgen_import::pcgen_desc::leaked_pcgen_syntax;

        let mut checked = 0usize;
        let mut leaks: Vec<String> = Vec::new();
        let mut check = |surface: &str, identity: &str, text: &str| {
            checked += 1;
            if let Some(leak) = leaked_pcgen_syntax(text) {
                leaks.push(format!("{surface} {identity}: {leak} in {text:?}"));
            }
        };

        for entry in &crate::spell_catalog::build_spell_catalog().entries {
            if let Some(description) = entry.description.as_deref() {
                check("spell", &entry.key, description);
            }
        }
        for entry in &crate::feat_catalog::build_feat_catalog().entries {
            if let Some(description) = entry.description.as_deref() {
                check("feat", &entry.key, description);
            }
        }
        for entry in &build_equipment_catalog().entries {
            if let Some(description) = entry.description.as_deref() {
                check("equipment", &entry.key, description);
            }
        }

        // The two corpus-backed surfaces report their own read failures. A
        // diagnostic here would mean the guard is inspecting a shrunken
        // catalog, so it fails rather than passing on less than it claims.
        let races = crate::race_catalog::build_race_catalog();
        assert!(races.diagnostics.is_empty(), "race catalog diagnostics: {:?}", races.diagnostics);
        for entry in &races.entries {
            let identity = format!("{}/{}", entry.race_id, entry.trait_name);
            check("race.detail", &identity, &entry.detail);
            check("race.traitName", &identity, &entry.trait_name);
        }

        let picker = crate::race_trait_picker::build_alternate_racial_traits();
        assert!(
            picker.diagnostics.is_empty(),
            "race trait picker diagnostics: {:?}",
            picker.diagnostics
        );
        for race in &picker.races {
            for trait_dto in &race.alternates {
                check("raceTrait.alternate", &trait_dto.key, &trait_dto.description);
            }
            for trait_dto in &race.standard_traits {
                check("raceTrait.standard", &trait_dto.key, &trait_dto.description);
            }
        }

        assert!(leaks.is_empty(), "catalogs serving raw PCGen syntax ({}): {leaks:#?}", leaks.len());
        // A guard that silently stopped reading anything would also report
        // zero leaks, so the reach is pinned as a floor. 5394 strings,
        // derived by printing each surface's own tally rather than assumed:
        // 1185 spell + 681 feat + 2856 equipment descriptions, 2x173 race
        // (detail and traitName), and 326 race-trait descriptions (153
        // alternates + 173 standard). The catalogs may grow; they cannot
        // quietly empty out beneath the guard.
        assert!(
            checked >= 5394,
            "the guard inspected only {checked} descriptions; it is no longer covering the \
             catalogs it claims to"
        );
    }

    /// The 58-record raw-syntax leak (54 literal-percent escapes + 4 unresolved choice
    /// markers), pinned on both
    /// sides of the render so the fix cannot be mistaken for the corpus
    /// having changed.
    ///
    /// **Widened `SD31-W6-INTEGRATE-001`**: `leaked_pcgen_syntax` originally
    /// only flagged `%%`/`%<digit>`; it was widened to also flag
    /// an unresolved choice marker after this test's own sibling
    /// (`no_catalog_serves_a_description_carrying_raw_pcgen_syntax`) caught
    /// the equipment catalog serving that marker verbatim to a player. That
    /// widening makes THIS test's raw-side scan see 4 more real occurrences
    /// it always contained but never counted (ACG's `Equipmods` category:
    /// Blood-Hunting/Spirit-Hunting Weapon + Amulet of Mighty Fists, all
    /// four `+2 enhancement... against <an unmade choice> bloodline/mystery` shaped) --
    /// the run-time renderer of the day was widened in the SAME cycle to drop an
    /// unresolved `%<KEYWORD>` the same no-fabrication way it already drops
    /// an unresolved `%N` (there is no `PcgenDisplayValues` slot for a
    /// chargen-time player selection like a bloodline choice), so the
    /// SERVED side stays 0 either way.
    ///
    /// The compiled tables still hold the raw escape — that is correct, they
    /// are a transcription of the corpus — and the catalog is what must not
    /// pass it on. Per book and category, derived by running
    /// `leaked_pcgen_syntax` over both sides:
    ///
    /// | book | category | raw table | served |
    /// |---|---|---:|---:|
    /// | CRB | MagicItems | 41 | 0 |
    /// | CRB | General | 6 | 0 |
    /// | CRB | ArmsArmor | 6 | 0 |
    /// | ARG | ArmsArmor | 1 | 0 |
    /// | ACG | Equipmods | 4 | 0 |
    /// | APG / B1 / PU | all | 0 | 0 |
    #[test]
    fn the_raw_percent_escape_stops_at_the_catalog_boundary() {
        use codex_ingest::pcgen_import::pcgen_desc::leaked_pcgen_syntax;

        let mut raw_leaks: BTreeMap<(&str, String), usize> = BTreeMap::new();
        let mut count_raw = |book: &'static str, category: String, description: Option<&str>| {
            if let Some(text) = description {
                if leaked_pcgen_syntax(text).is_some() {
                    *raw_leaks.entry((book, category)).or_default() += 1;
                }
            }
        };
        for entry in crb::equipment_tables::equipment_tables() {
            count_raw("CRB", format!("{:?}", entry.category), entry.description);
        }
        for entry in &apg::equipment_tables::EQUIPMENT_TABLE {
            count_raw("APG", format!("{:?}", entry.category), entry.description);
        }
        for entry in acg::equipment_tables::equipment_tables() {
            count_raw("ACG", format!("{:?}", entry.category), entry.description);
        }
        for entry in &beastiary1::equipment_tables::EQUIPMENT_TABLE {
            count_raw("B1", format!("{:?}", entry.category), entry.description);
        }
        for entry in arg::equipment_tables::equipment_tables() {
            count_raw("ARG", format!("{:?}", entry.category), entry.description);
        }
        for entry in pu::equipment_tables::equipment_tables() {
            count_raw("PU", PU_CATEGORY.to_owned(), entry.description);
        }

        let expected: BTreeMap<(&str, String), usize> = [
            (("CRB", "MagicItems".to_owned()), 41),
            (("CRB", "General".to_owned()), 6),
            (("CRB", "ArmsArmor".to_owned()), 6),
            (("ARG", "ArmsArmor".to_owned()), 1),
            // `("ACG", "Equipmods") => 4` is GONE, and its removal is a fix
            // landing, not a loss. SD-35 `AT-35-E6-003-SWEEP` cycle 5
            // (`6fe6131922`) moved `gen_equipment_gap_tables.rs::
            // safe_description` from *rendering a description only to decide
            // whether to keep it, then storing the raw one* to storing the
            // rendered text. ACG's four Equipmods rows were exactly that case:
            // their stored strings leaked a raw `%` hole onto the sheet and so
            // were also refused a description downstream. They now carry
            // rendered prose, which is why this bucket empties and
            // `with_description("ACG")` rises by the same 4 below -- the two
            // assertions move together, which is what says the movement is one
            // real change rather than two unrelated drifts.
            //
            // Attributed by bisection over the desktop crate, not assumed:
            // green at `6fe6131922~1` (`b069f01962`), red at `6fe6131922`, red
            // at every tree since, including this cycle's start `94b4db5306`.
            // It sat red from cycle 5 to cycle 15 because `apps/` is on epic
            // cadence and no cycle between them touched it, so no cycle ran
            // this crate. Re-derive:
            //   git worktree add /tmp/wt <sha> && cd /tmp/wt/apps/desktop/src-tauri
            //   cargo test --locked -j 4 equipment_catalog
            // SD31-W8-INTEGRATE-001: `leaked_pcgen_syntax` widened to catch
            // a bare '%' hole neither a digit nor an uppercase keyword
            // follows (wave-8 adversarial review). This surfaced ONE
            // pre-existing, previously-invisible hand-authored leak:
            // ACG's "Gloves of Marking" (`equipment_data/magic_items.rs`)
            // reads "...must save (Will DC %) or be shaken..." -- a
            // literal unfilled DC placeholder that predates every wave-8
            // lane and is untouched by any of them. Pinned here, not
            // fabricated a value for: this repo's own no-stub doctrine
            // forbids inventing the missing DC, and the source book text
            // is not available to re-derive it from.
            (("ACG", "MagicItems".to_owned()), 1),
        ]
        .into_iter()
        .collect();
        assert_eq!(raw_leaks, expected, "the raw tables' own leak profile");
        // 59 -> 55: the four ACG Equipmods rows named above. Re-derived from
        // the assertion's own `left`, not adjusted by delta.
        assert_eq!(raw_leaks.values().sum::<usize>(), 55);

        let served_leaks: Vec<&str> = build_equipment_catalog()
            .entries
            .iter()
            .filter(|entry| {
                entry
                    .description
                    .as_deref()
                    .is_some_and(|d| leaked_pcgen_syntax(d).is_some())
            })
            .map(|_| "leak")
            .collect();
        assert!(served_leaks.is_empty(), "{} served equipment descriptions still leak", served_leaks.len());
    }

    /// The record the defect was reported against, asserted as the whole
    /// sentence a player reads rather than as "does not contain `%%`" — a
    /// containment check would also pass if the renderer had eaten the
    /// number along with the escape.
    #[test]
    #[ignore = "slow"]
    fn helmet_dwarven_boulder_reads_as_prose() {
        let helmet = build_equipment_catalog()
            .entries
            .into_iter()
            .find(|entry| entry.key == "Helmet (Dwarven Boulder)")
            .expect("ARG's Dwarven Boulder Helmet is in the catalog");
        assert_eq!(helmet.book, "ARG");

        let description = helmet.description.expect("the ARG record states its own words");
        assert!(
            description.contains(
                "A dwarven boulder helmet adds 20% to the wearer's arcane spell failure chance."
            ),
            "the arcane-spell-failure sentence must read as prose: {description}"
        );
        assert_eq!(
            description,
            "This heavy, reinforced helmet can be used to make melee attacks. The wearer may \
             also use the helmet when attempting bull rush maneuvers, granting a +2 circumstance \
             bonus on the check, but after completing the maneuver (whether successful or not), \
             the wearer is staggered until the end of his next turn. In addition, the helmet \
             grants a +2 circumstance bonus to the wearer's AC against critical hit confirmation \
             rolls. A dwarven boulder helmet adds 20% to the wearer's arcane spell failure \
             chance. It occupies the head slot and is made of metal, not stone, meaning that it \
             can be crafted from unusual materials as a metal weapon. A dwarven boulder helmet \
             can be enchanted as a weapon (not as armor, despite providing some protection)."
        );
    }

    /// How many records actually carry description text, per book. Pinned
    /// because `description` is `Option` and a mapper silently handing out
    /// `None` everywhere would pass every leak assertion above.
    #[test]
    #[ignore = "slow"]
    fn description_coverage_is_pinned_per_book() {
        let response = build_equipment_catalog();
        let with_description = |book: &str| {
            response
                .entries
                .iter()
                .filter(|e| e.book == book && e.description.is_some())
                .count()
        };

        // Real corpus coverage, not a target: CRB and ARG carry template and
        // bookkeeping rows that state no description at all, and that gap is
        // documented on `crb::equipment_tables::EquipmentTableEntry`.
        //
        // RAISED `SD31-E6-F6-001`, 2026-08-16: `gen_equipment_gap_tables.rs`
        // gained copy-row inheritance (a copy row with no descriptive or
        // `SPROP:` of its own now inherits its base record's real one) --
        // every book whose gap-lane rows include `.COPY=` variants gained
        // real, corpus-true descriptions that were previously `None` purely
        // because the parser never looked at the base row. One newly-
        // recovered description (`CRB IntItemBase`) was refused rather than
        // shipped: its base's `SPROP:` states 4 bare (unnumbered) `%`
        // placeholders with a 4-argument tail the run-time renderer's
        // numbered-reference detection does not resolve, so `gen_equipment_
        // gap_tables.rs`'s own `safe_description` gate (reusing this exact
        // module's `leaked_pcgen_syntax` check) ships `None` instead of
        // broken syntax -- see `no_catalog_serves_a_description_carrying_
        // raw_pcgen_syntax` immediately below, which is what caught it.
        // Books untouched by the fix (`B1`, `PU`, `UE`, `UM`) are unpinned-
        // changed; `UW`'s own 2 recovered fields were `weight_lbs`, not
        // `description`, so its count is unchanged too. Every figure below
        // re-derived fresh from the catalog itself, not adjusted by delta.
        // `SD31-E6-F10-002`: `Poison (Violet Venom)` (has a description)
        // moved CRB -> B1 (`decisions.md §9`); `Rock (Small)`/`Rock
        // (Medium)` (no description) moved the same way. 2219 - 1 = 2218;
        // 4 + 1 = 5.
        // 2647 -> 2648, SD-35 `AT-35-E6-003-SWEEP` cycle 17, and the +1 is one record, named:
        // cycle 16's `description` fallback gave `core_rulebook:equipment:staff_of_the_magi` the
        // book's own sentence, and cycle 17 collapsed the `%%` literal-percent escape that
        // sentence carried (`text_stat`, `printable_description`), so it stops being refused at
        // this catalog's own `safe_description` gate. Re-derive with
        // `cargo test --locked --bin codex-desktop description_coverage_is_pinned_per_book`.
        // Cycle 17 note: these pins are COLLECTED and reported together, not asserted one at
        // a time. A per-book `assert_eq!` stops at the first stale pin and hides every one
        // behind it — cycle 17 fixed `CRB` and only then learned `APG` had been stale too,
        // at the cost of a twenty-minute crate run per book. `AGENTS.md`'s concurrency
        // section asks for exactly this: attribute every failure and name each, rather than
        // discover them one run at a time.
        let pinned: Vec<(&str, usize)> = vec![
            // 2648 -> 2650. Re-derived from the built catalog (this test's own "catalog says" line) after the books added to the book table: 
            // the name and base-name steps of `converted_prose::rule_id_for` now meet their records.
            ("CRB", 2650),
            // 368 -> 374, and `UE` 573 -> 586: cycle 16's `description` fallback
            // (`dca9c80fe3`, 239 equipment + 44 equipment_modifier rule files) gave these rows the
            // book's own sentence, and `catalog_description` now has words to return for them.
            // Not cycle 17's escape fix, which touched four `core_rulebook` files only. Both pins
            // had been stale since cycle 16, which did not run this crate; both surfaced in one
            // run because the pins are collected rather than asserted one at a time.
            ("APG", 374),
            // 307 -> 311, SD-35 `AT-35-E6-003-SWEEP` cycle 5 (`6fe6131922`),
            // pinned here by cycle 15, the first run of this crate since. The four
            // are ACG's Equipmods rows whose stored string used to leak a raw `%`
            // and was therefore refused; `safe_description` now stores the rendered
            // text and they serve real prose. Same four rows as the
            // `("ACG", "Equipmods")` bucket that disappears from
            // `the_raw_percent_escape_stops_at_the_catalog_boundary` above.
            // Re-derived from the built catalog itself (the assertion's own
            // `left`), not adjusted by delta.
            ("ACG", 311),
            ("B1", 5),
            ("ARG", 205),
            ("PU", 42),
            ("UI", 48),
            // 586 -> 565 (and `ISG` 139 -> 136): the regeneration that gives each item spell its
            // own line (5ad16d6c2b) moved 24 records' only `Special` words (a use frequency
            // such as "At will") from the item record to its `#spellN` line, so the item record
            // states no description of its own. 565 -> 587 (and `ISG` 136 -> 138): a record that
            // states no words of its own is now served its `#spell` lines' words, each named by its
            // spell (`converted_prose::record_description`, ba0a533aed).
            // 587 -> 595, same re-derivation as CRB above.
            // 595 -> 598, the assertion's own `left`. The first book lane batch changes no UE file; the likely
            // source is a reprint's prose served on UE rows (the staffs of courage, radiance and understanding
            // carry no prose in UE and do in pathfinder_society_field_guide). Not checked row by row.
            // 598 -> 597, the assertion's own `left`, fix round 4 of the big join: a big-join book serves a same-named record, so one UE row now meets two
            // and answers none (the shape of UI 105 -> 104 below); not attributed by key.
            // 597 -> 598, the assertion's own `left`: the row is Horns of Naraga, held under a neutral id
            // (another book prints the item under a product-identity name); the join's label-in-book step finds it.
            ("UE", 598),
            // 24 of UM's 26 (both Scrollmaster Gear ArmsArmor rows carry no
            // description; all 24 General spellbooks do).
            ("UM", 24),
            // 403 -> 404, SD-35 `AT-35-E6-003` cycle 10. Re-derived from the
            // built catalog itself (the assertion's own `left`), not adjusted by
            // delta. This is the first run of the desktop crate since cycle 7
            // swapped this catalog's description source from the compiled
            // table's stored string to the converted package -- the crate is a
            // separate cargo workspace, so the root `cargo test` never builds it
            // and `workflow-instruction.md` §6 runs it only for a cycle that
            // touches `apps/`. Cycles 8 and 9 regenerated `data/sheet_rules/`
            // and did not. One further Ultimate Psionics row therefore reaches a
            // player with its own words; verified NOT to be this cycle's own
            // converter change, which altered exactly one field (`print`, 527
            // times) and no rule's prose or id -- `catalog_description` does not
            // read `print`.
            ("UPSI", 404),
            // Most ArmsArmor rows (ammunition, armor, plain weapons) carry no
            // `SPROP:` token at all, matching every other book's own
            // weapon-heavy shortfall.
            // 105 -> 104, same re-derivation as CRB above; the one row is not attributed by key here (the
            // cross-book name step can now meet a second same-named record and answers none).
            // 104 -> 105, the assertion's own `left`: the join's label-in-book step finds Throwing Shield, the
            // book's own record `ultimate_combat:equipment_modifier:special_quality_throwing_shield_shield`
            // (`uc_equipmods.lst:47`).
            ("UC", 105),
            // UW reaches this catalog only through the corpus gap lane; 57 of its
            // 127 rows state real descriptive or special-property text.
            ("UW", 56),
            // `SD31-E6-F10-003`: 8 further already-compiled books (`OA`, `HA`,
            // `ISR`, `ISWG`, `MC`, `B2`, `B3`, `B4`) extended into the corpus
            // gap lane -- same "no hand-authored table, every row from the gap
            // lane" shape as `UW` above. Re-derived fresh from the built
            // catalog, not adjusted by delta: 4235 + 195 = 4430 (`declared_pi_at`'s
            // own fix in `gen_equipment_gap_tables.rs` redacts/excludes 4 fewer
            // than the earlier, pre-fix intermediate count -- re-derived fresh,
            // not hand-adjusted, after that fix landed).
            // `SD31-E6-F10-004`: 5 further already-compiled books extended into
            // the corpus gap lane -- same shape. Per-book, re-derived fresh from
            // the built catalog: `ISG` 72/125, `MYTHIC` 97/252 (most mythic
            // items are `.MOD`/`NAMEISPI` rows or bare stat-boost items with no
            // descriptive or special-property text), `ISC` 7/65, `ISI` 9/34, `BOTD2` 3/5.
            // SD-32 `decisions.md §24` re-derivation (`t9-onboarding-unowned-
            // reds`): `ISG`'s 25 newly-included neutral-named rows contribute
            // 25 more real descriptions (72 -> 97); `ISI`'s 8 newly-included
            // rows contribute 3 more (9 -> 12); `BOTD2`'s 1 newly-included row
            // contributes 1 more (3 -> 4). `MYTHIC`'s and `ISC`'s newly-
            // included rows state no descriptive or special-property text of their own, so
            // their description counts are unchanged.
            // 138 -> 139, same re-derivation as CRB above.
            ("ISG", 139),
            ("MYTHIC", 116),
            ("ISC", 7),
            ("ISI", 12),
            ("BOTD2", 4),
            // 4430 + 188 (72 + 97 + 7 + 9 + 3) = 4618.
            // SD-32 T9 onboarding (card 11): `ISTEM` 33/43, `ISM` 4/6 --
            // re-derived directly against the generated `equipment_gap_tables.rs`
            // (counting non-`None` `description` fields, not hand-adjusted).
            ("ISTEM", 33),
            // SD-32 T9 residual (`decisions.md §20`): `ISM` 4 -> 54.
            // `cache_gen::equipment_gap::book_routing` had no arm for `"ISM"`
            // at all (fixed) and `ism_equipmods.lst` regained its citations on
            // a stale exclusion (fixed) -- ISM's row count itself grew 6 -> 68,
            // and 54 of those 68 state real descriptive or special-property text,
            // re-derived directly against the regenerated
            // `equipment_gap_tables.rs`.
            ("ISM", 54),
            // SD-32 T9 residual: the new `AG` book (`adventurers_guide`, no
            // corpus gap config at all before this cycle) -- 14 of its 97 rows
            // carry a real description, re-derived directly against the
            // generated table.
            // SD-32 `decisions.md §24`/T9 residual re-derivation: `AG`'s
            // newly-included rows (97 -> 116 total, see `catalog_spans_every_
            // ingested_book_with_their_real_counts`) contribute 4 more real
            // descriptions (14 -> 18).
            // 19 -> 20, same re-derivation as CRB above.
            // 20 -> 22, the assertion's own `left`, fix round 4 of the big join.
            ("AG", 22),
            // SD-32 desktop count re-sweep: `BB` (`beginner_box`) -- 13 of its
            // 19 rows state real descriptive or special-property text (6 `description:
            // None`), re-derived directly against the regenerated
            // `equipment_gap_tables.rs`.
            ("BB", 15),
            // The two newest player companion books (1766d2d0c5), gap-lane rows.
            ("AA2", 193),
            ("MTT", 63),
        ];
        // Re-derived fresh this cycle (`sd32-desktop-count-resweep`) as the
        // real, measured total -- not the old 4719 plus a hand-adjusted
        // delta, because `OA`/`HA`/`ISR`/`ISWG`/`MC`/`B2`/`B3`/`B4` are not
        // individually pinned above and their own description counts moved
        // too (their ROW counts drifted in `catalog_spans_every_ingested_
        // book_with_their_real_counts` above, and some of that growth
        // states real descriptive or special-property text). 4756 -> 4769 (+13, `BB`
        // above). Command: `cd apps/desktop/src-tauri && cargo test
        // --locked --bin codex-desktop equipment_catalog -- --nocapture`
        // with a temporary per-book description-count dump.
        // 5389 -> 5390, SD-35 `AT-35-E6-003` cycle 10: the SAME single row
        // as the `UPSI` pin above, and the only one -- every other book's
        // per-book count is unchanged, which is what makes the total's +1 a
        // confirmation of that story rather than a second, unattributed
        // move. Re-derived from the built catalog (the assertion's own
        // `left`).
        // 5390 -> 5394, SD-35 `AT-35-E6-003-SWEEP` cycle 5 (`6fe6131922`),
        // pinned by cycle 15. The whole +4 is ACG's four Equipmods rows named
        // in the per-book pin above and in the leak profile; no other book's
        // per-book count moved, which is what makes the total's +4 a
        // confirmation of that one story rather than a second, unattributed
        // move. Re-derived from the built catalog (the assertion's own `left`).

        let mut stale: Vec<String> = Vec::new();
        for (book, expected) in &pinned {
            let actual = with_description(book);
            if actual != *expected {
                stale.push(format!("{book}: pinned {expected}, catalog says {actual}"));
            }
        }
        assert!(stale.is_empty(), "per-book description pins are stale:\n  {}", stale.join("\n  "));
        // 5394 -> 5414, SD-35 `AT-35-E6-003-SWEEP` cycle 17, and the +20 is fully attributed
        // by the per-book pins above rather than left as a bare total: `CRB` +1 (this cycle's
        // `%%` escape collapse freeing `staff_of_the_magi`), `APG` +6 and `UE` +13 (cycle 16's
        // `description` fallback). 1 + 6 + 13 = 20, and no other book's per-book count moved,
        // which is what makes the total a confirmation of those two stories rather than a
        // third, unattributed one. Re-derived from the built catalog (the assertion's own
        // `left`).
        assert_eq!(
            response.entries.iter().filter(|e| e.description.is_some()).count(),
            // 5414 -> 5646: `UE` -21 and `ISG` -3 (the item spell lines), plus the two newest
            // books' rows pinned above (193 + 63): 5414 - 24 + 256. 5646 -> 5670: `UE` +22 and
            // `ISG` +2, the records served their `#spell` lines' words (pinned above).
            // 5670 -> 6022: the per-book moves above (+2 +8 -1 +1 +1) and the added books' own described rows
            // (`converted_equipment_prose_population` prints them per book).
            // 6022 -> 6219: `UE` +3 (pinned above) and the first book lane batch's described rows, as
            // `converted_equipment_prose_population` prints them: AandL 98, AquA 21, CTR 7, CoG 1, CoS 5,
            // DM 13, DW 3, PFSFG 46 (194). 6022 + 3 + 194 = 6219.
            // 6219 -> 6625: the book lane batches 2 to 4, same print: AoE 28, AM 15, PCFG 16, GTTRK 6, HOTJ 1,
            // RG 12, SOS 127 (205); ArcA 17, AMH 48, BM 13, BOS 16, BOTE 1, BotM 20 (115); COB 1, COC 4, COP 9,
            // CAC 26, DHH 1, DTT 26, DD 17, DA 2 (86). 6219 + 406 = 6625.
            // 6625 -> 7094: `AG` +2 and `UE` -1 (pinned above) and the big join's books' described rows (the assertion's
            // own `left`; `converted_equipment_prose_population` prints them per book). Not attributed per book here.
            // 7094 -> 7097, the assertion's own `left`: the join's label-in-book step, `UE` +1 and `UC` +1 (pinned
            // above) and one row of a book this test pins no count for (not attributed by key).
            7097
        );
    }

    /// Every count in this module's tests was derived, never assumed, by
    /// running the catalog itself and printing the tallies:
    ///
    /// ```text
    /// cd apps/desktop/src-tauri && CARGO_TARGET_DIR=/tmp/codex-target-equipment \
    ///   cargo test --locked --bin codex-desktop equipment_catalog -- --nocapture
    /// ```
    ///
    /// The per-book totals independently agree with `reach_gate.rs`'s own
    /// `OPEN_FINDINGS` prose (APG 338, ACG 269, Bestiary 1 4, ARG 200) and
    /// with `pathfinder_unchained::equipment_tables`'s documented 42.
    fn count_by_book(response: &EquipmentCatalogResponse, book: &str) -> usize {
        response.entries.iter().filter(|e| e.book == book).count()
    }

    fn count_by_book_category(
        response: &EquipmentCatalogResponse,
        book: &str,
        category: &str,
    ) -> usize {
        response
            .entries
            .iter()
            .filter(|e| e.book == book && e.category == category)
            .count()
    }

    #[test]
    #[ignore = "slow"]
    fn catalog_spans_every_ingested_book_with_their_real_counts() {
        let response = build_equipment_catalog();

        // `SD31-E6-F10-002`: 3 corpus-gap rows re-attributed CRB -> B1
        // (`decisions.md §9`, `tests/corpus_catalogs/equipment_gap_tables.rs` has the full
        // story). 3312 - 3 = 3309; 4 + 3 = 7. Catalog total is unchanged.
        assert_eq!(count_by_book(&response, "CRB"), 3309);
        assert_eq!(count_by_book(&response, "APG"), 375);
        // 319 -> 317: the two `.FORGET` directive rows left ACG's gap table (`b2745f217f`, CODEX-136).
        assert_eq!(count_by_book(&response, "ACG"), 317);
        assert_eq!(count_by_book(&response, "B1"), 7);
        assert_eq!(count_by_book(&response, "ARG"), 215);
        assert_eq!(count_by_book(&response, "PU"), 42);
        // 91 equipment + 7 equipmods -- see `ultimate_intrigue::equipment_tables`'s
        // own doc comment for why 7, not the 14 `work-inventory.json` reports.
        assert_eq!(count_by_book(&response, "UI"), 105);
        // 1,369 equipment + 180 equipmods -- see
        // `ultimate_equipment::equipment_tables`'s own doc comment for the
        // full raw/dupe/collision reconciliation (1,425 raw - 1 same-book
        // dupe - 55 cross-book collisions = 1,369; 190 raw - 10 collisions
        // = 180).
        // `SD31-E6-F10-003`: 1614 -> 1613, `declared_pi_at`'s extension over
        // this whole compiled table catching a pre-existing PI leak
        // (`ultimate_equipment:"Elysian Shield"`, `NAMEISPI:YES`) that
        // predates this cycle -- see `equipment_resolver.rs`'s own comment
        // on the same number for the full citation.
        //
        // SD-32 T9 onboarding (card 11): re-derived pre-existing red,
        // unrelated to this cycle's own changes -- see
        // `equipment_resolver.rs`'s identical correction (same underlying
        // `ue::equipment_tables()` static table, byte-identical to this
        // branch's pinned base) for the full citation. 1613 was already
        // stale before this cycle touched anything; 1614 is the real count.
        assert_eq!(count_by_book(&response, "UE"), 1614);
        // 24 General (pregenerated spellbooks) + 2 ArmsArmor (Scrollmaster
        // Gear); no `um_equipmods.lst` file exists for this book. Matches
        // `equipment_resolver::EQUIPMENT_BOOK_UM`'s own pinned 26.
        assert_eq!(count_by_book(&response, "UM"), 26);
        // 326 equipment + 113 equipmods (the `VISIBLE:NO` `.COPY=`
        // legacy-alias-excluded count). Matches
        // `equipment_resolver::EQUIPMENT_BOOK_UPSI`'s own pinned 439.
        assert_eq!(count_by_book(&response, "UPSI"), 552);
        // 185 equipment (26 General + 10 MagicItems + 149 ArmsArmor) + 19
        // equipmods (39 raw lines minus 20 VISIBLE:NO .COPY= legacy
        // aliases). Matches `equipment_resolver::EQUIPMENT_BOOK_UC`'s own
        // pinned 204.
        assert_eq!(count_by_book(&response, "UC"), 224);

        // UW: 127 rows, every one of them from the corpus gap lane -- this
        // book has no hand-authored equipment table at all, so before that
        // lane landed it served ZERO rows here despite already being a
        // compiled rule set whose feats and archetypes reach the player.
        assert_eq!(count_by_book(&response, "UW"), 127);

        // `SD31-E6-F10-003`: 8 further already-compiled books extended into
        // the corpus gap lane, same "no hand-authored table" shape as `UW`
        // above -- each book's count here is exactly its
        // `gen_cache_equipment_gap` file count (`find data/corpus/<book>/
        // equipment -name '*.json' | wc -l`), one catalog row per shipped
        // JSON file, one to one.
        assert_eq!(count_by_book(&response, "OA"), 119);
        assert_eq!(count_by_book(&response, "HA"), 117);
        // SD-32 `decisions.md §24` (re-derived this cycle, `t9-onboarding-
        // unowned-reds`, against `tests/corpus_catalogs/equipment_gap_tables.rs`'s own
        // already-correct `EXPECTED_PER_BOOK`, which independently agrees):
        // a declared-PI/blacklisted-name row is no longer excluded from
        // this book whole -- it is INCLUDED under a Codex-generated
        // neutral name. ISR 71 -> 72 (+1), ISWG 46 -> 53 (+7).
        assert_eq!(count_by_book(&response, "ISR"), 72);
        assert_eq!(count_by_book(&response, "ISWG"), 53);
        assert_eq!(count_by_book(&response, "MC"), 49);
        // `B2`/`B3`: 7/8, not 8/9 -- each net of 1 bare PFS organized-play
        // legality OVERLAY row (`is_non_record_line`'s `PFSNotLegal`
        // extension) that was shipping as a spurious second catalog entry;
        // see `tests/corpus_catalogs/equipment_gap_tables.rs`'s own `EXPECTED_PER_BOOK` for
        // the full citation.
        assert_eq!(count_by_book(&response, "B2"), 7);
        assert_eq!(count_by_book(&response, "B3"), 8);
        // SD-32 `decisions.md §24`: 5 -> 8 (+3), same neutral-name-inclusion
        // shape as ISR/ISWG above.
        assert_eq!(count_by_book(&response, "B4"), 8);

        // `SD31-E6-F10-004`: 5 further already-compiled books, the ones
        // `SD31-E6-F10-003` deliberately left out (`OPEN-ISSUES.md` row 186)
        // because their real corpus text hit `screen_generated_table`'s
        // whole-file blacklist hard stop. Reachable now that a per-record
        // `blacklist_hit` pre-filter excludes/redacts only the individual
        // offending rows; see `tests/corpus_catalogs/equipment_gap_tables.rs`'s own
        // `EXPECTED_PER_BOOK` for the full citation.
        // SD-32 `decisions.md §24` (re-derived this cycle against
        // `tests/corpus_catalogs/equipment_gap_tables.rs`'s own already-correct
        // `EXPECTED_PER_BOOK`, which independently agrees): each book's
        // declared-PI/blacklist name exclusions are no longer excluded
        // whole -- they are INCLUDED under a Codex-generated neutral name.
        // 125 -> 150 (`inner_sea_gods`, +25), 252 -> 255 (`mythic_
        // adventures`, +3), 65 -> 72 (`inner_sea_combat`, +7), 34 -> 42
        // (`inner_sea_intrigue`, +8), 5 -> 6 (`book_of_the_damned_
        // volume_2`, +1).
        assert_eq!(count_by_book(&response, "ISG"), 150);
        assert_eq!(count_by_book(&response, "MYTHIC"), 255);
        assert_eq!(count_by_book(&response, "ISC"), 72);
        assert_eq!(count_by_book(&response, "ISI"), 42);
        assert_eq!(count_by_book(&response, "BOTD2"), 6);
        // SD-32 T9 onboarding (card 11), `decisions.md §19` PI sign-off --
        // two more already-compiled books; see `tests/corpus_catalogs/equipment_gap_tables.rs`
        // `EXPECTED_PER_BOOK` for the full citation.
        assert_eq!(count_by_book(&response, "ISTEM"), 43);
        // SD-32 T9 residual (`decisions.md §20`): 6 -> 68.
        // `cache_gen::equipment_gap::book_routing` had no arm for `"ISM"`
        // (nor `"ISTEM"` above) at all -- the corpus gap lane's own config
        // table already generated these rows, but the cache writer silently
        // dropped every one before it reached `data/corpus/`. Fixed; see
        // `tests/corpus_catalogs/equipment_gap_tables.rs`'s own `EXPECTED_PER_BOOK` for the
        // full citation, including the separately-recovered
        // `ism_equipmods.lst` (+62) that raises this to 68.
        assert_eq!(count_by_book(&response, "ISM"), 68);
        // SD-32 `decisions.md §24`/T9 residual (`decisions.md §20`):
        // `adventurers_guide` (`AG`) had no corpus gap config at all before
        // T9 residual landed -- the single largest un-covered `equipment`
        // population. 97 -> 115 (+18, its declared-PI exclusions are no
        // longer excluded whole under `§24`) -> 116 (+1, `ag_equipmods.lst`
        // was absent from `AG`'s `BOOK_INPUTS`, recovering one real
        // `equipment_modifier` object). `tests/corpus_catalogs/equipment_gap_tables.rs`'s
        // own already-correct `EXPECTED_PER_BOOK` independently agrees.
        assert_eq!(count_by_book(&response, "AG"), 116);
        // SD-32 desktop count re-sweep: `beginner_box` (`BB`) was ingested
        // (`decisions.md §27b`, the `EXCLUDED_BOOKS` carve-out removed) --
        // 19 new corpus files under `data/corpus/beginner_box/equipment/`,
        // every one routed through the same corpus gap lane as `UW`/`ISG`/
        // etc above, one catalog row per shipped JSON file. Re-derived
        // directly against the regenerated `equipment_gap_tables.rs`
        // (`grep -c 'book: "BB"'`).
        assert_eq!(count_by_book(&response, "BB"), 19);
        // The two Player Companion books added through the one book table, one row per row of
        // their generated gap tables (`tests/corpus_catalogs/equipment_gap_tables.rs`
        // `EXPECTED_PER_BOOK`).
        assert_eq!(count_by_book(&response, "AA2"), 258);
        assert_eq!(count_by_book(&response, "MTT"), 91);

        // Pinned as a total as well as per book so that a book silently
        // dropping out of the chain cannot be masked by another book
        // growing. Re-derived fresh this cycle (`sd32-desktop-count-
        // resweep`) by summing every `count_by_book` assertion above (equal
        // to `response.entries.len()` itself, run via `cd apps/desktop/
        // src-tauri && cargo test --locked --bin codex-desktop
        // equipment_catalog -- --nocapture` with a temporary per-book
        // dump, matching `tests/corpus_catalogs/equipment_gap_tables.rs`'s independently-
        // derived `EXPECTED_PER_BOOK` sum): 8025 -> 8100 (+75 = the 9
        // `decisions.md §24` neutral-name-inclusion deltas above -- ISR +1,
        // ISWG +7, B4 +3, ISG +25, MYTHIC +3, ISC +7, ISI +8, BOTD2 +1,
        // AG +19 (97->116) -- plus the pre-existing 1-unit UE-total
        // inconsistency this same pass also closed: the per-book `UE`
        // assertion above was already 1614, but the OLD total assertion
        // (8025) had never been updated off the superseded 1613, so 8025
        // was already 1 short of its own per-book sum before this cycle
        // touched anything) -> 8119 (+19, `BB` above; `beginner_box`
        // ingestion, `decisions.md §27b` -- a pinned-count staleness
        // regression, not a logic regression: this workspace is a
        // SEPARATE cargo build from the root-level sweep that ingested
        // `beginner_box`, so nothing here re-ran until now) -> 8468 (+349,
        // `AA2` 258 + `MTT` 91 above).
        // 8468 -> 9414: + the gap rows of the books added to the book table (AA 311, TG 281, ANAR 135,
        // MHH 140, ACO 43, HHH 13, MAH 15, HEOG 8, OO 1, BOTB 1 = 948), - ACG's two `.FORGET` rows.
        // 9414 -> 9775: the first book lane batch's 361 gap rows (equipment gap table 3268 -> 3629).
        // 9775 -> 10556: the book lane batches 2 to 4, 781 gap rows (equipment gap table 3629 -> 4410).
        // 10556 -> 11603: the big join's books (the assertion's own `left`, fix round 4 of the big join).
        assert_eq!(response.entries.len(), 11603);
    }

    #[test]
    #[ignore = "slow"]
    fn every_book_code_is_a_declared_one_and_every_declared_code_is_present() {
        let response = build_equipment_catalog();
        let declared: BTreeSet<&str> = equipment_catalog_books().into_iter().collect();
        let seen: BTreeSet<&str> = response.entries.iter().map(|e| e.book.as_str()).collect();
        assert_eq!(
            seen,
            declared,
            "every emitted book code must be declared, and every declared code must \
             actually reach the response — an unreachable code is the same defect this \
             widening exists to fix"
        );
    }

    #[test]
    fn per_book_category_counts_are_pinned() {
        let response = build_equipment_catalog();

        // CRB — `SD31-E6-F10-002` moved 2 ArmsArmor rows (`Rock (Small)`,
        // `Rock (Medium)`) and 1 General row (`Poison (Violet Venom)`) to
        // B1 below (`decisions.md §9` re-attribution).
        assert_eq!(count_by_book_category(&response, "CRB", "ArmsArmor"), 310);
        assert_eq!(count_by_book_category(&response, "CRB", "General"), 453);
        assert_eq!(count_by_book_category(&response, "CRB", "MagicItems"), 1556);
        assert_eq!(count_by_book_category(&response, "CRB", "Equipmods"), 990);

        // APG — no `apg_equipmods.lst` in the corpus, so no Equipmods rows.
        assert_eq!(count_by_book_category(&response, "APG", "ArmsArmor"), 75);
        assert_eq!(count_by_book_category(&response, "APG", "General"), 93);
        assert_eq!(count_by_book_category(&response, "APG", "MagicItems"), 170);
        assert_eq!(count_by_book_category(&response, "APG", "Equipmods"), 37);

        assert_eq!(count_by_book_category(&response, "ACG", "ArmsArmor"), 20);
        // 62 -> 60: the two `.FORGET` directive rows left the ACG gap table (CODEX-136).
        assert_eq!(count_by_book_category(&response, "ACG", "General"), 60);
        assert_eq!(count_by_book_category(&response, "ACG", "MagicItems"), 141);
        assert_eq!(count_by_book_category(&response, "ACG", "Equipmods"), 96);

        // Bestiary 1 — 4 hand-authored monster-intrinsic items plus, as of
        // `SD31-E6-F10-002`, 3 corpus-gap rows re-attributed from CRB
        // (`Rock (Small)`/`Rock (Medium)` ArmsArmor, `Poison (Violet
        // Venom)` General; `decisions.md §9`) — genuinely no
        // `b1_equipmods.lst` file at all, so Equipmods stays 0.
        assert_eq!(count_by_book_category(&response, "B1", "ArmsArmor"), 4);
        assert_eq!(count_by_book_category(&response, "B1", "General"), 2);
        assert_eq!(count_by_book_category(&response, "B1", "MagicItems"), 1);
        assert_eq!(count_by_book_category(&response, "B1", "Equipmods"), 0);

        assert_eq!(count_by_book_category(&response, "ARG", "ArmsArmor"), 29);
        assert_eq!(count_by_book_category(&response, "ARG", "General"), 79);
        assert_eq!(count_by_book_category(&response, "ARG", "MagicItems"), 78);
        assert_eq!(count_by_book_category(&response, "ARG", "Equipmods"), 29);

        // PU has no category enum: every row is an `pu_equipmods.lst`
        // equipment modifier, so all 42 land in Equipmods and nowhere else.
        assert_eq!(count_by_book_category(&response, "PU", "Equipmods"), 42);
    }

    // ----- v0.8 B-8: weight on the catalog DTO -----

    /// The compiled row's own `weight_lbs` reaches the wire. Longsword
    /// (Base) is CRB's 15 gp / 4 lb row; its non-`(Base)` twin is a
    /// template row that carries neither cost nor weight, and must arrive
    /// as `None` (no weight known), never a fabricated 0.
    #[test]
    #[ignore = "slow"]
    fn crb_longsword_base_carries_its_weight_and_its_template_twin_does_not() {
        let response = build_equipment_catalog();
        let base = response
            .entries
            .iter()
            .find(|e| e.book == "CRB" && e.key == "Longsword (Base)")
            .expect("CRB Longsword (Base) must be in the catalog");
        assert_eq!(base.weight_lbs, Some(4.0));
        assert_eq!(base.cost_gp, Some(15.0));

        let template = response
            .entries
            .iter()
            .find(|e| e.book == "CRB" && e.key == "Longsword")
            .expect("CRB's Longsword template row must be in the catalog");
        assert_eq!(template.weight_lbs, None, "a template row has no weight of its own");
        assert_eq!(template.cost_gp, None);
    }

    /// PU's entry type carries no weight field at all (`pu_equipmods.lst`
    /// has no `WT:` on any row), so every PU row is an honest `None`.
    #[test]
    fn pu_rows_arrive_with_an_honest_absent_weight() {
        let response = build_equipment_catalog();
        let pu: Vec<_> = response.entries.iter().filter(|e| e.book == "PU").collect();
        assert_eq!(pu.len(), 42);
        for entry in pu {
            assert!(entry.weight_lbs.is_none(), "{:?} must not fabricate a weight", entry.key);
        }
    }

    /// **One weight, not two.** Encumbrance reads each carried item's
    /// weight off its corpus record's own CONVERTED `weight_lbs`
    /// (`encumbrance::weight_and_cost_from_record`); this catalog reads
    /// the compiled table's `weight_lbs`. Both are transcriptions of the
    /// same source `WT:` token -- one at ingest time onto
    /// `CorpusEquipmentRecord`, `decisions.md §11`'s converted shape, the
    /// other into the hand-authored table -- and this test proves they
    /// agree for every CRB catalog row the corpus resolver can find, so
    /// the picker's weight can never disagree with the encumbrance tab's
    /// for the same item.
    #[test]
    #[ignore = "slow"]
    fn catalog_weight_agrees_with_the_encumbrance_corpus_read_for_every_resolvable_crb_row() {
        use codex::rules_core::equipment_resolver::equipment_id_resolve;
        use codex::rules_core::rules_catalog::RuleSetId;
        use crate::corpus_full::full_corpus_bundle;

        let corpus = full_corpus_bundle();
        let response = build_equipment_catalog();
        let mut compared = 0usize;
        let mut disagreements: Vec<String> = Vec::new();
        for entry in response.entries.iter().filter(|e| e.book == "CRB") {
            let Some((record, _cell)) = equipment_id_resolve(&entry.key, RuleSetId::Crb, corpus) else {
                continue;
            };
            let corpus_weight = record.weight_lbs;
            compared += 1;
            if corpus_weight != entry.weight_lbs {
                disagreements.push(format!(
                    "{}: catalog {:?} vs corpus WT {:?}",
                    entry.key, entry.weight_lbs, corpus_weight
                ));
            }
        }
        assert!(compared >= 100, "expected to compare at least 100 CRB rows, compared {compared}");
        assert!(disagreements.is_empty(), "{} disagreement(s):\n{}", disagreements.len(), disagreements.join("\n"));
    }

    #[test]
    fn pu_rows_are_all_equipmods_with_an_honest_absent_cost() {
        let response = build_equipment_catalog();
        let pu: Vec<_> = response.entries.iter().filter(|e| e.book == "PU").collect();
        assert_eq!(pu.len(), 42);
        for entry in pu {
            assert_eq!(entry.category, PU_CATEGORY);
            assert!(
                entry.cost_gp.is_none(),
                "`pu_equipmods.lst` carries no COST: token on any row, so {:?} must arrive \
                 as a null cost rather than a fabricated 0",
                entry.key
            );
        }
    }

    #[test]
    #[ignore = "slow"]
    fn every_entry_has_a_non_empty_key_name_and_book() {
        let response = build_equipment_catalog();
        for entry in &response.entries {
            assert!(!entry.key.is_empty());
            assert!(!entry.name.is_empty());
            assert!(!entry.book.is_empty());
            assert!(!entry.category.is_empty());
        }
    }

    #[test]
    #[ignore = "slow"]
    fn keys_do_not_collide_across_books_and_crbs_own_duplicates_are_pinned() {
        let response = build_equipment_catalog();

        let mut books_per_key: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
        let mut rows_per_book_key: BTreeMap<(&str, &str), usize> = BTreeMap::new();
        for entry in &response.entries {
            books_per_key
                .entry(entry.key.as_str())
                .or_default()
                .insert(entry.book.as_str());
            *rows_per_book_key
                .entry((entry.book.as_str(), entry.key.as_str()))
                .or_default() += 1;
        }

        let cross_book: BTreeSet<&str> = books_per_key
            .iter()
            .filter(|(_, books)| books.len() > 1)
            .map(|(key, _)| *key)
            .collect();
        // SD28-C4.9: UC joining the catalog introduced 136 real cross-book
        // key collisions with UE, none of it a defect. Ultimate Equipment
        // is a consolidation reprint of earlier books' weapon/armor
        // catalogs, and UC is one of the books it consolidates -- spot
        // checked directly against both source files: `Bo Staff`
        // (`uc_equip_arms_armor.lst:63`, cost 1gp/weight 3lb) and UE's own
        // copy (`ue_equip_arms_armor.lst:365`, identical cost/weight);
        // `Gladius` the same shape (15gp/3lb, both books). Every one of the
        // 136 is UC<->UE only -- confirmed no third book is ever involved
        // in any of them. Pinned by exact set, not by count, so a new,
        // unrelated collision still fails here rather than silently
        // hiding behind this one's growth.
        let expected_cross_book: BTreeSet<&str> = [
            "Alchemical Cartridge (Dragon's Breath)",
            "Alchemical Cartridge (Entangling Shot)",
            "Alchemical Cartridge (Flare)",
            "Alchemical Cartridge (Paper/Bullet)",
            "Alchemical Cartridge (Paper/Pellet)",
            "Alchemical Cartridge (Salt Shot)",
            "Amulet of Bullet Protection +1",
            "Amulet of Bullet Protection +2",
            "Amulet of Bullet Protection +3",
            "Amulet of Bullet Protection +4",
            "Amulet of Bullet Protection +5",
            "Atlatl",
            "Atlatl Dart",
            "Black Powder (Dose)",
            "Blunderbuss",
            "Bo Staff",
            "Broadsword (Nine Ring)",
            "Buckler Gun",
            "Bullet (Firearm)",
            "Bullet (Firearm/30)",
            "Bullet (Firearm/Pitted)",
            "Butterfly Sword",
            "Culverin",
            "Dan Bong",
            "Do-maru",
            "Double Chicken Saber",
            "Double Hackbut",
            "Dry Load Powder Horn",
            "Emei Piercer",
            "Far-Reaching Sight",
            "Fighting Fan",
            "Figurine of Wondrous Power (Slate Spider)",
            "Fire Lance",
            "Flying Blade",
            "Four-mirror Armor",
            "Gladius",
            "Gunsmith's Kit",
            "Haramaki",
            "Harpoon",
            "Hooked Axe",
            "Hooked Lance",
            "Iron Brush",
            "Jutte",
            "Kama (Double-Chained)",
            "Katana",
            "Katana (Double Walking Stick)",
            "Kerambit",
            "Kestros",
            "Kestros Dart (10)",
            "Kikko Armor",
            "Knuckle Axe",
            "Kusari Gusoku",
            "Kusarigama (Sickle and Chain)",
            "Kyoketsu Shoge",
            "Lamellar (Horn)",
            "Lamellar (Iron)",
            "Lamellar (Leather)",
            "Lamellar (Steel)",
            "Lamellar (Stone)",
            "Lamellar Cuirass",
            "Lungchuan Tamo",
            "Madu (Leather)",
            "Madu (Steel)",
            "Material ~ Bone",
            "Material ~ Bronze",
            "Material ~ Gold",
            "Material ~ Obsidian",
            "Material ~ Stone",
            "Mattock",
            "Mere Club",
            "Metal Cartridge",
            "Meteor Hammer",
            "Monk's Spade",
            "Mountain Pattern Armor",
            "Musket",
            "Musket (Axe)",
            "Musket (Double-Barreled)",
            "Musket (Warhammer)",
            "Naginata",
            "Nine-Section Whip",
            "Nodachi",
            "O-yoroi",
            "Oil (Of Silence)",
            "Pata",
            "Pellets (Handful)",
            "Pellets (Handful/30)",
            "Pepperbox",
            "Pistol",
            "Pistol (Coat)",
            "Pistol (Dagger)",
            "Pistol (Double-Barreled)",
            "Pistol (Dragon)",
            "Pistol (Sword Cane)",
            "Poisoned Sand Tube",
            "Powder Horn",
            "Powder Keg",
            "Quadrens",
            "Revolver",
            "Rhomphaia",
            "Rifle",
            "Rifle (Pepperbox)",
            "Rope Dart",
            "Sansetsukon",
            "Scizore",
            "Scorpion Whip",
            "Shang Gou",
            "Shotel",
            "Shotgun",
            "Shotgun (Double-Barreled)",
            "Sibat",
            "Sica",
            "Silken Ceremonial Armor",
            "Special Ability ~ Dry Load ~ Firearm / Ammunition",
            "Special Ability ~ Lucky / Greater ~ Firearm",
            "Special Ability ~ Lucky ~ Firearm",
            "Special Ability ~ Reliable / Greater ~ Firearm",
            "Special Ability ~ Reliable ~ Firearm",
            "Special Quality ~ Fragile",
            "Special Quality ~ Performance",
            "Special Quality ~ Scatter ~ Firearm",
            "Sword (Seven-Branched)",
            "Sword (Tri-Point Double-Edged)",
            "Taiaha",
            "Tatami-do",
            "Tekko-Kagi (Iron Claw)",
            "Tepoztopilli",
            "Terbutje",
            "Terbutje (Great)",
            "Tetsubo",
            "Throwing Shield",
            "Tiger Fork",
            "Tonfa",
            "Tube Arrow Shooter",
            "Urumi",
            "Wahaika",
            "Wakizashi",
        ]
        .into_iter()
        .collect();
        // The pinned set above is the HAND-AUTHORED baseline, so it is
        // asserted against the hand-authored rows alone. Recomputed here by
        // removing every `(book, key)` pair the corpus gap lane contributes,
        // which keeps the original UC/UE review intact instead of dissolving
        // it into a larger, unreviewed set.
        let gap_pairs: BTreeSet<(&str, &str)> =
            equipment_gap_tables::equipment_gap_rows().map(|r| (r.book, r.key)).collect();
        let mut hand_books_per_key: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
        for entry in &response.entries {
            let pair = (entry.book.as_str(), entry.key.as_str());
            if gap_pairs.contains(&pair) {
                continue;
            }
            hand_books_per_key.entry(entry.key.as_str()).or_default().insert(entry.book.as_str());
        }
        let hand_cross_book: BTreeSet<&str> = hand_books_per_key
            .iter()
            .filter(|(_, books)| books.len() > 1)
            .map(|(key, _)| *key)
            .collect();
        assert_eq!(
            hand_cross_book, expected_cross_book,
            "cross-book equipment key collisions among the HAND-AUTHORED tables changed -- \
             every UC/UE reprint pair is named above; a key outside that set is a new, \
             unreviewed collision"
        );

        // The corpus gap lane (`epic-4-proven-equip-mod`) raises the
        // cross-book total from 136 to 203, and that is the CORRECT answer
        // rather than a defect to dedupe away: an item Ultimate Equipment
        // reprints out of the Core Rulebook is a record in BOTH books, and
        // this lane's whole predicate is "a record this book's own table does
        // not hold". Each DTO carries its own `book` tag, so the catalog
        // shows the CRB copy as CRB's and the UE copy as UE's. What is
        // asserted here is that every collision the lane introduced actually
        // involves a gap row -- a new collision between two hand tables would
        // still fail, above.
        // `SD31-E6-F10-003`: +12 new cross-book collisions from the 8
        // newly-extended gap-lane books (203 -> 215), every one verified
        // below to involve a gap row.
        // 213 -> 212: `bestiary_2`'s bare `Maul of the Titans` PFS legality
        // overlay row (removed, `is_non_record_line`'s `PFSNotLegal`
        // extension) was one of the 12 new cross-book collisions; the
        // `bestiary_3` `Ranged Cannon` removal did not change this count
        // (it never collided with another book's key).
        // `SD31-E6-F10-004`: 212 -> 213, +1 new cross-book collision from
        // the 5 newly-extended gap-lane books (`inner_sea_gods`/
        // `mythic_adventures`/`inner_sea_combat`/`inner_sea_intrigue`/
        // `book_of_the_damned_volume_2`), verified below (the loop over
        // `cross_book.difference(&expected_cross_book)`) to involve a gap
        // row, same discipline as every prior growth of this count.
        // SD-32 T9 residual (`decisions.md §20`): 213 -> 225, +12 new
        // cross-book collisions from the `ISM` routing/citation fix and the
        // new `AG`/`UM` books, every one verified below (the loop
        // immediately following) to involve a gap row -- not hand-counted.
        // SD-32 desktop count re-sweep (`beginner_box` ingested,
        // `decisions.md §27b`): 225 -> 230, +5 new cross-book collisions
        // from `BB` (`Bandages of Rapid Recovery`, `Campfire Bead`,
        // `Dawnflower Sash`, `Flying Ointment`, `Glowing Glove`, each
        // shared with an already-cataloged book's hand table or gap row),
        // every one verified below (the loop immediately following) to
        // involve a gap row -- not hand-counted. Command: `cd apps/desktop/
        // src-tauri && cargo test --locked --bin codex-desktop
        // keys_do_not_collide -- --nocapture` with a temporary
        // `cross_book.difference(&expected_cross_book)` dump.
        // 230 -> 384 (+154): the cross-book keys the books added to the book table (E1.x) share with an
        // earlier book, every one checked by the loop below to involve a gap row. Re-derived from this
        // assertion's own `left` (`cargo test --locked --bins -- --include-ignored keys_do_not_collide`).
        // 384 -> 412 (+28): the first book lane batch's keys shared with an earlier book, each checked by
        // the loop below to involve a gap row (the assertion's own `left`).
        // 412 -> 435 (+23): the book lane batches 2 to 4, the same way (the assertion's own `left`).
        // 435 -> 520 (+85): the big join's books, each checked by the loop below to involve a gap row (the assertion's own `left`, fix round 4 of the big join).
        assert_eq!(cross_book.len(), 520);
        for key in cross_book.difference(&expected_cross_book) {
            assert!(
                gap_pairs.iter().any(|(_, gap_key)| gap_key == key),
                "new cross-book collision {key:?} involves no gap row -- unreviewed"
            );
        }

        // 316 keys appear twice within CRB alone (e.g. `Holy Symbol
        // (Silver)`). That is a pre-existing property of
        // `crb::equipment_tables`, not something this widening introduced,
        // and it is pinned here so it cannot grow unnoticed — and so that
        // the cross-book assertion above is not quietly passing because
        // duplicate detection broke.
        //
        // UE adds one more, of a genuinely different shape: `Masterwork
        // Tool` is both a real purchasable item (`ue_equip_general.lst`,
        // `General`, 50 gp) and a real equipment *modifier* (a bonus you
        // apply, the UE equipment-modifier source, `Equipmods`, `<an unmade choice> circumstance
        // Bonus`) -- two distinct corpus records that happen to share a
        // display name, the same "kept, not deduped" treatment CRB's own
        // 316 already get, not a defect this widening introduced.
        let intra_book_dupes = rows_per_book_key.values().filter(|count| **count > 1).count();
        assert_eq!(intra_book_dupes, 317);
        let intra_book_dupes_outside_crb: Vec<&(&str, &str)> = rows_per_book_key
            .iter()
            .filter(|((book, _), count)| **count > 1 && *book != "CRB")
            .map(|(key, _)| key)
            .collect();
        assert_eq!(intra_book_dupes_outside_crb, vec![&("UE", "Masterwork Tool")]);
    }

    #[test]
    #[ignore = "slow"]
    fn filter_equipment_catalog_with_no_filter_fields_returns_the_full_catalog() {
        let response = filter_equipment_catalog(&EquipmentCatalogFilter::default());
        assert_eq!(response.entries.len(), build_equipment_catalog().entries.len());
    }

    #[test]
    #[ignore = "slow"]
    fn filter_equipment_catalog_matches_name_contains_case_insensitively() {
        let response = filter_equipment_catalog(&EquipmentCatalogFilter {
            name_contains: Some("dagger".to_owned()),
            category: None,
            book: None,
        });

        assert!(
            !response.entries.is_empty(),
            "the real CRB corpus has known Dagger records"
        );
        assert!(response.entries.len() < build_equipment_catalog().entries.len());
        for entry in &response.entries {
            assert!(
                entry.name.to_lowercase().contains("dagger"),
                "entry {:?} does not contain 'dagger'",
                entry.name
            );
        }
    }

    #[test]
    #[ignore = "slow"]
    fn filter_equipment_catalog_matches_category_exactly_across_every_book() {
        let response = filter_equipment_catalog(&EquipmentCatalogFilter {
            name_contains: None,
            category: Some("ArmsArmor".to_owned()),
            book: None,
        });

        // 310 CRB + 75 APG + 20 ACG + 4 B1 + 29 ARG + 0 PU + 14 UI + 281 UE
        // + 2 UM + 52 UPSI + 149 UC + 1 UW. (`SD31-E6-F10-002`: 2 ArmsArmor
        // rows moved CRB -> B1, `decisions.md §9`; the 937 total is
        // unchanged.) `SD31-E6-F10-003`: +86 ArmsArmor rows across the 8
        // newly-extended gap-lane books (937 -> 1023), re-derived fresh from
        // the built catalog, not adjusted by a hand count.
        // 1017 -> 1015: both removed PFS legality overlay rows
        // (`bestiary_2`'s `Maul of the Titans`, `bestiary_3`'s `Ranged
        // Cannon`) were `ArmsArmor` category.
        // `SD31-E6-F10-004`: +35 ArmsArmor rows across the 5 newly-extended
        // gap-lane books (1015 -> 1050), re-derived fresh from the built
        // catalog, not adjusted by a hand count.
        // SD-32 T9 onboarding (card 11): +8 ArmsArmor rows, all from
        // inner_sea_temples (ism contributes 0 -- its 6 rows are all
        // `General`), re-derived directly against the generated
        // `equipment_gap_tables.rs` (1050 -> 1058).
        // SD-32 T9 residual (`decisions.md §20`): +19 ArmsArmor rows, all
        // from the new `AG` book (`ism`'s routing fix and recovered
        // `ism_equipmods.lst` rows are all `Equipmods` category, 0
        // ArmsArmor; `um` contributes 0 rows at all), re-derived directly
        // against the regenerated table (1058 -> 1077).
        // SD-32 `decisions.md §24` re-derivation (`t9-onboarding-unowned-
        // reds`): 1077 -> 1095 (+18), measured directly (not hand-summed
        // from a per-book delta) via a temporary per-book/per-category
        // dump against the current corpus, alongside the neutral-name-
        // inclusion widening documented on `catalog_spans_every_ingested_
        // book_with_their_real_counts` above (whose per-book row-count
        // deltas this total is consistent with: `ISG`/`MYTHIC`/`ISI`/
        // `BOTD2`'s current `ArmsArmor` counts are all 0, so their growth
        // is entirely `General`/`Equipmods`; `ISR`/`ISWG`/`B4`/`ISC` each
        // currently carry a nonzero `ArmsArmor` count, consistent with
        // being the source of this delta). Command: `cd apps/desktop/
        // src-tauri && cargo test --locked --bin codex-desktop
        // equipment_catalog -- --nocapture` with a temporary per-book
        // `ArmsArmor`-count dump.
        // SD-32 desktop count re-sweep: 1095 -> 1097 (+2, `BB`'s 2
        // `ArmsArmor` rows -- `beginner_box` ingestion, `decisions.md
        // §27b`).
        // 1097 -> 1180 (+83): the two Player Companion books' `ArmsArmor` gap rows
        // (adventurers_armory_2 42 + melee_tactics_toolbox 41, their `_GAP_ROWS.json` categories).
        // 1180 -> 1251 (+71): the added books' `ArmsArmor` gap rows (adventurers_armory 68,
        // advanced_class_origins 2, monster_hunters_handbook 1; per file: `python3 -c "import json,glob;print({f.split('/')[-1]:sum(r.get('category')=='ArmsArmor' for r in json.load(open(f))['rows']) for f in glob.glob('data/rules_tables/equipment_gap_tables/*.json')})"`).
        // 1251 -> 1294 (+43): the first book lane batch's `ArmsArmor` gap rows (artifacts_and_legends 27,
        // dark_markets 10, chronicle_of_the_righteous 3, classic_treasures_revisited 3; same command).
        // 1294 -> 1333 (+39): batches 2 to 4 (armor_masters_handbook 19, dirty_tactics_toolbox 7, agents_of_evil 5,
        // blood_of_shadows 4, faction_guide 2, seekers_of_secrets 1, divine_anthology 1; same command).
        // 1333 -> 1528 (+195): the big join's `ArmsArmor` gap rows (the assertion's own `left`, fix round 4 of the big join).
        assert_eq!(response.entries.len(), 1528);
        for entry in &response.entries {
            assert_eq!(entry.category, "ArmsArmor");
        }
    }

    #[test]
    #[ignore = "slow"]
    fn filter_equipment_catalog_narrows_to_one_book() {
        for (book, expected) in [
            // `SD31-E6-F10-002`: 3 rows moved CRB -> B1 (`decisions.md §9`).
            ("CRB", 3309),
            ("APG", 375),
            // 319 -> 317: the two `.FORGET` directive rows left ACG's gap table (`b2745f217f`).
            ("ACG", 317),
            ("B1", 7),
            ("ARG", 215),
            ("PU", 42),
            // UW is filterable only because the corpus gap lane put it in
            // the catalog at all.
            ("UW", 127),
        ] {
            let response = filter_equipment_catalog(&EquipmentCatalogFilter {
                name_contains: None,
                category: None,
                book: Some(book.to_owned()),
            });
            assert_eq!(response.entries.len(), expected, "book {book}");
            for entry in &response.entries {
                assert_eq!(entry.book, book);
            }
        }
    }

    #[test]
    #[ignore = "slow"]
    fn filter_equipment_catalog_with_an_unknown_book_matches_nothing() {
        // "UM" used to be this test's sentinel -- it stopped being unknown
        // the moment UM joined the catalog, so a genuinely unassigned code
        // is needed instead ("ZZ" is not, and never has been, declared by
        // `equipment_catalog_books`).
        let response = filter_equipment_catalog(&EquipmentCatalogFilter {
            name_contains: None,
            category: None,
            book: Some("ZZ".to_owned()),
        });
        assert!(response.entries.is_empty());
    }

    #[test]
    #[ignore = "slow"]
    fn filter_equipment_catalog_combines_name_category_and_book_filters() {
        let response = filter_equipment_catalog(&EquipmentCatalogFilter {
            name_contains: Some("shield".to_owned()),
            category: Some("MagicItems".to_owned()),
            book: None,
        });

        assert!(
            !response.entries.is_empty(),
            "the real CRB corpus has known Shield-named magic items (e.g. Ring of Force Shield)"
        );
        for entry in &response.entries {
            assert_eq!(entry.category, "MagicItems");
            assert!(entry.name.to_lowercase().contains("shield"));
        }

        let apg_only = filter_equipment_catalog(&EquipmentCatalogFilter {
            name_contains: Some("shield".to_owned()),
            category: Some("MagicItems".to_owned()),
            book: Some("APG".to_owned()),
        });
        assert!(apg_only.entries.len() <= response.entries.len());
        for entry in &apg_only.entries {
            assert_eq!(entry.book, "APG");
        }
    }

    /// The `book` field must actually serialize onto the wire under the
    /// camelCase name the TypeScript boundary reads — a Rust-side field
    /// that never crosses the IPC boundary would surface nothing, which is
    /// the exact defect class this change closes.
    #[test]
    #[ignore = "slow"]
    fn book_is_serialized_onto_the_wire() {
        let entry = build_equipment_catalog()
            .entries
            .into_iter()
            .find(|entry| entry.book == "ARG")
            .expect("ARG entries are in the catalog");
        let json = serde_json::to_value(&entry).expect("entry serializes");
        assert_eq!(json.get("book").and_then(|v| v.as_str()), Some("ARG"));
        assert!(json.get("costGp").is_some(), "existing camelCase fields are unchanged");
    }

    /// Rows carry the PCGen `TYPE:` tags the picker's category filter is built from
    /// (`data/equipment_types.json`). The equipment modifiers are their own category already, so
    /// the floor is measured over everything else; an untyped row is shown as uncategorized, not guessed.
    #[test]
    #[ignore = "slow"]
    fn catalog_rows_carry_pcgen_type_tags_and_most_item_rows_are_typed() {
        let catalog = build_equipment_catalog();
        assert!(catalog.types_error.is_none(), "type sidecar failed to load: {:?}", catalog.types_error);

        let staff = catalog
            .entries
            .iter()
            .find(|e| e.name == "Staff of Scorching")
            .expect("Staff of Scorching is in the catalog");
        assert_eq!(staff.types[..2], ["Magic".to_string(), "Staff".to_string()]);

        let items: Vec<_> = catalog.entries.iter().filter(|e| e.category != "Equipmods").collect();
        let typed = items.iter().filter(|e| !e.types.is_empty()).count();
        let percent = typed * 100 / items.len();
        eprintln!("equipment type coverage: {typed}/{} = {percent}%", items.len());
        // Measured 95% (5941/6225 item rows): re-derive with
        // `cargo test --bin codex-desktop catalog_rows_carry_pcgen -- --nocapture`. The untyped
        // remainder is rows whose identity is a PI-neutral generated name or has no `TYPE:` token.
        assert!(percent >= 90, "only {percent}% of item rows carry a type ({typed}/{})", items.len());
    }

    // ---- Market ----------------------------------------------------------------------------

    fn market(category: MarketCategory) -> Vec<MarketEntryDto> {
        let filter = MarketFilter { category, name_contains: None, book: None };
        let response = market_from_catalog(built_catalog(), &filter);
        assert!(response.types_error.is_none(), "type sidecar failed: {:?}", response.types_error);
        response.entries
    }

    fn holds_tag(types: &[String], tags: &[&str]) -> bool {
        types.iter().any(|tag| tags.contains(&tag.as_str()))
    }

    fn entry<'a>(entries: &'a [MarketEntryDto], key: &str) -> Option<&'a MarketEntryDto> {
        entries.iter().find(|row| row.entry.key == key)
    }

    const ALL_MARKET_CATEGORIES: [MarketCategory; 5] = [
        MarketCategory::Weapon,
        MarketCategory::Armor,
        MarketCategory::Shield,
        MarketCategory::Gear,
        MarketCategory::MagicItem,
    ];

    /// D3, the defect itself: the Add Armor list held ammunition, rods and weapons, because it
    /// loaded the whole `ArmsArmor` engine category. The control proves this count can fail: the
    /// same predicate over that old list is far from zero.
    #[test]
    fn market_category_filter_armor_holds_no_ammunition_weapon_or_rod_record() {
        const CROSS_TYPE: &[&str] = &["Ammunition", "Ammo", "Weapon", "Rod", "Shield", "Barding", "Stack"];

        let old_list: Vec<_> = built_catalog().entries.iter().filter(|e| e.category == "ArmsArmor").collect();
        let old_cross = old_list.iter().filter(|e| holds_tag(&e.types, CROSS_TYPE)).count();
        assert!(old_cross > 100, "control: the old ArmsArmor list must hold cross-type rows, got {old_cross}");

        let armor = market(MarketCategory::Armor);
        let cross: Vec<&str> = armor
            .iter()
            .filter(|row| holds_tag(&row.entry.types, CROSS_TYPE))
            .map(|row| row.entry.key.as_str())
            .collect();
        println!("armor list cross-type records: {} of {}; old list: {old_cross} of {}", cross.len(), armor.len(), old_list.len());
        assert!(cross.is_empty(), "cross-type rows in the Armor list: {cross:?}");
        assert!(armor.len() > 40, "a near-empty Armor list passes the count vacuously: {}", armor.len());
        assert!(armor.iter().all(|row| holds_tag(&row.entry.types, &["Armor"])), "every Armor row carries the tag");

        assert!(entry(&armor, "Chain Shirt (Base)").is_some());
        for absent in ["Longsword (Base)", "Arrow (Base)", "Arrows (20)", "Heavy Wooden Shield (Base)"] {
            assert!(entry(&armor, absent).is_none(), "{absent} must not be in the Armor list");
        }
    }

    #[test]
    fn market_category_filter_files_the_named_records() {
        let weapons = market(MarketCategory::Weapon);
        let shields = market(MarketCategory::Shield);
        let gear = market(MarketCategory::Gear);
        let magic = market(MarketCategory::MagicItem);

        for key in ["Longsword (Base)", "Arrow (Base)", "Arrows (20)", "Shuriken (Base)"] {
            assert!(entry(&weapons, key).is_some(), "{key} is bought with the weapons");
        }
        assert!(entry(&shields, "Heavy Wooden Shield (Base)").is_some());
        assert!(entry(&weapons, "Heavy Wooden Shield (Base)").is_none(), "a shield with a bash stays a shield");
        assert!(entry(&gear, "Backpack").is_some() || gear.iter().any(|r| r.entry.name == "Backpack"));
        assert!(gear.iter().any(|r| r.entry.key.contains("Barding")), "barding is the mount's gear");
        assert!(entry(&magic, "Staff of Scorching").is_some() || magic.iter().any(|r| r.entry.name == "Staff of Scorching"));
        assert!(entry(&weapons, "Staff of Scorching").is_none(), "a weapon-tagged staff is a magic item");
    }

    /// Market replaces the only other add path (E3.3), so a row left out of every list cannot be
    /// bought at all. Every catalog key lands in exactly one list unless a named rule hides it.
    #[test]
    fn market_category_filter_files_every_row_once_and_loses_only_the_named_hides() {
        let catalog = built_catalog();
        let items: Vec<&EquipmentCatalogEntryDto> =
            catalog.entries.iter().filter(|e| e.category != "Equipmods").collect();
        let all_keys: BTreeSet<&str> = items.iter().map(|e| e.key.as_str()).collect();

        let mut seen: BTreeMap<String, usize> = BTreeMap::new();
        for category in ALL_MARKET_CATEGORIES {
            let rows = market(category);
            println!("{category:?}: {} rows", rows.len());
            for row in rows {
                assert_ne!(row.entry.category, "Equipmods", "{} is a modifier, not an item", row.entry.key);
                *seen.entry(row.entry.key).or_default() += 1;
            }
        }
        let twice: Vec<_> = seen.iter().filter(|(_, count)| **count > 1).collect();
        assert!(twice.is_empty(), "keys in more than one list or twice in one: {twice:?}");

        let listed_keys: BTreeSet<&str> = seen.keys().map(String::as_str).collect();
        let lost: Vec<&str> = all_keys.difference(&listed_keys).copied().collect();
        // A key whose first catalog row is a modifier: the Market and the buy read that first row, so the
        // item under the same key is not sold. Pinned, so a new one fails here (STC-50 batch 2: two
        // alchemy_manual reagents share the core rulebook's material modifier keys; listed as open work in the J2 receipt).
        let shadowed: BTreeSet<&str> = lost
            .iter()
            .copied()
            .filter(|key| catalog.entries.iter().find(|e| e.key == *key).is_some_and(|first| first.category == "Equipmods"))
            .collect();
        assert_eq!(shadowed, BTreeSet::from(["Cold Iron", "Darkwood"]), "items shadowed by a same-key modifier");
        let unexplained: Vec<&&str> = lost
            .iter()
            .filter(|key| !shadowed.contains(**key))
            .filter(|key| {
                !items.iter().find(|e| e.key == **key).is_some_and(|first| hidden_from_market(first))
            })
            .collect();
        println!("distinct item keys {}; listed {}; hidden by a named rule {}", all_keys.len(), listed_keys.len(), lost.len());
        assert!(unexplained.is_empty(), "rows lost without a named rule: {unexplained:?}");

        // A hidden template names its twin, and the twin is on sale (a retirement row has none). An item of its own that only
        // shares the base's name stays on the shelf.
        for key in lost.iter().filter(|key| !key.starts_with("Codex-Named Unit") && !key.ends_with(".FORGET") && !shadowed.contains(**key)) {
            let twin = format!("{key} (Base)");
            assert!(listed_keys.contains(twin.as_str()), "{key}'s twin {twin} is not listed");
        }
        for key in ["Holy Avenger", "Flame Tongue", "Mithral Shirt"] {
            assert!(listed_keys.contains(key), "{key} was hidden as if it were a template");
        }
    }

    /// The price a Market row shows is the price `purchase_equipment` charges: both read the first
    /// row of a key, and 205 keys are held twice, some at two prices.
    #[test]
    fn market_category_filter_shows_the_price_a_purchase_charges() {
        let mut checked = 0;
        for category in ALL_MARKET_CATEGORIES {
            for row in market(category) {
                let charged = equipment_catalog_row_by_key(&row.entry.key).and_then(|r| r.cost_gp);
                assert_eq!(row.entry.cost_gp, charged, "{}", row.entry.key);
                checked += 1;
            }
        }
        assert!(checked > 5000, "only {checked} rows checked");
    }

    #[test]
    fn market_category_filter_narrows_by_name_and_book_and_shows_a_readable_name() {
        let narrowed = market_from_catalog(
            built_catalog(),
            &MarketFilter {
                category: MarketCategory::Weapon,
                name_contains: Some("LONGSW".to_string()),
                book: Some("CRB".to_string()),
            },
        );
        assert!(!narrowed.entries.is_empty());
        assert!(narrowed.entries.iter().all(|r| r.entry.book == "CRB" && r.entry.name.to_lowercase().contains("longsw")));

        // The catalog's `name` on a derived row is its base (`Arrows (20)` reads `Arrow (Base)`):
        // on a shop shelf that is a wrong item, so the key is shown.
        let weapons = market(MarketCategory::Weapon);
        assert_eq!(entry(&weapons, "Arrows (20)").unwrap().entry.name, "Arrows (20)");
        assert_eq!(entry(&weapons, "Longsword (Base)").unwrap().entry.name, "Longsword");
        assert!(weapons.iter().all(|r| !r.entry.name.ends_with(" (Base)")));
    }

    /// With no type data every row would land in the fallback list. That is a wrong answer, so the
    /// list is empty and says why.
    #[test]
    fn market_category_filter_refuses_to_guess_without_type_data() {
        let mut catalog = built_catalog().clone();
        catalog.types_error = Some("could not read data/equipment_types.json".to_string());
        let filter = MarketFilter { category: MarketCategory::Gear, name_contains: None, book: None };
        let response = market_from_catalog(&catalog, &filter);
        assert!(response.entries.is_empty());
        assert_eq!(response.types_error.as_deref(), Some("could not read data/equipment_types.json"));
    }

    /// `price = base + masterwork + N² × unit`. The rows are the printed CRB examples and the
    /// oracle's own cost chain: `cr_equipmods.lst`, `KEY:Special Ability ~ +N ~ Weapon`,
    /// `BONUS:ITEMCOST|TYPE.WEAPON|2000*HEADPLUSTOTAL*HEADPLUSTOTAL` and `|300|` masterwork;
    /// `~ Armor` and `~ Shield`, `1000*PLUSTOTAL*PLUSTOTAL` and `|150|` masterwork.
    #[test]
    #[ignore = "slow"]
    fn enhancement_price_table_prices_all_five_bonuses_for_each_kind() {
        let weapons = market(MarketCategory::Weapon);
        let armor = market(MarketCategory::Armor);
        let shields = market(MarketCategory::Shield);
        let table: [(&[MarketEntryDto], &str, [f64; 5], &str); 4] = [
            (&weapons, "Longsword (Base)", [2_315.0, 8_315.0, 18_315.0, 32_315.0, 50_315.0], "Weapon"),
            (&weapons, "Quarterstaff (Base)", [2_300.0, 8_300.0, 18_300.0, 32_300.0, 50_300.0], "Weapon"),
            (&armor, "Chain Shirt (Base)", [1_250.0, 4_250.0, 9_250.0, 16_250.0, 25_250.0], "Armor"),
            (&shields, "Heavy Wooden Shield (Base)", [1_157.0, 4_157.0, 9_157.0, 16_157.0, 25_157.0], "Shield"),
        ];
        for (list, key, prices, family) in table {
            let row = entry(list, key).unwrap_or_else(|| panic!("{key} is on sale"));
            let got: Vec<(u8, f64, &str)> =
                row.variants.iter().map(|v| (v.bonus, v.price_gp, v.modifier_key.as_str())).collect();
            let want: Vec<(u8, f64, String)> = (1..=5u8)
                .zip(prices)
                .map(|(bonus, price)| (bonus, price, format!("Special Ability ~ +{bonus} ~ {family}")))
                .collect();
            assert_eq!(got.len(), 5, "{key}: {got:?}");
            for (have, wanted) in got.iter().zip(&want) {
                assert_eq!((have.0, have.1, have.2), (wanted.0, wanted.1, wanted.2.as_str()), "{key}");
            }
        }
        assert_eq!(entry(&weapons, "Longsword (Base)").unwrap().variants[0].name, "+1 Longsword");
    }

    /// One code path attaches the bonus: `attach_equipment_modifier_at_root` gates a modifier on
    /// this lookup alone, and charges its `cost_gp` when it has one. So the row must exist, and
    /// must have no price of its own or the bonus is charged twice.
    #[test]
    #[ignore = "slow"]
    fn enhancement_price_table_maps_each_offer_to_a_real_uncharged_eqmod() {
        let mut offers = 0;
        for category in [MarketCategory::Weapon, MarketCategory::Armor, MarketCategory::Shield] {
            for row in market(category) {
                for variant in &row.variants {
                    let modifier = equipment_catalog_row_by_key(&variant.modifier_key)
                        .unwrap_or_else(|| panic!("{} is not in the catalog", variant.modifier_key));
                    assert_eq!(modifier.cost_gp, None, "{} would charge twice", variant.modifier_key);
                    offers += 1;
                }
            }
        }
        println!("{offers} offers map to a catalog eqmod");
        assert!(offers > 1000, "only {offers} offers");
    }

    #[test]
    #[ignore = "slow"]
    fn enhancement_price_table_offers_nothing_on_what_cannot_take_a_bonus() {
        let weapons = market(MarketCategory::Weapon);
        let armor = market(MarketCategory::Armor);
        let gear = market(MarketCategory::Gear);
        let shields = market(MarketCategory::Shield);
        let none_on = [
            (&weapons, "Arrow (Base)", "ammunition"),
            (&weapons, "Arrows (20)", "a stack of ammunition"),
            (&weapons, "Shuriken (Base)", "ammunition"),
            (&weapons, "Touch Attack (Ray)", "not an item"),
            (&weapons, "Brawler's Flurry", "not an item"),
            (&weapons, "Mind Blade (Light Piercing)", "not an item"),
            (&weapons, "Demon Armor Claw Attack", "a negative price"),
            (&weapons, "Gauntlet (Part of Armor Suit)", "comes with the armor"),
            (&weapons, "Holy Avenger", "a named magic item, priced"),
            (&weapons, "Flame Tongue", "a named magic item"),
            (&weapons, "Oathbow", "a named magic item"),
            (&weapons, "Javelin of Lightning", "a named magic item priced under a +1"),
            (&weapons, "Trident of Warning", "a named magic item"),
            (&weapons, "Mace of Terror", "a named magic item"),
            (&armor, "Mind Armor (Light)", "not an item"),
            (&shields, "Mind Shield", "not an item"),
            (&gear, "Backpack", "not arms or armor"),
        ];
        for (list, key, why) in none_on {
            if let Some(row) = entry(list, key) {
                assert!(row.variants.is_empty(), "{key} ({why}) has offers: {:?}", row.variants);
            }
        }
        for key in ["Arrow (Base)", "Touch Attack (Ray)", "Holy Avenger", "Flame Tongue", "Javelin of Lightning"] {
            assert!(entry(&weapons, key).is_some(), "{key} must be listed for this check to mean anything");
        }
        // Masterwork and special-material copies of a base weapon are not magic: they keep their `+N`.
        for (list, key) in [
            (&weapons, "Longsword (Cold Iron/Masterwork)"),
            (&weapons, "Battleaxe (Adamantine)"),
            (&weapons, "Dagger (Silver/Masterwork)"),
            (&shields, "Mithral Heavy Shield"),
        ] {
            let row = entry(list, key).unwrap_or_else(|| panic!("{key} is on sale"));
            assert_eq!(row.variants.len(), 5, "{key} keeps its +1…+5");
        }
        for list in [&gear, &market(MarketCategory::MagicItem)] {
            assert!(list.iter().all(|r| r.variants.is_empty()), "gear and magic items take no +N");
        }
    }

    /// The census the receipt quotes: every priced arms-and-armor Market row with `+N` offers, one
    /// line each (`--nocapture`), so a change to who takes a bonus is a diff of this output.
    #[test]
    #[ignore = "slow"]
    fn enhancement_price_table_census_of_rows_with_offers() {
        let mut lines = Vec::new();
        for category in [MarketCategory::Weapon, MarketCategory::Armor, MarketCategory::Shield] {
            for row in market(category).iter().filter(|row| !row.variants.is_empty()) {
                let base = built_catalog().entries.iter().find(|e| e.key == row.entry.key).map(|e| e.name.as_str());
                let desc: String = row.entry.description.as_deref().unwrap_or("").chars().take(70).collect();
                lines.push(format!("OFFERS\t{:?}\t{}\t{:?}\t{:?}\t{desc}", category, row.entry.key, row.entry.cost_gp, base));
            }
        }
        println!("{}", lines.join("\n"));
        assert!(!lines.is_empty());
    }

    #[test]
    #[ignore = "slow"]
    fn enhancement_price_table_reaches_the_wire_in_camel_case() {
        let weapons = market(MarketCategory::Weapon);
        let wire = serde_json::to_value(entry(&weapons, "Longsword (Base)").unwrap()).unwrap();
        assert_eq!(wire["key"], "Longsword (Base)");
        assert_eq!(wire["costGp"], 15.0);
        assert_eq!(wire["variants"][0]["bonus"], 1);
        assert_eq!(wire["variants"][0]["priceGp"], 2315.0);
        assert_eq!(wire["variants"][0]["modifierKey"], "Special Ability ~ +1 ~ Weapon");
        let filter: MarketFilter = serde_json::from_value(serde_json::json!({ "category": "magicItem" })).unwrap();
        assert_eq!(filter.category, MarketCategory::MagicItem);
    }

    /// E4.2: the Equipment Catalog screen reads the same catalog as the Market, so an approved name
    /// shows there too, not only on a Market row.
    #[test]
    fn the_catalog_shows_an_approved_name_not_the_unfilled_template() {
        let catalog = build_equipment_catalog();
        let hill = catalog.entries.iter().find(|e| e.key == "Giant Hide (Hill)").expect("the Hill giant-hide record is in the catalog");
        assert_eq!(hill.name, "Hill Giant-hide");
        assert!(catalog.entries.iter().all(|e| !codex::rules_core::display_name::holds_placeholder(&e.name) || e.name.ends_with(" (Base)")));
    }
}
