//! `print_pf_blocks` (E8.2, `decisions.md §4`, operator rulings R4, R17, R21): the Pathfinder sheet
//! prints all 15 blocks through the real print path, and the three option boxes (Spellbook, Show
//! the math, Bio and campaign notes) each add what they name.
//!
//! Run (from `apps/desktop/src-tauri`):
//!
//! ```text
//! cargo test --locked -j 8 print_pf_blocks -- --test-threads=8
//! ```

use crate::character_custom::{load_character_custom_at_root, save_character_custom_at_root};
use crate::character_hub::{
    add_feat_selection_enforcing_prerequisites_at_root, load_character_bio_at_root, save_character_bio_at_root, CharacterBioDto, list_held_equipment_at_root, load_saved_character_at_root,
    seed_default_characters_at, set_equipment_active_state_at_root, ActiveStateDto,
};
use crate::print::{render_sheet_pdf_at_root, sheet_document_at_root, CampaignNote, Paper, PrintRequest, PrintSections, Section};
use codex::rules_core::character_input::ActiveState;
use std::path::{Path, PathBuf};

const ALDRIC_ID: &str = "00000000-0000-0000-0000-000000000001";
const ELOWEN_ID: &str = "00000000-0000-0000-0000-000000000002";
const TOMAS_ID: &str = "00000000-0000-0000-0000-000000000003";
const AT: &str = "2026-11-05T00:00:00Z";

/// The 24 blocks every Pathfinder sheet prints, in the layout file's order: the Combat block split
/// along the screen's boxes (SD-40 `decisions.md §8`), page 1 laid out on the round-2 grid (E2.18,
/// `decisions.md §24.3.1`: the AC boxes with no heading, then Speed; the left column, then the
/// Abilities over the Skills), the Hit Points and Initiative one square block, the Resistances block under the Saving Throws, the
/// Conditional Bonuses box under it (E2.20; swapped by SD-41 `decisions.md §34` (2)); then the sections, each under its title (E2.23,
/// `decisions.md §24.3.7`): Abilities and Feats, Inventory (Armor and Shields, Gear, Money, E3.2): the
/// first-time sections, 1 + 2 + 3 (E4.1, `decisions.md §23.4`; Bio is its own box since E4.1).
const BASE_HEADINGS: [&str; 24] = [
    "",
    "Character Name",
    "",
    "Speed",
    "Hit Points",
    "Weapons",
    "Attack",
    "Saving Throws",
    "Resistances",
    "Conditional Bonuses",
    "Abilities",
    "Skills",
    "Abilities and Feats",
    "Feats",
    "Chosen Abilities",
    "Class Features",
    "Actions",
    "Spells",
    "Custom",
    "Pets",
    "Inventory",
    "Armor and Shields",
    "Gear",
    "Money",
];
const SPELLBOOK: &str = "Spellbook";
const MATH: &str = "Show the Math";
const NO_DERIVATION: &str = "(no derivation recorded)";

/// A fresh app-data directory holding the starter seeds; returns the named seed's character root.
fn seeded(tag: &str, character_id: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("codex-print-pf-blocks-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp app-data dir is creatable");
    seed_default_characters_at(&dir, "0.0.0-test").expect("starter seeding succeeds");
    let root = dir.join("characters").join(character_id);
    assert!(root.is_dir(), "the seed's saved root exists at {}", root.display());
    root
}

/// An old option set as the golden cases name it, as sections (`decisions.md §23.4`, §24.3.7):
/// Primary, Abilities and Feats and Inventory, plus the Spellbook, Math and Bio each names; all
/// three is sections 1-7.
fn request(spellbook: bool, math: bool, bio: bool) -> PrintRequest {
    let progression = spellbook && math && bio;
    let sections = PrintSections { spellbook, bio, progression, math, ..PrintSections::FIRST_TIME };
    PrintRequest { paper: Paper::A4, sections: Some(sections), campaigns: Vec::new() }
}

/// The one section `section` ticked alone.
fn only(section: Section) -> PrintSections {
    let none = PrintSections::default();
    match section {
        Section::Main => PrintSections { main: true, ..none },
        Section::Feats => PrintSections { feats: true, ..none },
        Section::Inventory => PrintSections { inventory: true, ..none },
        Section::Spellbook => PrintSections { spellbook: true, ..none },
        Section::Bio => PrintSections { bio: true, ..none },
        Section::Progression => PrintSections { progression: true, ..none },
        Section::Math => PrintSections { math: true, ..none },
        Section::Notes => PrintSections { notes: true, ..none },
    }
}

fn pdf_text(bytes: &[u8]) -> String {
    let raw = pdf_extract::extract_text_from_mem(bytes).expect("the PDF's text extracts");
    raw.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn page_count(bytes: &[u8]) -> usize {
    lopdf::Document::load_mem(bytes).expect("the PDF parses").get_pages().len()
}

/// Renders and insists Typst raised no diagnostic: a sheet that overflows or misnames a field says so.
fn render(root: &Path, request: &PrintRequest) -> Vec<u8> {
    let rendered = render_sheet_pdf_at_root(root, request).expect("the sheet renders");
    assert!(rendered.warnings.is_empty(), "Typst reports no diagnostics: {:?}", rendered.warnings);
    rendered.pdf
}

/// Each heading is found after the one before it in the extracted text.
fn assert_in_order(text: &str, headings: &[&str]) {
    let mut from = 0;
    for heading in headings {
        let at = text[from..].find(heading).unwrap_or_else(|| panic!("`{heading}` printed after byte {from}: {text}"));
        from += at + heading.len();
    }
}

#[test]
#[ignore = "slow"]
fn print_pf_blocks_every_block_heading_prints_in_layout_order() {
    for (tag, id) in [("order-aldric", ALDRIC_ID), ("order-elowen", ELOWEN_ID)] {
        let root = seeded(tag, id);
        let all = request(true, true, true);
        let document = sheet_document_at_root(&root, &all).expect("the document builds");
        let headings: Vec<&str> = document.blocks.iter().map(|block| block.heading.as_str()).collect();
        // Every option: the Spellbook section before Bio, the Bio notes inside its details (E3.4), the Math section last.
        let mut expected: Vec<&str> = BASE_HEADINGS.to_vec();
        expected.extend(["Spellbook", SPELLBOOK, "Bio", "Languages", "Details", "Rest and Recovery", "Progression", "", "Math", "Initiative Breakdown", "Saving Throw Breakdown", "Skill Breakdown", "Weapon Breakdown", MATH]);
        assert_eq!(headings, expected, "{tag}: the 40 blocks and titles, in the layout file's order (E3.5: the Math section's four breakdowns; E3.7: the Progression section, its block untitled under its title)");
        let full = render(&root, &all);
        // The PDF's text reads the portrait's two-row cell after the name row (E2.18, `print_order`).
        let printed: Vec<&str> = crate::print::print_golden::print_order(&document).iter().map(|block| block.heading.as_str()).collect();
        assert_in_order(&pdf_text(&full), &printed);
        // For a reader's own look (`pdftotext`, a viewer): the full sheet, when asked for.
        if let Ok(out) = std::env::var("PRINT_PF_BLOCKS_OUT") {
            std::fs::create_dir_all(&out).expect("the output dir is creatable");
            std::fs::write(Path::new(&out).join(format!("{tag}-full.pdf")), &full).expect("the PDF writes");
        }

        let none = sheet_document_at_root(&root, &request(false, false, false)).expect("the document builds");
        let headings: Vec<&str> = none.blocks.iter().map(|block| block.heading.as_str()).collect();
        assert_eq!(headings, BASE_HEADINGS.to_vec(), "{tag}: basic prints no option block");
        let text = pdf_text(&render(&root, &request(false, false, false)));
        let printed: Vec<&str> = crate::print::print_golden::print_order(&none).iter().map(|block| block.heading.as_str()).collect();
        assert_in_order(&text, &printed);
        for option in [SPELLBOOK, MATH, NO_DERIVATION] {
            assert!(!text.contains(option), "{tag}: basic prints no `{option}`: {text}");
        }
    }
}

#[test]
#[ignore = "slow"]
fn print_pf_blocks_each_option_adds_pages() {
    for (tag, id) in [("pages-aldric", ALDRIC_ID), ("pages-elowen", ELOWEN_ID)] {
        let root = seeded(tag, id);
        let basic = page_count(&render(&root, &request(false, false, false)));
        let spellbook = page_count(&render(&root, &request(true, false, false)));
        let math = page_count(&render(&root, &request(false, true, false)));
        let bio_pdf = render(&root, &request(false, false, true));
        let bio = page_count(&bio_pdf);
        let full = page_count(&render(&root, &request(true, true, true)));
        eprintln!("{tag}: pages basic {basic}, spellbook {spellbook}, math {math}, bio {bio}, full {full}");
        assert!(spellbook > basic, "{tag}: Spellbook on adds a page ({basic} -> {spellbook})");
        assert!(math > basic, "{tag}: Show the math on adds a page ({basic} -> {math})");
        // The Bio section prints on every sheet (E2.23); its notes join its details, on its pages, when
        // asked (E3.4: the seeds hold no Biography and the request no campaign, so nothing joins here;
        // `print_pf_blocks_bio_prints_every_detail_then_notes_then_ruled_lines` prints both).
        assert!(bio >= basic && pdf_text(&bio_pdf).contains("Bio Languages"), "{tag}: Bio on prints the Bio section ({basic} -> {bio})");
        assert!(full > spellbook && full > math && full > bio, "{tag}: full is longer than any one option ({full})");
    }
}

#[test]
#[ignore = "slow"]
fn print_pf_blocks_the_blocks_print_the_values_the_response_holds() {
    let root = seeded("values-elowen", ELOWEN_ID);
    let loaded = load_saved_character_at_root(&root).expect("Elowen loads");
    let explained = |id: &str| loaded.explanations.iter().find(|row| row.id == id).unwrap_or_else(|| panic!("{id}")).value;
    let signed = |n: i16| if n >= 0 { format!("+{n}") } else { n.to_string() };
    let text = pdf_text(&render(&root, &request(false, false, false)));
    let expected = [
        // Skills (E2.11): the name and the load response's total, nothing else.
        format!("Spellcraft {} Stealth", signed(explained("skill.total.spellcraft"))),
        format!("Climb {} Craft", signed(explained("skill.total.climb"))),
        // Weapons (E2.10): the attack total, the engine's damage total (the dice literal), the critical.
        format!(
            "Longsword {} 1d8{} 19-20/x2",
            signed(explained("combat.weapon_attack_bonus.longsword")),
            signed(explained("combat.weapon_damage_total.longsword"))
        ),
        // Armor: the worn armor's own numbers.
        "Chain Shirt +4".to_owned(),
        // Inventory: the encumbrance the engine computed.
        "Load Medium".to_owned(),
        // Feats: the engine's budget rows, one line `<pool> <spent> of <granted>` (E3.1).
        format!("Feat slots: level {} of {}", explained("feats.budget.level.spent"), explained("feats.budget.level.granted")),
        // Spells (E3.3): level 3's line, its save DC then its spells per day.
        format!(
            "Level 3 {} {}",
            explained("class_chassis.wizard.spell_save_dc.spell_level_3"),
            explained("class_spell.wizard.total_spells_per_day.spell_level_3")
        ),
        "Fireball".to_owned(),
        // Actions: the race's own traits.
        "Skilled".to_owned(),
    ];
    for line in expected {
        assert!(text.contains(&line), "the PDF prints `{line}`: {text}");
    }
}

/// A Skills line in the PDF's text (SD-40 E2.2; E2.11): the name, then the total.
fn assert_skill_line(tag: &str, skills: &str, name: &str, total: &str) {
    let at = skills
        .match_indices(name)
        .map(|(at, _)| at)
        .find(|at| *at == 0 || skills[..*at].ends_with(' '))
        .unwrap_or_else(|| panic!("{tag}: the Skills block prints `{name}`: {skills}"));
    // E2.11: the name, then its total, and nothing else on the line (no mark, ability or ranks).
    let after = skills[at + name.len()..].split_whitespace().next();
    assert_eq!(after, Some(total), "{tag}: `{name}` prints its total {total} right after its name: {}", &skills[at..]);
}

/// E8.7: every skill a seed holds ranks in prints its ranks and the load response's own total
/// (`skill.total.<skill>`), the value the Skills panel reads. A few totals are also held to the book
/// (CRB Chapter 4: ranks + the key ability's modifier + 3 for a class skill with a rank).
#[test]
#[ignore = "slow"]
fn print_pf_blocks_every_ranked_skill_prints_the_load_responses_total() {
    let signed = |n: i16| if n >= 0 { format!("+{n}") } else { n.to_string() };
    let book = [
        // Aldric, Human Fighter 3: Str +4, Dex +1, Int +2, Wis +1; Ride, Survival and Knowledge
        // (Dungeoneering) are Fighter class skills. Ride is a Dexterity skill: his worn Chain Shirt's
        // -2 armor check penalty, less Armor Training's 1 (SD-42 E4.17 (a)).
        (ALDRIC_ID, "ride", 3 + 1 + 3 - 1),
        (ALDRIC_ID, "survival", 3 + 1 + 3),
        (ALDRIC_ID, "knowledge_dungeoneering", 3 + 2 + 3),
        // Elowen, Human Wizard 5: Int +4, Dex +2; Spellcraft, Fly and Knowledge (Arcana) are Wizard
        // class skills. Fly is a Dexterity skill: her worn Chain Shirt's -2 and her Medium load's -3
        // do not stack; the worse applies (CRB Table 7-4), so -3.
        (ELOWEN_ID, "spellcraft", 5 + 4 + 3),
        (ELOWEN_ID, "fly", 5 + 2 + 3 - 3),
        (ELOWEN_ID, "knowledge_arcana", 5 + 4 + 3),
    ];
    for (tag, id) in [("skills-aldric", ALDRIC_ID), ("skills-elowen", ELOWEN_ID)] {
        let root = seeded(tag, id);
        let loaded = load_saved_character_at_root(&root).expect("the seed loads");
        let text = pdf_text(&render(&root, &request(false, false, true)));
        // E2.18: the Skills close page 1's right column; the Bio details print after them (E3.4), Bio ticked (E4.1).
        let skills = &text[text.find("Skills").expect("Skills")..text.find("Bio Languages").expect("Bio Languages")];
        let ranked: Vec<_> = loaded.skill_allocations.iter().filter(|allocation| allocation.ranks > 0).collect();
        assert!(ranked.len() >= 7, "{tag}: the seed holds ranks in at least 7 skills: {ranked:?}");
        for allocation in ranked {
            let slug = allocation.skill_id.strip_prefix("skill:").expect("a skill id");
            let total = loaded
                .explanations
                .iter()
                .find(|row| row.id == format!("skill.total.{slug}"))
                .unwrap_or_else(|| panic!("{tag}: the load response has the skill.total.{slug} row"))
                .value;
            assert_skill_line(tag, skills, &super::skills::skill_name(slug), &signed(total));
        }
        for (_, slug, value) in book.iter().filter(|(seed, _, _)| *seed == id) {
            let row = loaded.explanations.iter().find(|row| row.id == format!("skill.total.{slug}")).expect("the row");
            assert_eq!(row.value, *value, "{tag}: {slug} is the book's total: {}", row.detail);
        }
    }
}

/// The Skills panel lists every skill with its total, ranked or not (`skill.total.<skill>`, one row
/// per panel row since E8.7), so the basic sheet does too: an unranked Perception is still a number
/// the player reads off the sheet.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_every_skills_panel_total_prints_ranked_or_not() {
    let signed = |n: i16| if n >= 0 { format!("+{n}") } else { n.to_string() };
    for (tag, id) in [("all-skills-aldric", ALDRIC_ID), ("all-skills-elowen", ELOWEN_ID), ("all-skills-tomas", TOMAS_ID)] {
        let root = seeded(tag, id);
        let loaded = load_saved_character_at_root(&root).expect("the seed loads");
        let text = pdf_text(&render(&root, &request(false, false, true)));
        let skills = &text[text.find("Skills").expect("Skills")..text.find("Bio Languages").expect("Bio Languages")];
        let totals: Vec<_> = loaded.explanations.iter().filter(|row| row.id.starts_with("skill.total.")).collect();
        assert_eq!(totals.len(), 35, "{tag}: one total per Skills panel row");
        for row in totals {
            let slug = row.id.strip_prefix("skill.total.").expect("a skill total");
            assert_skill_line(tag, skills, &super::skills::skill_name(slug), &signed(row.value));
        }
    }
}

/// The Gear tab's money tiles (PP, GP, SP, CP, `load_character_money`; the Money block's, E3.2) and the
/// Details panel's Size and Vision (the race roster's, `deriveRaceTraits`) print on the basic sheet as
/// the screen shows them.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_money_size_and_vision_print_as_the_sheet_shows_them() {
    let root = seeded("money-size", ALDRIC_ID);
    crate::character_hub::adjust_character_money_at_root(&root, 1_234_567).expect("money adjusts");
    let money = crate::character_hub::load_character_money_at_root(&root).expect("money loads");
    assert!(money.platinum > 0 && money.gold > 0 && money.silver > 0 && money.copper > 0, "{money:?}");
    let loaded = load_saved_character_at_root(&root).expect("the seed loads");
    let roster = crate::character_hub::list_race_creation_roster();
    let race = roster.races.iter().find(|race| race.race_id == loaded.summary.race_id).expect("the seed's race is on the roster");
    let text = pdf_text(&render(&root, &request(false, false, true)));
    // The details are the Bio section's, the sheet's last with Bio ticked (E2.23, E3.4, E4.1).
    let identity = &text[text.find("Bio Languages").expect("the Bio section opens with the details")..];
    assert!(identity.contains(&format!("Size {}", race.size)), "Size {}: {identity}", race.size);
    assert!(identity.contains(&format!("Vision {}", race.vision)), "Vision {}: {identity}", race.vision);
    // Each coin's label is over its value in its box; the text extraction runs the two together.
    let coins: String = text_between(&text, "Money PP", "Bio Languages").split_whitespace().collect();
    for (label, value) in [("PP", money.platinum), ("GP", money.gold), ("SP", money.silver), ("CP", money.copper)] {
        assert!(coins.contains(&format!("{label}{value}")), "{label} {value}: {coins}");
    }
}

#[test]
#[ignore = "slow"]
fn print_pf_blocks_show_the_math_prints_every_derivation_and_names_the_rest() {
    for (tag, id) in [("math-aldric", ALDRIC_ID), ("math-elowen", ELOWEN_ID)] {
        let root = seeded(tag, id);
        let loaded = load_saved_character_at_root(&root).expect("the seed loads");
        let document = sheet_document_at_root(&root, &request(false, true, false)).expect("the document builds");
        let math = document.blocks.iter().find(|block| block.heading == MATH).expect("the math block");
        let printed = document.blocks.iter().filter(|block| block.heading != MATH).flat_map(|block| &block.rows);
        let derived: Vec<_> = printed.filter(|row| row.derivation.is_some()).collect();
        // Plus one per pooled Abilities sub-tab: its pick count prints on the math sheet only (E2.7).
        let pooled: std::collections::BTreeSet<&str> =
            loaded.explanations.iter().filter_map(|row| row.id.strip_prefix("abilities.budget.")?.split('.').next()).collect();
        assert_eq!(math.rows.len(), derived.len() + pooled.len(), "{tag}: one math entry per printed value that has one, and per pooled sub-tab");
        let missing = derived.iter().filter(|row| row.derivation.as_ref().is_some_and(Vec::is_empty)).count();
        eprintln!("{tag}: {} printed values, {missing} `{NO_DERIVATION}`", derived.len());
        let text = pdf_text(&render(&root, &request(false, true, false)));
        let occurrences = text.matches(NO_DERIVATION).count();
        assert_eq!(occurrences, missing, "{tag}: the PDF prints the marker once per value with no row");
        // Every explanations row the printed values name prints its detail, verbatim.
        for id in ["defense.baseline_armor_class", "initiative.total", "defense.total_save.will", "ability_modifier.strength"] {
            let row = loaded.explanations.iter().find(|row| row.id == id).unwrap_or_else(|| panic!("{tag}: {id}"));
            let detail: String = row.detail.split_whitespace().take(12).collect::<Vec<_>>().join(" ");
            assert!(text.contains(id), "{tag}: the math names `{id}`: {text}");
            assert!(text.contains(&detail), "{tag}: the math prints `{id}`'s detail `{detail}`");
        }
    }
}

#[test]
#[ignore = "slow"]
fn print_pf_blocks_spellbook_prints_each_known_spells_full_text() {
    let root = seeded("spellbook-elowen", ELOWEN_ID);
    let loaded = load_saved_character_at_root(&root).expect("Elowen loads");
    let text = pdf_text(&render(&root, &request(true, false, false)));
    let spellbook = &text[text.find(SPELLBOOK).expect("the Spellbook prints")..];
    for name in ["Fireball", "Light"] {
        let line = loaded.sheet_lines.iter().find(|line| line.kind == "spell" && line.label == name).expect("the spell's line");
        // Compared with every space removed: the text's own line breaks print as separate lines,
        // which the extraction joins with no space ("level.Casting time").
        let bare = |text: &str| text.split_whitespace().collect::<String>();
        // E3.3: the stat-block lines (`Casting time: ...`) print as the card's fields; the rest of the
        // rule's words print whole as its text.
        let is_stat = |l: &str| l.split_once(": ").is_some_and(|(label, _)| ["School", "Subschool", "Descriptor", "Casting time", "Components", "Range", "Target or area", "Duration", "Saving throw", "Spell resistance"].contains(&label));
        let words = bare(&line.prose.lines().filter(|l| !is_stat(l)).collect::<Vec<_>>().join(" "));
        assert!(words.len() > 200, "{name}: the rules hold its full text ({} chars)", words.len());
        assert!(bare(spellbook).contains(&words), "the Spellbook prints {name}'s whole text: {spellbook}");
        for stat in line.prose.lines().filter(|l| is_stat(l) && !l.starts_with("School") && !l.starts_with("Descriptor")) {
            assert!(bare(spellbook).contains(&bare(stat)), "the Spellbook prints {name}'s `{stat}`: {spellbook}");
        }
    }
    // A character with no spell says so rather than printing an empty page.
    let aldric = seeded("spellbook-aldric", ALDRIC_ID);
    let text = pdf_text(&render(&aldric, &request(true, false, false)));
    assert!(text.contains("No spell is known."), "{text}");
}

#[test]
#[ignore = "slow"]
fn print_pf_blocks_bio_prints_the_bio_and_the_campaigns_description() {
    let root = seeded("bio-aldric", ALDRIC_ID);
    std::fs::write(
        root.join("bio.json"),
        r#"{"playerName":"Todd","alignment":"Lawful Good","deity":"Iomedae","eyes":"Grey"}"#,
    )
    .expect("the bio writes");
    let mut with_campaign = request(false, false, true);
    with_campaign.campaigns =
        vec![CampaignNote { name: "Rise of the Runelords".to_owned(), description: "Sandpoint, autumn 4707.".to_owned() }];
    let text = pdf_text(&render(&root, &with_campaign));
    for line in ["Player Todd", "Alignment Lawful Good", "Deity Iomedae", "Eyes Grey", "Rise of the Runelords", "Sandpoint, autumn 4707."] {
        assert!(text.contains(line), "the bio page prints `{line}`: {text}");
    }
    // No campaign prints no campaign notes (E3.4: none → nothing).
    let text = pdf_text(&render(&root, &request(false, false, true)));
    assert!(!text.contains("Rise of the Runelords") && !text.contains("No campaign lists this character."), "{text}");
}

#[test]
fn print_pf_blocks_page_one_names_the_campaign_without_the_bio_section() {
    // The dialog sends the campaigns on every print (E4.MC): page 1's Campaign cell prints their
    // names; their descriptions print only in the Bio section, which the first-time set leaves out.
    let root = seeded("campaign-page-one-aldric", ALDRIC_ID);
    let mut first_time = request(false, false, false);
    first_time.campaigns = vec![CampaignNote { name: "Rise of the Runelords".to_owned(), description: "Sandpoint, autumn 4707.".to_owned() }];
    let text = pdf_text(&render(&root, &first_time));
    let page_one = text.split("Abilities and Feats").next().unwrap_or_default();
    assert!(page_one.contains("Rise of the Runelords"), "page 1 names the campaign: {page_one}");
    assert!(!text.contains("Sandpoint, autumn 4707."), "no Bio section, no description: {text}");
}

#[test]
#[ignore = "slow"]
fn print_pf_blocks_an_override_tag_prints_on_what_it_let_in() {
    let root = seeded("override-aldric", ALDRIC_ID);
    let mut custom = load_character_custom_at_root(&root).expect("custom loads");
    custom.overrides.feats_without_prerequisites = true;
    custom.grants.push(crate::character_custom::CustomGrantDto { id: "room".to_owned(), label: "Room".to_owned(), target: "feat_budget".to_owned(), value: 1, reason: String::new() });
    save_character_custom_at_root(&root, &custom, AT).expect("the flags save");
    add_feat_selection_enforcing_prerequisites_at_root(&root, "Improved Two-Weapon Fighting", None, AT)
        .expect("the override admits the feat");
    let loaded = load_saved_character_at_root(&root).expect("Aldric loads");
    assert!(!loaded.admitted_under_override.is_empty(), "the feat came in under an override");
    let text = pdf_text(&render(&root, &request(false, false, false)));
    assert!(text.contains("Override: Feats without prerequisites"), "the tag prints on the feat: {text}");
}

/// The Gear block's text: in the Inventory section (its title, then the Armor and Shields block), up
/// to the Money block after it (E3.2).
fn gear_text(text: &str) -> &str {
    let section = &text[text.find("Inventory Armor and Shields").expect("the Inventory section opens with the Armor and Shields block")..];
    text_between(section, "Gear Item", "Money PP")
}

#[test]
fn print_pf_blocks_a_left_behind_item_is_owned_with_no_weight() {
    let root = seeded("left-behind-aldric", ALDRIC_ID);
    set_equipment_active_state_at_root(&root, "item:chain_shirt", ActiveState::Absent, AT).expect("left behind");
    let held = list_held_equipment_at_root(&root).expect("held");
    assert!(held.iter().any(|copy| copy.item_id == "item:chain_shirt" && copy.active_state == ActiveStateDto::Absent));
    let text = pdf_text(&render(&root, &request(false, false, false)));
    let inventory = gear_text(&text);
    // A section's title and its first line are two table rows, which the text extraction runs together.
    let bare: String = inventory.split_whitespace().collect();
    assert!(bare.contains("NotCarriedChainShirt"), "listed as owned, Not Carried, name only: {inventory}");
    // The loadout's `item:shield` row and the Power Attack toggle are not things the character owns.
    assert!(!inventory.contains("power_attack") && !inventory.contains("shield"), "{inventory}");
}

/// E8.8: the Class Features panel lists every `class_feature.*` / `class_chassis.*` row the engine
/// computed (`buildClassFeatureSurface`), each with its class, its label and its value, so the basic
/// sheet prints every one. The label is the panel's own rule: `golden/class_feature_labels.json`
/// holds every seed's panel rows, which `classFeatureLabelParity.test.ts` holds the panel to and this
/// test holds the print and the seeds' own load to.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_every_class_features_panel_row_prints_its_label_and_value() {
    let fixture: serde_json::Value =
        serde_json::from_str(include_str!("../golden/class_feature_labels.json")).expect("the label fixture is JSON");
    for (tag, id) in [("aldric", ALDRIC_ID), ("elowen", ELOWEN_ID), ("tomas", TOMAS_ID)] {
        let root = seeded(&format!("class-features-{tag}"), id);
        let loaded = load_saved_character_at_root(&root).expect("the seed loads");
        let seed = &fixture[tag];
        assert_eq!(seed["characterId"].as_str(), Some(id), "{tag}: the fixture names the seed");
        let is_class_record = |row: &&crate::character_hub::ExplanationDto| {
            row.id.starts_with("class_feature.") || row.id.starts_with("class_chassis.")
        };
        let listed: Vec<(String, i64)> = loaded
            .explanations
            .iter()
            .filter(is_class_record)
            .filter(|row| !row.id.ends_with(".unsupported"))
            .map(|row| (row.id.clone(), i64::from(row.value)))
            .collect();
        let expected = seed["features"].as_array().expect("features is a list");
        let fixture_rows: Vec<(String, i64)> = expected
            .iter()
            .map(|row| (row["id"].as_str().expect("id").to_owned(), row["value"].as_i64().expect("value")))
            .collect();
        assert_eq!(listed, fixture_rows, "{tag}: the fixture holds every row the panel lists, in the engine's order");
        let unsupported: Vec<&str> = loaded
            .explanations
            .iter()
            .filter(is_class_record)
            .filter(|row| row.id.ends_with(".unsupported"))
            .map(|row| row.id.as_str())
            .collect();
        let fixture_unsupported: Vec<&str> =
            seed["notComputed"].as_array().expect("notComputed is a list").iter().map(|id| id.as_str().expect("an id")).collect();
        assert_eq!(unsupported, fixture_unsupported, "{tag}: the fixture holds every row the panel files as not computed");

        let document = sheet_document_at_root(&root, &request(false, false, false)).expect("the document builds");
        let block = document.blocks.iter().find(|block| block.heading == "Class Features").expect("Class Features");
        let text = pdf_text(&render(&root, &request(false, false, false)));
        // Up to the Custom heading: a feature's own label may hold the word "Spells".
        let start = text.find("Class Features").expect("Class Features");
        let features = &text[start..start + text[start..].find("Custom").expect("Custom")];
        for row in expected {
            let class = row["classLabel"].as_str().unwrap_or("Chassis");
            let label = format!("{class}: {}", row["label"].as_str().expect("label"));
            let value = row["value"].as_i64().expect("value").to_string();
            let printed = block
                .rows
                .iter()
                .find(|printed| printed.label == label)
                .unwrap_or_else(|| panic!("{tag}: the Class Features block holds `{label}`: {:?}", block.rows));
            // E3.1: the block's class lines carry two cells, so a feature row's value is its first.
            assert_eq!(printed.values.first(), Some(&value), "{tag}: `{label}` prints its value");
            assert!(printed.values[1..].iter().all(String::is_empty), "{tag}: `{label}` prints one value");
            let line = format!("{label} {value}");
            assert!(features.contains(&line), "{tag}: the PDF's Class Features prints `{line}`: {features}");
        }
    }
}

/// The printed blocks read the engine's part rows and add nothing: the Skill Breakdown's
/// ability modifier, ranks and armor-check mark are the `skill.<part>.<skill>` rows (rows moved here
/// print as moved), the Armor Class box prints its eighth part, Dodge, and the Melee line prints every
/// attack the engine states (`combat.baseline_melee_iterative_attack.<n>`).
#[test]
fn print_pf_blocks_parts_print_the_engine_rows_as_they_are() {
    let root = seeded("part-rows", ALDRIC_ID);
    let mut loaded = load_saved_character_at_root(&root).expect("Aldric loads");
    let set = |loaded: &mut crate::character_hub::LoadSavedCharacterResponse, id: &str, value: i16| {
        loaded.explanations.retain(|row| row.id != id);
        loaded.explanations.push(crate::character_hub::ExplanationDto { id: id.to_owned(), value, detail: String::new() });
    };
    set(&mut loaded, "skill.ranks.climb", 9);
    set(&mut loaded, "skill.ability_modifier.climb", -1);
    set(&mut loaded, "skill.armor_check.knowledge_arcana", 1);
    set(&mut loaded, "skill.armor_check.climb", 0);
    set(&mut loaded, "defense.armor_class.dodge", 1);
    let melee = loaded.explanations.iter().find(|row| row.id == "combat.baseline_melee_attack_bonus").expect("the melee row").value;
    set(&mut loaded, "combat.baseline_melee_iterative_attack.2", melee - 5);
    let basic = request(false, true, false);
    let sources = super::SheetSources {
        loaded: &loaded,
        held: list_held_equipment_at_root(&root).expect("held copies list"),
        custom: load_character_custom_at_root(&root).unwrap_or_default(),
        bio: crate::character_hub::load_character_bio_at_root(&root).expect("bio loads"),
        money: None,
        portrait: None,
        progression: None,
        chosen_abilities: Vec::new(),
        request: &basic,
    };
    let breakdown = super::skills::skills_breakdown(&sources);
    let line = |name: &str| breakdown.rows.iter().find(|row| row.label == name).unwrap_or_else(|| panic!("a {name} line: {:?}", breakdown.rows)).values.clone();
    let climb = line("Climb");
    assert_eq!((climb[2].as_str(), climb[3].as_str(), climb[4].as_str()), ("Str -1", "9", ""), "Climb reads its rows: {climb:?}");
    assert_eq!(line("Knowledge (Arcana)")[4], "*", "the armor-check mark is the row's");
    let armor_class = super::core::armor_class(&sources);
    let dodge = armor_class.rows.iter().find(|row| row.label == "Dodge").expect("the Dodge part prints");
    assert_eq!(dodge.values, ["+1"]);
    let attack = super::core::attack(&sources);
    let printed = &attack.rows.iter().find(|row| row.label == "Melee").expect("the Melee line").values[0];
    let signed = |n: i16| if n >= 0 { format!("+{n}") } else { n.to_string() };
    assert_eq!(printed, &format!("{}/{}", signed(melee), signed(melee - 5)), "the whole attack line");
}

/// The printed sheet shows what the screen shows from the engine's own rows, and sums nothing: a
/// feat a held record grants (`feat.granted.<feat>`) is a Feats line of its own naming its source,
/// never a chosen feat; the Vision detail is every `senses.<sense>` row; and the ranks of a skill
/// with no Skills panel total are its `skill.ranks.<skill>` row, not a sum of the saved allocations.
#[test]
fn print_pf_blocks_granted_feats_senses_and_unpanelled_ranks_print_the_engine_rows() {
    use crate::character_hub::{ExplanationDto, SkillAllocationDto};
    let root = seeded("granted-senses", ALDRIC_ID);
    let mut loaded = load_saved_character_at_root(&root).expect("Aldric loads");
    let row = |id: &str, value: i16, detail: &str| ExplanationDto { id: id.to_owned(), value, detail: detail.to_owned() };
    loaded.explanations.retain(|row| !row.id.starts_with("senses.") && !row.id.starts_with("feat.granted."));
    loaded.explanations.extend([
        row("feat.granted.improved_critical", 1, "Improved Critical: granted by the worn Bracers of Falcons Aim; not a chosen feat"),
        row("senses.darkvision", 60, "darkvision: 60 from Goggles (Darkvision 60 ft.)"),
        row("senses.low_light_vision", 1, "low_light_vision: 1 from a race (Low-Light Vision)"),
        row("skill.ranks.made_up_lore", 3, "3 ranks in made_up_lore"),
    ]);
    loaded.skill_allocations.extend([2, 2].map(|ranks| SkillAllocationDto { skill_id: "skill:made_up_lore".to_owned(), ranks }));
    let basic = request(false, false, true);
    let sources = super::SheetSources {
        loaded: &loaded,
        held: list_held_equipment_at_root(&root).expect("held copies list"),
        custom: load_character_custom_at_root(&root).unwrap_or_default(),
        bio: crate::character_hub::load_character_bio_at_root(&root).expect("bio loads"),
        money: None,
        portrait: None,
        progression: None,
        chosen_abilities: Vec::new(),
        request: &basic,
    };
    let feats = super::feats::feats(&sources);
    let granted = feats.rows.iter().find(|line| line.label == "Improved Critical").unwrap_or_else(|| panic!("the granted feat prints: {:?}", feats.rows));
    assert_eq!(granted.notes, vec!["granted by the worn Bracers of Falcons Aim".to_owned()], "its line names its source");
    assert!(!loaded.selected_feats.iter().any(|feat| feat.contains("improved_critical")), "never a chosen feat");
    let details = super::core::character_details(&sources);
    let vision = details.rows.iter().find(|line| line.label == "Vision").expect("the Vision detail");
    assert_eq!(vision.values, vec!["Darkvision 60 ft., Low-Light Vision".to_owned()], "every senses row, as the screen shows them");
    let skills = super::skills::skills(&sources);
    let note = skills.rows.iter().find(|line| line.label == "Ranks with no Skills panel total:").expect("the unpanelled ranks note");
    assert_eq!(note.notes, vec!["Made Up Lore: 3 ranks, total —".to_owned()], "the ranks row's value, not 2 + 2 summed here");
}

/// E8.8: the Defense tab shows `Damage Reduction: <n>/—` whenever the snapshot holds one, so the
/// basic sheet prints it then, and not otherwise. No seed holds one (the engine grounds it for a
/// Barbarian), so the snapshot is given one here.
#[test]
fn print_pf_blocks_damage_reduction_prints_as_the_defense_tab_shows_it() {
    let root = seeded("damage-reduction", ALDRIC_ID);
    let mut loaded = load_saved_character_at_root(&root).expect("Aldric loads");
    let basic = request(false, false, false);
    let typeset_text = |loaded: &crate::character_hub::LoadSavedCharacterResponse| {
        let sources = super::SheetSources {
            loaded,
            held: list_held_equipment_at_root(&root).expect("held copies list"),
            custom: load_character_custom_at_root(&root).unwrap_or_default(),
            bio: crate::character_hub::load_character_bio_at_root(&root).expect("bio loads"),
            money: Some(crate::character_hub::load_character_money_at_root(&root).expect("money loads")),
            portrait: None,
            progression: None,
            chosen_abilities: Vec::new(),
            request: &basic,
        };
        let document = crate::print::layout::pf1e::layout(&sources);
        let typeset = crate::print::typst::typeset(&document).expect("the sheet typesets");
        assert!(typeset.warnings.is_empty(), "Typst reports no diagnostics: {:?}", typeset.warnings);
        pdf_text(&typeset.pdf)
    };
    assert_eq!(loaded.snapshot.as_ref().and_then(|snapshot| snapshot.damage_reduction), None, "the seed holds no Damage Reduction");
    assert!(loaded.resistances.damage_reduction.is_empty(), "nor does its resistances field");

    // A barbarian's class DR, as the load response carries it (E2.21): the snapshot's and the
    // resistances field's. It prints in the Resistances block (E2.22, `decisions.md §24.3.6`), not
    // under Hit Points.
    loaded.snapshot.as_mut().expect("Aldric computes a snapshot").damage_reduction = Some(3);
    loaded.resistances.add_damage_reduction(3, "—", "class_feature.barbarian.damage_reduction");
    let text = typeset_text(&loaded);
    let hit_points = &text[text.find("Hit Points").expect("Hit Points")..text.find("Weapons").expect("Weapons")];
    assert!(!hit_points.contains("Damage Reduction"), "the Hit Points print no Damage Reduction: {hit_points}");
    let resistances = &text[text.find("Resistances").expect("the Resistances block prints")..];
    assert!(resistances.contains("Damage Reduction 3/—"), "the Resistances block prints `Damage Reduction 3/—`: {resistances}");
}

/// The screen's and the paper's one vocabulary (SD-40 `decisions.md §5`): every block the
/// Pathfinder sheet prints, option pages too, carries an id the shared fixture lists, once.
/// `sheetLayout.test.ts` holds the fixture's UI-sourced ids to the screen's registry and tabs.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_every_pf_block_id_is_in_the_shared_vocabulary() {
    let vocabulary: serde_json::Value =
        serde_json::from_str(include_str!("../golden/block_vocabulary.json")).expect("the vocabulary fixture is JSON");
    let vocabulary = vocabulary.as_object().expect("the vocabulary is an object of ids");
    for (tag, id) in [("vocabulary-aldric", ALDRIC_ID), ("vocabulary-elowen", ELOWEN_ID)] {
        let root = seeded(tag, id);
        let document = sheet_document_at_root(&root, &request(true, true, true)).expect("the document builds");
        let ids: Vec<&str> = document.blocks.iter().map(|block| block.id).collect();
        for block in &document.blocks {
            assert!(vocabulary.contains_key(block.id), "{tag}: block {:?} prints as id {:?}, which block_vocabulary.json lists", block.heading, block.id);
        }
        let mut unique = ids.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), ids.len(), "{tag}: each block id prints once: {ids:?}");
        assert!(!ids.contains(&"identity") && ids.contains(&"characterDetails"), "{tag}: the identity block is the screen's characterDetails: {ids:?}");
    }
}

/// Each look names one Typst template (SD-40 `decisions.md §4`): `typst.rs`'s `LOOKS` holds one
/// entry per `Look` variant by its JSON name, `resources/print/looks/` holds that file and no other,
/// `blocks.typ` dispatches to it, and a block in that look typesets with no diagnostic.
#[test]
fn print_pf_blocks_every_look_has_its_template() {
    use crate::print::model::{Look, SheetBlock, SheetDocument, SheetRow};
    use crate::print::typst::LOOKS;
    let dispatcher = include_str!("../../../resources/print/blocks.typ");
    let looks_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("resources/print/looks");
    let mut on_disk: Vec<String> = std::fs::read_dir(&looks_dir)
        .expect("resources/print/looks is a directory")
        .map(|entry| entry.expect("a directory entry").file_name().to_string_lossy().into_owned())
        .collect();
    on_disk.sort();
    let mut named: Vec<String> = Look::ALL.iter().map(|look| format!("{}.typ", look.name())).collect();
    named.sort();
    assert_eq!(on_disk, named, "one template file per look, and no file without a look");
    assert_eq!(LOOKS.len(), Look::ALL.len(), "typst.rs holds one LOOKS entry per look");
    for look in Look::ALL {
        let name = look.name();
        assert_eq!(serde_json::to_value(look).expect("a look serialises"), serde_json::json!(name), "{name}: the JSON name is the template's");
        let template = LOOKS.iter().find(|(entry, _)| *entry == name).map(|(_, text)| *text).unwrap_or_else(|| panic!("{name}: LOOKS holds it"));
        assert_eq!(template, std::fs::read_to_string(looks_dir.join(format!("{name}.typ"))).expect("the template reads"), "{name}: LOOKS holds the file");
        assert!(dispatcher.contains(&format!("\"/looks/{name}.typ\"")), "{name}: blocks.typ imports its template");
        let mut block = SheetBlock::new("Look Probe", vec![SheetRow::new("Probe label", ["probe value".to_owned()])]);
        block.look = look;
        let document = SheetDocument { title: "Look probe".to_owned(), paper: "a4", blocks: vec![block] };
        let typeset = crate::print::typst::typeset(&document).unwrap_or_else(|err| panic!("{name}: typesets: {err}"));
        assert!(typeset.warnings.is_empty(), "{name}: Typst reports no diagnostics: {:?}", typeset.warnings);
        let text = pdf_text(&typeset.pdf);
        if look == Look::Portrait {
            // SD-41 E4.4 (`decisions.md §34` (7)): the portrait box prints its image only, never a word.
            assert!(!text.contains("Look Probe") && !text.contains("Probe label"), "{name}: prints no words: {text}");
        } else {
            assert!(text.contains("Look Probe") && text.contains("Probe label") && text.contains("probe value"), "{name}: prints the block: {text}");
        }
    }
}

/// The page grid (SD-40 `decisions.md §4`): the Pathfinder layout places the Combat block beside
/// the Abilities on page 1's 12 columns, and a block placed past the grid's last column is refused
/// by name before Typst sees it, never clipped or wrapped in silence.
#[test]
fn print_pf_blocks_a_place_past_the_grid_is_refused() {
    use crate::print::model::{Place, GRID_COLUMNS};
    let root = seeded("place-past-grid", ALDRIC_ID);
    let mut document = sheet_document_at_root(&root, &request(false, false, false)).expect("the document builds");
    assert_eq!(document.columns(), GRID_COLUMNS, "the Pathfinder sheet prints on the page grid");
    let place = |id: &str| document.blocks.iter().find(|block| block.id == id).unwrap_or_else(|| panic!("{id} prints")).place;
    assert_eq!(place("squareBlock"), Place::at(0, 7), "the square block takes the row's left seven columns (E2.9)");
    assert_eq!(place("abilities"), Place::at(7, 5), "the Abilities sit beside it, on the right");
    assert_eq!(place("attack"), Place::under(0, 7), "the Attack is stacked in the left column, under the Weapons (E2.18)");
    let abilities = document.blocks.iter().position(|block| block.id == "abilities").expect("the Abilities");
    assert_eq!(document.blocks[abilities - 1].id, "conditionalBonuses", "one row: the left column's cell, then the Abilities beside it");
    crate::print::typst::typeset(&document).expect("the layout's own places typeset");

    document.blocks[abilities].place = Place::at(8, 5);
    document.blocks[abilities + 1].place = Place::under(8, 5);
    let refused = crate::print::typst::typeset(&document).expect_err("a block past column 12 is refused");
    assert!(refused.contains("print.layout") && refused.contains("abilities") && refused.contains("past the 12-column grid"), "the refusal names the block and the grid: {refused}");
}

/// The page grid's other refusals (`SheetDocument::check_places`, SD-40 `decisions.md §21`): a block
/// that starts past its row's next free column (a gap Typst's auto-placement would fill out of
/// order), a row left open before a page break or the sheet's end, and a block of no width.
#[test]
fn print_pf_blocks_a_row_left_open_or_out_of_order_is_refused() {
    use crate::print::model::{Place, SheetBlock, SheetDocument, SheetRow};
    let block = |id: &'static str, x: u8, span: u8| {
        SheetBlock::new(id, vec![SheetRow::new("Probe", ["1".to_owned()])]).with_id(id).at(Place::at(x, span))
    };
    let sheet = |blocks: Vec<SheetBlock>| SheetDocument { title: "Grid probe".to_owned(), paper: "a4", blocks };

    sheet(vec![block("left", 0, 6), block("right", 6, 6), block("under", 0, 12), block("next", 0, 4).on_new_page(), block("rest", 4, 8)])
        .check_places()
        .expect("full rows, a page break after a full row: printable");

    let gap = sheet(vec![block("left", 0, 4), block("right", 6, 6)]).check_places().expect_err("a gap before `right`");
    assert!(gap.contains("`right`") && gap.contains("starts at column 6") && gap.contains("next free column is 4"), "{gap}");

    let open_end = sheet(vec![block("under", 0, 12), block("left", 0, 6)]).check_places().expect_err("the last row is half full");
    assert!(open_end.contains("the sheet's end") && open_end.contains("ends at column 6"), "{open_end}");

    let open_break = sheet(vec![block("left", 0, 6), block("next", 0, 12).on_new_page()]).check_places().expect_err("a page break mid-row");
    assert!(open_break.contains("`next`'s page break") && open_break.contains("ends at column 6"), "{open_break}");

    let empty = sheet(vec![block("empty", 0, 0)]).check_places().expect_err("a block of no width");
    assert!(empty.contains("`empty`") && empty.contains("past the 12-column grid"), "{empty}");

    // A block stacked `under` another shares that block's cell (SD-40 E2.3): the same columns.
    let under = |id: &'static str, x: u8, span: u8| block(id, x, span).at(Place::under(x, span));
    sheet(vec![block("tall", 0, 7), block("top", 7, 5), under("middle", 7, 5), under("bottom", 7, 5), block("next", 0, 12)])
        .check_places()
        .expect("a column of stacked blocks beside a tall one: printable");
    let astray = sheet(vec![block("left", 0, 6), under("astray", 6, 6), block("right", 6, 6)]).check_places().expect_err("stacked in another cell");
    assert!(astray.contains("`astray`") && astray.contains("stacked under `left`") && astray.contains("not in its cell"), "{astray}");
    let alone = sheet(vec![under("alone", 0, 12)]).check_places().expect_err("stacked under nothing");
    assert!(alone.contains("`alone`") && alone.contains("stacked under no block"), "{alone}");
    let broken = sheet(vec![block("top", 0, 12), under("broken", 0, 12).on_new_page()]).check_places().expect_err("a stacked block on a new page");
    assert!(broken.contains("`broken`") && broken.contains("not in its cell"), "{broken}");

    // A cell two rows tall (E2.18's portrait): the next row's blocks start beside it, never under it,
    // and the sheet does not break or end while it still holds its rows.
    let tall = |id: &'static str, x: u8, span: u8| block(id, x, span).at(Place::at(x, span).spanning_rows(2));
    sheet(vec![tall("portrait", 0, 3), block("name", 3, 9), block("ac", 3, 6), block("speed", 9, 3), block("body", 0, 12)])
        .check_places()
        .expect("a two-row cell beside two rows: printable");
    let beneath = sheet(vec![tall("portrait", 0, 3), block("name", 3, 9), block("under-it", 0, 12)]).check_places().expect_err("a block in the tall cell's columns");
    assert!(beneath.contains("`under-it`") && beneath.contains("starts at column 0") && beneath.contains("next free column is 3"), "{beneath}");
    let held = sheet(vec![tall("portrait", 0, 3), block("name", 3, 9), block("next", 0, 12).on_new_page()]).check_places().expect_err("a page break while the tall cell holds a row");
    assert!(held.contains("`next`'s page break"), "{held}");
    let ended = sheet(vec![tall("portrait", 0, 3), block("name", 3, 9)]).check_places().expect_err("the sheet ends while the tall cell holds a row");
    assert!(ended.contains("the sheet's end"), "{ended}");
}

/// (block id, heading, look, row label, the row's cells, the engine row behind its number)
type SplitLine<'a> = (&'a str, &'a str, &'a str, &'a str, Vec<String>, Option<&'a str>);

/// The Combat block split along the screen's boxes (SD-40 `decisions.md §8`, E2.1): `hitPoints`,
/// `armorClass`, `initiative`, `saves`, `attack` and `speed` each print in a look of their own, and
/// together they print the same 13 numbers the one Combat block printed, each with the same engine
/// row behind it (Show the math), and the AC's seven parts from the engine's rows (E2.12). The
/// write-in cells print empty: no number is invented for them.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_the_split_combat_blocks_print_the_same_values() {
    use crate::print::model::Derivation;
    for (tag, id) in [("split-aldric", ALDRIC_ID), ("split-elowen", ELOWEN_ID), ("split-tomas", TOMAS_ID)] {
        let root = seeded(tag, id);
        let loaded = load_saved_character_at_root(&root).expect("the seed loads");
        let snapshot = loaded.snapshot.as_ref().expect("the seed computes");
        let row = |id: &str| loaded.explanations.iter().find(|row| row.id == id).unwrap_or_else(|| panic!("{tag}: the {id} row"));
        let signed = |n: i16| if n >= 0 { format!("+{n}") } else { n.to_string() };
        // An AC part (E2.12): signed, `0` where the engine states 0.
        let part = |id: &str| if row(id).value == 0 { "0".to_owned() } else { signed(row(id).value) };
        let behind = |id: &str| vec![Derivation { source: format!("{id} = {}", row(id).value), detail: row(id).detail.clone() }];
        let document = sheet_document_at_root(&root, &request(false, false, false)).expect("the document builds");
        assert!(document.blocks.iter().all(|block| block.id != "combatStrip" && block.heading != "Combat"), "{tag}: no Combat block is left");
        let block = |id: &str| document.blocks.iter().find(|block| block.id == id).unwrap_or_else(|| panic!("{tag}: the {id} block prints"));

        let w = String::new;
        let expected: Vec<SplitLine> = vec![
            ("squareBlock", "Hit Points", "square-block", "Max", vec![row("hit_points.max").value.to_string()], Some("hit_points.max")),
            ("squareBlock", "Hit Points", "square-block", "Current", vec![w()], None),
            ("squareBlock", "Hit Points", "square-block", "Nonlethal", vec![w()], None),
            ("squareBlock", "Hit Points", "square-block", "Initiative", vec![signed(row("initiative.total").value)], Some("initiative.total")),
            ("armorClass", "", "armor-class", "Armor Class", vec![snapshot.baseline_armor_class.to_string()], Some("defense.baseline_armor_class")),
            ("armorClass", "", "armor-class", "Touch", vec![row("defense.touch_armor_class").value.to_string()], Some("defense.touch_armor_class")),
            ("armorClass", "", "armor-class", "Flat-Footed", vec![row("defense.flat_footed_armor_class").value.to_string()], Some("defense.flat_footed_armor_class")),
            ("armorClass", "", "armor-class", "Armor", vec![part("defense.armor_class.armor")], Some("defense.armor_class.armor")),
            ("armorClass", "", "armor-class", "Shield", vec![part("defense.armor_class.shield")], Some("defense.armor_class.shield")),
            ("armorClass", "", "armor-class", "Dex", vec![part("defense.armor_class.dexterity")], Some("defense.armor_class.dexterity")),
            ("armorClass", "", "armor-class", "Size", vec![part("defense.armor_class.size")], Some("defense.armor_class.size")),
            ("armorClass", "", "armor-class", "Natural", vec![part("defense.armor_class.natural")], Some("defense.armor_class.natural")),
            ("armorClass", "", "armor-class", "Deflection", vec![part("defense.armor_class.deflection")], Some("defense.armor_class.deflection")),
            ("armorClass", "", "armor-class", "Misc", vec![part("defense.armor_class.misc")], Some("defense.armor_class.misc")),
            ("armorClass", "", "armor-class", "Dodge", vec![part("defense.armor_class.dodge")], Some("defense.armor_class.dodge")),
            ("saves", "Saving Throws", "saves", "Fortitude", vec![signed(snapshot.total_saves.fortitude)], Some("defense.total_save.fortitude")),
            ("saves", "Saving Throws", "saves", "Reflex", vec![signed(snapshot.total_saves.reflex)], Some("defense.total_save.reflex")),
            ("saves", "Saving Throws", "saves", "Will", vec![signed(snapshot.total_saves.will)], Some("defense.total_save.will")),
            ("attack", "Attack", "attack", "Base Attack Bonus", vec![signed(snapshot.base_attack_bonus)], Some("class_chassis.base_attack_bonus")),
            ("attack", "Attack", "attack", "Melee", vec![signed(snapshot.baseline_melee_attack_bonus)], Some("combat.baseline_melee_attack_bonus")),
            // SD-42 E4.20: the ranged attack beside the melee one, the engine's row (E4.17 (d)).
            ("attack", "Attack", "attack", "Ranged", vec![signed(row("combat.baseline_ranged_attack_bonus").value)], Some("combat.baseline_ranged_attack_bonus")),
            ("attack", "Attack", "attack", "CMB", vec![signed(row("combat.combat_maneuver_bonus").value)], Some("combat.combat_maneuver_bonus")),
            ("attack", "Attack", "attack", "CMD", vec![row("defense.combat_maneuver_defense").value.to_string()], Some("defense.combat_maneuver_defense")),
            ("speed", "Speed", "speed", "Land", vec![format!("{} ft.", row("speed.land").value)], Some("speed.land")),
            // E2.18: Fly and Swim boxes, empty for the pencil: no seed states either mode; SD-41
            // E4.3: Climb, "—" with no `speed.climb` row (`decisions.md §34` (6)).
            ("speed", "Speed", "speed", "Fly", vec![w()], None),
            ("speed", "Speed", "speed", "Swim", vec![w()], None),
            ("speed", "Speed", "speed", "Climb", vec!["—".to_owned()], None),
        ];
        let mut numbers = 0;
        for (id, heading, look, label, cells, source) in &expected {
            let printed = block(id);
            assert_eq!((printed.heading.as_str(), printed.look.name()), (*heading, *look), "{tag}: {id}'s heading and look");
            let line = printed.rows.iter().find(|line| line.label == *label).unwrap_or_else(|| panic!("{tag}: {id} prints `{label}`"));
            // The square block pads every line to its widest (Encumbrance's seven cells).
            let values: Vec<String> = line.values.iter().take(cells.len()).cloned().collect();
            assert!(line.values[cells.len()..].iter().all(String::is_empty), "{tag}: {id} `{label}` pads with empty cells only");
            assert_eq!(&values, cells, "{tag}: {id} `{label}` prints the engine's value, write-in cells empty");
            assert_eq!(line.derivation, source.map(behind), "{tag}: {id} `{label}` has the same engine row behind it");
            numbers += usize::from(source.is_some());
        }
        assert_eq!(numbers, 13 + 8 + 1, "{tag}: the 13 numbers the Combat block printed, the AC's eight parts (E2.12, with Dodge) and the ranged attack (E4.20)");
        for id in ["armorClass", "saves", "attack", "speed"] {
            let rows = expected.iter().filter(|line| line.0 == id).count();
            assert_eq!(block(id).rows.len(), rows, "{tag}: {id} prints exactly its rows");
        }
        // The square block also prints Encumbrance and Conditions (E2.9); no Damage Reduction on a seed.
        assert_eq!(block("squareBlock").rows.len(), 4 + 2, "{tag}: the square block's rows");

        let text = pdf_text(&render(&root, &request(false, false, false)));
        assert_in_order(&text, &["Armor Class", "Speed", "Hit Points", "Initiative", "Weapons", "Attack", "Saving Throws", "Abilities", "Skills"]);
        for line in [
            format!("Max {}", row("hit_points.max").value),
            format!("Touch {}", row("defense.touch_armor_class").value),
            format!("CMD {}", row("defense.combat_maneuver_defense").value),
            format!("Ranged {}", signed(row("combat.baseline_ranged_attack_bonus").value)),
            format!("Land {} ft.", row("speed.land").value),
        ] {
            assert!(text.contains(&line), "{tag}: the PDF prints `{line}`: {text}");
        }
    }
}

/// The Abilities look (SD-40 E2.1; E2.10, `decisions.md §23.1` item 3b): six lines, each the score
/// and the modifier the engine holds, white space beside them (no temp boxes).
#[test]
#[ignore = "slow"]
fn print_pf_blocks_abilities_print_six_boxes_with_write_in_cells() {
    let root = seeded("abilities-boxes", ALDRIC_ID);
    let loaded = load_saved_character_at_root(&root).expect("Aldric loads");
    let scores = &loaded.ability_scores;
    let modifiers = &loaded.snapshot.as_ref().expect("Aldric computes").ability_modifiers;
    let signed = |n: i16| if n >= 0 { format!("+{n}") } else { n.to_string() };
    let document = sheet_document_at_root(&root, &request(false, false, false)).expect("the document builds");
    let abilities = document.blocks.iter().find(|block| block.id == "abilities").expect("the Abilities block");
    assert_eq!(abilities.look.name(), "abilities", "the Abilities print in their own look");
    let expected = [
        ("Strength", scores.strength, modifiers.strength),
        ("Dexterity", scores.dexterity, modifiers.dexterity),
        ("Constitution", scores.constitution, modifiers.constitution),
        ("Intelligence", scores.intelligence, modifiers.intelligence),
        ("Wisdom", scores.wisdom, modifiers.wisdom),
        ("Charisma", scores.charisma, modifiers.charisma),
    ];
    assert_eq!(abilities.rows.len(), 6, "six ability boxes");
    for ((label, score, modifier), row) in expected.iter().zip(&abilities.rows) {
        assert_eq!(row.label, *label);
        assert_eq!(row.values, vec![score.to_string(), signed(*modifier)], "{label}: score and modifier only");
        assert!(row.derivation.is_some(), "{label}: the modifier keeps its engine row");
    }
    let text = pdf_text(&render(&root, &request(false, false, false)));
    assert!(text.contains(&format!("Strength {} {}", scores.strength, signed(modifiers.strength))), "the PDF prints Strength's score and modifier: {text}");
    for caption in ["Temp score", "Temp modifier"] {
        assert!(!text.contains(caption), "no temp column is captioned `{caption}`: {text}");
    }
}

/// The Skills look (SD-40 E2.2; E2.11 one column): the 35 Skills-panel rows (`skill.total.<skill>`),
/// each the name and the load response's total, with the engine row behind it (Show the math). The
/// block spans 5 of the 12 columns with the Weapons beside it; on Letter it prints whole on one
/// page, beside the Weapons, and prints no breakdown captions.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_skills_print_every_panel_row_in_one_column() {
    use crate::print::model::Place;
    let signed = |n: i16| if n >= 0 { format!("+{n}") } else { n.to_string() };
    for (tag, id) in [("skills-look-aldric", ALDRIC_ID), ("skills-look-elowen", ELOWEN_ID), ("skills-look-tomas", TOMAS_ID)] {
        let root = seeded(tag, id);
        let loaded = load_saved_character_at_root(&root).expect("the seed loads");
        let document = sheet_document_at_root(&root, &request(false, false, false)).expect("the document builds");
        let skills = document.blocks.iter().find(|block| block.id == "skills").expect("the Skills block");
        assert_eq!(skills.look.name(), "skills", "{tag}: the Skills print in their own look");
        assert_eq!(skills.place, Place::under(7, 5), "{tag}: the Skills span 5 of the 12 columns, under the Abilities (E2.18)");
        let weapons = document.blocks.iter().find(|block| block.id == "weapons").expect("the Weapons block");
        assert_eq!(weapons.place, Place::under(0, 7), "{tag}: the Weapons print in the left column, beside the Skills");

        let totals: Vec<_> = loaded.explanations.iter().filter(|row| row.id.starts_with("skill.total.")).collect();
        assert_eq!(totals.len(), 35, "{tag}: one total per Skills panel row");
        let panel_rows: Vec<_> = skills.rows.iter().filter(|row| row.derivation.is_some()).collect();
        assert_eq!(panel_rows.len(), 35, "{tag}: the block prints the 35 panel rows: {:?}", skills.rows);
        let mut lines = Vec::new();
        for total in &totals {
            let name = super::skills::skill_name(total.id.strip_prefix("skill.total.").expect("a skill total"));
            let row = panel_rows.iter().find(|row| row.label == name).unwrap_or_else(|| panic!("{tag}: the `{name}` row"));
            assert_eq!(row.values, vec![signed(total.value)], "{tag}: `{name}` prints its total only");
            assert_eq!(row.derivation.as_deref(), Some(&[crate::print::model::Derivation { source: format!("{} = {}", total.id, total.value), detail: total.detail.clone() }][..]));
            lines.push(format!("{name} {}", signed(total.value)));
        }

        // On Letter the Skills print whole on one page, the Weapons beside them.
        let letter = PrintRequest { paper: Paper::Letter, ..request(false, false, false) };
        let pdf = render(&root, &letter);
        let parsed = lopdf::Document::load_mem(&pdf).expect("the PDF parses");
        let pages: Vec<String> = (1..=parsed.get_pages().len() as u32)
            .map(|page| parsed.extract_text(&[page]).expect("the page's text").split_whitespace().collect::<Vec<_>>().join(" "))
            .collect();
        let first = super::skills::skill_name(totals.first().expect("a total").id.strip_prefix("skill.total.").expect("a skill total"));
        let page = pages.iter().find(|text| text.contains(&first)).unwrap_or_else(|| panic!("{tag}: `{first}` prints on a Letter page"));
        assert!(page.contains("Weapons"), "{tag}: the Weapons print on the Skills' Letter page: {page}");
        let text = pdf_text(&pdf);
        let block = &text[text.find("Skills").expect("Skills")..text.find("Abilities and Feats").expect("the next section's title")];
        for line in &lines {
            assert!(block.contains(line.as_str()), "{tag}: the Skills block prints `{line}`: {block}");
            let name = line.rsplit_once(' ').map(|(name, _)| name).unwrap_or_default();
            assert!(page.contains(name), "{tag}: `{name}` prints on the Skills' Letter page: {page}");
        }
        for caption in ["Total", "Tot.", "Abil.", "Rk.", "key ability modifier", "class skill", "armor check penalty"] {
            assert!(!block.contains(caption), "{tag}: no breakdown caption `{caption}`: {block}");
        }
    }
}

/// The Weapons look (SD-40 E2.3; E2.10 totals only): one table, a line per weapon in hand, its cells
/// the attack total (`combat.weapon_attack_bonus.<weapon>`), the damage total
/// (`combat.weapon_damage_total.<weapon>`, E2.14), the critical and the range; the engine's four
/// per-weapon rows behind that line, never lines of their own; the feat notes under the line; then
/// two blank lines and an ammunition write-in for the pencil.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_weapons_print_as_one_table() {
    use crate::print::model::Derivation;
    let signed = |n: i16| if n >= 0 { format!("+{n}") } else { n.to_string() };
    for (tag, id) in [("weapons-aldric", ALDRIC_ID), ("weapons-elowen", ELOWEN_ID), ("weapons-tomas", TOMAS_ID)] {
        let root = seeded(tag, id);
        let loaded = load_saved_character_at_root(&root).expect("the seed loads");
        let document = sheet_document_at_root(&root, &request(false, false, false)).expect("the document builds");
        let weapons = document.blocks.iter().find(|block| block.id == "weapons").expect("the Weapons block");
        assert_eq!(weapons.look.name(), "weapons", "{tag}: the Weapons print in their own look");
        assert!(!loaded.weapon_damage.is_empty(), "{tag}: the seed holds a weapon in hand");
        // The four rows behind a weapon's line: attack, damage total (SD-40 E2.14), damage bonus, threat
        // (beside them the full attack's rows, one per attack, which the attack cell prints, and the
        // range increment, range band and firearm rows).
        let per_weapon: Vec<_> = loaded
            .explanations
            .iter()
            .filter(|row| {
                row.id.starts_with("combat.weapon_")
                    && ![
                        "combat.weapon_iterative_attack.",
                        "combat.weapon_range_",
                        "combat.weapon_misfire.",
                        "combat.weapon_capacity.",
                        // A line's parts, behind its cells.
                        "combat.weapon_base_damage.",
                        "combat.weapon_category.",
                        "combat.weapon_crit_multiplier.",
                    ]
                        .iter()
                        .any(|prefix| row.id.starts_with(prefix))
                    // A thrown or Hand of the Acolyte line's rows print under its weapon's line.
                    && ![codex::rules_core::damage_total::THROWN_LINE.0, codex::rules_core::damage_total::HAND_OF_THE_ACOLYTE_LINE.0].iter().any(|line| row.id.ends_with(line))
            })
            .collect();
        assert_eq!(per_weapon.len(), 4 * loaded.weapon_damage.len(), "{tag}: four engine rows per weapon in hand");
        for weapon in &loaded.weapon_damage {
            // The engine keys a weapon's rows by its record's name, letters and digits only.
            let key = weapon.weapon_record_key.as_deref().expect("the seed's weapon resolves");
            let key = key.strip_prefix("item:").unwrap_or(key);
            let slug: String = key.strip_suffix(" (Base)").unwrap_or(key).chars().filter(char::is_ascii_alphanumeric).map(|c| c.to_ascii_lowercase()).collect();
            let row = |prefix: &str| per_weapon.iter().find(|row| row.id == format!("{prefix}{slug}")).unwrap_or_else(|| panic!("{tag}: {prefix}{slug}"));
            let (attack, total, damage, threat) =
                (row("combat.weapon_attack_bonus."), row("combat.weapon_damage_total."), row("combat.weapon_damage_bonus."), row("combat.weapon_threat_range_low."));
            let dice = weapon.base_dice.as_ref().map(|dice| format!("{}d{}", dice.count, dice.die_size)).expect("the seed's weapon has dice");
            let [low, high] = weapon.critical_threat_range.expect("the seed's weapon has a threat range");
            let critical = format!("{}/x{}", if low == high { low.to_string() } else { format!("{low}-{high}") }, weapon.critical_multiplier.expect("a multiplier"));
            let line = weapons
                .rows
                .iter()
                .find(|line| line.values.first() == Some(&signed(attack.value)) && line.values.get(1).is_some_and(|damage| damage.starts_with(&dice)))
                .unwrap_or_else(|| panic!("{tag}: a line for {key}: {:?}", weapons.rows));
            assert_eq!(
                line.values,
                vec![
                    signed(attack.value),
                    if total.value == 0 { dice.clone() } else { format!("{dice}{}", signed(total.value)) },
                    critical.clone(),
                    weapon.range_increment.map_or_else(|| "—".to_owned(), |feet| format!("{feet} ft.")),
                ],
                "{tag}: {key}'s line: attack total, damage total, critical, range"
            );
            let behind: Vec<Derivation> =
                [attack, total, damage, threat].iter().map(|row| Derivation { source: format!("{} = {}", row.id, row.value), detail: row.detail.clone() }).collect();
            assert_eq!(line.derivation.as_deref(), Some(&behind[..]), "{tag}: {key}'s line keeps the four engine rows behind it");
        }
        for line in &weapons.rows {
            assert!(
                !["Attack bonus (", "Damage bonus (", "Threat range from ("].iter().any(|prefix| line.label.starts_with(prefix)),
                "{tag}: a weapon's engine row is a cell of its line, not a line `{}`",
                line.label
            );
        }
        let text = pdf_text(&render(&root, &request(false, false, false)));
        let block = &text[text.find("Weapons").expect("Weapons")..];
        for caption in ["Weapon", "Attack", "Damage", "Critical", "Range"] {
            assert!(block.contains(caption), "{tag}: the Weapons look prints `{caption}`: {block}");
        }
    }
}

/// Page 1 is whole (operator ruling R5, SD-40 `technical-design.md §4`): the PDF's text before
/// page 1's footer holds the character's details and every step-1 block, each found by its heading
/// and its first printed words; and the text after that footer starts with the block page 2 opens
/// with (the Abilities and Feats section's title, E2.23), so no page-1 block ran over onto page 2 (E2.MC: an anchor alone passes a
/// block whose tail spilled).
fn assert_page_one_whole(tag: &str, document: &crate::print::model::SheetDocument, pdf: &[u8]) {
    use crate::print::print_golden::{block_anchor, page_one, PAGE_ONE_BLOCKS};
    let unspaced = |text: &str| text.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    let text = pdf_text(pdf);
    let pages = page_count(pdf);
    let one = page_one(&text, &document.title, pages).unwrap_or_else(|| panic!("{tag}: page 1's footer prints: {text}"));
    let first = unspaced(one);
    for block_id in PAGE_ONE_BLOCKS {
        let block = document.blocks.iter().find(|block| block.id == block_id).unwrap_or_else(|| panic!("{tag}: the {block_id} block"));
        assert!(first.contains(&block_anchor(block)), "{tag}: page 1 holds {:?}; page 1 reads: {first}", block.heading);
    }
    let (_, after) = text[one.len()..].split_once(&format!("page 1 of {pages}")).unwrap_or_else(|| panic!("{tag}: page 1's footer"));
    let second = document.blocks.iter().find(|block| block.id == "abilitiesAndFeatsTitle").expect("the Abilities and Feats title");
    assert!(
        unspaced(after).starts_with(&block_anchor(second)),
        "{tag}: page 2 starts with {:?}, nothing of page 1 ran over; page 2 reads: {}",
        second.heading,
        &after[..after.len().min(400)]
    );
}

/// Page 1 (operator ruling R5, SD-40 `technical-design.md §4`, `decisions.md §23.3`, E2.4): on
/// Letter and on A4, the first page holds its twelve blocks (portrait, Character Name and Campaign,
/// square block, abilities, armor class, attack, speed, saves, weapons, skills; no Languages), each
/// whole (`assert_page_one_whole`), for the three seeds; with three weapons in hand too.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_page_one_holds_the_step_one_blocks_on_both_papers() {
    for (tag, id) in [("page-one-aldric", ALDRIC_ID), ("page-one-elowen", ELOWEN_ID), ("page-one-tomas", TOMAS_ID)] {
        let root = seeded(tag, id);
        for paper in [Paper::Letter, Paper::A4] {
            let printed = PrintRequest { paper, ..request(false, false, false) };
            let document = sheet_document_at_root(&root, &printed).expect("the document builds");
            assert_page_one_whole(&format!("{tag} {paper:?}"), &document, &render(&root, &printed));
        }
    }
    // A character with three weapons in hand (the seed's longsword line three times over: the
    // seeds hold one each) still prints the twelve blocks on page 1, on Letter and on A4.
    let root = seeded("page-one-three-weapons", ALDRIC_ID);
    for paper in [Paper::Letter, Paper::A4] {
        let mut document = sheet_document_at_root(&root, &PrintRequest { paper, ..request(false, false, false) }).expect("the document builds");
        let weapons = document.blocks.iter_mut().find(|block| block.id == "weapons").expect("the Weapons block");
        let line = weapons.rows[1].clone();
        weapons.rows.splice(2..2, [line.clone(), line]);
        let typeset = crate::print::typst::typeset(&document).expect("three weapons typeset");
        assert!(typeset.warnings.is_empty(), "three weapons {paper:?}: Typst reports no diagnostics: {:?}", typeset.warnings);
        assert_page_one_whole(&format!("three weapons {paper:?}"), &document, &typeset.pdf);
    }
}

/// E2.MC's population probe (SD-40 `epic-breakdown.md` E2.MC): page 1 stays whole, with Typst
/// diagnostics 0, on Letter and A4, for shapes the seeds do not hold: Aldric with a dagger and a
/// Ring of Protection +1 bought at the Market (standard price) and worn, so a second weapon line
/// and a deflection bonus print; Aldric with every skill rank taken away; and Elowen.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_page_one_stays_whole_with_a_bought_weapon_and_ring_with_no_ranks_and_for_elowen() {
    use crate::character_hub::{adjust_character_money_at_root, purchase_equipment_priced_at_root, PriceMode, PurchaseEquipmentResponse};
    use crate::equipment_catalog::{list_market, MarketCategory, MarketFilter};
    use codex::saved_character::local_store::SavedCharacterStore;

    let bought = seeded("page-one-bought", ALDRIC_ID);
    let before = load_saved_character_at_root(&bought).expect("the seed loads");
    adjust_character_money_at_root(&bought, 1_000_000).expect("funds for the Market");
    for (category, name) in [(MarketCategory::Weapon, "Dagger"), (MarketCategory::MagicItem, "Ring of Protection +1")] {
        // The key the Market's row hands the purchase, as the equipment screen does.
        let shelf = list_market(MarketFilter { category, name_contains: Some(name.to_owned()), book: None }).entries;
        let row = shelf.iter().find(|row| row.entry.name == name && row.entry.cost_gp.is_some()).unwrap_or_else(|| panic!("the Market sells {name}"));
        let response = purchase_equipment_priced_at_root(&bought, &row.entry.key, ActiveState::EquippedActive, AT, PriceMode::Standard).expect("the purchase runs");
        assert!(matches!(response, PurchaseEquipmentResponse::Purchased { .. }), "{name} is bought: {response:?}");
        // A purchase lands Carried (SD-41 `decisions.md §10`); worn by a move.
        crate::character_hub::set_equipment_active_state_at_root(&bought, &row.entry.key, ActiveState::EquippedActive, AT).expect("worn");
    }
    let after = load_saved_character_at_root(&bought).expect("the bought character loads");
    assert_eq!(after.weapon_damage.len(), before.weapon_damage.len() + 1, "the dagger is a second weapon in hand");
    assert_eq!(
        after.corpus_derived.equipment_effects.armor_class_delta,
        before.corpus_derived.equipment_effects.armor_class_delta + 1,
        "the worn ring adds its +1"
    );

    let unranked = seeded("page-one-no-ranks", ALDRIC_ID);
    let mut envelope = SavedCharacterStore::load(&unranked).expect("the seed's envelope loads");
    assert!(envelope.character_input.chosen.skill_allocations.iter().any(|allocation| allocation.ranks > 0), "the seed holds ranks to take away");
    envelope.character_input.chosen.skill_allocations.clear();
    SavedCharacterStore::save(&envelope, &unranked).expect("the unranked character saves");
    let loaded = load_saved_character_at_root(&unranked).expect("the unranked character loads");
    assert!(loaded.skill_allocations.iter().all(|allocation| allocation.ranks == 0), "no skill holds a rank");

    let elowen = seeded("page-one-population-elowen", ELOWEN_ID);
    for (tag, root) in [("bought dagger and ring", &bought), ("no ranks", &unranked), ("elowen", &elowen)] {
        for paper in [Paper::Letter, Paper::A4] {
            let printed = PrintRequest { paper, ..request(false, false, false) };
            let document = sheet_document_at_root(root, &printed).expect("the document builds");
            let weapons = document.blocks.iter().find(|block| block.id == "weapons").expect("the Weapons block");
            if tag == "bought dagger and ring" {
                assert!(weapons.rows.iter().any(|line| line.label.contains("Dagger")), "{tag}: the dagger prints a weapon line: {:?}", weapons.rows);
            }
            assert_page_one_whole(&format!("{tag} {paper:?}"), &document, &render(root, &printed));
        }
    }
}

/// E2.4 (`decisions.md §23.2` new SD-b, §23.5): page 1's overflow rule. A Dwarf (Aldric with his
/// race saved as `race:dwarf`: Hardy, Bravery and Stability in the Conditional Bonuses box, E2.20)
/// under each stress alone and all at once: six weapon lines, ten more lines in the Conditional
/// Bonuses box (the notes case, `decisions.md §24.4`), a 40-character name, three campaigns.
/// On Letter and A4, Typst diagnostics 0, and:
/// - no page-1 block leaves page 1: each of the twelve `PAGE_ONE_BLOCKS` prints its heading and first
///   words before page 1's footer;
/// - every line prints: each weapon line, conditional bonus, skill line, the name and each campaign
///   is on page 1, or on page 2 after its block's `<heading> (continued)`;
/// - a continuation opens page 2 (nothing else of page 1 ran over), and all four at once on Letter
///   needs one (the rule fires).
#[test]
#[ignore = "slow"]
fn print_pf_blocks_page_one_lists_continue_on_page_two_and_no_block_leaves() {
    use crate::print::model::{SheetDocument, SheetRow};
    use crate::print::print_golden::{block_anchor, page_one, PAGE_ONE_BLOCKS};
    use codex::saved_character::local_store::SavedCharacterStore;
    const NAME: &str = "Aldric Stonehammer of the Western Marche";
    assert_eq!(NAME.chars().count(), 40, "the long name is 40 characters");
    let unspaced = |text: &str| text.chars().filter(|c| !c.is_whitespace()).collect::<String>();

    let root = seeded("overflow-dwarf", ALDRIC_ID);
    let mut envelope = SavedCharacterStore::load(&root).expect("the seed's envelope loads");
    envelope.character_input.chosen.race_id = "race:dwarf".to_owned();
    SavedCharacterStore::save(&envelope, &root).expect("the dwarf saves");
    let three_campaigns: Vec<CampaignNote> = ["Rise of the Runelords", "Curse of the Crimson Throne", "Second Darkness"]
        .into_iter()
        .map(|name| CampaignNote { name: name.to_owned(), description: String::new() })
        .collect();

    let block = |document: &mut SheetDocument, id: &str| -> usize {
        document.blocks.iter().position(|block| block.id == id).unwrap_or_else(|| panic!("the {id} block"))
    };
    let six_weapons = |document: &mut SheetDocument| {
        let at = block(document, "weapons");
        let weapons = &mut document.blocks[at];
        let line = weapons.rows[1].clone();
        let lines = (1..=6).map(|n| SheetRow { label: format!("{} {n}", line.label), ..line.clone() });
        weapons.rows.splice(1..2, lines);
    };
    let ten_conditional = |document: &mut SheetDocument| {
        let at = block(document, "conditionalBonuses");
        let lines = (1..=10).map(|n| SheetRow::new("Skills", [format!("Probe feat {n:02} on Perception: +2 when the stress test says so")]));
        document.blocks[at].rows.extend(lines);
    };
    let long_name = |document: &mut SheetDocument| {
        document.title = NAME.to_owned();
        let at = block(document, "nameCampaign");
        document.blocks[at].rows[0].values[0] = NAME.to_owned();
    };
    type Stress<'a> = &'a dyn Fn(&mut SheetDocument);
    let shapes: [(&str, bool, &[Stress]); 6] = [
        ("dwarf", false, &[]),
        ("six weapons", false, &[&six_weapons]),
        ("ten conditional lines", false, &[&ten_conditional]),
        ("40-character name", false, &[&long_name]),
        ("three campaigns", true, &[]),
        ("all at once", true, &[&six_weapons, &ten_conditional, &long_name]),
    ];
    for (shape, with_campaigns, stresses) in shapes {
        for paper in [Paper::Letter, Paper::A4] {
            let tag = format!("{shape} {paper:?}");
            let campaigns = if with_campaigns { three_campaigns.clone() } else { Vec::new() };
            let mut document = sheet_document_at_root(&root, &PrintRequest { paper, campaigns, ..request(false, false, false) }).expect("the document builds");
            for stress in stresses {
                stress(&mut document);
            }
            let typeset = crate::print::typst::typeset(&document).expect("the stressed sheet typesets");
            assert!(typeset.warnings.is_empty(), "{tag}: Typst reports no diagnostics: {:?}", typeset.warnings);
            if let Ok(out) = std::env::var("PRINT_PF_BLOCKS_OUT") {
                std::fs::create_dir_all(&out).expect("the output dir is creatable");
                std::fs::write(Path::new(&out).join(format!("overflow-{}-{paper:?}.pdf", shape.replace(' ', "-"))), &typeset.pdf).expect("the PDF writes");
            }
            let text = pdf_text(&typeset.pdf);
            let pages = page_count(&typeset.pdf);
            let one = page_one(&text, &document.title, pages).unwrap_or_else(|| panic!("{tag}: page 1's footer prints: {text}"));
            let first = unspaced(one);
            for block_id in PAGE_ONE_BLOCKS {
                let block = document.blocks.iter().find(|block| block.id == block_id).unwrap_or_else(|| panic!("{tag}: the {block_id} block"));
                assert!(first.contains(&block_anchor(block)), "{tag}: no block leaves page 1: page 1 holds {:?}; page 1 reads: {one}", block.heading);
            }
            let (_, after) = text[one.len()..].split_once(&format!("page 1 of {pages}")).unwrap_or_else(|| panic!("{tag}: page 1's footer"));
            let second = unspaced(after.split_once(" page 2 of ").map_or(after, |(page, _)| page));

            // Every line of page 1's lists, by the block that prints it.
            let mut lines: Vec<(&str, String)> = Vec::new();
            for block in &document.blocks {
                let listed: Vec<String> = match block.id {
                    "weapons" => block.rows.iter().skip(1).map(|row| row.label.clone()).collect(),
                    "conditionalBonuses" => block.rows.iter().map(|row| format!("{}: {}", row.label, row.values[0])).collect(),
                    // Each skill line by its name, then each line under the column.
                    "skills" => block.rows.iter().flat_map(|row| if row.values.iter().all(|value| value.is_empty()) { row.notes.clone() } else { vec![row.label.clone()] }).collect(),
                    "nameCampaign" => block.rows.iter().flat_map(|row| row.values.clone()).filter(|value| !value.is_empty()).collect(),
                    _ => continue,
                };
                lines.extend(listed.into_iter().map(|line| (block.heading.as_str(), line)));
            }
            let mut continued = 0;
            for (heading, line) in &lines {
                let line = unspaced(line);
                if first.contains(&line) {
                    continue;
                }
                let head = unspaced(&format!("{heading} (continued)"));
                let at = second.find(&head).unwrap_or_else(|| panic!("{tag}: `{line}` is not on page 1, so page 2 holds `{heading} (continued)`; page 2 reads: {second}"));
                assert!(second[at..].contains(&line), "{tag}: `{line}` prints under `{heading} (continued)`; page 2 reads: {second}");
                continued += 1;
            }
            if continued == 0 {
                assert!(second.starts_with(&unspaced("Abilities and Feats")), "{tag}: nothing continues, page 2 opens the Abilities and Feats section; page 2 reads: {second}");
            } else {
                let opens = document.blocks.iter().any(|block| second.starts_with(&unspaced(&format!("{} (continued)", block.heading))));
                assert!(opens, "{tag}: page 2 opens with a continuation; page 2 reads: {second}");
            }
            if shape == "all at once" && matches!(paper, Paper::Letter) {
                assert!(continued > 0, "{tag}: page 1 cannot hold every line at once, so a list continues on page 2");
            }
        }
    }
}

/// A 2 x 1 RGB PNG: the smallest real portrait a test can save (`save_character_portrait` writes
/// the PNG bytes it is sent to `portrait.png` in the character's directory).
const TEST_PORTRAIT_PNG: [u8; 70] = [
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00,
    0x01, 0x08, 0x02, 0x00, 0x00, 0x00, 0x7b, 0x40, 0xe8, 0xdd, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9c, 0x63, 0x68, 0x70,
    0x50, 0x00, 0x22, 0x00, 0x06, 0xe7, 0x01, 0xc1, 0x53, 0x8c, 0x54, 0x83, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60,
    0x82,
];

/// How many image objects the PDF holds (each stream whose `/Subtype` is `/Image`).
fn image_objects(pdf: &[u8]) -> usize {
    let document = lopdf::Document::load_mem(pdf).expect("the PDF parses");
    document
        .objects
        .values()
        .filter(|object| match object {
            lopdf::Object::Stream(stream) => matches!(stream.dict.get(b"Subtype"), Ok(lopdf::Object::Name(name)) if name == b"Image"),
            _ => false,
        })
        .count()
}

/// Page 1's text (everything before its footer) for `root` printed on `paper` with `campaigns`.
fn page_one_text(root: &Path, paper: Paper, campaigns: Vec<CampaignNote>) -> (crate::print::model::SheetDocument, String, Vec<u8>) {
    let printed = PrintRequest { paper, campaigns, ..request(false, false, false) };
    let document = sheet_document_at_root(root, &printed).expect("the document builds");
    let pdf = render(root, &printed);
    let text = pdf_text(&pdf);
    let one = crate::print::print_golden::page_one(&text, &document.title, page_count(&pdf))
        .unwrap_or_else(|| panic!("page 1's footer prints: {text}"))
        .to_owned();
    (document, one, pdf)
}

/// E2.5 (`decisions.md §23.1` items 1, 2): page 1 opens with the portrait box and the Character
/// Name and Campaign fields, with no title above them; the name prints once on page 1 (the footer
/// keeps it, §23.6 Q4); the Identity block has left page 1 (for the Bio section, E2.23). Letter and A4.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_page_one_opens_with_the_portrait_and_name_campaign() {
    let root = seeded("header-no-portrait", ALDRIC_ID);
    for paper in [Paper::Letter, Paper::A4] {
        let (document, one, _) = page_one_text(&root, paper, Vec::new());
        let name = document.title.clone();
        // E2.18: the portrait's cell is two rows tall, so the PDF's text reads it after the name row.
        assert!(one.starts_with("Character Name"), "{paper:?}: page 1's text opens with the name row: {one}");
        assert_in_order(&one, &["Character Name", &name, "Campaign"]);
        assert_eq!(one.matches(name.as_str()).count(), 1, "{paper:?}: the name prints once on page 1: {one}");
        assert!(!one.contains("Identity"), "{paper:?}: page 1 holds no Identity block: {one}");
        let ids: Vec<&str> = document.blocks.iter().map(|block| block.id).collect();
        assert_eq!(&ids[..2], ["portrait", "nameCampaign"], "{paper:?}: the top band's blocks lead the sheet (no Languages line, it prints in the Bio section)");
        let next = document.blocks.iter().position(|block| block.new_page).expect("a block opens page 2");
        assert!(document.blocks[..next].iter().all(|block| block.id != "characterDetails"), "{paper:?}: the details print in the Bio section only, never on page 1");
    }
}

/// The width and height of every image the PDF holds (each stream whose `/Subtype` is `/Image`).
fn image_sizes(pdf: &[u8]) -> Vec<(i64, i64)> {
    let document = lopdf::Document::load_mem(pdf).expect("the PDF parses");
    let int = |dict: &lopdf::Dictionary, key: &[u8]| dict.get(key).and_then(|value| value.as_i64()).expect("an image states its size");
    document
        .objects
        .values()
        .filter_map(|object| match object {
            lopdf::Object::Stream(stream) if matches!(stream.dict.get(b"Subtype"), Ok(lopdf::Object::Name(name)) if name == b"Image") => {
                Some((int(&stream.dict, b"Width"), int(&stream.dict, b"Height")))
            }
            _ => None,
        })
        .collect()
}

/// A PNG file's width and height, from its IHDR header.
fn png_size(png: &[u8]) -> (i64, i64) {
    assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n", "a PNG file");
    let be = |at: usize| i64::from(u32::from_be_bytes([png[at], png[at + 1], png[at + 2], png[at + 3]]));
    (be(16), be(20))
}

/// SD-41 E4.4 (`decisions.md §34` (7)): a saved `portrait.png` prints inside page 1's portrait box
/// (the one image in the PDF is the portrait's 2 x 1 pixels, not the logo) and the word "portrait"
/// prints nowhere on page 1; an unreadable one never fails the print: the box prints without it
/// and the render's warnings name the file. Letter and A4.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_page1_portrait_prints_the_stored_image() {
    let root = seeded("page1-portrait", ALDRIC_ID);
    std::fs::write(root.join("portrait.png"), TEST_PORTRAIT_PNG).expect("the portrait saves");
    for paper in [Paper::Letter, Paper::A4] {
        let (_, one, pdf) = page_one_text(&root, paper, Vec::new());
        assert_eq!(image_sizes(&pdf), vec![png_size(&TEST_PORTRAIT_PNG)], "{paper:?}: the saved portrait is the one image printed");
        assert!(!one.to_lowercase().contains("portrait"), "{paper:?}: the word never prints on page 1: {one}");
        if let Ok(out) = std::env::var("PRINT_PF_BLOCKS_OUT") {
            std::fs::create_dir_all(&out).expect("the output dir is creatable");
            std::fs::write(Path::new(&out).join(format!("aldric-portrait-page1-{paper:?}.pdf")), &pdf).expect("the PDF writes");
        }
    }
    std::fs::write(root.join("portrait.png"), b"not a png").expect("the broken portrait writes");
    let rendered = render_sheet_pdf_at_root(&root, &request(false, false, false)).expect("an unreadable portrait never fails the print");
    assert_eq!(image_objects(&rendered.pdf), 0, "the unreadable portrait is left out");
    assert!(
        rendered.warnings.iter().any(|warning| warning.contains("portrait.png")),
        "the warnings name the unreadable file: {:?}",
        rendered.warnings
    );
}

/// SD-41 E4.4 (`decisions.md §34` (7), §35 Q10): with no portrait saved, page 1's portrait box
/// prints the Pathfinder logo (`resources/print/logos/pf1e.png`, the one image in the PDF) and
/// never the word "portrait". Letter and A4.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_page1_no_portrait_prints_the_system_logo_never_the_word() {
    let root = seeded("page1-no-portrait", ALDRIC_ID);
    let logo = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("resources/print/logos/pf1e.png")).unwrap_or_default();
    assert!(!logo.is_empty(), "the Pathfinder logo is bundled at resources/print/logos/pf1e.png");
    for paper in [Paper::Letter, Paper::A4] {
        let (_, one, pdf) = page_one_text(&root, paper, Vec::new());
        assert_eq!(image_sizes(&pdf), vec![png_size(&logo)], "{paper:?}: the system logo is the one image printed");
        assert!(!one.to_lowercase().contains("portrait"), "{paper:?}: the word never prints on page 1: {one}");
        if let Ok(out) = std::env::var("PRINT_PF_BLOCKS_OUT") {
            std::fs::create_dir_all(&out).expect("the output dir is creatable");
            std::fs::write(Path::new(&out).join(format!("aldric-no-portrait-page1-{paper:?}.pdf")), &pdf).expect("the PDF writes");
        }
    }
}

/// E2.5 (`decisions.md §23.1` item 2): the Campaign field prints the names of the campaigns the
/// request carries, joined by ", "; with none, a blank write-in line under the label, never a dash.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_campaign_prints_names_or_a_blank_line() {
    let root = seeded("header-campaigns", ALDRIC_ID);
    let campaigns = vec![
        CampaignNote { name: "Rise of the Runelords".to_owned(), description: "Sandpoint.".to_owned() },
        CampaignNote { name: "Kingmaker".to_owned(), description: String::new() },
    ];
    let (document, one, _) = page_one_text(&root, Paper::Letter, campaigns);
    assert!(one.contains("Campaign Rise of the Runelords, Kingmaker"), "the campaigns' names, joined: {one}");
    assert!(!one.contains("Sandpoint"), "a campaign's description is not page 1's: {one}");
    let header = document.blocks.iter().find(|block| block.id == "nameCampaign").expect("the nameCampaign block");
    assert_eq!(header.rows.last().map(|row| row.values.clone()), Some(vec!["Rise of the Runelords, Kingmaker".to_owned()]));

    let (document, one, _) = page_one_text(&root, Paper::Letter, Vec::new());
    let header = document.blocks.iter().find(|block| block.id == "nameCampaign").expect("the nameCampaign block");
    assert_eq!(header.rows.last().map(|row| (row.label.clone(), row.values.clone())), Some(("Campaign".to_owned(), vec![String::new()])), "no campaign: a write-in cell");
    let campaign = &one[one.find("Campaign").expect("the Campaign label prints")..];
    assert!(!campaign.starts_with("Campaign —") && !campaign.starts_with("Campaign -"), "no campaign prints no dash: {campaign}");
}

/// The square block's text in the PDF: from its heading to the Abilities block after it.
fn square_text(text: &str) -> &str {
    let from = text.find("Hit Points").expect("the square block prints");
    &text[from..from + text[from..].find("Abilities").expect("the Abilities block follows the square block")]
}

/// E2.9 (`decisions.md §23.1` item 3a, §23.3): one `squareBlock` replaces page 1's Hit Points and
/// Initiative blocks: Hit Points (max, the current and nonlethal write-ins), Initiative (the total
/// only), Encumbrance (Light / Medium / Heavy limits, carried, remaining, gear value, the load's
/// name) and Conditions (the `custom.json` conditions the screen shows, else a write-in). Every
/// number is the load response's field, formatted.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_square_block_prints_hp_initiative_encumbrance_and_conditions() {
    use super::pounds;
    let root = seeded("square-aldric", ALDRIC_ID);
    let loaded = load_saved_character_at_root(&root).expect("Aldric loads");
    let row = |id: &str| loaded.explanations.iter().find(|row| row.id == id).unwrap_or_else(|| panic!("the {id} row")).value;
    let signed = |n: i16| if n >= 0 { format!("+{n}") } else { n.to_string() };
    let load = &loaded.corpus_derived.encumbrance;
    assert_eq!(load.level, "Light", "Aldric carries a light load");
    let encumbrance = vec![
        pounds(load.light_max_lbs),
        pounds(load.medium_max_lbs),
        pounds(load.heavy_max_lbs),
        pounds(load.total_carried_weight_lbs),
        pounds(load.remaining_lbs),
        format!("{} gp", super::trim_number(load.total_carried_cost_gp)),
        "Light Load".to_owned(),
    ];
    let square = |root: &Path| {
        let document = sheet_document_at_root(root, &request(false, false, false)).expect("the document builds");
        for retired in ["hitPoints", "initiative"] {
            assert!(document.blocks.iter().all(|block| block.id != retired), "no `{retired}` block is left on the sheet");
        }
        document.blocks.iter().find(|block| block.id == "squareBlock").expect("the squareBlock prints").clone()
    };
    // A row's cells, without the padding `SheetBlock::new` adds to match the widest row.
    let cells = |block: &crate::print::model::SheetBlock, label: &str| {
        let mut values = block.rows.iter().find(|row| row.label == label).unwrap_or_else(|| panic!("the square block prints `{label}`: {:?}", block.rows)).values.clone();
        while values.last().is_some_and(String::is_empty) {
            values.pop();
        }
        values
    };

    let block = square(&root);
    assert_eq!(block.look.name(), "square-block", "the square block prints in its own look");
    assert_eq!(cells(&block, "Max"), vec![row("hit_points.max").to_string()], "Max is hit_points.max");
    assert_eq!(cells(&block, "Current"), Vec::<String>::new(), "Current is the pencil's");
    assert_eq!(cells(&block, "Nonlethal"), Vec::<String>::new(), "Nonlethal is the pencil's");
    assert_eq!(cells(&block, "Initiative"), vec![signed(row("initiative.total"))], "Initiative is the total only");
    assert_eq!(cells(&block, "Encumbrance"), encumbrance, "each encumbrance cell is the response's field");
    assert_eq!(cells(&block, "Conditions"), Vec::<String>::new(), "no condition saved: a write-in box");
    let text = pdf_text(&render(&root, &request(false, false, false)));
    let printed = square_text(&text);
    for piece in ["Initiative", "Encumbrance", "Conditions"].into_iter().map(str::to_owned).chain(encumbrance.iter().cloned()).chain([row("hit_points.max").to_string()]) {
        assert!(printed.contains(&piece), "the square block prints `{piece}`: {printed}");
    }

    let mut custom = load_character_custom_at_root(&root).unwrap_or_default();
    custom.conditions = vec!["Shaken".to_owned()];
    save_character_custom_at_root(&root, &custom, AT).expect("the condition saves");
    assert_eq!(cells(&square(&root), "Conditions"), vec!["Shaken".to_owned()], "the saved condition fills the box");
    let text = pdf_text(&render(&root, &request(false, false, false)));
    let printed = square_text(&text);
    assert!(printed[printed.find("Conditions").expect("Conditions")..].contains("Shaken"), "Shaken prints in the Conditions box: {printed}");
}

/// E2.9, re-pinned by E2.20 (`decisions.md §24.3.4`): the square block prints no notes, no notes
/// captions and no blank notes lines; the engine's hit point and initiative notes (E2.6's
/// `conditionalNotes`) print in the Conditional Bonuses box, each `<what>: label: value condition`.
/// Aldric as seeded holds none; saved as a 3rd-level gunslinger (Gunslinger Initiative, UC p.11) he
/// prints that note in the box under `Initiative`, on Letter page 1.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_square_block_prints_the_engine_notes() {
    use codex::saved_character::local_store::SavedCharacterStore;
    let document_of = |root: &Path| sheet_document_at_root(root, &request(false, false, false)).expect("the document builds");
    let block = |document: &crate::print::model::SheetDocument, id: &str| document.blocks.iter().find(|block| block.id == id).unwrap_or_else(|| panic!("the {id} block")).clone();

    let plain = seeded("square-notes-aldric", ALDRIC_ID);
    let loaded = load_saved_character_at_root(&plain).expect("Aldric loads");
    assert!(loaded.conditional_notes.hit_points.is_empty() && loaded.conditional_notes.initiative.is_empty(), "Aldric holds no HP or initiative note");
    let square = block(&document_of(&plain), "squareBlock");
    assert!(square.rows.iter().all(|row| row.notes.is_empty()), "the square block carries no notes: {:?}", square.rows);
    let text = pdf_text(&render(&plain, &request(false, false, false)));
    for retired in ["Hit point notes", "Initiative notes", "Encumbrance notes"] {
        assert!(!square_text(&text).contains(retired), "no `{retired}` under the square block: {}", square_text(&text));
    }

    let veteran = seeded("square-notes-veteran", ALDRIC_ID);
    let mut envelope = SavedCharacterStore::load(&veteran).expect("the seed's envelope loads");
    // A 3rd-level gunslinger: Gunslinger Initiative (UC p.11) is the engine's initiative note. (Veteran
    // of Battle's +1 is a bonus, not a note, now that its prerequisite is read.)
    envelope.character_input.chosen.class_levels = vec![codex::rules_core::character_input::CharacterClassLevel { class_id: "class:gunslinger".to_owned(), level: 3 }];
    envelope.character_input.chosen.selected_choices.extend(codex::rules_core::class_seeds::canonical_seeds_for("gunslinger", 3).0);
    SavedCharacterStore::save(&envelope, &veteran).expect("the class saves");
    let loaded = load_saved_character_at_root(&veteran).expect("the veteran loads");
    let note = loaded
        .conditional_notes
        .initiative
        .iter()
        // The record's bonus is its `#bonus0` line since its special ability splits into its printed line and its bonus.
        .find(|note| note.rule_id.split('#').next() == Some("ultimate_combat:class_feature:gunslinger_gunslinger_initiative"))
        .unwrap_or_else(|| panic!("E2.6's initiative fixture lands in `initiative`: {:?}", loaded.conditional_notes));
    let words = format!("{}: {} {}", note.label, note.value, note.condition);
    let document = document_of(&veteran);
    assert!(block(&document, "squareBlock").rows.iter().all(|row| row.notes.is_empty()), "the note leaves the square block");
    let boxed = block(&document, "conditionalBonuses");
    assert!(boxed.rows.iter().any(|row| row.label == "Initiative" && row.values == vec![words.clone()]), "the note, in the engine's words, under Initiative: {:?}", boxed.rows);
    let letter = PrintRequest { paper: Paper::Letter, ..request(false, false, false) };
    let pdf = render(&veteran, &letter);
    // For a reader's own look: the veteran's page 1, with Shaken saved too, when asked for.
    if let Ok(out) = std::env::var("PRINT_PF_BLOCKS_OUT") {
        let mut custom = load_character_custom_at_root(&veteran).unwrap_or_default();
        custom.conditions = vec!["Shaken".to_owned(), "Fatigued".to_owned()];
        save_character_custom_at_root(&veteran, &custom, AT).expect("the conditions save");
        std::fs::create_dir_all(&out).expect("the output dir is creatable");
        std::fs::write(Path::new(&out).join("veteran-shaken-letter.pdf"), render(&veteran, &letter)).expect("the PDF writes");
    }
    let text = pdf_text(&pdf);
    let one = crate::print::print_golden::page_one(&text, &document.title, page_count(&pdf)).expect("page 1's footer");
    let boxed = &one[one.find("Conditional Bonuses").expect("the box prints on page 1")..];
    assert!(boxed.contains(&format!("Initiative: {words}")), "`Initiative: {words}` prints in the box: {boxed}");
}

/// How often `token` prints as a word of its own in `text` (split on whitespace).
fn word_count(text: &str, token: &str) -> usize {
    text.split_whitespace().filter(|word| *word == token).count()
}

/// E2.10 (`decisions.md §23.1` items 3b, 4; §23.3): page 1 prints totals only. On Letter and A4,
/// page 1's text holds none of the breakdown captions (`Temp`, `Base`, `Str`, `Enh.`, `Thr.`,
/// `Wield`) beyond what the blocks E2.10 does not own print as their own words (the Attack box's
/// `Base Attack Bonus`; the Skills' key abilities, E2.11's); the Abilities print score + modifier,
/// the saves their totals, and each weapon line reads `<name> <attack> <damage total> <critical>`
/// from the engine rows (`combat.weapon_attack_bonus.<weapon>`, `combat.weapon_damage_total.<weapon>`).
#[test]
#[ignore = "slow"]
fn print_pf_blocks_page_one_prints_totals_only() {
    let signed = |n: i16| if n >= 0 { format!("+{n}") } else { n.to_string() };
    const CAPTIONS: [&str; 8] = ["Temp", "Base", "Str", "Enh.", "Thr.", "Wield", "Dice", "Dmg"];
    for (tag, id) in [("totals-aldric", ALDRIC_ID), ("totals-elowen", ELOWEN_ID)] {
        let root = seeded(tag, id);
        let loaded = load_saved_character_at_root(&root).expect("the seed loads");
        let row = |id: &str| loaded.explanations.iter().find(|row| row.id == id).unwrap_or_else(|| panic!("{tag}: the {id} row"));
        for paper in [Paper::Letter, Paper::A4] {
            let (document, one, _) = page_one_text(&root, paper, Vec::new());
            // Each caption's words in the page-1 blocks E2.10 does not own, as the document holds them.
            let elsewhere = |token: &str| {
                use crate::print::print_golden::PAGE_ONE_BLOCKS;
                document
                    .blocks
                    .iter()
                    .filter(|block| PAGE_ONE_BLOCKS.contains(&block.id) && !["abilities", "saves", "weapons"].contains(&block.id))
                    .flat_map(|block| std::iter::once(&block.heading).chain(block.rows.iter().flat_map(|r| std::iter::once(&r.label).chain(&r.values).chain(&r.notes))))
                    .map(|piece| word_count(piece, token))
                    .sum::<usize>()
            };
            for caption in CAPTIONS {
                assert_eq!(word_count(&one, caption), elsewhere(caption), "{tag} {paper:?}: page 1 prints no `{caption}` caption: {one}");
            }
            let block = |id: &str| document.blocks.iter().find(|block| block.id == id).unwrap_or_else(|| panic!("{tag}: the {id} block")).clone();
            assert!(block("abilities").rows.iter().all(|r| r.values.len() == 2), "{tag}: an ability prints score + modifier: {:?}", block("abilities").rows);
            assert!(block("saves").rows.iter().all(|r| r.values.len() == 1), "{tag}: a save prints its total: {:?}", block("saves").rows);
            for weapon in &loaded.weapon_damage {
                let key = weapon.weapon_record_key.as_deref().expect("the seed's weapon resolves");
                let slug: String = key.strip_suffix(" (Base)").unwrap_or(key).chars().filter(char::is_ascii_alphanumeric).map(|c| c.to_ascii_lowercase()).collect();
                let dice = weapon.base_dice.as_ref().map(|dice| format!("{}d{}", dice.count, dice.die_size)).expect("the seed's weapon has dice");
                let total = row(&format!("combat.weapon_damage_total.{slug}")).value;
                let damage = if total == 0 { dice } else { format!("{dice}{}", signed(total)) };
                let [low, high] = weapon.critical_threat_range.expect("a threat range");
                let critical = format!("{}/x{}", if low == high { low.to_string() } else { format!("{low}-{high}") }, weapon.critical_multiplier.expect("a multiplier"));
                let name = key.strip_suffix(" (Base)").unwrap_or(key);
                // The line's marks (SD-41 E4.1, `decisions.md §9, §22`): carried, nonlethal.
                let name = format!("{name}{}{}", if weapon.in_hand { "" } else { " (carried)" }, if weapon.nonlethal { " (nonlethal)" } else { "" });
                let line = format!("{name} {} {damage} {critical}", signed(row(&format!("combat.weapon_attack_bonus.{slug}")).value));
                assert!(one.contains(&line), "{tag} {paper:?}: the weapon line reads `{line}`: {one}");
            }
        }
    }
}

/// E2.10, re-pinned by E2.20 (`decisions.md §24.3.4–5`): the Saving Throws print their three
/// totals and no note; each save's notes print in the Conditional Bonuses box, a note the rules give
/// all three saves once under `Saves`. A Dwarf (Aldric with his race saved as `race:dwarf`): Hardy's
/// words (CRB p.21) print once in the box under `Saves`; Bravery (CRB p.55, Will alone) under `Will`.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_save_notes_print_under_the_saves() {
    use codex::saved_character::local_store::SavedCharacterStore;
    let root = seeded("save-notes-dwarf", ALDRIC_ID);
    let mut envelope = SavedCharacterStore::load(&root).expect("the seed's envelope loads");
    envelope.character_input.chosen.race_id = "race:dwarf".to_owned();
    SavedCharacterStore::save(&envelope, &root).expect("the dwarf saves");
    let loaded = load_saved_character_at_root(&root).expect("the dwarf loads");
    let notes = &loaded.conditional_notes;
    let hardy = notes.fortitude.iter().find(|note| note.label == "Hardy").unwrap_or_else(|| panic!("Hardy lands under Fortitude: {notes:?}"));
    for list in [&notes.reflex, &notes.will] {
        assert!(list.iter().any(|note| note.rule_id == hardy.rule_id), "Hardy lands under each save: {notes:?}");
    }
    let hardy_words = format!("Saves: {}", box_words(hardy));
    let bravery = notes.will.iter().find(|note| note.label == "Bravery").expect("Bravery lands under Will");
    let bravery_words = format!("Will: {}", box_words(bravery));

    let document = sheet_document_at_root(&root, &request(false, false, false)).expect("the document builds");
    let saves = document.blocks.iter().find(|block| block.id == "saves").expect("the saves block");
    assert!(saves.rows.iter().all(|row| row.notes.is_empty()), "the saves carry no notes: {:?}", saves.rows);
    let boxed = document.blocks.iter().find(|block| block.id == "conditionalBonuses").expect("the box");
    let printed: Vec<String> = boxed.rows.iter().map(|row| format!("{}: {}", row.label, row.values[0])).collect();
    assert_eq!(printed.iter().filter(|line| **line == hardy_words).count(), 1, "Hardy prints once: {printed:?}");
    assert!(printed.contains(&bravery_words), "Bravery prints: {printed:?}");
    for paper in [Paper::Letter, Paper::A4] {
        let (_, one, _) = page_one_text(&root, paper, Vec::new());
        let saves_text = &one[one.find("Saving Throws").expect("the saves print")..one.find("Conditional Bonuses").expect("the box prints")];
        assert!(!saves_text.contains("Hardy") && !saves_text.contains("Bravery"), "{paper:?}: no note under the saves: {saves_text}");
        assert_eq!(one.matches(&hardy_words).count(), 1, "{paper:?}: Hardy's words print once: {one}");
        assert!(one.contains(&bravery_words), "{paper:?}: Bravery's words print in the box: {one}");
    }
}

/// Page 1's text lines as the PDF holds them (before the first footer), each line's whitespace
/// folded: a name and a number on one line sit on one baseline. In-process, as `pdftotext -layout`
/// would read them, so the check needs no poppler on the test machine.
fn page_one_lines(pdf: &[u8]) -> Vec<String> {
    let raw = pdf_extract::extract_text_from_mem(pdf).expect("the PDF's text extracts");
    let one = &raw[..raw.find("page 1 of").unwrap_or_else(|| panic!("page 1's footer prints: {raw}"))];
    one.lines().map(|line| line.split_whitespace().collect::<Vec<_>>().join(" ")).filter(|line| !line.is_empty()).collect()
}

/// E2.11 (`decisions.md §23.1` item 3c; §23.3): the Skills print in ONE column, every Skills panel
/// row (`skill.total.<skill>`) on one line holding its name and signed total only: no class-skill
/// box, no `*` mark, no key ability, no ranks, no misc cell, no column captions for them. On Letter
/// and A4, for Aldric and Elowen, no name wraps at the page-1 width and none is shortened (each
/// fits). A Knowledge name shortens to `Know. (<Subject>)` only when the full name would wrap in its
/// cell (the look's `measure`): a probe narrows the column to 3 of the 12 and Knowledge
/// (Dungeoneering) shortens while Knowledge (Local), which fits, does not.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_skills_print_one_line_each_with_name_and_total() {
    use crate::print::model::Place;
    let signed = |n: i16| if n >= 0 { format!("+{n}") } else { n.to_string() };
    const ABILITIES: [&str; 6] = ["Str", "Dex", "Con", "Int", "Wis", "Cha"];
    for (tag, id) in [("skill-lines-aldric", ALDRIC_ID), ("skill-lines-elowen", ELOWEN_ID)] {
        let root = seeded(tag, id);
        let loaded = load_saved_character_at_root(&root).expect("the seed loads");
        let totals: Vec<_> = loaded.explanations.iter().filter(|row| row.id.starts_with("skill.total.")).collect();
        assert_eq!(totals.len(), 35, "{tag}: one total per Skills panel row");
        let names: Vec<String> = totals.iter().map(|row| super::skills::skill_name(row.id.strip_prefix("skill.total.").expect("a skill total"))).collect();
        for paper in [Paper::Letter, Paper::A4] {
            let (document, one, pdf) = page_one_text(&root, paper, Vec::new());
            let skills = document.blocks.iter().find(|block| block.id == "skills").expect("the Skills block");
            for (row, name) in totals.iter().zip(&names) {
                let line = skills.rows.iter().find(|line| &line.label == name).unwrap_or_else(|| panic!("{tag}: the `{name}` row"));
                assert_eq!(line.values, vec![signed(row.value)], "{tag}: `{name}` sends its signed total only");
            }
            let lines = page_one_lines(&pdf);
            for (row, name) in totals.iter().zip(&names) {
                let printed = format!("{name} {}", signed(row.value));
                let (line, at) = lines
                    .iter()
                    .find_map(|line| line.match_indices(&printed).map(|(at, _)| at).find(|at| *at == 0 || line[..*at].ends_with(' ')).map(|at| (line, at)))
                    .unwrap_or_else(|| panic!("{tag} {paper:?}: `{printed}` prints on one line of page 1: {lines:#?}"));
                let after = line[at + printed.len()..].trim_start();
                assert!(!ABILITIES.iter().any(|ability| after.starts_with(&format!("{ability} "))), "{tag} {paper:?}: no key-ability cell after `{printed}`: {line}");
                assert!(!line[..at].ends_with("X "), "{tag} {paper:?}: no class-skill mark before `{name}`: {line}");
                let others: Vec<&String> = names.iter().filter(|other| *other != name && line.contains(&**other)).collect();
                assert!(others.is_empty(), "{tag} {paper:?}: one column: `{name}`'s line holds no other skill {others:?}: {line}");
            }
            for name in &names {
                assert!(!one.contains(&format!("{name}*")), "{tag} {paper:?}: no armor-check mark after `{name}`: {one}");
            }
            for caption in ["Tot.", "Abil.", "Rk.", "key ability modifier", "class skill", "armor check penalty"] {
                assert!(!one.contains(caption), "{tag} {paper:?}: page 1 prints no `{caption}` caption: {one}");
            }
        }
    }

    // The probe: the same Skills in a column 3 of the 12 wide.
    let root = seeded("skill-lines-narrow", ALDRIC_ID);
    let loaded = load_saved_character_at_root(&root).expect("the seed loads");
    let total = |slug: &str| signed(loaded.explanations.iter().find(|row| row.id == format!("skill.total.{slug}")).expect("the total").value);
    let mut document = sheet_document_at_root(&root, &PrintRequest { paper: Paper::Letter, ..request(false, false, false) }).expect("the document builds");
    for block in &mut document.blocks {
        match block.id {
            "squareBlock" => block.place = Place::at(0, 9),
            "weapons" | "attack" | "saves" | "conditionalBonuses" | "resistances" => block.place = Place::under(0, 9),
            "abilities" => block.place = Place::at(9, 3),
            "skills" => block.place = Place::under(9, 3),
            _ => {}
        }
    }
    let typeset = crate::print::typst::typeset(&document).expect("the narrow probe typesets");
    assert!(typeset.warnings.is_empty(), "Typst reports no diagnostics: {:?}", typeset.warnings);
    let lines = page_one_lines(&typeset.pdf);
    let short = format!("Know. (Dungeoneering) {}", total("knowledge_dungeoneering"));
    assert!(lines.iter().any(|line| line.contains(&short)), "the narrow column shortens a Knowledge name that would wrap: `{short}`: {lines:#?}");
    let full = format!("Knowledge (Local) {}", total("knowledge_local"));
    assert!(lines.iter().any(|line| line.contains(&full)), "a Knowledge name that fits is never shortened: `{full}`: {lines:#?}");
}

/// E2.12 (`decisions.md §23.1` item 4, the AC exception): the Armor Class box prints its eight
/// parts (Armor, Shield, Dex, Size, Natural, Deflection, Misc, Dodge), each the value of E2.7's
/// `defense.armor_class.<part>` row (signed, `0` where the engine states 0) with that row behind
/// it (Show the math). For Aldric and Aldric wearing a Ring of Protection +1 bought at the Market,
/// on Letter and A4, the parts printed on page 1 add up, with 10, to the AC printed beside them;
/// the sum is made here, in the test, never in the print.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_armor_class_prints_every_part_from_the_engine() {
    use crate::character_hub::{adjust_character_money_at_root, purchase_equipment_priced_at_root, PriceMode, PurchaseEquipmentResponse};
    use crate::equipment_catalog::{list_market, MarketCategory, MarketFilter};
    use crate::print::model::Derivation;

    const PARTS: [(&str, &str); 8] = [
        ("Armor", "armor"),
        ("Shield", "shield"),
        ("Dex", "dexterity"),
        ("Size", "size"),
        ("Natural", "natural"),
        ("Deflection", "deflection"),
        ("Misc", "misc"),
        ("Dodge", "dodge"),
    ];
    let aldric = seeded("ac-parts-aldric", ALDRIC_ID);
    let ringed = seeded("ac-parts-ringed", ALDRIC_ID);
    adjust_character_money_at_root(&ringed, 1_000_000).expect("funds for the Market");
    let shelf = list_market(MarketFilter { category: MarketCategory::MagicItem, name_contains: Some("Ring of Protection +1".to_owned()), book: None }).entries;
    let ring = shelf.iter().find(|row| row.entry.name == "Ring of Protection +1" && row.entry.cost_gp.is_some()).expect("the Market sells the ring");
    let bought = purchase_equipment_priced_at_root(&ringed, &ring.entry.key, ActiveState::EquippedActive, AT, PriceMode::Standard).expect("the purchase runs");
    assert!(matches!(bought, PurchaseEquipmentResponse::Purchased { .. }), "the ring is bought: {bought:?}");
    // A purchase lands Carried (SD-41 `decisions.md §10`); worn by a move.
    crate::character_hub::set_equipment_active_state_at_root(&ringed, &ring.entry.key, ActiveState::EquippedActive, AT).expect("worn");

    let mut printed_acs = Vec::new();
    for (tag, root) in [("aldric", &aldric), ("aldric + ring", &ringed)] {
        let loaded = load_saved_character_at_root(root).expect("the character loads");
        let row = |id: &str| loaded.explanations.iter().find(|row| row.id == id).unwrap_or_else(|| panic!("{tag}: the {id} row"));
        let shown = |n: i16| if n == 0 { "0".to_owned() } else if n > 0 { format!("+{n}") } else { n.to_string() };
        for paper in [Paper::Letter, Paper::A4] {
            let (document, one, _) = page_one_text(root, paper, Vec::new());
            let block = document.blocks.iter().find(|block| block.id == "armorClass").expect("the Armor Class block");
            let ac = block.rows.iter().find(|line| line.label == "Armor Class").expect("the AC line").values[0].clone();
            let mut sum = 10;
            let mut printed = Vec::new();
            for (label, part) in PARTS {
                let id = format!("defense.armor_class.{part}");
                let line = block.rows.iter().find(|line| line.label == label).unwrap_or_else(|| panic!("{tag}: `{label}` prints"));
                assert_eq!(line.values, vec![shown(row(&id).value)], "{tag} {paper:?}: `{label}` prints the {id} row");
                assert_eq!(
                    line.derivation,
                    Some(vec![Derivation { source: format!("{id} = {}", row(&id).value), detail: row(&id).detail.clone() }]),
                    "{tag} {paper:?}: `{label}` has its row behind it"
                );
                printed.push(format!("{label} {}", line.values[0]));
                sum += line.values[0].parse::<i16>().expect("a printed part is a number");
            }
            let strip = printed.join(" ");
            assert!(one.contains(&strip), "{tag} {paper:?}: page 1 prints `{strip}`: {one}");
            // The AC's box prints just before the strip of its parts (pdf_extract's order).
            let at = one.find(&strip).expect("the strip prints");
            let before: Vec<&str> = one[..at].split_whitespace().rev().take(6).collect();
            assert!(before.contains(&ac.as_str()), "{tag} {paper:?}: the AC {ac} prints in the box above `{strip}`: {before:?}");
            assert_eq!(sum.to_string(), ac, "{tag} {paper:?}: 10 + the printed parts ({strip}) is the printed AC");
            printed_acs.push(sum);
        }
    }
    assert_eq!(printed_acs[2], printed_acs[0] + 1, "the worn ring prints one more AC, in Deflection");
}

/// The Bio box ticked on top of the first-time sections: the document, page 1's text and the whole
/// PDF's text, so a test can ask where a block prints.
fn bio_ticked_text(root: &Path, paper: Paper) -> (crate::print::model::SheetDocument, String, String) {
    let printed = PrintRequest { paper, ..request(false, false, true) };
    let document = sheet_document_at_root(root, &printed).expect("the document builds");
    let pdf = render(root, &printed);
    let text = pdf_text(&pdf);
    let one = crate::print::print_golden::page_one(&text, &document.title, page_count(&pdf)).unwrap_or_else(|| panic!("page 1's footer prints: {text}")).to_owned();
    (document, one, text)
}

/// The languages block prints in the Bio section (item 14; the operator's ruling Q-1): the load
/// response's `languages.known` as one comma list under the heading `Languages`, with no write-in
/// line, on the Bio page only. Page 1 holds no Languages; with the Bio box off (the default) no
/// languages print at all. Aldric the fighter, Elowen the wizard; Letter and A4.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_languages_print_a_comma_list_and_write_in_lines() {
    for (tag, id) in [("languages-aldric", ALDRIC_ID), ("languages-elowen", ELOWEN_ID)] {
        let root = seeded(tag, id);
        let loaded = load_saved_character_at_root(&root).expect("the seed loads");
        let known = loaded.languages.known.join(", ");
        assert!(known.contains("Common"), "{tag}: the engine's known list holds Common: {known}");
        for paper in [Paper::Letter, Paper::A4] {
            let (document, one, text) = bio_ticked_text(&root, paper);
            let block = document.blocks.iter().find(|block| block.id == "languages").unwrap_or_else(|| panic!("{tag} {paper:?}: a languages block prints with the Bio box ticked"));
            assert_eq!(block.heading, "Languages", "{tag} {paper:?}: the heading is the Skills panel's word");
            let values: Vec<&String> = block.rows.iter().flat_map(|row| &row.values).collect();
            assert_eq!(values, [&known], "{tag} {paper:?}: the comma list and no write-in line (E2.16, decisions.md §24.3.3)");
            assert!(!one.contains("Languages"), "{tag} {paper:?}: page 1 holds no Languages block: {one}");
            let bio = &text[text.find("Bio Languages").unwrap_or_else(|| panic!("{tag} {paper:?}: the Bio page prints: {text}"))..];
            let at = bio.find("Languages").unwrap_or_else(|| panic!("{tag} {paper:?}: the Bio page holds `Languages`: {bio}"));
            assert!(bio[at..].starts_with(&format!("Languages {known}")), "{tag} {paper:?}: the list prints under its heading: {}", &bio[at..]);
            assert!(!text.contains("bonus language"), "{tag} {paper:?}: no bonus-slot count prints: {text}");
            // The default print (Bio box off) carries no languages (Q-1).
            let (default_document, default_one, _) = page_one_text(&root, paper, Vec::new());
            assert!(default_document.blocks.iter().all(|block| block.id != "languages"), "{tag} {paper:?}: no languages block without the Bio box");
            assert!(!default_one.contains("Languages"), "{tag} {paper:?}: page 1 of a default print holds no Languages");
        }
    }
}

/// E2.16 (`decisions.md §24.3.3`), moved to the Bio section: Aldric with seven languages stored
/// through the bio save path (E2.27) prints every name after `Languages` on the Bio page, whole, on
/// Letter and A4: one comma list, no write-in row, no Typst warning (`render` asserts it).
#[test]
#[ignore = "slow"]
fn print_pf_blocks_seven_languages_print_whole_under_the_portrait() {
    let root = seeded("languages-seven", ALDRIC_ID);
    let seven = crate::print::print_proof::ALDRIC_SEVEN_LANGUAGES;
    let bio = CharacterBioDto { languages: seven.map(str::to_owned).to_vec(), ..load_character_bio_at_root(&root).expect("the bio loads") };
    save_character_bio_at_root(&root, &bio).expect("the seven languages save");
    assert_eq!(load_saved_character_at_root(&root).expect("Aldric loads").languages.known, seven, "the load response reads the stored list");
    for paper in [Paper::Letter, Paper::A4] {
        let (document, one, text) = bio_ticked_text(&root, paper);
        let block = document.blocks.iter().find(|block| block.id == "languages").unwrap_or_else(|| panic!("{paper:?}: a languages block prints"));
        let values: Vec<&String> = block.rows.iter().flat_map(|row| &row.values).collect();
        assert_eq!(values, [&seven.join(", ")], "{paper:?}: one comma list and no write-in row");
        assert!(!one.contains("Languages"), "{paper:?}: page 1 holds no Languages: {one}");
        let at = text.find("Languages").unwrap_or_else(|| panic!("{paper:?}: the Bio page holds `Languages`: {text}"));
        assert_in_order(&text[at..], &seven);
    }
}

/// E2.18 (`decisions.md §24.3.1`, the operator's round-2 grid): page 1 on Letter and A4, for Aldric
/// and Elowen. Row 1: the portrait (columns 0–2, two rows tall, the Languages under it) beside one
/// Character Name and Campaign block (3–11). Row 2 beside the portrait: the Armor Class boxes with
/// no "Armor Class" heading (3–8), then Speed (9–11). Then the left column (0–6): square block,
/// Weapons, Attack, Saving Throws stacked in one cell; the right column (7–11, one width): Abilities
/// then Skills. The page-1 text reads in that order and says "Armor Class" once (the AC box's label).
#[test]
#[ignore = "slow"]
fn print_pf_blocks_page_one_follows_the_round_two_grid() {
    let place = |x: u8, span: u8, under: bool, rows: u8| serde_json::json!({ "x": x, "span": span, "under": under, "row_span": rows });
    let grid = [
        ("portrait", place(0, 3, false, 2)),
        ("nameCampaign", place(3, 9, false, 1)),
        ("armorClass", place(3, 6, false, 1)),
        ("speed", place(9, 3, false, 1)),
        ("squareBlock", place(0, 7, false, 1)),
        ("weapons", place(0, 7, true, 1)),
        ("attack", place(0, 7, true, 1)),
        ("saves", place(0, 7, true, 1)),
        ("resistances", place(0, 7, true, 1)),
        ("conditionalBonuses", place(0, 7, true, 1)),
        ("abilities", place(7, 5, false, 1)),
        ("skills", place(7, 5, true, 1)),
    ];
    for (tag, id) in [("grid-aldric", ALDRIC_ID), ("grid-elowen", ELOWEN_ID)] {
        let root = seeded(tag, id);
        for paper in [Paper::Letter, Paper::A4] {
            let (document, one, _) = page_one_text(&root, paper, Vec::new());
            let placed: Vec<(&str, serde_json::Value)> =
                document.blocks.iter().take(grid.len()).map(|block| (block.id, serde_json::to_value(block.place).expect("a place serialises"))).collect();
            assert_eq!(placed, grid.to_vec(), "{tag} {paper:?}: page 1's blocks, in order, at their places on the round-2 grid");
            let ac = document.blocks.iter().find(|block| block.id == "armorClass").expect("the Armor Class block");
            assert_eq!(ac.heading, "", "{tag} {paper:?}: the AC block has no heading (§24.3.1)");
            assert_eq!(one.matches("Armor Class").count(), 1, "{tag} {paper:?}: `Armor Class` prints once, as the AC box's label: {one}");
            assert_in_order(
                &one,
                &["Character Name", "Campaign", "Armor Class", "Touch", "Flat-Footed", "Speed", "Land", "Fly", "Swim", "Climb", "Hit Points", "Weapons", "Attack", "Saving Throws", "Resistances", "Conditional Bonuses", "Abilities", "Skills"],
            );
        }
    }
}

/// E2.18 (`decisions.md §24.3.2`, §24.6 Q3): the Speed block prints Land, Swim and Fly boxes from
/// `speed.land` / `speed.swim` / `speed.fly` as `<n> ft.`, the fly value followed by
/// `(<maneuverability>)` from `flyManeuverability`; a mode the character lacks prints an empty box
/// (no dash, no 0) with no engine row behind it. Aldric (Human: land only), Aldric saved as an
/// Undine (swim 30) and as a Strix (fly 60, average); Letter and A4. SD-41 E4.3 re-pins the order
/// to the 2×2 reading order (Land, Fly, Swim, then Climb, which
/// `print_pf_blocks_page1_speed_is_a_2x2_with_climb_dash` covers).
#[test]
#[ignore = "slow"]
fn print_pf_blocks_speed_prints_land_swim_fly_boxes() {
    use codex::saved_character::local_store::SavedCharacterStore;
    let as_race = |tag: &str, race: &str| {
        let root = seeded(tag, ALDRIC_ID);
        let mut envelope = SavedCharacterStore::load(&root).expect("the seed's envelope loads");
        envelope.character_input.chosen.race_id = race.to_owned();
        SavedCharacterStore::save(&envelope, &root).expect("the race saves");
        root
    };
    let cases = [
        ("aldric", seeded("speed-aldric", ALDRIC_ID), ["30 ft.", "", ""]),
        ("undine", as_race("speed-undine", "race:undine"), ["30 ft.", "", "30 ft."]),
        ("strix", as_race("speed-strix", "race:strix"), ["30 ft.", "60 ft. (average)", ""]),
    ];
    for (tag, root, expected) in &cases {
        let loaded = load_saved_character_at_root(root).expect("the character loads");
        for paper in [Paper::Letter, Paper::A4] {
            let (document, one, pdf) = page_one_text(root, paper, Vec::new());
            let speed = document.blocks.iter().find(|block| block.id == "speed").expect("the Speed block");
            let lines: Vec<(&str, Vec<String>)> = speed.rows.iter().take(3).map(|row| (row.label.as_str(), row.values.clone())).collect();
            let want: Vec<(&str, Vec<String>)> = ["Land", "Fly", "Swim"].into_iter().zip(expected.iter().map(|v| vec![(*v).to_owned()])).collect();
            assert_eq!(lines, want, "{tag} {paper:?}: Land, Fly, Swim boxes");
            for (row, id) in speed.rows.iter().zip(["speed.land", "speed.fly", "speed.swim"]) {
                let held = loaded.explanations.iter().any(|row| row.id == id);
                assert_eq!(row.derivation.is_some(), held, "{tag} {paper:?}: `{}` has the {id} row behind it only when the engine states one", row.label);
                assert!(!row.values.iter().any(|value| value.contains('—') || value == "0"), "{tag} {paper:?}: no dash, no 0: {:?}", row.values);
            }
            for (label, value) in ["Land", "Fly", "Swim"].into_iter().zip(expected) {
                if !value.is_empty() {
                    assert!(one.contains(&format!("{label} {value}")), "{tag} {paper:?}: page 1 prints `{label} {value}`: {one}");
                }
            }
            if let Ok(out) = std::env::var("PRINT_PF_BLOCKS_OUT") {
                std::fs::create_dir_all(&out).expect("the output dir is creatable");
                std::fs::write(Path::new(&out).join(format!("speed-{tag}-{paper:?}.pdf")), &pdf).expect("the PDF writes");
            }
        }
    }
}

/// The `conditional-bonuses` look's own facts about its box (`look_metadata`): the box's lines, the
/// blank ones among them, and its measured height in points.
fn conditional_box(document: &crate::print::model::SheetDocument) -> (u64, u64, f64) {
    let facts = crate::print::typst::look_metadata(document, "conditional-bonuses-box").expect("the sheet typesets");
    assert_eq!(facts.len(), 1, "one Conditional Bonuses box prints: {facts:?}");
    let fact = &facts[0];
    let number = |key: &str| fact[key].as_f64().unwrap_or_else(|| panic!("the box states `{key}`: {fact}"));
    (number("lines") as u64, number("blank") as u64, number("height"))
}

/// The engine's words for `note`, as the box prints them after `<what>: `: `label: value condition`.
fn box_words(note: &codex::rules_core::pilot_compute::conditional_notes::ConditionalNote) -> String {
    let said: Vec<&str> = [note.value.as_str(), note.condition.as_str()].into_iter().filter(|part| !part.is_empty()).collect();
    format!("{}: {}", note.label, said.join(" "))
}

/// E2.20 (`decisions.md §24.3.4–5`, §24.6 Q1): the Conditional Bonuses box, under the Resistances (SD-41 E4.2; under the Saving Throws before)
/// in the left column, lists every conditional the engine states, in order HP, Initiative,
/// Fortitude, Reflex, Will (a note on several saves once), AC, CMB, CMD, Skills, each line
/// `<what>: <label>: <value> <condition>`, in an outlined box of 10 lines of which at least 4 are
/// blank. Nothing conditional prints anywhere else on page 1: no `Hit point notes`, `Initiative
/// notes`, `Encumbrance notes`, `Not added to a total`. Letter and A4: Aldric (Bravery), Aldric
/// saved as an Elf (Elven Immunities, on all three saves, once), and a fixture holding a note of
/// every kind (Aldric as a Dwarf: Hardy, Bravery, Stability from the engine; an HP, an initiative,
/// an AC, a CMB and a skill line added to its load
/// response): more lines than the box holds, so the rest continue on page 2, each once, and the
/// Weapons keep page 1.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_conditional_bonuses_box_lists_every_conditional() {
    use crate::character_custom::CharacterCustomDto;
    use codex::rules_core::pilot_compute::conditional_notes::ConditionalNote;
    use codex::rules_core::pilot_compute::feat_skill_bonus_sheet_rules::FeatSkillNotFolded;
    use codex::saved_character::local_store::SavedCharacterStore;
    const RETIRED: [&str; 4] = ["Hit point notes", "Initiative notes", "Encumbrance notes", "Not added to a total"];
    let as_race = |tag: &str, race: &str, traits: &[&str]| {
        let root = seeded(tag, ALDRIC_ID);
        let mut envelope = SavedCharacterStore::load(&root).expect("the seed's envelope loads");
        envelope.character_input.chosen.race_id = race.to_owned();
        envelope.character_input.chosen.selected_traits.extend(traits.iter().map(|t| (*t).to_owned()));
        SavedCharacterStore::save(&envelope, &root).expect("the race saves");
        root
    };
    let lines_of = |document: &crate::print::model::SheetDocument| -> Vec<String> {
        let block = document.blocks.iter().find(|block| block.id == "conditionalBonuses").unwrap_or_else(|| panic!("the conditionalBonuses block: {:?}", document.blocks.iter().map(|b| b.id).collect::<Vec<_>>()));
        assert_eq!((block.heading.as_str(), block.look.name()), ("Conditional Bonuses", "conditional-bonuses"), "the box's heading and look");
        let at = document.blocks.iter().position(|b| b.id == "conditionalBonuses").expect("placed");
        assert_eq!(document.blocks[at - 1].id, "resistances", "the box sits under the Resistances (`decisions.md §34` (2))");
        assert_eq!((block.place.x, block.place.span, block.place.under), (0, 7, true), "in the left column");
        block.rows.iter().map(|row| format!("{}: {}", row.label, row.values.join(" "))).collect()
    };
    // Each line prints once: in the box on page 1, or (`may_continue`, a box too full for its lines)
    // under `Conditional Bonuses (continued)` at the top of page 2.
    let check_page_one = |tag: &str, document: &crate::print::model::SheetDocument, pdf: &[u8], lines: &[String], may_continue: bool| {
        let text = pdf_text(pdf);
        let pages = page_count(pdf);
        let one = crate::print::print_golden::page_one(&text, &document.title, pages).unwrap_or_else(|| panic!("{tag}: page 1's footer: {text}"));
        let boxed = &one[one.find("Conditional Bonuses").unwrap_or_else(|| panic!("{tag}: the box prints on page 1: {one}"))..];
        let (_, after) = text[one.len()..].split_once(&format!("page 1 of {pages}")).unwrap_or_else(|| panic!("{tag}: page 1's footer"));
        let two = after.split_once(" page 2 of ").map_or(after, |(page, _)| page).trim_start();
        // Matched without whitespace: a line breaks at a word's own hyphen ("spell-like").
        let unspaced = |text: &str| text.chars().filter(|c| !c.is_whitespace()).collect::<String>();
        let continued = unspaced(two.strip_prefix("Conditional Bonuses (continued)").unwrap_or(""));
        assert!(may_continue || continued.is_empty(), "{tag}: every line fits the box: page 2 reads {two}");
        let (one_flat, boxed) = (unspaced(one), unspaced(boxed));
        for line in lines {
            let line = unspaced(line);
            assert_eq!(one_flat.matches(&line).count() + continued.matches(&line).count(), 1, "{tag}: `{line}` prints once: page 1 {one}, page 2 {two}");
            assert!(boxed.contains(&line) || continued.contains(&line), "{tag}: `{line}` prints in the box or its continuation: {boxed}");
        }
        for retired in RETIRED {
            assert!(!one.contains(retired), "{tag}: page 1 prints no `{retired}`: {one}");
        }
        let (lines, blank, _) = conditional_box(document);
        assert_eq!(lines, 10, "{tag}: the box is 10 lines (operator Q1)");
        assert!(blank >= 4, "{tag}: at least 4 blank lines, {blank} printed");
    };

    // Aldric: Bravery, in the box and nowhere else on page 1.
    let aldric = seeded("box-aldric", ALDRIC_ID);
    let loaded = load_saved_character_at_root(&aldric).expect("Aldric loads");
    let bravery = loaded.conditional_notes.will.iter().find(|note| note.label == "Bravery").expect("Aldric holds Bravery");
    let bravery_line = format!("Will: {}", box_words(bravery));
    // Elf: Elven Immunities on every save, printed once.
    let elf = as_race("box-elf", "race:elf", &[]);
    let elf_loaded = load_saved_character_at_root(&elf).expect("the elf loads");
    let immunities = elf_loaded.conditional_notes.will.iter().find(|note| note.label == "Elven Immunities").unwrap_or_else(|| panic!("the elf holds Elven Immunities: {:?}", elf_loaded.conditional_notes));
    assert!(elf_loaded.conditional_notes.fortitude.iter().chain(&elf_loaded.conditional_notes.reflex).filter(|n| n.rule_id == immunities.rule_id).count() == 2, "on all three saves");
    let immunities_line = format!("Saves: {}", box_words(immunities));
    for (tag, root, line) in [("aldric", &aldric, &bravery_line), ("elf", &elf, &immunities_line)] {
        for paper in [Paper::Letter, Paper::A4] {
            let (document, _, pdf) = page_one_text(root, paper, Vec::new());
            let lines = lines_of(&document);
            assert!(lines.contains(line), "{tag} {paper:?}: the box lists `{line}`: {lines:?}");
            check_page_one(&format!("{tag} {paper:?}"), &document, &pdf, &lines, false);
            if let Ok(out) = std::env::var("PRINT_PF_BLOCKS_OUT") {
                std::fs::create_dir_all(&out).expect("the output dir is creatable");
                std::fs::write(Path::new(&out).join(format!("box-{tag}-{paper:?}.pdf")), &pdf).expect("the PDF writes");
            }
        }
    }

    // Every kind: the engine's Dwarf notes, and an HP, initiative, AC, CMB and skill line.
    let every = as_race("box-every", "race:dwarf", &[]);
    let mut loaded = load_saved_character_at_root(&every).expect("the dwarf loads");
    let probe = |label: &str, condition: &str| ConditionalNote { label: label.to_owned(), value: "+2".to_owned(), condition: condition.to_owned(), rule_id: format!("probe:{label}") };
    let notes = &mut loaded.conditional_notes;
    assert!(!notes.combat_maneuver_defense.is_empty() && !notes.fortitude.is_empty(), "the engine's notes: {notes:?}");
    notes.hit_points.push(probe("Probe Toughness", "when the probe says so"));
    notes.initiative.push(probe("Probe Reflexes", "before the probe acts"));
    notes.armor_class.push(probe("Probe Dodge", "against the probe"));
    notes.combat_maneuver_bonus.push(probe("Probe Grapple", "to grapple the probe"));
    loaded.feat_skill_bonuses.situational.push(FeatSkillNotFolded {
        skill: "perception".to_owned(),
        rule_id: "probe:alert".to_owned(),
        label: "Probe Alert".to_owned(),
        reason: "+2 when the probe listens".to_owned(),
    });
    let notes = &loaded.conditional_notes;
    let hardy = notes.fortitude.iter().find(|n| n.label == "Hardy").expect("Hardy");
    let mut want = vec![format!("HP: {}", box_words(&notes.hit_points[0]))];
    want.extend(notes.initiative.iter().map(|n| format!("Initiative: {}", box_words(n))));
    want.push(format!("Saves: {}", box_words(hardy)));
    want.extend(notes.will.iter().filter(|n| n.rule_id != hardy.rule_id).map(|n| format!("Will: {}", box_words(n))));
    want.push(format!("AC: {}", box_words(&notes.armor_class[0])));
    want.push(format!("CMB: {}", box_words(&notes.combat_maneuver_bonus[0])));
    want.extend(notes.combat_maneuver_defense.iter().map(|n| format!("CMD: {}", box_words(n))));
    want.push("Skills: Probe Alert on Perception: +2 when the probe listens".to_owned());
    assert!(notes.fortitude.iter().chain(&notes.reflex).all(|n| n.rule_id == hardy.rule_id), "the dwarf's only Fortitude and Reflex note is Hardy: {notes:?}");
    for paper in [Paper::Letter, Paper::A4] {
        let request = PrintRequest { paper, ..request(false, false, false) };
        let sources = super::SheetSources {
            loaded: &loaded,
            held: list_held_equipment_at_root(&every).expect("the copies list"),
            custom: CharacterCustomDto::default(),
            bio: CharacterBioDto::default(),
            money: None,
            portrait: None,
            progression: None,
            chosen_abilities: Vec::new(),
            request: &request,
        };
        let document = crate::print::layout::pf1e::layout(&sources);
        assert_eq!(lines_of(&document), want, "{paper:?}: every kind, under its word, in order");
        let typeset = crate::print::typst::typeset(&document).expect("the sheet typesets");
        assert!(typeset.warnings.is_empty(), "{paper:?}: Typst reports no diagnostics: {:?}", typeset.warnings);
        check_page_one(&format!("every kind {paper:?}"), &document, &typeset.pdf, &want, true);
        if let Ok(out) = std::env::var("PRINT_PF_BLOCKS_OUT") {
            std::fs::create_dir_all(&out).expect("the output dir is creatable");
            std::fs::write(Path::new(&out).join(format!("box-every-kind-{paper:?}.pdf")), &typeset.pdf).expect("the PDF writes");
        }
        let identity = pdf_text(&typeset.pdf);
        assert!(!identity.contains("Weapons (continued)"), "every kind {paper:?}: a full box takes no room from the Weapons: {identity}");
    }
}

/// E2.20 (`decisions.md §24.3.5`, SD-b): 30 notes in the box. On Letter and A4 the box keeps its
/// height (the one-note box's) and its 4 blank lines; every note prints once, on page 1 in the box
/// or at the top of page 2 under `Conditional Bonuses (continued)`; some do continue.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_conditional_bonuses_overflow_continues_on_page_two() {
    use crate::print::model::SheetRow;
    let root = seeded("box-overflow", ALDRIC_ID);
    let unspaced = |text: &str| text.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    for paper in [Paper::Letter, Paper::A4] {
        let tag = format!("thirty {paper:?}");
        let printed = PrintRequest { paper, ..request(false, false, false) };
        let mut document = sheet_document_at_root(&root, &printed).expect("the document builds");
        let at = document.blocks.iter().position(|block| block.id == "conditionalBonuses").expect("the conditionalBonuses block");
        let (_, _, one_note_height) = conditional_box(&document);
        let notes: Vec<String> = (1..=30).map(|n| format!("Probe note {n:02}: +1 when the overflow test says so")).collect();
        document.blocks[at].rows = notes.iter().map(|note| SheetRow::new("Will", [note.clone()])).collect();
        let typeset = crate::print::typst::typeset(&document).expect("thirty notes typeset");
        assert!(typeset.warnings.is_empty(), "{tag}: Typst reports no diagnostics: {:?}", typeset.warnings);
        if let Ok(out) = std::env::var("PRINT_PF_BLOCKS_OUT") {
            std::fs::create_dir_all(&out).expect("the output dir is creatable");
            std::fs::write(Path::new(&out).join(format!("box-thirty-{paper:?}.pdf")), &typeset.pdf).expect("the PDF writes");
        }
        let (lines, blank, height) = conditional_box(&document);
        assert_eq!(lines, 10, "{tag}: the box is 10 lines");
        assert!(blank >= 4, "{tag}: the 4 blank lines stay, {blank} printed");
        assert!((height - one_note_height).abs() < 0.01, "{tag}: the box keeps its height: {height} pt against {one_note_height} pt");
        let text = pdf_text(&typeset.pdf);
        let pages = page_count(&typeset.pdf);
        let one = crate::print::print_golden::page_one(&text, &document.title, pages).unwrap_or_else(|| panic!("{tag}: page 1's footer"));
        let first = unspaced(one);
        let (_, after) = text[one.len()..].split_once(&format!("page 1 of {pages}")).unwrap_or_else(|| panic!("{tag}: page 1's footer"));
        let second = unspaced(after.split_once(" page 2 of ").map_or(after, |(page, _)| page));
        let head = unspaced("Conditional Bonuses (continued)");
        assert!(second.starts_with(&head), "{tag}: page 2 opens with the continuation: {second}");
        let mut continued = 0;
        for note in &notes {
            let line = unspaced(&format!("Will: {note}"));
            let on_one = first.matches(&line).count();
            let on_two = second[head.len()..].matches(&line).count();
            assert_eq!(on_one + on_two, 1, "{tag}: `{note}` prints once, on page 1 ({on_one}) or under the continuation ({on_two})");
            continued += on_two;
        }
        assert!(continued > 0 && continued < notes.len(), "{tag}: some notes fill the box, the rest continue: {continued} of 30 on page 2");
    }
}

/// E2.22 (`decisions.md §24.3.6`): the Resistances block, under the Saving Throws (SD-41 E4.2) in the
/// left column, prints the five energy boxes (Acid, Cold, Electricity, Fire, Sonic), Damage
/// Reduction, Spell Resistance and Immunities from the load response's `resistances` (E2.21), each
/// box empty when the character has none; the Hit Points print no Damage Reduction; page 1 stays
/// whole. Letter and A4: Aldric (none), Aldric's root holding an Ifrit (Fire 5), an Undine (Cold
/// 5) and a Human Barbarian 7 (DR 1/—), each built through the creation path's input.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_resistances_print_boxes_and_values() {
    use codex::saved_character::local_store::SavedCharacterStore;
    const LABELS: [&str; 8] = ["Acid", "Cold", "Electricity", "Fire", "Sonic", "Damage Reduction", "Spell Resistance", "Immunities"];
    let unspaced = |text: &str| text.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    // Aldric's saved root holding a character built as `race`, `class`, `level`.
    let built = |tag: &str, race: &str, class: &str, level: u8| {
        let root = seeded(tag, ALDRIC_ID);
        let request: crate::character_hub::CreateCharacterRequest = serde_json::from_value(serde_json::json!({
            "characterId": "char-test", "displayLabel": "Test Character", "raceId": race, "classId": class, "level": level,
            "abilityScores": { "strength": 16, "dexterity": 14, "constitution": 14, "intelligence": 10, "wisdom": 12, "charisma": 8 },
            "abilityBonusTarget": "strength", "savedAt": AT,
        }))
        .expect("a creation request");
        let mut envelope = SavedCharacterStore::load(&root).expect("the seed's envelope loads");
        envelope.character_input = crate::pf1_adapter::compose_character_input(&request);
        SavedCharacterStore::save(&envelope, &root).expect("the character saves");
        root
    };
    type Filled = &'static [(&'static str, &'static str)];
    let cases: [(&str, PathBuf, Filled); 4] = [
        ("aldric", seeded("resist-aldric", ALDRIC_ID), &[]),
        ("ifrit", built("resist-ifrit", "race:ifrit", "class:fighter", 1), &[("Fire", "5")]),
        ("undine", built("resist-undine", "race:undine", "class:fighter", 1), &[("Cold", "5")]),
        ("barbarian", built("resist-barbarian", "race:human", "class:barbarian", 7), &[("Damage Reduction", "1/—")]),
    ];
    for (tag, root, filled) in &cases {
        for paper in [Paper::Letter, Paper::A4] {
            let tag = format!("{tag} {paper:?}");
            let printed = PrintRequest { paper, ..request(false, false, false) };
            let document = sheet_document_at_root(root, &printed).expect("the document builds");
            let at = document.blocks.iter().position(|block| block.id == "resistances").unwrap_or_else(|| panic!("{tag}: the resistances block: {:?}", document.blocks.iter().map(|b| b.id).collect::<Vec<_>>()));
            let block = &document.blocks[at];
            assert_eq!((block.heading.as_str(), block.look.name()), ("Resistances", "resistances"), "{tag}: heading and look");
            assert_eq!(document.blocks[at - 1].id, "saves", "{tag}: under the Saving Throws (`decisions.md §34` (2))");
            assert_eq!((block.place.x, block.place.span, block.place.under), (0, 7, true), "{tag}: in the left column");
            let rows: Vec<(&str, &str)> = block.rows.iter().map(|row| (row.label.as_str(), row.values[0].as_str())).collect();
            let want: Vec<(&str, &str)> = LABELS.iter().map(|label| (*label, filled.iter().find(|(l, _)| l == label).map_or("", |(_, v)| *v))).collect();
            assert_eq!(rows, want, "{tag}: every box, filled from `resistances` or empty");

            let pdf = render(root, &printed);
            let text = pdf_text(&pdf);
            let one = crate::print::print_golden::page_one(&text, &document.title, page_count(&pdf)).unwrap_or_else(|| panic!("{tag}: page 1's footer: {text}"));
            let hit_points = &one[one.find("Hit Points").expect("Hit Points")..one.find("Weapons").expect("Weapons")];
            assert!(!hit_points.contains("Damage Reduction"), "{tag}: no Damage Reduction under Hit Points: {hit_points}");
            let flat = unspaced(one);
            let section = &flat[flat.find("ResistancesAcid").unwrap_or_else(|| panic!("{tag}: the Resistances block prints on page 1: {one}"))..];
            for label in LABELS {
                assert!(section.contains(&unspaced(label)), "{tag}: `{label}` prints: {section}");
            }
            for (label, value) in filled.iter() {
                assert!(section.contains(&unspaced(&format!("{label}{value}"))), "{tag}: `{label} {value}` prints: {section}");
            }
            // The Barbarian's rage conditionals fill the Conditional Bonuses box and continue on page 2
            // (SD-b); every other case leaves nothing of page 1 to page 2.
            if !tag.starts_with("barbarian") {
                assert_page_one_whole(&tag, &document, &pdf);
            }
            if let Ok(out) = std::env::var("PRINT_PF_BLOCKS_OUT") {
                std::fs::create_dir_all(&out).expect("the output dir is creatable");
                std::fs::write(Path::new(&out).join(format!("resist-{}.pdf", tag.replace(' ', "-"))), &pdf).expect("the PDF writes");
            }
        }
    }
}

/// The section titles after Primary, in the operator's order (E2.23, `decisions.md §24.3.7`;
/// Progression's with E3.7, printed with every option until E4.1).
const SECTION_TITLES: [&str; 6] = ["Abilities and Feats", "Inventory", "Spellbook", "Bio", "Progression", "Math"];

/// The PDF's text page by page: each page's words before its footer (`<title> · page <n> of <pages>`).
fn pages_text(text: &str, title: &str, pages: usize) -> Vec<String> {
    let title = title.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut rest = text;
    (1..=pages)
        .map(|page| {
            let footer = format!("{title} · page {page} of {pages}");
            let (on_page, after) = rest.split_once(&footer).unwrap_or_else(|| panic!("page {page}'s footer prints: {rest}"));
            rest = after;
            on_page.trim().to_owned()
        })
        .collect()
}

/// E2.23 (`decisions.md §24.3.7`): each section after Primary starts a page under its prominent
/// title and ends with a page break: the titles are each the first text of a page, in order, and
/// each section's blocks are the operator's list, so no page holds blocks of two sections.
/// Aldric with every option, Letter and A4.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_each_section_starts_a_page_under_its_title() {
    let root = seeded("sections", ALDRIC_ID);
    for paper in [Paper::Letter, Paper::A4] {
        let tag = format!("aldric all {paper:?}");
        let printed = PrintRequest { paper, ..request(true, true, true) };
        let document = sheet_document_at_root(&root, &printed).expect("the document builds");
        // The sections as the document holds them: each title, then its blocks up to the next title.
        let mut sections: Vec<(&str, Vec<&str>)> = Vec::new();
        for block in &document.blocks {
            if block.look.name() == "section-title" {
                assert!(block.new_page, "{tag}: the {} title starts a page", block.heading);
                sections.push((block.heading.as_str(), Vec::new()));
            } else if let Some((_, ids)) = sections.last_mut() {
                assert!(!block.new_page, "{tag}: {} breaks no page inside its section", block.heading);
                ids.push(block.id);
            }
        }
        let expected: Vec<(&str, Vec<&str>)> = vec![
            ("Abilities and Feats", vec!["feats", "chosenAbilities", "classFeatures", "actions", "spells", "custom", "pets"]),
            ("Inventory", vec!["defense", "gear", "money"]),
            ("Spellbook", vec!["spellbook"]),
            ("Bio", vec!["languages", "characterDetails", "restAndRecovery"]),
            ("Progression", vec!["showProgression"]),
            ("Math", vec!["initiativeMath", "savesMath", "skillsMath", "weaponsMath", "math"]),
        ];
        assert_eq!(sections, expected, "{tag}: the sections, their titles and their blocks, in the operator's order");

        let pdf = render(&root, &printed);
        let pages = page_count(&pdf);
        let text = pdf_text(&pdf);
        let on_pages = pages_text(&text, &document.title, pages);
        let mut last = 0;
        for title in SECTION_TITLES {
            let at = on_pages
                .iter()
                .position(|page| page.starts_with(title))
                .unwrap_or_else(|| panic!("{tag}: `{title}` is the first text of a page; pages open: {:?}", on_pages.iter().map(|p| p.chars().take(40).collect::<String>()).collect::<Vec<_>>()));
            assert!(at > last, "{tag}: `{title}` opens page {} after the section before it (page {})", at + 1, last + 1);
            last = at;
        }
        if let Ok(out) = std::env::var("PRINT_PF_BLOCKS_OUT") {
            std::fs::create_dir_all(&out).expect("the output dir is creatable");
            std::fs::write(Path::new(&out).join(format!("sections-{paper:?}.pdf")), &pdf).expect("the PDF writes");
        }
    }
}

/// E2.23 (`decisions.md §24.3.7`): Primary (page 1) carries no section title: the document holds a
/// title per section asked for, none of them in page 1's run, and page 1's text prints none.
/// Aldric with no option and with every option, Letter and A4.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_page_one_carries_no_section_title() {
    let root = seeded("page-one-untitled", ALDRIC_ID);
    for paper in [Paper::Letter, Paper::A4] {
        for (options, all) in [("none", false), ("all", true)] {
            let tag = format!("aldric {options} {paper:?}");
            let printed = PrintRequest { paper, ..request(all, all, all) };
            let document = sheet_document_at_root(&root, &printed).expect("the document builds");
            let titles: Vec<&str> = document.blocks.iter().filter(|block| block.look.name() == "section-title").map(|block| block.heading.as_str()).collect();
            let expected: Vec<&str> = if all { SECTION_TITLES.to_vec() } else { vec!["Abilities and Feats", "Inventory"] };
            assert_eq!(titles, expected, "{tag}: a title per section printed");
            let page_one_run = document.blocks.iter().skip(1).position(|block| block.new_page).map_or(document.blocks.len(), |at| at + 1);
            assert!(
                document.blocks[..page_one_run].iter().all(|block| block.look.name() != "section-title"),
                "{tag}: page 1's run holds no section title"
            );
            let pdf = render(&root, &printed);
            let text = pdf_text(&pdf);
            let one = &pages_text(&text, &document.title, page_count(&pdf))[0];
            assert!(one.starts_with("Character Name"), "{tag}: page 1 opens with the Character Name field, untitled: {one}");
            assert!(!one.contains("Abilities and Feats"), "{tag}: page 1 prints no section title: {one}");
        }
    }
}

/// A look's one stated fact about itself (`look_metadata` under `label`): one per block printed in it.
fn look_fact(document: &crate::print::model::SheetDocument, label: &str) -> serde_json::Value {
    let facts = crate::print::typst::look_metadata(document, label).expect("the sheet typesets");
    assert_eq!(facts.len(), 1, "one block states `{label}`: {facts:?}");
    facts[0].clone()
}

/// The PDF's text from `from` up to the next `to` after it.
fn text_between<'a>(text: &'a str, from: &str, to: &str) -> &'a str {
    let start = text.find(from).unwrap_or_else(|| panic!("`{from}` prints: {text}"));
    let rest = &text[start..];
    &rest[..rest[from.len()..].find(to).map_or(rest.len(), |at| at + from.len())]
}

/// E3.1 (`decisions.md §23.4`, section 2 "Abilities and Feats"): the Feats block prints in its own
/// look, two columns: each feat's name, its chosen target in brackets and its rule's whole text
/// (the "Rules and features" words the Feats tab shows); the budget rows as one line, `<pool>
/// <spent> of <granted>` per pool, from the engine's `feats.budget.*` rows; then two blank rows.
/// Aldric (Weapon Focus (longsword)) and Elowen, Letter and A4.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_feats_print_name_target_and_text() {
    for (tag, id) in [("aldric", ALDRIC_ID), ("elowen", ELOWEN_ID)] {
        let root = seeded(&format!("feats-look-{tag}"), id);
        let loaded = load_saved_character_at_root(&root).expect("the seed loads");
        let row_value = |id: &str| loaded.explanations.iter().find(|row| row.id == id).map(|row| row.value).unwrap_or_else(|| panic!("{tag}: {id}"));
        let mut pools: Vec<&str> = Vec::new();
        for row in loaded.explanations.iter().filter(|row| row.id.starts_with("feats.budget.")) {
            let pool = row.id["feats.budget.".len()..].rsplit_once('.').map_or("", |(pool, _)| pool);
            if !pools.contains(&pool) {
                pools.push(pool);
            }
        }
        assert!(!pools.is_empty(), "{tag}: the engine states a feat budget");
        let budget: Vec<String> = pools
            .iter()
            .map(|pool| {
                let field = |name: &str| row_value(&format!("feats.budget.{pool}.{name}"));
                format!("{} {} of {}", pool.replace('_', " "), field("spent"), field("granted"))
            })
            .collect();
        let budget = budget.join(" · ");
        for paper in [Paper::Letter, Paper::A4] {
            let printed = PrintRequest { paper, ..request(false, false, false) };
            let document = sheet_document_at_root(&root, &printed).expect("the document builds");
            let block = document.blocks.iter().find(|block| block.id == "feats").expect("the Feats block");
            assert_eq!(block.look.name(), "feats", "{tag} {paper:?}: the Feats block prints in the feats look");
            let slots = block.rows.iter().filter(|row| row.label == "Feat slots").collect::<Vec<_>>();
            assert_eq!(slots.len(), 1, "{tag} {paper:?}: the budget is one line: {:?}", block.rows);
            assert_eq!(slots[0].values.first().map(String::as_str), Some(budget.as_str()), "{tag} {paper:?}: `<pool> <spent> of <granted>` per pool");
            assert!(slots[0].derivation.as_ref().is_some_and(|rows| rows.len() == pools.len() * 3), "{tag} {paper:?}: Show the math keeps every budget row");
            let fact = look_fact(&document, "feats-look");
            assert_eq!((fact["columns"].as_u64(), fact["blank"].as_u64()), (Some(2), Some(2)), "{tag} {paper:?}: two columns, two blank rows: {fact}");

            let text = pdf_text(&render(&root, &printed));
            let feats = text_between(&text, "Feats", "Class Features");
            assert!(feats.contains(&format!("Feat slots: {budget}")), "{tag} {paper:?}: the budget line prints: {feats}");
            for feat in &loaded.selected_feats {
                let label = super::feats::feat_label(feat);
                let target = loaded
                    .chosen_feat_targets
                    .iter()
                    .find(|chosen| &chosen.feat_id == feat && !chosen.targets.is_empty())
                    .map(|chosen| format!(" ({})", chosen.targets.join(", ")))
                    .unwrap_or_default();
                let name = format!("{label}{target}");
                let row = block.rows.iter().find(|row| row.label == name).unwrap_or_else(|| panic!("{tag}: `{name}` is a row: {:?}", block.rows));
                assert!(feats.contains(&name), "{tag} {paper:?}: `{name}` prints: {feats}");
                let id_tail = format!(":feat:{}", feat.strip_prefix("feat:").unwrap_or(feat).to_lowercase().replace([' ', '-'], "_"));
                let words = loaded.sheet_lines.iter().find(|line| line.kind == "feat" && (line.id.ends_with(&id_tail) || line.label == label)).map(|line| line.prose.clone()).unwrap_or_default();
                for line in words.split('\n').filter(|line| !line.trim().is_empty()) {
                    assert!(row.notes.iter().any(|note| note == line), "{tag}: `{name}` holds its rule's words `{line}`");
                    let flat = line.split_whitespace().collect::<Vec<_>>().join(" ");
                    assert!(feats.contains(&flat), "{tag} {paper:?}: `{name}`'s whole text prints `{flat}`: {feats}");
                }
            }
            if tag == "aldric" {
                assert!(feats.contains("Weapon Focus (longsword)"), "{tag} {paper:?}: the target prints in brackets: {feats}");
            }
        }
    }
}

/// A feat whose converted rule is labelled differently from its saved name (`Combat Expertise` is
/// the rule `Combat Expertise (AC)`, `Slashing Grace` the rule `chosen weapon damage`) still prints
/// its rule's text: the text is found by the rule id (`<book>:feat:<slug>`), not by the label.
#[test]
fn print_pf_blocks_feats_print_text_when_the_rule_label_differs() {
    use codex::saved_character::local_store::SavedCharacterStore;
    let root = seeded("feats-label-differs", ALDRIC_ID);
    let mut envelope = SavedCharacterStore::load(&root).expect("the seed's envelope loads");
    for feat in ["Combat Expertise", "Slashing Grace", "Point-Blank Shot"] {
        envelope.character_input.chosen.selected_feats.push(feat.to_owned());
    }
    SavedCharacterStore::save(&envelope, &root).expect("the character saves");
    let loaded = load_saved_character_at_root(&root).expect("the character loads");
    let document = sheet_document_at_root(&root, &request(false, false, false)).expect("the document builds");
    let block = document.blocks.iter().find(|block| block.id == "feats").expect("the Feats block");
    for (name, slug) in [("Combat Expertise", "combat_expertise"), ("Slashing Grace", "slashing_grace"), ("Point-Blank Shot", "point_blank_shot")] {
        let id_tail = format!(":feat:{slug}");
        let line = loaded.sheet_lines.iter().find(|line| line.kind == "feat" && line.id.ends_with(&id_tail)).unwrap_or_else(|| panic!("{name}: the rule's line"));
        assert!(!line.prose.trim().is_empty(), "{name}: the rule states text");
        let row = block.rows.iter().find(|row| row.label == name).unwrap_or_else(|| panic!("{name} is a row: {:?}", block.rows));
        for words in line.prose.split('\n').filter(|words| !words.trim().is_empty()) {
            assert!(row.notes.iter().any(|note| note == words), "{name}: holds its rule's words `{words}`: {:?}", row.notes);
        }
    }
    // On the printed page itself, each feat's text follows its name (a reader's own look: PRINT_PF_BLOCKS_OUT).
    let pdf = render(&root, &request(false, false, false));
    let printed = pdf_text(&pdf);
    for (name, slug) in [("Combat Expertise", "combat_expertise"), ("Slashing Grace", "slashing_grace")] {
        let line = loaded.sheet_lines.iter().find(|line| line.kind == "feat" && line.id.ends_with(&format!(":feat:{slug}"))).expect("the rule's line");
        let first = line.prose.split('\n').find(|words| !words.trim().is_empty()).expect("a line of text").split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(printed.contains(&first), "{name}: the printed page holds `{first}`");
    }
    if let Ok(out) = std::env::var("PRINT_PF_BLOCKS_OUT") {
        std::fs::create_dir_all(&out).expect("the output dir is creatable");
        std::fs::write(Path::new(&out).join("feats-label-differs.pdf"), &pdf).expect("the PDF writes");
    }
}

/// E3.1 (`decisions.md §23.4`, section 2): the Class Features block prints in its own look: per held
/// class, its name and level, its hit die and its skill ranks per level (the class's own "Rules and
/// features" words, held here to the engine's `class_hit_die_for` and the converted record's `Skill
/// ranks per level`), then every feature line
/// with its value and condition, in two columns; the Actions block prints the Actions tab's lines as
/// a table under `Name`, `Kind`, `Value`. Aldric (Fighter), Elowen (Wizard), Letter and A4.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_class_features_print_in_two_columns() {
    use codex::rules_core::pilot_compute::class_chassis_sheet_rules::skill_ranks_per_level_from_package;
    for (tag, id, class_id, name) in [("aldric", ALDRIC_ID, "class:fighter", "Fighter"), ("elowen", ELOWEN_ID, "class:wizard", "Wizard")] {
        let root = seeded(&format!("class-look-{tag}"), id);
        let loaded = load_saved_character_at_root(&root).expect("the seed loads");
        let level = loaded
            .summary
            .class_summary
            .split(',')
            .find_map(|segment| segment.trim().strip_prefix(&format!("{class_id}:")).map(str::to_owned))
            .unwrap_or_else(|| panic!("{tag}: holds {class_id}: {}", loaded.summary.class_summary));
        let die = crate::character_hub::class_hit_die_for(class_id).expect("the engine states the hit die");
        let ranks = skill_ranks_per_level_from_package(&class_id["class:".len()..]).expect("the record states skill ranks").0;
        let header = format!("{name} level {level}");
        let facts = [format!("Hit die: d{die}"), format!("Skill ranks per level: {ranks}")];
        for paper in [Paper::Letter, Paper::A4] {
            let printed = PrintRequest { paper, ..request(false, false, false) };
            let document = sheet_document_at_root(&root, &printed).expect("the document builds");
            let block = document.blocks.iter().find(|block| block.id == "classFeatures").expect("the Class Features block");
            assert_eq!(block.look.name(), "class-features", "{tag} {paper:?}: Class Features prints in its own look");
            let first = block.rows.first().expect("a row");
            assert_eq!((first.label.as_str(), &first.values[..2]), (header.as_str(), &facts[..]), "{tag} {paper:?}: the class line opens the block");
            let fact = look_fact(&document, "class-features-look");
            assert_eq!(fact["columns"].as_u64(), Some(2), "{tag} {paper:?}: the feature lines print in two columns: {fact}");
            let actions = document.blocks.iter().find(|block| block.id == "actions").expect("the Actions block");
            assert_eq!(actions.look.name(), "actions", "{tag} {paper:?}: Actions prints in its own look");

            let text = pdf_text(&render(&root, &printed));
            let features = text_between(&text, "Class Features", "Actions");
            assert!(features.contains(&format!("{header} {} {}", facts[0], facts[1])), "{tag} {paper:?}: the class line prints: {features}");
            assert_eq!(features.matches(&facts[0]).count(), 1, "{tag} {paper:?}: the hit die prints once, on the class line: {features}");
            let table = text_between(&text, "Actions", "Spells");
            assert!(table.starts_with("Actions Name Kind Value"), "{tag} {paper:?}: the Actions table's columns: {table}");
            for applied in &loaded.resolved_racial_traits.applied_traits {
                assert!(table.contains(&format!("{} Racial trait", applied.name)), "{tag} {paper:?}: `{}` prints with its kind: {table}", applied.name);
            }
        }
    }
}

/// The Inventory section's blocks (E3.2, `decisions.md §23.1` item 5, §24.3.7): Defense, Gear, Money.
const INVENTORY_BLOCKS: [&str; 3] = ["defense", "gear", "money"];

/// E3.2 (`decisions.md §23.1` item 5 "Inventory: its own page(s), starts on a new page"): the
/// Inventory section opens a page under its title, then the armor and shield table (`defense`, in
/// its own look, a Weight column and one blank row), then `gear`, then `money`; nothing else is in
/// it. Aldric with no option and with every option, Letter and A4.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_inventory_starts_on_a_new_page() {
    let root = seeded("inventory-page", ALDRIC_ID);
    for paper in [Paper::Letter, Paper::A4] {
        for all in [false, true] {
            let tag = format!("aldric all={all} {paper:?}");
            let printed = PrintRequest { paper, ..request(all, all, all) };
            let document = sheet_document_at_root(&root, &printed).expect("the document builds");
            let title = document.blocks.iter().position(|block| block.id == "inventoryTitle").expect("the Inventory title");
            assert!(document.blocks[title].new_page, "{tag}: the Inventory title starts a page");
            let ids: Vec<&str> = document.blocks[title + 1..].iter().take_while(|block| block.look.name() != "section-title").map(|block| block.id).collect();
            assert_eq!(ids, INVENTORY_BLOCKS.to_vec(), "{tag}: the Inventory section holds Defense, Gear, Money");
            let looks: Vec<&str> = document.blocks[title + 1..title + 4].iter().map(|block| block.look.name()).collect();
            assert_eq!(looks, vec!["defense", "gear", "money"], "{tag}: each prints in its own look");
            let defense = &document.blocks[title + 1];
            assert_eq!(defense.rows[0].values.last().map(String::as_str), Some("Weight"), "{tag}: the armor table has a Weight column: {:?}", defense.rows[0]);
            assert_eq!(look_fact(&document, "defense-look")["blank"].as_u64(), Some(1), "{tag}: one blank row");

            let pdf = render(&root, &printed);
            let text = pdf_text(&pdf);
            let pages = pages_text(&text, &document.title, page_count(&pdf));
            let opening = format!("Inventory {}", defense.heading);
            assert!(
                pages.iter().any(|page| page.starts_with(&opening)),
                "{tag}: a page opens `{opening}`; pages open: {:?}",
                pages.iter().map(|p| p.chars().take(40).collect::<String>()).collect::<Vec<_>>()
            );
        }
    }
}

/// The Gear block's rows by section (SD-41 E4.1): each section's title, then its item lines (every
/// kind but the captions, the titles and the totals: `item`, and `in-<n>` for a line nested `n` deep).
fn gear_sections(gear: &crate::print::model::SheetBlock) -> Vec<(&str, Vec<&crate::print::model::SheetRow>)> {
    let mut sections: Vec<(&str, Vec<&crate::print::model::SheetRow>)> = Vec::new();
    for row in &gear.rows {
        match row.kind {
            "section" => sections.push((row.label.as_str(), Vec::new())),
            "captions" | "total" => {}
            _ => sections.last_mut().expect("an item under a section").1.push(row),
        }
    }
    sections
}

fn gear_block(document: &crate::print::model::SheetDocument) -> &crate::print::model::SheetBlock {
    document.blocks.iter().find(|block| block.id == "gear").expect("the Gear block")
}

/// Holds `item` (a fixture record's name) in `state` on Aldric's saved root.
fn hold(root: &Path, item: &str, state: ActiveState) {
    let response = crate::pf1_adapter::add_equipment_selection_at_root(root, item, state, AT).expect("the hold runs");
    assert!(matches!(response, crate::character_hub::CreateCharacterResponse::Saved { .. }), "{item}: {response:?}");
}

/// Moves the copy `item`/`ordinal` (bonus 0) to `location` in the active set.
fn move_to(root: &Path, item: &str, ordinal: u32, location: codex::saved_character::equipment_sets::Location) {
    let copy = codex::saved_character::equipment_sets::CopyKey { item_id: item.to_owned(), bonus: 0, ordinal };
    let response = crate::character_hub::move_equipment_copy_at_root(root, &copy, location, None, AT).expect("the move runs");
    assert!(matches!(response, crate::character_hub::CreateCharacterResponse::Saved { .. }), "{item} #{ordinal}: {response:?}");
}

fn inside(item: &str) -> codex::saved_character::equipment_sets::Location {
    codex::saved_character::equipment_sets::Location::Inside { container: codex::saved_character::equipment_sets::CopyKey { item_id: item.to_owned(), bonus: 0, ordinal: 0 } }
}

/// Creates an item (the Market's Create) on the root; returns its copy.
fn create_item(root: &Path, name: &str, weight_lbs: f64, capacity_lbs: Option<f64>) -> codex::saved_character::equipment_sets::CopyKey {
    create_item_for(root, ALDRIC_ID, name, weight_lbs, capacity_lbs)
}

/// [`create_item`] for any seed.
fn create_item_for(root: &Path, character_id: &str, name: &str, weight_lbs: f64, capacity_lbs: Option<f64>) -> codex::saved_character::equipment_sets::CopyKey {
    use crate::character_custom::{create_custom_item_at_root, CreateCustomItemRequest, CreateCustomItemResponse};
    let request = CreateCustomItemRequest {
        character_id: character_id.to_owned(),
        name: name.to_owned(),
        description: String::new(),
        weight_lbs: Some(weight_lbs),
        price_gp: None,
        container_capacity_lbs: capacity_lbs,
        slot: None,
        saved_at: AT.to_owned(),
        price_mode: crate::character_hub::PriceMode::Cashless,
    };
    match create_custom_item_at_root(root, &request).expect("the item is created") {
        CreateCustomItemResponse::Created { copy, .. } => copy,
        other => panic!("{name} is created: {other:?}"),
    }
}

/// With `PRINT_PF_BLOCKS_OUT` set, keeps the PDF there as `<name>.pdf` to look at (E4.1 Looked at).
fn keep_pdf(name: &str, pdf: &[u8]) {
    if let Ok(out) = std::env::var("PRINT_PF_BLOCKS_OUT") {
        std::fs::create_dir_all(&out).expect("the output dir is creatable");
        std::fs::write(Path::new(&out).join(format!("{name}.pdf")), pdf).expect("the PDF writes");
    }
}

/// A container's load as the print words it (`gearScreenModel.ts`'s `capacityLabel`), off the engine's row.
fn load_words(load: &crate::character_hub::ContainerLoadDto) -> String {
    use crate::character_hub::ContainerCapacityDto;
    let lb = |value: f64| super::trim_number(value);
    match load.capacity {
        ContainerCapacityDto::Pounds { lbs } => format!("{} of {} lb", lb(load.contents_lbs), lb(lbs)),
        ContainerCapacityDto::Unlimited => format!("{} lb, no limit", lb(load.contents_lbs)),
        ContainerCapacityDto::Unstated => format!("{} lb", lb(load.contents_lbs)),
    }
}

/// SD-41 E4.1 (`decisions.md §9` A7): the Gear block lists the active set by location: Worn (each
/// slot in use, in body-slot order, the slot's words beside the copy, and its weight), then
/// Carried (with its weight), then Not Carried as names only; then the carried weight, the load and
/// the three limits as the engine states them. Aldric with a Dagger and a Ring of Protection +1
/// bought and worn, his chain shirt Not Carried and his longsword carried, Letter and A4.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_gear_prints_the_active_set_by_location() {
    use crate::character_hub::{adjust_character_money_at_root, list_held_equipment_stacks_at_root, purchase_equipment_priced_at_root, PriceMode, PurchaseEquipmentResponse};
    use crate::equipment_catalog::{list_market, MarketCategory, MarketFilter};
    use codex::saved_character::equipment_sets::Location;
    let root = seeded("gear-locations", ALDRIC_ID);
    adjust_character_money_at_root(&root, 1_000_000).expect("funds for the Market");
    for (category, name) in [(MarketCategory::Weapon, "Dagger"), (MarketCategory::MagicItem, "Ring of Protection +1")] {
        let shelf = list_market(MarketFilter { category, name_contains: Some(name.to_owned()), book: None }).entries;
        let row = shelf.iter().find(|row| row.entry.name == name && row.entry.cost_gp.is_some()).unwrap_or_else(|| panic!("the Market sells {name}"));
        let response = purchase_equipment_priced_at_root(&root, &row.entry.key, ActiveState::EquippedActive, AT, PriceMode::Standard).expect("the purchase runs");
        assert!(matches!(response, PurchaseEquipmentResponse::Purchased { .. }), "{name} is bought: {response:?}");
        set_equipment_active_state_at_root(&root, &row.entry.key, ActiveState::EquippedActive, AT).expect("worn");
    }
    set_equipment_active_state_at_root(&root, "item:chain_shirt", ActiveState::Absent, AT).expect("not carried");
    set_equipment_active_state_at_root(&root, "item:longsword", ActiveState::SelectedInactive, AT).expect("carried");
    let held = list_held_equipment_stacks_at_root(&root).expect("held");
    let loaded = load_saved_character_at_root(&root).expect("Aldric loads");
    let encumbrance = &loaded.corpus_derived.encumbrance;
    let section_of = |location: &Location| match location {
        Location::Slot { .. } | Location::Equipped => "Worn",
        Location::Carried => "Carried",
        Location::NotCarried => "Not Carried",
        Location::Inside { .. } => "nested",
    };
    for title in ["Worn", "Carried", "Not Carried"] {
        assert!(held.iter().any(|copy| section_of(&copy.location) == title), "Aldric holds a {title} copy: {held:?}");
    }
    for paper in [Paper::Letter, Paper::A4] {
        let tag = format!("aldric {paper:?}");
        let printed = PrintRequest { paper, ..request(false, false, false) };
        let document = sheet_document_at_root(&root, &printed).expect("the document builds");
        let gear = gear_block(&document);
        assert_eq!(gear.look.name(), "gear", "{tag}: Gear prints in its own look");
        let sections = gear_sections(gear);
        let titles: Vec<&str> = sections.iter().map(|(title, _)| *title).collect();
        assert_eq!(titles, vec!["Worn", "Carried", "Not Carried"], "{tag}: the three locations, in order");
        for (title, rows) in &sections {
            let mut expected: Vec<&str> = held.iter().filter(|copy| section_of(&copy.location) == *title).map(|copy| copy.name.as_str()).collect();
            let mut printed: Vec<&str> = rows.iter().map(|row| row.label.as_str()).collect();
            printed.sort_unstable();
            expected.sort_unstable();
            assert_eq!(printed, expected, "{tag}: `{title}` lists every copy there");
        }
        // Worn by slot: in body-slot order, each with its slot's words.
        let mut worn: Vec<_> = held.iter().filter(|copy| matches!(copy.location, Location::Slot { .. })).collect();
        worn.sort_by_key(|copy| copy.slot);
        assert!(worn.len() >= 2 && worn[0].slot < worn[1].slot, "{tag}: two worn copies in two slots: {worn:?}");
        let printed_worn: Vec<(&str, &str)> = sections[0].1.iter().map(|row| (row.label.as_str(), row.values[0].as_str())).collect();
        let expected_worn: Vec<(&str, String)> =
            worn.iter().map(|copy| (copy.name.as_str(), super::words_of(serde_json::to_value(copy.slot).unwrap().as_str().unwrap()))).collect();
        assert_eq!(printed_worn, expected_worn.iter().map(|(name, slot)| (*name, slot.as_str())).collect::<Vec<_>>(), "{tag}: Worn is in slot order, slot beside");
        // Not Carried: names only.
        for left in &sections[2].1 {
            assert!(left.values.iter().all(String::is_empty) && left.notes.is_empty(), "{tag}: a Not Carried copy prints its name only: {left:?}");
        }
        // A worn or carried single copy prints the weight the engine carries it at.
        for carried in sections[0].1.iter().chain(&sections[1].1) {
            let copy = held.iter().find(|copy| copy.name == carried.label).expect("a held copy");
            let stated = encumbrance.per_item.iter().find(|item| item.item_id == copy.item_id);
            let expected = stated.map_or_else(|| crate::print::layout::NO_VALUE.to_owned(), |item| super::pounds(item.weight_lbs));
            assert_eq!(carried.values[1], expected, "{tag}: `{}` prints its weight", carried.label);
        }
        let text = pdf_text(&render(&root, &printed));
        let block = text_between(&text, "Gear Item", "Money PP");
        let bare: String = block.split_whitespace().collect();
        assert_in_order(&bare, &["Worn", "Ring", "Carried", "Longsword", "NotCarried", "ChainShirt", "Carriedweight"]);
        for (label, value) in [
            ("Carried weight", super::pounds(encumbrance.total_carried_weight_lbs)),
            ("Load", encumbrance.level.clone()),
            ("Light load up to", super::pounds(encumbrance.light_max_lbs)),
            ("Medium load up to", super::pounds(encumbrance.medium_max_lbs)),
            ("Heavy load up to", super::pounds(encumbrance.heavy_max_lbs)),
        ] {
            let pair: String = format!("{label}{value}").split_whitespace().collect();
            assert!(bare.contains(&pair), "{tag}: `{label} {value}` prints: {block}");
        }
    }
}

/// SD-41 E4.1: a container's contents print under it, one level deeper per nesting (`in-1`,
/// `in-2`, which the `gear` look indents), the container's load beside it as the engine states it
/// ("Holds 10 of 60 lb"). Aldric carries a Backpack holding a Sack holding a Rope (50 ft.).
#[test]
#[ignore = "slow"]
fn print_pf_blocks_gear_nests_container_contents() {
    let root = seeded("gear-nested", ALDRIC_ID);
    for item in ["Backpack", "Sack", "Rope (50 ft.)"] {
        hold(&root, item, ActiveState::SelectedInactive);
    }
    move_to(&root, "Sack", 0, inside("Backpack"));
    move_to(&root, "Rope (50 ft.)", 0, inside("Sack"));
    let loaded = load_saved_character_at_root(&root).expect("Aldric loads");
    let load_of = |item: &str| loaded.container_loads.iter().find(|load| load.copy.item_id == item).unwrap_or_else(|| panic!("{item}'s load: {:?}", loaded.container_loads));
    let document = sheet_document_at_root(&root, &request(false, false, false)).expect("the document builds");
    let sections = gear_sections(gear_block(&document));
    let carried = &sections.iter().find(|(title, _)| *title == "Carried").expect("Carried").1;
    let at = |label: &str| carried.iter().position(|row| row.label == label).unwrap_or_else(|| panic!("`{label}` under Carried: {carried:?}"));
    let (pack, sack, rope) = (at("Backpack"), at("Sack"), at("Rope (50 ft.)"));
    assert_eq!((sack, rope), (pack + 1, pack + 2), "each content line follows its container: {carried:?}");
    assert_eq!([carried[pack].kind, carried[sack].kind, carried[rope].kind], ["item", "in-1", "in-2"], "one level deeper per nesting");
    for (index, item) in [(pack, "Backpack"), (sack, "Sack")] {
        let words = format!("Holds {}", load_words(load_of(item)));
        assert!(carried[index].notes.contains(&words), "{item} states its load `{words}`: {:?}", carried[index]);
    }
    assert!(load_of("Sack").contents_lbs > 0.0, "the rope weighs in the sack");
    let fact = look_fact(&document, "gear-look");
    assert_eq!(fact["deepest"].as_u64(), Some(2), "the look indents two levels: {fact}");
    let pdf = render(&root, &request(false, false, false));
    keep_pdf("gear-nested-aldric-a4", &pdf);
    let text = pdf_text(&pdf);
    let bare: String = text_between(&text, "Gear Item", "Money PP").split_whitespace().collect();
    assert_in_order(&bare, &["Carried", "Backpack", "Holds", "Sack", "Holds", "Rope(50ft.)", "NotCarried"]);
}

/// SD-42 E4.9 (operator REN-1, `decisions.md §27.3`): a renamed copy prints its name with its
/// record's beside it, `Camping Gear (Sack)`, its contents still under it; the other Sack prints
/// as it did. Aldric carries a Backpack and two Sacks, one renamed and holding a Rope (50 ft.).
#[test]
#[ignore = "slow"]
fn print_pf_blocks_gear_renamed_copy_prints_its_base_name() {
    use codex::saved_character::equipment_sets::CopyKey;
    let root = seeded("gear-renamed", ALDRIC_ID);
    for item in ["Backpack", "Sack", "Sack", "Rope (50 ft.)"] {
        hold(&root, item, ActiveState::SelectedInactive);
    }
    let sack = CopyKey { item_id: "Sack".to_owned(), bonus: 0, ordinal: 1 };
    move_to(&root, "Rope (50 ft.)", 0, codex::saved_character::equipment_sets::Location::Inside { container: sack.clone() });
    crate::character_hub::rename_equipment_copy_at_root(&root, &sack, "Camping Gear").expect("the rename saves");
    let document = sheet_document_at_root(&root, &request(false, false, false)).expect("the document builds");
    let sections = gear_sections(gear_block(&document));
    let carried = &sections.iter().find(|(title, _)| *title == "Carried").expect("Carried").1;
    let at = |label: &str| carried.iter().position(|row| row.label == label).unwrap_or_else(|| panic!("`{label}` under Carried: {carried:?}"));
    let (named, rope) = (at("Camping Gear (Sack)"), at("Rope (50 ft.)"));
    assert_eq!(rope, named + 1, "the rope prints under the renamed sack: {carried:?}");
    assert_eq!(carried.iter().filter(|row| row.label == "Sack").count(), 1, "the other sack prints as it did: {carried:?}");
    let text = pdf_text(&render(&root, &request(false, false, false)));
    let bare: String = text_between(&text, "Gear Item", "Money PP").split_whitespace().collect();
    assert!(bare.contains("CampingGear(Sack)"), "{bare}");
}

/// SD-42 E4.11 (operator STK-1, `decisions.md §27.5`): a Backpack holding four empty Sacks prints
/// them as one line, `Sack ×4`, not one line per sack. Aldric carries the Backpack and the Sacks.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_gear_stacks_empty_containers_print_one_line() {
    let root = seeded("gear-stacks-sacks", ALDRIC_ID);
    for item in ["Backpack", "Sack", "Sack", "Sack", "Sack"] {
        hold(&root, item, ActiveState::SelectedInactive);
    }
    move_to(&root, "Sack", 0, inside("Backpack"));
    let document = sheet_document_at_root(&root, &request(false, false, false)).expect("the document builds");
    let sections = gear_sections(gear_block(&document));
    let carried = &sections.iter().find(|(title, _)| *title == "Carried").expect("Carried").1;
    let sacks: Vec<(&str, &str)> = carried.iter().filter(|row| row.label.starts_with("Sack")).map(|row| (row.label.as_str(), row.kind)).collect();
    assert_eq!(sacks, [("Sack ×4", "in-1")], "one line for the four: {carried:?}");
    let bare: String = text_between(&pdf_text(&render(&root, &request(false, false, false))), "Gear Item", "Money PP").split_whitespace().collect();
    assert!(bare.contains("Sack×4") && !bare.contains("Sack#"), "{bare}");
}

/// SD-42 E4.11: with a Rope (50 ft.) in one of the four Sacks, that Sack prints as its own line
/// with the rope under it, then `Sack ×3`.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_gear_stacks_a_filled_container_prints_apart() {
    let root = seeded("gear-stacks-filled", ALDRIC_ID);
    for item in ["Backpack", "Sack", "Sack", "Sack", "Sack", "Rope (50 ft.)"] {
        hold(&root, item, ActiveState::SelectedInactive);
    }
    move_to(&root, "Sack", 0, inside("Backpack"));
    move_to(&root, "Rope (50 ft.)", 0, inside("Sack"));
    let document = sheet_document_at_root(&root, &request(false, false, false)).expect("the document builds");
    let sections = gear_sections(gear_block(&document));
    let carried = &sections.iter().find(|(title, _)| *title == "Carried").expect("Carried").1;
    let lines: Vec<(&str, &str)> = carried.iter().map(|row| (row.label.as_str(), row.kind)).collect();
    let from = lines.iter().position(|(label, _)| *label == "Backpack").unwrap_or_else(|| panic!("{lines:?}"));
    assert_eq!(lines[from..from + 4], [("Backpack", "item"), ("Sack", "in-1"), ("Rope (50 ft.)", "in-2"), ("Sack ×3", "in-1")], "{lines:?}");
    let bare: String = text_between(&pdf_text(&render(&root, &request(false, false, false))), "Gear Item", "Money PP").split_whitespace().collect();
    assert_in_order(&bare, &["Backpack", "Sack", "Rope(50ft.)", "Sack×3"]);
}

/// Page 1's Weapons block with the Other Weapons block's lines after them: every weapon line the sheet prints.
fn all_weapons(document: &crate::print::model::SheetDocument) -> crate::print::model::SheetBlock {
    let mut all = document.blocks.iter().find(|block| block.id == "weapons").expect("the Weapons block").clone();
    all.rows.extend(document.blocks.iter().filter(|block| block.id == "otherWeapons").flat_map(|block| block.rows[1..].iter().cloned()));
    all
}

/// Page 1's Weapons block lists the weapons in hand, then the Unarmed strike last, marked
/// "(nonlethal)" when it is; a weapon carried but not in hand is on the Other Weapons block, marked
/// "(carried)". Aldric (longsword in hand) carrying a Dagger, with a Shortbow left Not Carried.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_gear_weapons_in_hand_then_carried_then_unarmed() {
    let root = seeded("gear-weapons-order", ALDRIC_ID);
    hold(&root, "Dagger (Base)", ActiveState::SelectedInactive);
    hold(&root, "Shortbow (Base)", ActiveState::SelectedInactive);
    move_to(&root, "Shortbow (Base)", 0, codex::saved_character::equipment_sets::Location::NotCarried);
    let loaded = load_saved_character_at_root(&root).expect("Aldric loads");
    let in_hand = loaded.weapon_damage.iter().filter(|weapon| weapon.in_hand).count();
    assert!(in_hand < loaded.weapon_damage.len(), "a carried weapon row: {:?}", loaded.weapon_damage);
    let document = sheet_document_at_root(&root, &request(false, false, false)).expect("the document builds");
    let labels = |id: &str| -> Vec<String> {
        let block = document.blocks.iter().find(|block| block.id == id).unwrap_or_else(|| panic!("the {id} block"));
        block.rows[1..].iter().filter(|row| row.values.len() >= 4 && !row.values[1].is_empty()).map(|row| row.label.clone()).collect()
    };
    let (page_one, other) = (labels("weapons"), labels("otherWeapons"));
    assert_eq!(page_one.len(), in_hand, "page 1 holds the weapons in hand only: {page_one:?}");
    assert!(page_one.iter().all(|label| !label.contains("(carried)")), "no carried line on page 1: {page_one:?}");
    let last = page_one.last().expect("a line");
    assert!(loaded.weapon_damage.last().is_some_and(|weapon| weapon.unarmed && weapon.nonlethal), "the engine's last row is Unarmed, nonlethal");
    assert!(last.starts_with("Unarmed") && last.ends_with(" (nonlethal)"), "Unarmed last, nonlethal: {page_one:?}");
    assert_eq!(other.len(), loaded.weapon_damage.len() - in_hand, "the rest is on page 2: {other:?}");
    assert!(other.iter().all(|label| label.ends_with(" (carried)")) && other[0].starts_with("Dagger"), "the dagger, carried: {other:?}");
    assert!(![&page_one, &other].iter().any(|lines| lines.iter().any(|label| label.contains("Shortbow"))), "a Not Carried weapon is on neither: {page_one:?} {other:?}");
    let text = pdf_text(&render(&root, &request(false, false, false)));
    let bare: String = text_between(&text, "Weapons Weapon", "Saving Throws").split_whitespace().collect();
    assert_in_order(&bare, &["Longsword", "Unarmed", "(nonlethal)"]);
    assert!(!bare.contains("Dagger"), "no dagger on page 1: {bare}");
}

/// A weapon carried in a pack prints with its numbers in the Other Weapons block, the first block
/// under the Abilities and Feats title (the top of page 2), and not in page 1's Weapons block.
#[test]
#[ignore = "slow"]
fn a_carried_weapon_prints_on_page_two_and_not_in_page_ones_weapons() {
    let root = seeded("other-weapons-page-two", ALDRIC_ID);
    hold(&root, "Dagger (Base)", ActiveState::SelectedInactive);
    let document = sheet_document_at_root(&root, &request(false, false, false)).expect("the document builds");
    let ids: Vec<&str> = document.blocks.iter().map(|block| block.id).collect();
    let title = ids.iter().position(|id| *id == "abilitiesAndFeatsTitle").expect("the Abilities and Feats title");
    assert_eq!(ids[title + 1], "otherWeapons", "the other weapons open page 2: {ids:?}");
    let weapons = document.blocks.iter().find(|block| block.id == "weapons").expect("the Weapons block");
    assert!(!weapons.rows.iter().any(|row| row.label.starts_with("Dagger")), "no dagger on page 1: {:?}", weapons.rows);
    let other = &document.blocks[title + 1];
    assert_eq!(other.heading, "Other Weapons");
    let dagger = other.rows.iter().find(|row| row.label.starts_with("Dagger")).unwrap_or_else(|| panic!("the dagger's line: {:?}", other.rows));
    assert!(dagger.values[0].starts_with(['+', '-']) && dagger.values[1] != crate::print::layout::NO_VALUE, "its numbers print: {dagger:?}");
    let text = pdf_text(&render(&root, &request(false, false, false)));
    let bare: String = text.split_whitespace().collect();
    assert_in_order(&bare, &["AbilitiesandFeats", "OtherWeapons", "Dagger(carried)"]);
}

/// A weapon left Not Carried (on the mule) prints on no page.
#[test]
#[ignore = "slow"]
fn a_stashed_weapon_does_not_print() {
    let root = seeded("other-weapons-stashed", ALDRIC_ID);
    hold(&root, "Shortbow (Base)", ActiveState::SelectedInactive);
    move_to(&root, "Shortbow (Base)", 0, codex::saved_character::equipment_sets::Location::NotCarried);
    let document = sheet_document_at_root(&root, &request(false, false, false)).expect("the document builds");
    assert!(document.blocks.iter().all(|block| block.id != "otherWeapons"), "no weapon is carried but the one in hand: nothing to list");
    assert!(!document.blocks.iter().any(|block| block.id == "weapons" && block.rows.iter().any(|row| row.label.contains("Shortbow"))));
    let text = pdf_text(&render(&root, &request(false, false, false)));
    // The Inventory lists it under Not Carried; the weapons blocks do not.
    assert!(!text_between(&text, "Weapons Weapon", "Saving Throws").contains("Shortbow") && !text.contains("Other Weapons"), "the stashed bow is on no weapons block");
}

/// With Abilities and Feats not ticked the other weapons print on a page of their own.
#[test]
#[ignore = "slow"]
fn without_abilities_and_feats_the_other_weapons_print_on_a_page_of_their_own() {
    let root = seeded("other-weapons-own-page", ALDRIC_ID);
    hold(&root, "Dagger (Base)", ActiveState::SelectedInactive);
    let sections = PrintSections { feats: false, ..PrintSections::FIRST_TIME };
    let without = PrintRequest { paper: Paper::A4, sections: Some(sections), campaigns: Vec::new() };
    let document = sheet_document_at_root(&root, &without).expect("the document builds");
    assert!(document.blocks.iter().all(|block| block.id != "abilitiesAndFeatsTitle"));
    let other = document.blocks.iter().find(|block| block.id == "otherWeapons").expect("the Other Weapons block");
    assert!(other.new_page, "its own page");
    let two_pages = PrintRequest { paper: Paper::A4, sections: Some(PrintSections { inventory: false, ..sections }), campaigns: Vec::new() };
    assert_eq!(page_count(&render(&root, &two_pages)), 2, "Primary, then the weapons on a page of their own");
}

/// With neither Primary nor Abilities and Feats ticked (Inventory is, a print needs one box) the other
/// weapons still print, on a page of their own ahead of the Inventory (Q-3).
#[test]
#[ignore = "slow"]
fn with_neither_primary_nor_abilities_and_feats_the_other_weapons_print_on_their_own_page() {
    let root = seeded("other-weapons-alone", ALDRIC_ID);
    hold(&root, "Dagger (Base)", ActiveState::SelectedInactive);
    let sections = PrintSections { main: false, feats: false, ..PrintSections::FIRST_TIME };
    let request = PrintRequest { paper: Paper::A4, sections: Some(sections), campaigns: Vec::new() };
    let document = sheet_document_at_root(&root, &request).expect("the document builds");
    let first = document.blocks.first().expect("a block");
    assert_eq!((first.id, first.new_page), ("otherWeapons", true), "the weapons open the print on a page of their own");
    assert!(document.blocks.iter().all(|block| block.id != "weapons" && block.id != "abilitiesAndFeatsTitle"));
    let bare: String = pdf_text(&render(&root, &request)).split_whitespace().collect();
    assert_in_order(&bare, &["OtherWeapons", "Dagger(carried)"]);
}

/// SD-41 E4.1 (`decisions.md §23, §28`): a weapon that fires ammunition prints 20 tick boxes under
/// its line, with "<kind>: <n> carried" when the engine counts any; the others print none; the
/// global Ammunition row is gone from the look. Aldric carrying a Longbow and three Arrows (20).
#[test]
#[ignore = "slow"]
fn print_pf_blocks_gear_ammunition_boxes_only_under_projectile_weapons() {
    let root = seeded("gear-ammunition", ALDRIC_ID);
    hold(&root, "Longbow (Base)", ActiveState::SelectedInactive);
    for _ in 0..3 {
        hold(&root, "Arrows (20)", ActiveState::SelectedInactive);
    }
    let loaded = load_saved_character_at_root(&root).expect("Aldric loads");
    let bow = loaded.weapon_damage.iter().find(|weapon| weapon.weapon_record_key.as_deref() == Some("Longbow (Base)")).expect("the longbow's row");
    assert!(bow.uses_ammunition && bow.ammunition_carried == 60, "three bundles of 20: {bow:?}");
    // E4.5 (`decisions.md §9`): the carried bow's attack total, as if wielded in the main hand.
    let bow_attack = loaded.explanations.iter().find(|row| row.id == "combat.weapon_attack_bonus.longbow").expect("the carried bow's attack row");
    let words = format!("{}: 60 carried", bow.ammunition_family.as_deref().unwrap_or("Ammunition"));
    let document = sheet_document_at_root(&root, &request(false, false, false)).expect("the document builds");
    let weapons = &all_weapons(&document);
    let lines: Vec<_> = weapons.rows[1..].iter().filter(|row| row.values.len() >= 4 && !row.values[1].is_empty()).collect();
    for line in &lines {
        if line.label.starts_with("Longbow") {
            assert_eq!((line.kind, line.values.get(4)), ("ammunition", Some(&words)), "the bow's boxes and count: {line:?}");
            assert_eq!(line.values[0], format!("{:+}", bow_attack.value), "the bow's Attack cell is the engine's signed total: {line:?}");
        } else {
            // `SheetBlock::new` pads every row to the widest; a padded cell is empty.
            assert_eq!((line.kind, line.values.get(4).map_or("", String::as_str)), ("", ""), "no boxes under `{}`", line.label);
        }
    }
    assert_eq!(lines.iter().filter(|line| line.kind == "ammunition").count(), 1, "boxes under the bow only: {lines:?}");
    // One `weapons-look` fact per Weapons block (page 1's and the Other Weapons'): one boxed row in all.
    let facts = crate::print::typst::look_metadata(&document, "weapons-look").expect("the sheet typesets");
    let total = |key: &str| facts.iter().filter_map(|fact| fact[key].as_u64()).sum::<u64>();
    assert_eq!((total("ammunition"), facts.iter().filter(|fact| fact["ammunition"].as_u64() == Some(1)).map(|fact| fact["boxes"].as_u64()).next()), (1, Some(Some(20))), "one row of 20 boxes: {facts:?}");
    let look = include_str!("../../../resources/print/looks/weapons.typ");
    assert_eq!(look.matches("\"Ammunition\"").count(), 0, "no global Ammunition row in the look");
    let pdf = render(&root, &request(false, false, false));
    keep_pdf("gear-ammunition-aldric-a4", &pdf);
    let text = pdf_text(&pdf);
    assert!(text.contains(&words), "`{words}` prints: {text}");
}

/// Print the rule: a weapon's line prints, in its Attack cell, each attack of its
/// full attack (`combat.weapon_iterative_attack.<weapon>.<n>`), and under it its range bands
/// ([`print_pf_blocks_weapons_print_each_band_as_distance_and_value`]) and a firearm's misfire and capacity (`combat.weapon_misfire.<weapon>`,
/// `combat.weapon_capacity.<weapon>`). The shape of the operator's imported swashbuckler: Aldric
/// saved as a Swashbuckler 10 / Gunslinger 1 (base attack +11, three attacks) carrying a Pistol and
/// a Pepperbox Rifle beside his Longsword. With `PRINT_PF_BLOCKS_OUT` set the PDF is kept as
/// `swashbuckler-gunslinger-weapons.pdf`.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_weapons_print_each_attack_the_range_bands_and_the_firearm_lines() {
    use codex::rules_core::character_input::CharacterClassLevel;
    use codex::saved_character::local_store::SavedCharacterStore;
    let root = seeded("weapons-full-attack", ALDRIC_ID);
    let mut envelope = SavedCharacterStore::load(&root).expect("the seed's envelope loads");
    envelope.character_input.chosen.class_levels = vec![
        CharacterClassLevel { class_id: "class:swashbuckler".to_owned(), level: 10 },
        CharacterClassLevel { class_id: "class:gunslinger".to_owned(), level: 1 },
    ];
    SavedCharacterStore::save(&envelope, &root).expect("the classes save");
    hold(&root, "Pistol", ActiveState::SelectedInactive);
    hold(&root, "Rifle (Pepperbox)", ActiveState::SelectedInactive);
    hold(&root, "Dagger (Base)", ActiveState::SelectedInactive);
    let loaded = load_saved_character_at_root(&root).expect("the build loads");
    let rows_of = |prefix: &str| -> Vec<&crate::character_hub::ExplanationDto> {
        (1..).map_while(|n| loaded.explanations.iter().find(|row| row.id == format!("{prefix}{n}"))).collect()
    };
    let find = |id: &str| loaded.explanations.iter().find(|row| row.id == id);
    let opening = |row: &crate::character_hub::ExplanationDto| row.detail.split_once(':').map_or(row.detail.clone(), |(printed, _)| printed.to_owned());
    let document = sheet_document_at_root(&root, &request(false, false, false)).expect("the document builds");
    let weapons = &all_weapons(&document);
    let line = |name: &str| weapons.rows.iter().find(|row| row.label.starts_with(name)).unwrap_or_else(|| panic!("a line for {name}: {:?}", weapons.rows));
    for (name, key) in [("Pistol", "pistol"), ("Rifle (Pepperbox)", "riflepepperbox"), ("Longsword", "longsword")] {
        let attacks: Vec<String> = rows_of(&format!("combat.weapon_iterative_attack.{key}.")).iter().map(|row| format!("{:+}", row.value)).collect();
        assert_eq!(attacks.len(), 3, "{name}: base attack +11 reads three attacks");
        // The Attack cell holds the whole full attack, so no note repeats it.
        assert_eq!(line(name).values[0], attacks.join("/"), "{name}: the Attack cell holds every attack: {:?}", line(name));
        assert!(line(name).notes.iter().all(|note| !note.starts_with("Full attack")), "{name}: no full-attack note: {:?}", line(name).notes);
    }
    let mut printed = Vec::new();
    for (name, key) in [("Pistol", "pistol"), ("Rifle (Pepperbox)", "riflepepperbox")] {
        assert_eq!(rows_of(&format!("combat.weapon_range_band.{key}.")).len(), 5, "{name}: a firearm reaches five range increments");
        // The engine's rows as filed: a record that states no misfire has no misfire row and prints the dash.
        let misfire = find(&format!("combat.weapon_misfire.{key}")).map_or_else(|| "—".to_owned(), opening);
        let capacity = find(&format!("combat.weapon_capacity.{key}")).unwrap_or_else(|| panic!("{name}: a capacity row")).value;
        let firearm = format!("Misfire {misfire} · Capacity {capacity}");
        assert!(line(name).notes.contains(&firearm), "`{firearm}` under the {name}: {:?}", line(name).notes);
        printed.push(firearm);
    }
    assert!(printed.contains(&"Misfire 1-2 · Capacity 4".to_owned()), "the rifle's record states its misfire and capacity: {printed:?}");
    // STC-45 E3.17: the Inner Sea World Guide's Pistol states its misfire as `FUMBLERANGE:1`
    // (`iswg_equip_arms_armor.lst:26`), the token the oracle's sheet prints as `FIREARM.n.MISFIRE`.
    assert!(printed.contains(&"Misfire 1 · Capacity 1".to_owned()), "the pistol's record states its misfire as FUMBLERANGE: {printed:?}");
    let sword = line("Longsword");
    assert!(sword.notes.iter().all(|note| !note.starts_with("Range: ") && !note.starts_with("Misfire ")), "a melee weapon prints no band or firearm line: {:?}", sword.notes);
    // STC-45 E3.14: the Dagger's thrown line (`daggerthrown`) prints under its line, its attacks and
    // damage total, then its bands; no row of it prints as a line of its own.
    let thrown: Vec<String> = rows_of("combat.weapon_iterative_attack.daggerthrown.").iter().map(|row| format!("{:+}", row.value)).collect();
    let total = find("combat.weapon_damage_total.daggerthrown").map(opening).expect("the thrown dagger's damage total");
    let thrown = format!("Thrown: {}, {total}", thrown.join("/"));
    let dagger = line("Dagger");
    assert!(dagger.notes.contains(&thrown), "`{thrown}` under the Dagger: {:?}", dagger.notes);
    assert!(weapons.rows.iter().all(|row| !row.label.contains("daggerthrown")), "no thrown row prints alone: {:?}", weapons.rows);
    printed.push(thrown);
    let pdf = render(&root, &request(false, false, false));
    keep_pdf("swashbuckler-gunslinger-weapons", &pdf);
    let text = pdf_text(&pdf);
    for words in &printed {
        assert!(text.contains(words.as_str()), "`{words}` prints: {text}");
    }
}

/// A ranged or thrown weapon prints its range bands on one line under its line, each band as its far
/// distance and that band's value (`combat.weapon_range_band.<weapon>.<n>`: the reach its detail
/// states, the row's value), `vs touch AC` where the engine says so: `Range: 20 ft. +12 vs touch AC,
/// 40 ft. +10, ...`. A thrown weapon's bands are its thrown line's. The words the Weapons tab shows.
/// A Swashbuckler 10 / Gunslinger 1 carrying a Pistol and a Dagger; with `PRINT_PF_BLOCKS_OUT` set
/// the PDF is kept as `weapon-range-bands.pdf`.
#[test]
fn print_pf_blocks_weapons_print_each_band_as_distance_and_value() {
    use codex::rules_core::character_input::CharacterClassLevel;
    use codex::saved_character::local_store::SavedCharacterStore;
    let root = seeded("weapons-range-bands", ALDRIC_ID);
    let mut envelope = SavedCharacterStore::load(&root).expect("the seed's envelope loads");
    envelope.character_input.chosen.class_levels = vec![
        CharacterClassLevel { class_id: "class:swashbuckler".to_owned(), level: 10 },
        CharacterClassLevel { class_id: "class:gunslinger".to_owned(), level: 1 },
    ];
    SavedCharacterStore::save(&envelope, &root).expect("the classes save");
    hold(&root, "Pistol", ActiveState::SelectedInactive);
    hold(&root, "Dagger (Base)", ActiveState::SelectedInactive);
    let loaded = load_saved_character_at_root(&root).expect("the build loads");
    let bands_of = |key: &str| -> Vec<&crate::character_hub::ExplanationDto> {
        (1..).map_while(|n| loaded.explanations.iter().find(|row| row.id == format!("combat.weapon_range_band.{key}.{n}"))).collect()
    };
    // Typed here from the engine's words, not read through the print's code: `up to 20 ft.` and
    // `21-40 ft.` read `20 ft.` and `40 ft.`.
    let far = |row: &crate::character_hub::ExplanationDto| -> String {
        let reach = row.detail.split_once('(').and_then(|(_, rest)| rest.split_once(')')).map(|(reach, _)| reach).expect("the band's reach");
        reach.rsplit(['-', ' ']).nth(1).map(|feet| format!("{feet} ft.")).expect("the band's far distance")
    };
    let expected = |key: &str| -> String {
        let bands = bands_of(key);
        assert!(!bands.is_empty(), "{key}: the engine states range bands");
        let words: Vec<String> = bands
            .iter()
            .map(|row| format!("{} {:+}{}", far(row), row.value, if row.detail.contains("Against touch AC.") { " vs touch AC" } else { "" }))
            .collect();
        format!("Range: {}", words.join(", "))
    };
    let pistol = expected("pistol");
    let first = bands_of("pistol")[0];
    assert!(pistol.starts_with(&format!("Range: 20 ft. {:+} vs touch AC, 40 ft. {:+}, ", first.value, first.value - 2)), "the pistol's first bands: {pistol}");
    let dagger = expected("daggerthrown");
    let document = sheet_document_at_root(&root, &request(false, false, false)).expect("the document builds");
    let weapons = &all_weapons(&document);
    let line = |name: &str| weapons.rows.iter().find(|row| row.label.starts_with(name)).unwrap_or_else(|| panic!("a line for {name}: {:?}", weapons.rows));
    for (name, words) in [("Pistol", &pistol), ("Dagger", &dagger)] {
        let bands: Vec<&String> = line(name).notes.iter().filter(|note| note.starts_with("Range") || note.starts_with("Band ")).collect();
        assert_eq!(bands, [words], "{name}: one band line, distance and value: {:?}", line(name).notes);
    }
    let pdf = render(&root, &request(false, false, false));
    keep_pdf("weapon-range-bands", &pdf);
    // The note may wrap in its cell: compare without the spaces and line breaks.
    let squeezed = |text: &str| text.split_whitespace().collect::<String>();
    let text = squeezed(&pdf_text(&pdf));
    for words in [&pistol, &dagger] {
        assert!(text.contains(&squeezed(words)), "`{words}` prints: {text}");
    }
}

/// Each box that holds an attack set (the Attack block's Melee and Ranged, a weapon's Attack cell)
/// is sized for four values of two digits: a Fighter 16 (base attack +16, four attacks) prints each
/// set on one line inside its box, as the looks measure it at their own font (`attack-look`,
/// `weapons-look-sets`: the set's width against the box's room). Letter and A4.
#[test]
fn a_base_attack_sixteen_character_prints_each_attack_set_inside_its_box() {
    use codex::rules_core::character_input::CharacterClassLevel;
    use codex::saved_character::local_store::SavedCharacterStore;
    let root = seeded("attack-sets-fit", ALDRIC_ID);
    let mut envelope = SavedCharacterStore::load(&root).expect("the seed's envelope loads");
    envelope.character_input.chosen.class_levels = vec![CharacterClassLevel { class_id: "class:fighter".to_owned(), level: 16 }];
    SavedCharacterStore::save(&envelope, &root).expect("the class saves");
    hold(&root, "Longbow", ActiveState::SelectedInactive);
    let four = |set: &str| set.split('/').count() == 4;
    for paper in [Paper::Letter, Paper::A4] {
        let (document, _, pdf) = page_one_text(&root, paper, Vec::new());
        keep_pdf(&format!("attack-sets-fit-{paper:?}"), &pdf);
        let attack = document.blocks.iter().find(|block| block.id == "attack").expect("the Attack block");
        for label in ["Melee", "Ranged"] {
            let set = &attack.rows.iter().find(|row| row.label == label).unwrap_or_else(|| panic!("a {label} line")).values[0];
            assert!(four(set), "{paper:?}: {label} prints four attacks: {set}");
        }
        let weapons = document.blocks.iter().find(|block| block.id == "weapons").expect("the Weapons block");
        let cells: Vec<&String> = weapons.rows.iter().skip(1).filter_map(|row| row.values.first()).filter(|cell| four(cell)).collect();
        assert!(cells.len() >= 2, "{paper:?}: the longsword and the longbow print four attacks in their Attack cells: {:?}", weapons.rows);
        let boxes: Vec<serde_json::Value> = ["attack-look", "weapons-look-sets"]
            .iter()
            .flat_map(|label| crate::print::typst::look_metadata(&document, label).expect("the sheet typesets"))
            .flat_map(|fact| fact["sets"].as_array().cloned().unwrap_or_default())
            .collect();
        let measured: Vec<&str> = boxes.iter().filter_map(|set| set["text"].as_str()).collect();
        for set in attack.rows.iter().filter(|row| ["Melee", "Ranged"].contains(&row.label.as_str())).map(|row| &row.values[0]).chain(cells) {
            assert!(measured.contains(&set.as_str()), "{paper:?}: the look measures `{set}`: {boxes:?}");
        }
        for set in &boxes {
            assert_eq!(set["fits"], true, "{paper:?}: `{}` prints on one line inside its box: {set}", set["text"]);
        }
    }
}

/// SD-42 E4.2 (`decisions.md §6, §24`): a copy's properties (a `.pcg` line's `SPROP`) print under
/// its Inventory line, and its own die (`_DAMAGE|2d4`) is the die its Weapons line prints. Aldric
/// carrying a Dagger written with two properties and a 2d4 die; with `PRINT_PF_BLOCKS_OUT` set the
/// PDF is kept as `aldric-copy-overrides.pdf`.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_gear_properties() {
    use codex::saved_character::equipment_sets::{self, CopyKey};
    let root = seeded("gear-properties", ALDRIC_ID);
    hold(&root, "Dagger (Base)", ActiveState::SelectedInactive);
    load_saved_character_at_root(&root).expect("the first load writes the sets");
    let mut sets = equipment_sets::load(&root).unwrap().expect("the sets file");
    let facts = sets.copies.entry(CopyKey { item_id: "Dagger (Base)".to_owned(), bonus: 0, ordinal: 0 }.map_key()).or_default();
    facts.properties = vec!["Keen edge".to_owned(), "Glows faintly".to_owned()];
    facts.damage_override = Some("2d4".to_owned());
    equipment_sets::save(&root, &sets).unwrap();

    let document = sheet_document_at_root(&root, &request(false, false, false)).expect("the document builds");
    let sections = gear_sections(gear_block(&document));
    let carried = &sections.iter().find(|(title, _)| *title == "Carried").expect("Carried").1;
    let dagger = carried.iter().find(|row| row.label.starts_with("Dagger")).unwrap_or_else(|| panic!("the dagger: {carried:?}"));
    assert_eq!(dagger.notes, ["Keen edge", "Glows faintly"], "the properties, under the line, as written");
    let weapons = &all_weapons(&document);
    let line = weapons.rows.iter().find(|row| row.label.starts_with("Dagger")).unwrap_or_else(|| panic!("the dagger's line: {:?}", weapons.rows));
    assert!(line.values[1].starts_with("2d4"), "the copy's die: {line:?}");
    let pdf = render(&root, &request(false, false, false));
    keep_pdf("aldric-copy-overrides", &pdf);
    let text = pdf_text(&pdf);
    let gear: String = text_between(&text, "Gear Item", "Money PP").split_whitespace().collect();
    assert!(gear.contains("Dagger1lbKeenedgeGlowsfaintly"), "the properties under the dagger: {gear}");
    let weapons_text: String = text[text.find("Other Weapons").expect("the Other Weapons block prints")..].split_whitespace().collect();
    assert!(weapons_text.contains("2d4"), "{weapons_text}");
}

/// SD-42 E4.15 (`decisions.md §6, §24`): two copies of one weapon kind, one written with its own die
/// (an imported "Mourn", base Longsword, `_DAMAGE|2d4`) beside a plain Longsword: each line of the
/// Weapons block prints its own copy's damage total, read off the engine's per-copy row.
#[test]
#[ignore = "slow"]
fn per_copy_weapon_rows_two_longswords_print_their_own_dice() {
    use codex::saved_character::equipment_sets::{self, CopyKey};
    const SWORD: &str = "Longsword (Base)";
    let root = seeded("per-copy-weapon-rows", ALDRIC_ID);
    // Aldric wields his own Longsword; Mourn is carried beside it.
    hold(&root, SWORD, ActiveState::SelectedInactive);
    load_saved_character_at_root(&root).expect("the first load writes the sets");
    let mut sets = equipment_sets::load(&root).unwrap().expect("the sets file");
    sets.copies.entry(CopyKey { item_id: SWORD.to_owned(), bonus: 0, ordinal: 0 }.map_key()).or_default().damage_override = Some("2d4".to_owned());
    equipment_sets::save(&root, &sets).unwrap();

    let loaded = load_saved_character_at_root(&root).expect("Aldric loads");
    let dice: Vec<_> = loaded.weapon_damage.iter().filter(|w| w.weapon_record_key.as_deref() == Some(SWORD)).map(|w| w.base_dice.map(|d| (d.count, d.die_size))).collect();
    assert_eq!(dice, [Some((1, 8)), Some((2, 4))], "the plain sword and Mourn: {:?}", loaded.weapon_damage);
    let totals: Vec<_> = loaded.explanations.iter().filter(|row| row.id.starts_with("combat.weapon_damage_total.longsword")).map(|row| row.id.as_str()).collect();
    assert_eq!(totals, ["combat.weapon_damage_total.longsword", "combat.weapon_damage_total.longsword.1"], "a row per copy whose total differs");
    let document = sheet_document_at_root(&root, &request(false, false, false)).expect("the document builds");
    let weapons = &all_weapons(&document);
    let damage: Vec<&str> = weapons.rows.iter().filter(|row| row.label.starts_with("Longsword")).map(|row| row.values[1].as_str()).collect();
    assert_eq!(damage.len(), 2, "one line per sword: {:?}", weapons.rows);
    assert!(damage[0].starts_with("1d8") && damage[1].starts_with("2d4"), "each sword its own die: {damage:?}");
    assert!(!weapons.rows.iter().any(|row| row.label.starts_with("Damage (")), "the per-copy row is behind its line, not a line of its own: {:?}", weapons.rows);
    let math = sheet_document_at_root(&root, &request(false, true, false)).expect("the document builds");
    let breakdown = math.blocks.iter().find(|block| block.id == "weaponsMath").expect("the Weapon Breakdown block");
    let dice: Vec<&str> = breakdown.rows.iter().filter(|row| row.label.starts_with("Longsword")).map(|row| row.values[1].as_str()).collect();
    assert_eq!(dice, ["1d8", "2d4"], "Show the math's Dice cell per copy");
    let printed = pdf_text(&render(&root, &request(false, false, false)));
    let text: String = text_between(&printed, "Weapons Weapon", "Saving Throws").split_whitespace().chain(printed[printed.find("Other Weapons").expect("the Other Weapons block prints")..].split_whitespace()).collect();
    assert!(text.contains("1d8") && text.contains("2d4"), "{text}");
}

/// Every copy is a line of its own: each Weapons row names its line (`copyRow`), the first
/// copy of a kind its kind (`dagger`), a further one `<kind>.<n>`, and two plain Daggers each have a
/// damage total, even where the two totals are the same.
#[test]
#[ignore = "slow"]
fn per_copy_weapon_rows_every_copy_is_a_line() {
    let lines = |loaded: &crate::character_hub::LoadSavedCharacterResponse, record: &str| -> Vec<Option<String>> {
        loaded.weapon_damage.iter().filter(|w| w.weapon_record_key.as_deref() == Some(record)).map(|w| w.copy_row.clone()).collect()
    };
    for id in [ALDRIC_ID, ELOWEN_ID, TOMAS_ID] {
        let root = seeded(&format!("per-copy-lines-{id}"), id);
        let loaded = load_saved_character_at_root(&root).expect("the seed loads");
        assert!(loaded.weapon_damage.iter().all(|w| w.copy_row.is_some()), "{id}: {:?}", loaded.weapon_damage);
    }
    let root = seeded("per-copy-two-daggers", ALDRIC_ID);
    hold(&root, "Dagger (Base)", ActiveState::SelectedInactive);
    hold(&root, "Dagger (Base)", ActiveState::SelectedInactive);
    let loaded = load_saved_character_at_root(&root).expect("Aldric loads");
    assert_eq!(lines(&loaded, "Dagger (Base)"), [Some("dagger".to_owned()), Some("dagger.1".to_owned())]);
    for line in ["dagger", "dagger.1"] {
        assert!(loaded.explanations.iter().any(|row| row.id == format!("combat.weapon_damage_total.{line}")), "{line}");
    }
}

/// SD-41 E4.1 (`decisions.md §25, §28`): identical copies print as one stack, `<name> ×<pieces>`
/// (a bundle's `(20)` dropped once bought), with the engine's weight per copy (`3 × 3 lb`); a
/// created item prints with the weight it states. Aldric carrying three Arrows (20) and a created
/// Lucky Charm of 0.5 lb.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_gear_stacks_and_created_items() {
    let root = seeded("gear-stacks", ALDRIC_ID);
    for _ in 0..3 {
        hold(&root, "Arrows (20)", ActiveState::SelectedInactive);
    }
    create_item(&root, "Lucky Charm", 0.5, None);
    let loaded = load_saved_character_at_root(&root).expect("Aldric loads");
    let arrows: Vec<f64> = loaded.corpus_derived.encumbrance.per_item.iter().filter(|item| item.item_id == "Arrows (20)").map(|item| item.weight_lbs).collect();
    assert_eq!(arrows.len(), 3, "the engine weighs three bundles: {arrows:?}");
    let document = sheet_document_at_root(&root, &request(false, false, false)).expect("the document builds");
    let sections = gear_sections(gear_block(&document));
    let carried = &sections.iter().find(|(title, _)| *title == "Carried").expect("Carried").1;
    let stack = carried.iter().find(|row| row.label.starts_with("Arrows")).unwrap_or_else(|| panic!("the arrows: {carried:?}"));
    assert_eq!(stack.label, "Arrows ×60", "one row, pieces counted");
    assert_eq!(stack.values[1], format!("3 × {}", super::pounds(arrows[0])), "the engine's weight per bundle");
    assert_eq!(carried.iter().filter(|row| row.label.starts_with("Arrows")).count(), 1, "one stack: {carried:?}");
    let charm = carried.iter().find(|row| row.label == "Lucky Charm").unwrap_or_else(|| panic!("the created item: {carried:?}"));
    assert_eq!(charm.values[1], "0.5 lb", "a created item prints its weight");
    let text = pdf_text(&render(&root, &request(false, false, false)));
    let bare: String = text_between(&text, "Gear Item", "Money PP").split_whitespace().collect();
    assert!(bare.contains("Arrows×60") && bare.contains("LuckyCharm"), "{bare}");
}

/// SD-41 E4.1 (`decisions.md §32`): a container over what it holds is flagged on its line; with
/// "Ignore container capacity limits" on, the flag goes and the override prints in the Custom
/// block's override line as the others do. A created Tiny Box (holds 1 lb) holding a Rope (50 ft.).
#[test]
#[ignore = "slow"]
fn print_pf_blocks_gear_capacity_override_hides_the_flag() {
    let root = seeded("gear-capacity", ALDRIC_ID);
    hold(&root, "Rope (50 ft.)", ActiveState::SelectedInactive);
    let tiny = create_item(&root, "Tiny Box", 1.0, Some(1.0));
    move_to(&root, "Rope (50 ft.)", 0, codex::saved_character::equipment_sets::Location::Inside { container: tiny.clone() });
    let over_line = |root: &Path| {
        let document = sheet_document_at_root(root, &request(false, false, false)).expect("the document builds");
        let sections = gear_sections(gear_block(&document));
        let carried = &sections.iter().find(|(title, _)| *title == "Carried").expect("Carried").1;
        let tiny = carried.iter().find(|row| row.label == "Tiny Box").unwrap_or_else(|| panic!("the box: {carried:?}"));
        let custom = document.blocks.iter().find(|block| block.id == "custom").expect("the Custom block");
        let overrides: Vec<String> = custom.rows.iter().filter(|row| row.label == "Overrides on").flat_map(|row| row.notes.clone()).collect();
        (tiny.notes.clone(), overrides)
    };
    let loaded = load_saved_character_at_root(&root).expect("Aldric loads");
    assert!(loaded.container_loads.iter().any(|load| load.copy == tiny && load.over), "the box is over: {:?}", loaded.container_loads);
    let (notes, overrides) = over_line(&root);
    assert!(notes.iter().any(|note| note.ends_with(", over capacity")), "flagged over: {notes:?}");
    assert!(!overrides.iter().any(|tag| tag.contains("container capacity")), "{overrides:?}");
    let mut custom = load_character_custom_at_root(&root).expect("custom loads");
    custom.overrides.ignore_container_capacity = true;
    save_character_custom_at_root(&root, &custom, AT).expect("the flag saves");
    let (notes, overrides) = over_line(&root);
    assert!(!notes.iter().any(|note| note.contains("over capacity")), "no flag under the override: {notes:?}");
    assert!(notes.iter().any(|note| note.starts_with("Holds ")), "the load still prints: {notes:?}");
    assert!(overrides.contains(&"Override: Ignore container capacity limits".to_owned()), "the override line names it: {overrides:?}");
}

/// SD-41 E4.MC (the E4.G gate's proof): Aldric and Elowen each carry a stocked set — a Backpack
/// holding a Pouch (Belt) holding Trail Rations, a Heavy Wooden Shield Not Carried, three
/// Arrow, Flight (20) and a Longbow, a created "Camping" container — with a "Formalwear" set made
/// and left inactive. The first-time print (page 1 + Feats + Inventory) lists the active set only:
/// the pack nests two deep, the shield under Not Carried, the arrows as one stack of 60 with 20 boxes
/// under the bow, Camping with its load. A4 and Letter; with `PRINT_PF_BLOCKS_OUT` set the four PDFs
/// are kept as `<seed>-stocked-<paper>.pdf` for the operator gate.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_gate_stocked_set_prints_by_location() {
    use crate::character_hub::{create_equipment_set_at_root, list_held_equipment_stacks_at_root};
    use codex::saved_character::equipment_sets::Location;
    for (seed, id) in [("aldric", ALDRIC_ID), ("elowen", ELOWEN_ID)] {
        let root = seeded(&format!("gate-stocked-{seed}"), id);
        for item in ["Backpack", "Pouch (Belt)", "Rations (Trail/Per Day)", "Heavy Wooden Shield (Base)", "Longbow (Base)"] {
            hold(&root, item, ActiveState::SelectedInactive);
        }
        for _ in 0..3 {
            hold(&root, "Arrows (Flight/20)", ActiveState::SelectedInactive);
        }
        move_to(&root, "Pouch (Belt)", 0, inside("Backpack"));
        move_to(&root, "Rations (Trail/Per Day)", 0, inside("Pouch (Belt)"));
        move_to(&root, "Heavy Wooden Shield (Base)", 0, Location::NotCarried);
        create_item_for(&root, id, "Camping", 2.0, Some(30.0));
        let sets = create_equipment_set_at_root(&root, "Formalwear", false).expect("the set is made");
        assert_eq!((sets.active.as_str(), sets.names.len()), ("Default", 2), "{seed}: Formalwear made, Default still active: {sets:?}");
        let held = list_held_equipment_stacks_at_root(&root).expect("held");
        let name_of = |item: &str| held.iter().find(|copy| copy.item_id == item).unwrap_or_else(|| panic!("{seed} holds {item}: {held:?}")).name.clone();
        let loaded = load_saved_character_at_root(&root).expect("the seed loads");
        let bow = loaded.weapon_damage.iter().find(|weapon| weapon.weapon_record_key.as_deref() == Some("Longbow (Base)")).expect("the longbow's row");
        assert!(bow.uses_ammunition && bow.ammunition_carried == 60, "{seed}: three bundles of 20 flight arrows count for the bow: {bow:?}");
        for (paper, paper_name) in [(Paper::A4, "a4"), (Paper::Letter, "letter")] {
            let tag = format!("{seed} {paper_name}");
            let printed = PrintRequest { paper, ..request(false, false, false) };
            let document = sheet_document_at_root(&root, &printed).expect("the document builds");
            let sections = gear_sections(gear_block(&document));
            let section = |title: &str| &sections.iter().find(|(name, _)| *name == title).unwrap_or_else(|| panic!("{tag}: `{title}`: {sections:?}")).1;
            let carried = section("Carried");
            let at = |label: &str| carried.iter().position(|row| row.label == label).unwrap_or_else(|| panic!("{tag}: `{label}` under Carried: {carried:?}"));
            let (pack, pouch, rations) = (at(&name_of("Backpack")), at(&name_of("Pouch (Belt)")), at(&name_of("Rations (Trail/Per Day)")));
            assert_eq!((pouch, rations), (pack + 1, pack + 2), "{tag}: pack, pouch in it, rations in that: {carried:?}");
            assert_eq!([carried[pack].kind, carried[pouch].kind, carried[rations].kind], ["item", "in-1", "in-2"], "{tag}: one level deeper per nesting");
            let arrows: Vec<_> = carried.iter().filter(|row| row.label.contains("Flight")).collect();
            assert_eq!(arrows.len(), 1, "{tag}: one stack: {arrows:?}");
            assert!(arrows[0].label.ends_with("×60"), "{tag}: pieces counted: {:?}", arrows[0]);
            let camping = &carried[at("Camping")];
            assert!(camping.notes.iter().any(|note| note.starts_with("Holds ")), "{tag}: Camping states its load: {camping:?}");
            let left: Vec<&str> = section("Not Carried").iter().map(|row| row.label.as_str()).collect();
            assert!(left.contains(&name_of("Heavy Wooden Shield (Base)").as_str()), "{tag}: the shield is Not Carried: {left:?}");
            let pdf = render(&root, &printed);
            keep_pdf(&format!("{seed}-stocked-{paper_name}"), &pdf);
            let bare: String = text_between(&pdf_text(&pdf), "Gear Item", "Money PP").split_whitespace().collect();
            assert_in_order(&bare, &["Carried", "Backpack", "Holds", "Camping", "NotCarried", "Carriedweight"]);
            assert!(!bare.contains("Formalwear"), "{tag}: an inactive set does not print: {bare}");
        }
    }
}

/// E3.2: Money is a block of its own: four coin boxes, PP, GP, SP and CP, each holding the Gear
/// tab's value (`load_character_money`), then a write-in ledger of four lines. Aldric, Letter and A4.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_money_prints_four_coin_boxes() {
    let root = seeded("money-boxes", ALDRIC_ID);
    crate::character_hub::adjust_character_money_at_root(&root, 1_234_567).expect("money adjusts");
    let money = crate::character_hub::load_character_money_at_root(&root).expect("money loads");
    let coins = [("PP", money.platinum), ("GP", money.gold), ("SP", money.silver), ("CP", money.copper)];
    for paper in [Paper::Letter, Paper::A4] {
        let tag = format!("aldric {paper:?}");
        let printed = PrintRequest { paper, ..request(false, false, false) };
        let document = sheet_document_at_root(&root, &printed).expect("the document builds");
        let block = document.blocks.iter().find(|block| block.id == "money").expect("the Money block");
        assert_eq!(block.look.name(), "money", "{tag}: Money prints in its own look");
        let rows: Vec<(&str, &str)> = block.rows.iter().map(|row| (row.label.as_str(), row.values[0].as_str())).collect();
        let values: Vec<String> = coins.iter().map(|(_, value)| value.to_string()).collect();
        let expected: Vec<(&str, &str)> = coins.iter().zip(&values).map(|((label, _), value)| (*label, value.as_str())).collect();
        assert_eq!(rows, expected, "{tag}: four coin boxes with the Gear tab's values");
        let fact = look_fact(&document, "money-look");
        assert_eq!((fact["boxes"].as_u64(), fact["ledger"].as_u64()), (Some(4), Some(4)), "{tag}: four boxes, a four-line ledger: {fact}");
        let gear = document.blocks.iter().find(|block| block.id == "gear").expect("the Gear block");
        assert!(gear.rows.iter().all(|row| !["PP", "GP", "SP", "CP"].contains(&row.label.as_str())), "{tag}: the coins left the Gear block");

        let text = pdf_text(&render(&root, &printed));
        let printed_money = &text[text.find("Money PP").unwrap_or_else(|| panic!("{tag}: the Money block opens with PP: {text}"))..];
        // Each coin's label is over its value in its box; the text extraction runs the two together.
        let bare: String = printed_money.split_whitespace().collect();
        let boxes: String = coins.iter().map(|(label, value)| format!("{label}{value}")).collect();
        assert!(bare.starts_with(&format!("Money{boxes}Ledger")), "{tag}: the four boxes in order, then the ledger: {printed_money}");
        assert!(printed_money.contains("Ledger"), "{tag}: the ledger prints: {printed_money}");
    }
}

/// E3.3 (`decisions.md §23.4`, §23.7 Q3: section 2's daily spells list, custom and pets): the Spells
/// block prints in its own look, per class: the class and its caster level, then per spell level a
/// heading of the save DC, the spells per day and the known / prepared counts, and under it each spell
/// on a line of its own, in two columns: a box per spell per day of that level (one at level 0), then
/// its name. A caster who prepares has no boxes on the heading. Every number is the engine's
/// `explanations` row (`class_chassis.<class>.caster_level`, `.spell_save_dc.spell_level_<n>`,
/// `class_spell.<class>.total_spells_per_day.spell_level_<n>`). Custom and Pets print as compact
/// tables in looks of their own. Elowen (Wizard 5: Light, Fireball) and Aldric (no spell), Letter and A4.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_spells_print_used_boxes_per_level() {
    let root = seeded("spells-look-elowen", ELOWEN_ID);
    let loaded = load_saved_character_at_root(&root).expect("Elowen loads");
    let value_of = |id: String| loaded.explanations.iter().find(|row| row.id == id).map(|row| row.value.to_string());
    // The levels the engine grounds a per-day count for, from its own rows.
    let mut per_day: Vec<(u8, String)> = loaded
        .explanations
        .iter()
        .filter_map(|row| row.id.strip_prefix("class_spell.wizard.total_spells_per_day.spell_level_").map(|level| (level.parse::<u8>().expect("a level"), row.value.to_string())))
        .collect();
    per_day.sort();
    assert!(per_day.iter().any(|(level, _)| *level == 3), "Elowen has third-level slots: {per_day:?}");
    let third_boxes = per_day.iter().find(|(level, _)| *level == 3).expect("third-level slots").1.clone();
    for paper in [Paper::Letter, Paper::A4] {
        let tag = format!("elowen {paper:?}");
        let printed = PrintRequest { paper, ..request(false, false, false) };
        let document = sheet_document_at_root(&root, &printed).expect("the document builds");
        let spells = document.blocks.iter().find(|block| block.id == "spells").expect("the Spells block");
        assert_eq!(spells.look.name(), "spells", "{tag}: Spells prints in its own look");
        let class = spells.rows.iter().find(|row| row.kind == "class").unwrap_or_else(|| panic!("{tag}: a class line: {:?}", spells.rows));
        assert_eq!(class.label, "Wizard", "{tag}");
        assert_eq!(class.values.first().cloned(), value_of("class_chassis.wizard.caster_level".to_owned()), "{tag}: the caster level");
        let levels: Vec<&crate::print::model::SheetRow> = spells.rows.iter().filter(|row| row.kind == "level").collect();
        assert_eq!(levels.len(), per_day.len(), "{tag}: one line per level with slots: {levels:?}");
        for ((level, count), row) in per_day.iter().zip(&levels) {
            assert_eq!(row.label, format!("Level {level}"), "{tag}");
            let dc = value_of(format!("class_chassis.wizard.spell_save_dc.spell_level_{level}")).unwrap_or_else(|| crate::print::layout::NO_VALUE.to_owned());
            assert_eq!(row.values[0], dc, "{tag}: level {level}'s save DC");
            assert_eq!(&row.values[1], count, "{tag}: level {level}'s spells per day");
            let held = match level {
                0 => "1 / 1",
                3 => "1 / 1",
                _ => "0 / 0",
            };
            assert_eq!(row.values[2], held, "{tag}: level {level}'s known / prepared (Light at 0, Fireball at 3)");
        }
        let names: Vec<(&str, &str)> = spells.rows.iter().filter(|row| row.kind == "spell").map(|row| (row.label.as_str(), row.values[0].as_str())).collect();
        assert!(spells.rows.iter().filter(|row| row.kind == "spell").all(|row| row.values[3..].iter().all(String::is_empty)), "{tag}: a spell line holds its level, its component codes and its boxes: {:?}", spells.rows);
        assert_eq!(names, vec![("Light", "0"), ("Fireball", "3")], "{tag}: the spell names by level");
        let fact = look_fact(&document, "spells-look");
        assert_eq!((fact["boxes"].as_u64(), fact["columns"].as_u64()), (Some(0), Some(2)), "{tag}: no box on a level's heading, spells in two columns: {fact}");
        assert_eq!(fact["spell-boxes"], serde_json::json!([1, third_boxes.parse::<u64>().expect("a count")]), "{tag}: Light one box, Fireball one per third-level spell per day: {fact}");

        let text = pdf_text(&render(&root, &printed));
        let block = text_between(&text, "Spells Wizard", "Custom");
        let bare: String = block.split_whitespace().collect();
        let caster = class.values[0].clone();
        assert!(bare.contains(&format!("Casterlevel{caster}")), "{tag}: the caster level prints: {block}");
        let third = levels.iter().find(|row| row.label == "Level 3").expect("level 3");
        let line: String = format!("Level3·DC{}·{}perday", third.values[0], third.values[1]);
        assert!(bare.contains(&line), "{tag}: level 3's DC and per day print on its line: {block}");
        assert_in_order(&bare, &["Light", "Fireball"]);

        // Custom and Pets (section 2): compact tables in looks of their own.
        for (id, look) in [("custom", "custom"), ("pets", "pets")] {
            let block = document.blocks.iter().find(|block| block.id == id).unwrap_or_else(|| panic!("{tag}: the {id} block"));
            assert_eq!(block.look.name(), look, "{tag}: {id} prints in its own look");
        }
        assert!(text.contains("No animal companion or mount."), "{tag}: Pets says so when there is none");
    }
    // No seed holds a companion: the `pets` look typesets one built as `blocks::pets` builds it.
    {
        use crate::print::model::{Look, SheetBlock, SheetDocument, SheetRow};
        let rows = vec![
            SheetRow::new("Animal companion", ["Wolf".to_owned()]).of_kind("companion").with_notes(["From Druid".to_owned()]),
            SheetRow::new("Bite", ["+3".to_owned()]).of_kind("stat"),
            SheetRow::new("AC", ["+4".to_owned()]).of_kind("stat"),
            SheetRow::new("Notes", Vec::<String>::new()).of_kind("notes").with_notes(["Trip on a bite.".to_owned()]),
        ];
        let document = SheetDocument { title: "Pets probe".to_owned(), paper: "us-letter", blocks: vec![SheetBlock::new("Pets", rows).in_look(Look::Pets)] };
        let typeset = crate::print::typst::typeset(&document).expect("the companion typesets");
        assert!(typeset.warnings.is_empty(), "{:?}", typeset.warnings);
        let bare: String = pdf_text(&typeset.pdf).split_whitespace().collect();
        assert_in_order(&bare, &["AnimalcompanionWolf", "FromDruid", "Bite+3", "AC+4", "Notes", "Triponabite."]);
    }
    // A character with no spell prints the block's one line and no class.
    let aldric = seeded("spells-look-aldric", ALDRIC_ID);
    let document = sheet_document_at_root(&aldric, &request(false, false, false)).expect("the document builds");
    let spells = document.blocks.iter().find(|block| block.id == "spells").expect("the Spells block");
    assert_eq!(spells.look.name(), "spells", "aldric: Spells prints in its own look");
    assert!(spells.rows.iter().all(|row| row.kind != "class"), "aldric: no class line: {:?}", spells.rows);
    assert!(pdf_text(&render(&aldric, &request(false, false, false))).contains("No spell is known."));
}

/// The printed spell page (`decisions.md §11` "No screen for the day's spells", D-19): per spell
/// level the number per day; for a caster who knows spells, that many tick boxes and the number
/// known (the engine's `spells_known` row) beside the count held; each spell with a tick box per
/// spell per day of its level (none when the character has no slot of that level) and its component
/// codes (the spell catalog's, as the Spells tab shows them); and a part "Spells from items" with
/// each item spell's rule (the engine's `item_spell.*` row, verbatim) and one tick box per daily use.
/// A wizard (Elowen), a 1st-level sorcerer who knows Magic Missile, and Aldric wearing a Helm of
/// Teleportation. The level-1 line of each page is printed to the test output for the receipt.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_spell_page_prints_per_day_boxes_number_known_codes_and_item_spells() {
    use crate::character_hub::{adjust_character_money_at_root, purchase_equipment_priced_at_root, PriceMode, PurchaseEquipmentResponse};
    use crate::equipment_catalog::{list_market, MarketCategory, MarketFilter};
    use codex::rules_core::character_input::{AcquisitionMode, CharacterClassLevel, SpellSelection};
    use codex::saved_character::local_store::SavedCharacterStore;
    let codes = |spell: &str| crate::spell_catalog::build_spell_catalog().entries.into_iter().find(|entry| entry.key == spell).and_then(|entry| entry.components).unwrap_or_else(|| panic!("the catalog states {spell}'s components"));
    let block_of = |root: &Path| {
        let document = sheet_document_at_root(root, &request(false, false, false)).expect("the document builds");
        let spells = document.blocks.iter().find(|block| block.id == "spells").expect("the Spells block").clone();
        (document, spells)
    };
    let printed = |root: &Path, name: &str| {
        let pdf = render(root, &request(false, false, false));
        keep_pdf(name, &pdf);
        let text = pdf_text(&pdf);
        // The Spells block's level-1 line (after its caster level), else its items part.
        let from = text.find("Caster level").and_then(|at| text[at..].find("Level 1").map(|level| at + level)).or_else(|| text.find("Spells from items"));
        let level_one = from.map(|at| text[at..].chars().take(160).collect::<String>()).unwrap_or_default();
        println!("{name} level-1 line: {level_one}");
        text
    };

    // The wizard: each book spell's codes and boxes; a 9th-level spell in the book of a wizard 5 has none.
    let elowen = seeded("spell-page-elowen", ELOWEN_ID);
    let mut envelope = SavedCharacterStore::load(&elowen).expect("the seed's envelope loads");
    envelope.character_input.chosen.spells_selected.push(SpellSelection { spell_id: "Wish".to_owned(), source_class_id: "class:wizard".to_owned(), acquisition_mode: AcquisitionMode::Known });
    SavedCharacterStore::save(&envelope, &elowen).expect("the wizard saves");
    let (document, spells) = block_of(&elowen);
    let fireball = spells.rows.iter().find(|row| row.kind == "spell" && row.label == "Fireball").expect("Fireball's line");
    assert_eq!(fireball.values[..2], ["3".to_owned(), codes("Fireball")], "the wizard's spell line: its level and component codes");
    let third = spells.rows.iter().find(|row| row.kind == "level" && row.label == "Level 3").expect("the level-3 line").values[1].clone();
    assert_eq!(fireball.values[2], third, "one tick box per third-level spell per day");
    let wish = spells.rows.iter().find(|row| row.kind == "spell" && row.label == "Wish").expect("Wish's line");
    assert_eq!((wish.values[0].as_str(), wish.values[2].as_str()), ("9", ""), "no box above the castable levels");
    let fact = look_fact(&document, "spells-look");
    assert_eq!(fact["boxes"].as_u64(), Some(0), "a caster who prepares has no box on a level's heading: {fact}");
    let text = printed(&elowen, "spell-page-wizard");
    assert!(text.split_whitespace().collect::<String>().contains(&format!("Fireball({})", codes("Fireball")).replace(' ', "")), "the codes print beside the name: {text}");

    // The sorcerer: the number known at level 1 is the engine's row, beside the count held.
    let sorcerer = seeded("spell-page-sorcerer", ALDRIC_ID);
    let mut envelope = SavedCharacterStore::load(&sorcerer).expect("the seed's envelope loads");
    envelope.character_input.chosen.class_levels = vec![CharacterClassLevel { class_id: "class:sorcerer".to_owned(), level: 1 }];
    envelope.character_input.chosen.selected_feats.clear();
    envelope.character_input.chosen.selected_choices.extend(codex::rules_core::class_seeds::canonical_seeds_for("sorcerer", 1).0);
    envelope.character_input.chosen.spells_selected = vec![SpellSelection { spell_id: "Magic Missile".to_owned(), source_class_id: "class:sorcerer".to_owned(), acquisition_mode: AcquisitionMode::Known }];
    SavedCharacterStore::save(&envelope, &sorcerer).expect("the sorcerer saves");
    let loaded = load_saved_character_at_root(&sorcerer).expect("the sorcerer loads");
    let known = loaded.explanations.iter().find(|row| row.id == "class_chassis.sorcerer.spontaneous.spells_known.spell_level_1").expect("the engine's spells-known row at level 1").value;
    let (document, spells) = block_of(&sorcerer);
    let level_one = spells.rows.iter().find(|row| row.kind == "level" && row.label == "Level 1").unwrap_or_else(|| panic!("a level-1 line: {:?}", spells.rows));
    let dc = loaded.explanations.iter().find(|row| row.id == "class_chassis.sorcerer.spontaneous.spell_save_dc.spell_level_1").expect("the engine's save DC row at level 1").value;
    assert_eq!(level_one.values[0], dc.to_string(), "the sorcerer's level-1 save DC is the engine's row");
    assert_eq!(level_one.values[2], format!("1 of {known} / 0"), "the sorcerer's level 1: 1 known of the engine's {known}, none prepared");
    let missile = spells.rows.iter().find(|row| row.kind == "spell" && row.label == "Magic Missile").expect("Magic Missile's line");
    let slots = loaded.explanations.iter().find(|row| row.id == "class_chassis.sorcerer.spontaneous.total_spells_per_day.spell_level_1").expect("the engine's per-day row at level 1").value;
    assert_eq!(missile.values[..3], ["1".to_owned(), codes("Magic Missile"), slots.to_string()], "a known spell's line: level, codes, a box per spell per day");
    let fact = look_fact(&document, "spells-look");
    assert_eq!((fact["boxes"].as_u64(), &fact["spell-boxes"]), (u64::try_from(slots).ok(), &serde_json::json!([slots])), "a caster who knows spells keeps the heading's boxes: {fact}");
    let text = printed(&sorcerer, "spell-page-sorcerer");
    assert!(text.contains(&format!("1 of {known} / 0")), "the number known prints: {text}");

    // An item spell: the engine's rule, verbatim, and one tick box per daily use.
    let helmed = seeded("spell-page-item", ALDRIC_ID);
    adjust_character_money_at_root(&helmed, 10_000_000).expect("funds for the Market");
    let shelf = list_market(MarketFilter { category: MarketCategory::MagicItem, name_contains: Some("Helm of Teleportation".to_owned()), book: None }).entries;
    let helm = shelf.iter().find(|row| row.entry.name == "Helm of Teleportation" && row.entry.cost_gp.is_some()).expect("the Market sells the helm");
    let bought = purchase_equipment_priced_at_root(&helmed, &helm.entry.key, ActiveState::EquippedActive, AT, PriceMode::Standard).expect("the purchase runs");
    assert!(matches!(bought, PurchaseEquipmentResponse::Purchased { .. }), "the helm is bought: {bought:?}");
    set_equipment_active_state_at_root(&helmed, &helm.entry.key, ActiveState::EquippedActive, AT).expect("worn");
    let loaded = load_saved_character_at_root(&helmed).expect("the character loads");
    let rule = loaded.explanations.iter().find(|row| row.id.starts_with("item_spell.helmofteleportation.")).expect("the engine's item-spell row");
    let (document, spells) = block_of(&helmed);
    let item = spells.rows.iter().find(|row| row.kind == "item").unwrap_or_else(|| panic!("an item line: {:?}", spells.rows));
    assert_eq!((item.label.as_str(), item.values[0].clone()), (rule.detail.as_str(), rule.value.to_string()), "the item's rule verbatim, its daily uses");
    let fact = look_fact(&document, "spells-look");
    assert_eq!(fact["item-boxes"].as_u64(), Some(u64::try_from(rule.value).expect("uses")), "one tick box per daily use: {fact}");
    let text = printed(&helmed, "spell-page-item");
    assert_in_order(&text, &["Spells", "Spells from items", &rule.detail]);
}

/// A caster who prepares from the whole class list (a Druid 11) on the printed spell page: one line
/// per spell of the class list at each castable level, each with a box per spell per day of its level
/// (one at level 0), and no boxes on the headings. A held spell of the list prints once; a held spell
/// off the list prints with no box, and no note says the class has no list. The list is never the
/// character's own picks: the saved picks and the Spellbook hold the three held spells only. No
/// stand-in name prints, and Typst raises no diagnostic on either paper.
///
/// Does not cover: domain and spirit slots, and spells an archetype or a feat adds to the list.
#[test]
fn print_pf_blocks_a_caster_who_knows_the_whole_list_prints_each_spell_with_its_boxes() {
    use codex::rules_core::character_input::{AcquisitionMode, CharacterClassLevel, SpellSelection};
    use codex::rules_core::rules_catalog::class_spell_levels::class_spell_list_entries;
    use codex::saved_character::local_store::SavedCharacterStore;
    let root = seeded("spell-page-druid", ALDRIC_ID);
    let mut envelope = SavedCharacterStore::load(&root).expect("the seed's envelope loads");
    envelope.character_input.chosen.class_levels = vec![CharacterClassLevel { class_id: "class:druid".to_owned(), level: 11 }];
    envelope.character_input.chosen.selected_feats.clear();
    envelope.character_input.chosen.ability_scores.wisdom = 18;
    envelope.character_input.chosen.selected_choices.extend(codex::rules_core::class_seeds::canonical_seeds_for("druid", 11).0);
    envelope.character_input.chosen.spells_selected = ["Call Lightning", "Fireball", "Wish"]
        .map(|spell| SpellSelection { spell_id: spell.to_owned(), source_class_id: "class:druid".to_owned(), acquisition_mode: AcquisitionMode::Known })
        .to_vec();
    SavedCharacterStore::save(&envelope, &root).expect("the druid saves");
    let list = class_spell_list_entries("class:druid").expect("the druid's list");
    assert!(list.iter().any(|(key, _)| *key == "Call Lightning") && !list.iter().any(|(key, _)| matches!(*key, "Fireball" | "Wish")), "one held spell on the list, two off it");

    let document = sheet_document_at_root(&root, &request(true, false, false)).expect("the document builds");
    let block = |id: &str| document.blocks.iter().find(|block| block.id == id).unwrap_or_else(|| panic!("the {id} block"));
    let of_kind = |kind: &str| block("spells").rows.iter().filter(|row| row.kind == kind).collect::<Vec<_>>();
    let loaded = load_saved_character_at_root(&root).expect("the druid loads");
    let per_day = |level: u8| loaded.explanations.iter().find(|row| row.id.contains("druid.") && row.id.ends_with(&format!(".total_spells_per_day.spell_level_{level}"))).unwrap_or_else(|| panic!("the engine's per-day row at level {level}")).value;
    let lines = of_kind("spell");
    let (off_list, lines): (Vec<_>, Vec<_>) = lines.into_iter().partition(|row| row.notes.iter().any(|note| note == "not on the class list"));
    for level in 0..=6u8 {
        let at: Vec<_> = lines.iter().filter(|row| row.values[0] == level.to_string()).collect();
        assert_eq!(at.len(), list.iter().filter(|(_, listed)| *listed == level).count(), "level {level}: a line per spell of the list");
        let boxes = if level == 0 { 1 } else { per_day(level) };
        assert!(boxes > 0 && at.iter().all(|row| row.values[2] == boxes.to_string()), "level {level}: {boxes} boxes on each line");
        let heading = of_kind("level").into_iter().find(|row| row.label == format!("Level {level}")).expect("the level's heading");
        assert_eq!(heading.values[1..], [per_day(level).to_string(), at.len().to_string(), String::new()], "level {level}: per day, known, and no boxes on the heading");
    }
    assert!(lines.iter().all(|row| row.values[0].parse::<u8>().is_ok_and(|level| level <= 6)), "no spell of the list above the castable levels");
    // Fireball's level is another class's, so the druid's 3rd-level slots give it no box.
    let off: Vec<_> = off_list.iter().map(|row| (row.label.as_str(), row.values[0].as_str(), row.values[2].as_str())).collect();
    assert_eq!(off, [("Fireball", "3", ""), ("Wish", "9", "")], "a held spell off the list prints, with no box");
    assert!(of_kind("class")[0].notes.is_empty(), "the druid has a list: {:?}", of_kind("class")[0].notes);

    assert_eq!(loaded.spells_selected.len(), 3, "the list is not the character's picks");
    assert_eq!(block("spellbook").rows.iter().filter(|row| row.kind == "spell").count(), 3, "the Spellbook holds the held spells only");

    let fact = look_fact(&document, "spells-look");
    let boxes: Vec<u64> = of_kind("spell").iter().map(|row| row.values[2].parse().unwrap_or(0)).collect();
    assert_eq!((fact["boxes"].as_u64(), &fact["spell-boxes"]), (Some(0), &serde_json::json!(boxes)), "the look draws each line's boxes");
    // The names are all different, so a player can tell two lines apart, and none is a stand-in.
    let names: std::collections::BTreeSet<&str> = lines.iter().map(|row| row.label.as_str()).collect();
    assert_eq!(names.len(), lines.len(), "each line has a name of its own");
    for paper in [Paper::Letter, Paper::A4] {
        let pdf = render(&root, &PrintRequest { paper, ..request(false, false, false) });
        keep_pdf(&format!("spell-page-druid-{paper:?}"), &pdf);
        println!("druid 11 {paper:?}: {} pages", page_count(&pdf));
        let bare = pdf_text(&pdf).split_whitespace().collect::<String>().to_lowercase().replace('-', "");
        assert!(!bare.contains("codexnamedunit"), "{paper:?}: no stand-in name prints");
        assert!(bare.contains("gozreh'strident") || bare.contains("gozreh\u{2019}strident"), "{paper:?}: the converted rule's name prints for a stand-in key");
    }
}

/// A psionic class on the printed spell page: under the Psion's line, its power point total (the
/// engine's `psion_manifesting.power_points` row) with one blank box per point, the powers it knows
/// of the engine's count and its highest power level; its power by level with its component codes.
/// A Psion 1 (Intelligence 16) who knows Control Sound's 1st-level neighbour.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_spell_page_prints_a_psions_power_points_with_a_box_per_point() {
    use codex::rules_core::character_input::{AcquisitionMode, CharacterClassLevel, SpellSelection};
    use codex::rules_core::rules_catalog::class_spell_levels::class_spell_list_entries;
    use codex::saved_character::local_store::SavedCharacterStore;
    let root = seeded("spell-page-psion", ALDRIC_ID);
    let mut envelope = SavedCharacterStore::load(&root).expect("the seed's envelope loads");
    let power = class_spell_list_entries("class:psion").expect("the psion's power list").into_iter().find(|(_, level)| *level == 1).expect("a 1st-level power").0;
    envelope.character_input.chosen.class_levels = vec![CharacterClassLevel { class_id: "class:psion".to_owned(), level: 1 }];
    envelope.character_input.chosen.selected_feats.clear();
    envelope.character_input.chosen.ability_scores.intelligence = 16;
    envelope.character_input.chosen.spells_selected = vec![SpellSelection { spell_id: power.to_owned(), source_class_id: "class:psion".to_owned(), acquisition_mode: AcquisitionMode::Known }];
    SavedCharacterStore::save(&envelope, &root).expect("the psion saves");
    let loaded = load_saved_character_at_root(&root).expect("the psion loads");
    let row = |what: &str| loaded.explanations.iter().find(|row| row.id == format!("class_feature.untabled.psion.psion_manifesting.{what}")).unwrap_or_else(|| panic!("the engine's {what} row")).value;
    let (points, known, highest) = (row("power_points"), row("powers_known"), row("max_power_level"));
    let document = sheet_document_at_root(&root, &request(false, false, false)).expect("the document builds");
    let spells = document.blocks.iter().find(|block| block.id == "spells").expect("the Spells block");
    let line = spells.rows.iter().find(|row| row.kind == "powers").unwrap_or_else(|| panic!("a power points line: {:?}", spells.rows));
    assert_eq!((line.label.as_str(), &line.values[..3]), ("Power points per day", &[points.to_string(), format!("1 of {known}"), highest.to_string()][..]));
    let printed = spells.rows.iter().find(|row| row.kind == "spell" && row.label == power).unwrap_or_else(|| panic!("{power}'s line: {:?}", spells.rows));
    assert_eq!(printed.values[0], "1", "{power} at power level 1");
    // The powers known is the one cap (the line above): the class record's per-level known table
    // (`class_chassis.psion.spells_known.spell_level_N`) is no level line and no `N of M` count.
    let levels: Vec<(&str, &str)> = spells.rows.iter().filter(|row| row.kind == "level").map(|row| (row.label.as_str(), row.values[2].as_str())).collect();
    assert_eq!(levels, vec![("Power level 1", "1 / 0")], "one power level line, no per-level known cap: {:?}", spells.rows);
    let fact = look_fact(&document, "spells-look");
    assert_eq!(fact["power-boxes"].as_u64(), Some(u64::try_from(points).expect("points")), "one blank box per power point: {fact}");
    let pdf = render(&root, &request(false, false, false));
    keep_pdf("spell-page-psion", &pdf);
    let text = pdf_text(&pdf);
    let at = text.find("Power points per day").unwrap_or_else(|| panic!("the power point line prints: {text}"));
    println!("psion power line: {}", text[at..].chars().take(120).collect::<String>());
    assert!(text.split_whitespace().collect::<String>().contains(&format!("Powerpointsperday{points}·Powersknown1of{known}")), "{text}");
}

/// A casting class an archetype grants on the printed spell page: an Investigator 1 and 4 holding the
/// Psychic Detective archetype (its template's `BONUS:PCLEVEL`, `oa_templates.lst:10`) who knows one
/// 1st-level Psychic Detective spell. The page prints a Psychic Detective line whose level-1 per day
/// is the engine's `class_spell.oa.psychic_detective.total_spells_per_day.spell_level_1` row and whose
/// number known is its spells-known row; the template's `-10` extracts leave no extract row and no
/// Investigator spell line.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_spell_page_prints_an_archetypes_granted_casting_class() {
    use codex::rules_core::character_input::{AcquisitionMode, CharacterClassLevel, SpellSelection};
    use codex::rules_core::rules_catalog::class_spell_levels::class_spell_list_entries;
    use codex::saved_character::local_store::SavedCharacterStore;
    let spell = class_spell_list_entries("class:psychic_detective").expect("the Psychic Detective list").into_iter().find(|(_, level)| *level == 1).expect("a 1st-level spell").0;
    for level in [1u8, 4] {
        let root = seeded(&format!("spell-page-psychic-detective-{level}"), ALDRIC_ID);
        let mut envelope = SavedCharacterStore::load(&root).expect("the seed's envelope loads");
        envelope.character_input.chosen.class_levels = vec![CharacterClassLevel { class_id: "class:investigator".to_owned(), level }];
        envelope.character_input.chosen.selected_feats.clear();
        envelope.character_input.chosen.selected_choices.extend(codex::rules_core::class_seeds::canonical_seeds_for("investigator", level).0);
        envelope.character_input.chosen.spells_selected = vec![SpellSelection { spell_id: spell.to_owned(), source_class_id: "class:psychic_detective".to_owned(), acquisition_mode: AcquisitionMode::Known }];
        SavedCharacterStore::save(&envelope, &root).expect("the investigator saves");
        let response = crate::abilities::add_ability_selection_at_root(&root, "archetype", "occult_adventures:class_feature:investigator_archetype_psychic_detective", AT).expect("the archetype add runs");
        assert!(matches!(response, crate::character_hub::CreateCharacterResponse::Saved { .. }), "level {level}: the archetype saves: {response:?}");
        let loaded = load_saved_character_at_root(&root).expect("the investigator loads");
        let row = |what: &str| loaded.explanations.iter().find(|row| row.id == format!("class_spell.oa.psychic_detective.{what}.spell_level_1")).unwrap_or_else(|| panic!("level {level}: the engine's {what} row")).value;
        let (per_day, known) = (row("total_spells_per_day"), row("spells_known"));
        assert!(!loaded.explanations.iter().any(|row| row.id.contains("extracts_per_day")), "level {level}: the template takes every extract");
        let document = sheet_document_at_root(&root, &request(false, false, false)).expect("the document builds");
        let spells = document.blocks.iter().find(|block| block.id == "spells").expect("the Spells block");
        let classes: Vec<&str> = spells.rows.iter().filter(|row| row.kind == "class").map(|row| row.label.as_str()).collect();
        assert_eq!(classes, ["Psychic detective"], "level {level}: the granted class's line, no Investigator line");
        let level_one = spells.rows.iter().find(|row| row.kind == "level" && row.label == "Level 1").unwrap_or_else(|| panic!("level {level}: a level-1 line: {:?}", spells.rows));
        assert_eq!(level_one.values[1..3], [per_day.to_string(), format!("1 of {known} / 0")], "level {level}: the engine's per day and spells known");
        if level == 4 {
            let pdf = render(&root, &request(false, false, false));
            keep_pdf("spell-page-psychic-detective", &pdf);
            let text = pdf_text(&pdf);
            let at = text.find("Psychic detective").unwrap_or_else(|| panic!("the class line prints: {text}"));
            println!("psychic detective lines: {}", text[at..].chars().take(200).collect::<String>());
            assert!(text[at..].contains(&format!("1 of {known} / 0")), "the number known prints: {text}");
        }
    }
}

/// A monster class's casting on the printed spell page: the character holds its race's racial hit
/// dice and `levels`, and knows one 1st-level spell of `slug`'s list. The page prints one line for
/// the caster, and its level-1 line is the engine's `<prefix>.total_spells_per_day.spell_level_1`
/// and `spells_known` rows.
fn assert_monster_tabled_caster_prints_its_spell_rows(slug: &str, prefix: &str, race: &str, levels: &[(&str, u8)]) {
    use codex::rules_core::character_input::{AcquisitionMode, CharacterClassLevel, SpellSelection};
    use codex::rules_core::pilot_compute::class_chassis_sheet_rules::racial_class_level;
    use codex::rules_core::rules_catalog::class_spell_levels::class_spell_list_entries;
    use codex::saved_character::local_store::SavedCharacterStore;
    let class_id = format!("class:{slug}");
    let spell = class_spell_list_entries(&class_id).expect("the class's spell list").into_iter().find(|(_, level)| *level == 1).expect("a 1st-level spell").0;
    let root = seeded(&format!("spell-page-{slug}"), ALDRIC_ID);
    let mut envelope = SavedCharacterStore::load(&root).expect("the seed's envelope loads");
    let (racial_class, hit_dice) = racial_class_level(race).expect("the race's racial hit dice");
    envelope.character_input.chosen.race_id = race.to_owned();
    envelope.character_input.chosen.class_levels = std::iter::once(CharacterClassLevel { class_id: racial_class, level: hit_dice })
        .chain(levels.iter().map(|(class_id, level)| CharacterClassLevel { class_id: (*class_id).to_owned(), level: *level }))
        .collect();
    envelope.character_input.chosen.selected_feats.clear();
    envelope.character_input.chosen.spells_selected = vec![SpellSelection { spell_id: spell.to_owned(), source_class_id: class_id.clone(), acquisition_mode: AcquisitionMode::Known }];
    SavedCharacterStore::save(&envelope, &root).expect("the character saves");
    let loaded = load_saved_character_at_root(&root).expect("the character loads");
    let row = |what: &str| loaded.explanations.iter().find(|row| row.id == format!("{prefix}.{what}.spell_level_1")).unwrap_or_else(|| panic!("{slug}: the engine's {what} row")).value;
    let (per_day, known) = (row("total_spells_per_day"), row("spells_known"));
    let document = sheet_document_at_root(&root, &request(false, false, false)).expect("the document builds");
    let spells = document.blocks.iter().find(|block| block.id == "spells").expect("the Spells block");
    let classes: Vec<&str> = spells.rows.iter().filter(|row| row.kind == "class").map(|row| row.label.as_str()).collect();
    assert_eq!(classes, [super::words_of(slug)], "{slug}: the caster's line");
    let level_one = spells.rows.iter().find(|row| row.kind == "level" && row.label == "Level 1").unwrap_or_else(|| panic!("{slug}: a level-1 line: {:?}", spells.rows));
    assert_eq!(level_one.values[1..3], [per_day.to_string(), format!("1 of {known} / 0")], "{slug}: the engine's per day and spells known");
    assert!(spells.rows.iter().any(|row| row.kind == "spell" && row.label == spell), "{slug}: {spell}'s line: {:?}", spells.rows);
}

/// A Naga (Guardian) with Guardian Naga 12, the level its table opens 1st-level spells.
#[test]
fn print_pf_blocks_a_guardian_naga_tabled_caster_prints_its_spell_rows() {
    assert_monster_tabled_caster_prints_its_spell_rows("guardian_naga", "class_spell.b1.guardian_naga", "race:naga (guardian)", &[("class:guardian_naga", 12)]);
}

/// A Naga (Spirit) with Spirit Naga 10, the level its table opens 1st-level spells.
#[test]
fn print_pf_blocks_a_spirit_naga_tabled_caster_prints_its_spell_rows() {
    assert_monster_tabled_caster_prints_its_spell_rows("spirit_naga", "class_spell.b1.spirit_naga", "race:naga (spirit)", &[("class:spirit_naga", 10)]);
}

/// A Couatl holding only its racial hit dice: its race grants Sorcerer/Cleric (Arcane) caster level 9.
#[test]
fn print_pf_blocks_a_couatls_sorcerer_cleric_arcane_tabled_caster_prints_its_spell_rows() {
    assert_monster_tabled_caster_prints_its_spell_rows("sorcerer_cleric_arcane", "class_spell.ce.sorcerer_cleric_arcane", "race:couatl", &[]);
}

/// E3.3 (`decisions.md §22` "2: A": the Spellbook prints spells only; R3: PCGen's 3x5 cards as the
/// picture): one entry per held spell, its name, school, level for the class that holds it, casting
/// time, range, duration, saving throw, spell resistance and its text, the entries two to a line.
/// Each field is the spell rule's own words (its stat-block lines), never re-derived. Elowen's
/// Fireball and Light, Letter and A4.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_spellbook_prints_card_entries() {
    let root = seeded("spellbook-cards-elowen", ELOWEN_ID);
    let loaded = load_saved_character_at_root(&root).expect("Elowen loads");
    for paper in [Paper::Letter, Paper::A4] {
        let tag = format!("elowen {paper:?}");
        let printed = PrintRequest { paper, ..request(true, false, false) };
        let document = sheet_document_at_root(&root, &printed).expect("the document builds");
        let book = document.blocks.iter().find(|block| block.id == "spellbook").expect("the Spellbook block");
        assert_eq!(book.look.name(), "spellbook", "{tag}: the Spellbook prints in its own look");
        let captions = book.rows.iter().find(|row| row.kind == "captions").expect("the field captions");
        let expected_captions = ["School", "Level", "Casting time", "Components", "Range", "Target or area", "Duration", "Saving throw", "Spell resistance"];
        assert_eq!(captions.values, expected_captions.map(str::to_owned).to_vec(), "{tag}: the card's fields");
        let field = |row: &crate::print::model::SheetRow, caption: &str| row.values[expected_captions.iter().position(|c| *c == caption).expect("a caption")].clone();
        let entries: Vec<&crate::print::model::SheetRow> = book.rows.iter().filter(|row| row.kind == "spell").collect();
        assert_eq!(entries.iter().map(|row| row.label.as_str()).collect::<Vec<_>>(), vec!["Light", "Fireball"], "{tag}: one entry per held spell");
        let fireball = entries[1];
        // The school with its descriptor, the way the books print it; the record's later
        // `School: FireSchool` line (its elemental-school tag) is not the spell's school.
        assert_eq!(field(fireball, "School"), "Evocation [Fire]", "{tag}: {fireball:?}");
        assert_eq!(field(fireball, "Level"), "Wizard 3", "{tag}");
        assert_eq!(field(fireball, "Casting time"), "1 standard action", "{tag}");
        let line = loaded.sheet_lines.iter().find(|line| line.kind == "spell" && line.label == "Fireball").expect("Fireball's line");
        let range = line.prose.lines().find_map(|l| l.strip_prefix("Range: ")).expect("the rule states a range");
        assert_eq!(field(fireball, "Range"), range, "{tag}: the range is the rule's own words");
        assert_eq!(field(fireball, "Duration"), "Instantaneous", "{tag}");
        assert_eq!(field(fireball, "Saving throw"), "Reflex half", "{tag}");
        assert_eq!(field(fireball, "Spell resistance"), "Yes", "{tag}");
        assert_eq!(field(entries[0], "Level"), "Wizard 0", "{tag}: Light is a cantrip");
        // The text is the rule's words with the stat-block lines lifted out into the fields.
        let text_lines: Vec<&str> = line.prose.lines().filter(|l| !l.starts_with("Casting time: ") && !l.starts_with("Duration: ")).collect();
        assert!(fireball.notes.iter().any(|note| text_lines.contains(&note.as_str())), "{tag}: the rule's text: {fireball:?}");
        assert!(fireball.notes.iter().all(|note| !note.starts_with("Casting time: ")), "{tag}: no stat-block line left in the text: {fireball:?}");
        let fact = look_fact(&document, "spellbook-look");
        assert_eq!((fact["entries"].as_u64(), fact["columns"].as_u64()), (Some(2), Some(2)), "{tag}: two entries, two to a line: {fact}");

        let text = pdf_text(&render(&root, &printed));
        let spellbook = &text[text.find("Spellbook Spellbook").unwrap_or_else(|| panic!("{tag}: the Spellbook section: {text}"))..];
        let bare: String = spellbook.split_whitespace().collect();
        for pair in ["Fireball", "Level:Wizard3", "Castingtime:1standardaction", "Duration:Instantaneous", "Savingthrow:Reflexhalf", "Spellresistance:Yes"] {
            assert!(bare.contains(pair), "{tag}: the Fireball card prints `{pair}`: {spellbook}");
        }
    }
}

/// The thirteen labels of the Bio section's details form (E3.4, `decisions.md §23.1` item 5), in order.
const BIO_LABELS: [&str; 13] = ["Alignment", "Deity", "Sex", "Age", "Height", "Weight", "Hair", "Eyes", "Size", "Vision", "Race", "Class and level", "Player"];

/// E3.4 (`decisions.md §23.1` item 5, §24.9): the Bio section opens its page with the details form
/// (the thirteen labels in order, an empty field its label and a blank line), then the Biography
/// as paragraphs, then each campaign's name and description, then blank ruled lines to the page's
/// foot (the look's own measure: the room left under the last line is less than one line).
/// Aldric with a saved bio (Hair left empty), a Biography of two paragraphs and one campaign,
/// Letter and A4.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_bio_prints_every_detail_then_notes_then_ruled_lines() {
    let root = seeded("bio-page", ALDRIC_ID);
    let bio = CharacterBioDto {
        player_name: "Todd".to_owned(),
        alignment: "Lawful Good".to_owned(),
        deity: "Iomedae".to_owned(),
        sex: "Male".to_owned(),
        age: "27".to_owned(),
        height: "6 ft. 1 in.".to_owned(),
        weight: "190 lb".to_owned(),
        eyes: "Grey".to_owned(),
        biography: "Born in Sandpoint to a family of smiths.\nSworn to the Inheritor at sixteen.".to_owned(),
        ..load_character_bio_at_root(&root).expect("the bio loads")
    };
    save_character_bio_at_root(&root, &bio).expect("the bio saves");
    let loaded = load_saved_character_at_root(&root).expect("the seed loads");
    let campaign = CampaignNote { name: "Rise of the Runelords".to_owned(), description: "Sandpoint, autumn 4707.".to_owned() };
    for paper in [Paper::Letter, Paper::A4] {
        let tag = format!("aldric bio {paper:?}");
        let printed = PrintRequest { paper, campaigns: vec![campaign.clone()], ..request(false, false, true) };
        let document = sheet_document_at_root(&root, &printed).expect("the document builds");
        let at = document.blocks.iter().position(|block| block.id == "characterDetails").expect("the details print");
        assert_eq!(document.blocks[at - 2].id, "bioTitle", "{tag}: the Languages line, then the details, open the Bio section");
        assert_eq!(document.blocks[at].look.name(), "bio", "{tag}: the details print in the bio look");
        let pdf = render(&root, &printed);
        let pages = page_count(&pdf);
        let on_pages = pages_text(&pdf_text(&pdf), &document.title, pages);
        // SD-43 E2.4: the Rest and Recovery block follows on the page after the details page.
        let at = on_pages.iter().position(|page| page.starts_with("Bio Languages")).unwrap_or_else(|| panic!("{tag}: a page opens with the details: {on_pages:?}"));
        assert!(on_pages.last().is_some_and(|last| last.starts_with("Rest and Recovery")), "{tag}: the rest block is the last page: {on_pages:?}");
        let page = &on_pages[at];
        let values = [
            "Lawful Good",
            "Iomedae",
            "Male",
            "27",
            "6 ft. 1 in.",
            "190 lb",
            "",
            "Grey",
            "",
            "",
            "",
            "",
            "Todd",
        ];
        let mut order: Vec<&str> = Vec::new();
        for (label, value) in BIO_LABELS.iter().zip(values) {
            order.push(label);
            if !value.is_empty() {
                order.push(value);
            }
        }
        order.extend(["Biography", "Born in Sandpoint to a family of smiths.", "Sworn to the Inheritor at sixteen.", "Rise of the Runelords", "Sandpoint, autumn 4707."]);
        assert_in_order(page, &order);
        assert!(page.contains("Hair Eyes Grey"), "{tag}: the empty Hair prints its label and a blank line: {page}");
        assert!(page.contains(&format!("Race {}", super::core::race_label(&loaded.summary.race_id))), "{tag}: {page}");
        assert!(page.contains(&format!("Class and level {}", super::core::class_label(&loaded.summary.class_summary))), "{tag}: {page}");
        let ruled = look_fact(&document, "bio-look");
        let lines = ruled["lines"].as_u64().expect("the look states its lines");
        let left = ruled["left"].as_f64().expect("the look states the room left");
        let slot = ruled["slot"].as_f64().expect("the look states a line's height");
        assert!(lines >= 10, "{tag}: blank ruled lines follow the notes: {ruled}");
        assert!((0.0..slot).contains(&left), "{tag}: the ruled lines run to the page's foot: {ruled}");
        if let Ok(out) = std::env::var("PRINT_PF_BLOCKS_OUT") {
            std::fs::create_dir_all(&out).expect("the output dir is creatable");
            std::fs::write(Path::new(&out).join(format!("bio-{paper:?}.pdf")), &pdf).expect("the PDF writes");
        }
    }
}

/// E3.4: the interim Identity block is gone: no block is headed Identity, the details print once,
/// as the Bio section's first block, and page 1 and the sections before Bio print none of the
/// details' labels. Aldric with Bio ticked and with every option, Letter.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_no_identity_block_before_the_bio() {
    let root = seeded("no-identity", ALDRIC_ID);
    for (options, all) in [("bio", false), ("all", true)] {
        let tag = format!("aldric {options}");
        let printed = PrintRequest { paper: Paper::Letter, ..request(all, all, true) };
        let document = sheet_document_at_root(&root, &printed).expect("the document builds");
        assert!(document.blocks.iter().all(|block| block.heading != "Identity" && block.id != "bioNotes"), "{tag}: no Identity or bioNotes block");
        let ids: Vec<&str> = document.blocks.iter().map(|block| block.id).collect();
        let title = ids.iter().position(|id| *id == "bioTitle").expect("the Bio section prints");
        assert_eq!(ids.iter().position(|id| *id == "characterDetails"), Some(title + 2), "{tag}: the details follow the Languages, the Bio section's first blocks: {ids:?}");
        assert_eq!(ids.iter().filter(|id| **id == "characterDetails").count(), 1, "{tag}: the details print once");
        let text = pdf_text(&render(&root, &printed));
        assert!(!text.contains("Identity"), "{tag}: no Identity heading prints: {text}");
        let before = &text[..text.find("Bio Languages").expect("the Bio section opens with the details")];
        for label in ["Alignment", "Deity", "Player", "Vision"] {
            assert!(!before.contains(label), "{tag}: `{label}` prints only on the Bio page");
        }
    }
}

/// The breakdown lines the E2.MC tree's page-1 builders printed (`git show
/// f5e4c781b2:apps/desktop/src-tauri/src/print/blocks/{core,skills,gear}.rs`), the list fixed here
/// from the load response the way those builders read it: each line its label, then each non-empty
/// cell in the old column order. Initiative: total, Dex modifier. Saves: total, base, ability
/// modifier. Skills (every `skill.total.<skill>` row): the class-skill mark, the total, the key
/// ability and its modifier, the ranks, the armor-check mark. Weapons (every weapon in hand): attack,
/// dice, Str, Enh., damage bonus, threat range from, critical, wield; then each feat's damage note.
fn page_one_breakdown_lines(loaded: &crate::character_hub::LoadSavedCharacterResponse) -> Vec<String> {
    use crate::print::layout::{signed, NO_VALUE};
    let sign = |value: Option<i16>| value.map_or_else(|| NO_VALUE.to_owned(), signed);
    let row = |id: &str| loaded.explanations.iter().find(|row| row.id == id);
    let snapshot = loaded.snapshot.as_ref().expect("the seed computes");
    let modifiers = &snapshot.ability_modifiers;
    let line = |label: &str, cells: Vec<String>| {
        std::iter::once(label.to_owned()).chain(cells.into_iter().filter(|cell| !cell.is_empty())).collect::<Vec<_>>().join(" ")
    };
    let mut lines = vec![line("Initiative", vec![sign(row("initiative.total").map(|r| r.value)), signed(modifiers.dexterity)])];
    for (label, total, base, ability) in [
        ("Fortitude", snapshot.total_saves.fortitude, snapshot.base_saves.fortitude, modifiers.constitution),
        ("Reflex", snapshot.total_saves.reflex, snapshot.base_saves.reflex, modifiers.dexterity),
        ("Will", snapshot.total_saves.will, snapshot.base_saves.will, modifiers.wisdom),
    ] {
        lines.push(line(label, vec![signed(total), signed(base), signed(ability)]));
    }
    let package = codex::rules_core::sheet_rule_package::package().as_ref().expect("the sheet-rule package loads");
    for total in loaded.explanations.iter().filter(|row| row.id.starts_with("skill.total.")) {
        let slug = total.id.trim_start_matches("skill.total.");
        let id = format!("skill:{slug}");
        let ability = [("Str", modifiers.strength), ("Dex", modifiers.dexterity), ("Int", modifiers.intelligence), ("Wis", modifiers.wisdom), ("Cha", modifiers.charisma)]
            .into_iter()
            .zip(["strength", "dexterity", "intelligence", "wisdom", "charisma"])
            .find(|(_, field)| codex::rules_core::equipment_effects::skill_set_rows(field).contains(&id))
            .map_or_else(|| NO_VALUE.to_owned(), |((abbreviation, modifier), _)| format!("{abbreviation} {}", signed(modifier)));
        let ranks: u32 = loaded.skill_allocations.iter().filter(|a| a.skill_id == id).map(|a| u32::from(a.ranks)).sum();
        let armor_check = package.find("skill", slug).and_then(|rule| package.rule(rule)).is_some_and(|rule| rule.tags.iter().any(|tag| tag == "ACHECK"));
        lines.push(line(
            &super::skills::skill_name(slug),
            vec![
                if total.detail.contains("class skill +3") { "X".to_owned() } else { String::new() },
                signed(total.value),
                ability,
                ranks.to_string(),
                if armor_check { "*".to_owned() } else { String::new() },
            ],
        ));
    }
    for weapon in &loaded.weapon_damage {
        let name = loaded
            .corpus_derived
            .equipped_items
            .iter()
            .find(|item| item.item_id == weapon.weapon_item_id)
            .map(|item| item.equipment_record_name.clone())
            .or_else(|| weapon.weapon_record_key.clone())
            .unwrap_or_else(|| weapon.weapon_item_id.clone());
        let record = weapon.weapon_record_key.clone().unwrap_or_else(|| name.clone());
        let record = record.strip_prefix("item:").unwrap_or(&record);
        let key: String = record.strip_suffix(" (Base)").unwrap_or(record).chars().filter(char::is_ascii_alphanumeric).map(|c| c.to_ascii_lowercase()).collect();
        let per_weapon = |prefix: &str| row(&format!("{prefix}{key}"));
        let critical = match (
            weapon.critical_threat_range.map(|[low, high]| if low == high { low.to_string() } else { format!("{low}-{high}") }),
            weapon.critical_multiplier.map(|m| format!("x{m}")),
        ) {
            (Some(range), Some(multiplier)) => format!("{range}/{multiplier}"),
            (Some(one), None) | (None, Some(one)) => one,
            (None, None) => NO_VALUE.to_owned(),
        };
        let wield = weapon.wield_category.as_deref().map_or_else(
            || NO_VALUE.to_owned(),
            |raw| raw.chars().enumerate().flat_map(|(i, c)| if i > 0 && c.is_uppercase() { vec![' ', c] } else { vec![c] }).collect(),
        );
        // The line's marks (SD-41 E4.1, `decisions.md §9, §22`): carried, nonlethal.
        let name = format!("{name}{}{}", if weapon.in_hand { "" } else { " (carried)" }, if weapon.nonlethal { " (nonlethal)" } else { "" });
        lines.push(line(
            &name,
            vec![
                sign(per_weapon("combat.weapon_attack_bonus.").map(|r| r.value)),
                weapon.base_dice.as_ref().map_or_else(|| NO_VALUE.to_owned(), |dice| format!("{}d{}", dice.count, dice.die_size)),
                sign(weapon.str_damage_modifier),
                sign(weapon.enhancement_damage_bonus),
                sign(per_weapon("combat.weapon_damage_bonus.").map(|r| r.value)),
                per_weapon("combat.weapon_threat_range_low.").map_or_else(|| NO_VALUE.to_owned(), |r| r.value.to_string()),
                critical,
                wield,
            ],
        ));
        lines.extend(weapon.feat_effects.iter().map(|effect| format!("{}: {} damage", effect.feat_key, signed(effect.damage_bonus))));
    }
    lines
}

/// The Math section's pages as text: from the page its title opens to the sheet's end.
fn math_pages(document: &crate::print::model::SheetDocument, pdf: &[u8]) -> String {
    let on_pages = pages_text(&pdf_text(pdf), &document.title, page_count(pdf));
    let at = on_pages.iter().position(|page| page.starts_with("Math")).expect("the Math section opens a page");
    on_pages[at..].join(" ")
}

/// E3.5 (`decisions.md §23.1` item 4, §24.3.7): the Math section's pages carry every breakdown page 1
/// dropped at E2.9–E2.11: each line the E2.MC tree printed in a page-1 breakdown cell (the list
/// above) prints on the math pages, then the derivation lines. Aldric and Elowen, Letter and A4.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_math_pages_print_every_page_one_breakdown() {
    for (tag, id) in [("breakdown-aldric", ALDRIC_ID), ("breakdown-elowen", ELOWEN_ID)] {
        let root = seeded(tag, id);
        let loaded = load_saved_character_at_root(&root).expect("the seed loads");
        let expected = page_one_breakdown_lines(&loaded);
        assert!(expected.len() > 4 + loaded.weapon_damage.len(), "{tag}: initiative, three saves and the skills at least: {expected:?}");
        for paper in [Paper::Letter, Paper::A4] {
            let printed = PrintRequest { paper, ..request(false, true, false) };
            let document = sheet_document_at_root(&root, &printed).expect("the document builds");
            let pdf = render(&root, &printed);
            let math = math_pages(&document, &pdf);
            for line in &expected {
                assert!(math.contains(line.as_str()), "{tag} {paper:?}: the math pages print `{line}`: {math}");
            }
            let derivations = math.find(MATH).unwrap_or_else(|| panic!("{tag} {paper:?}: the derivation lines print: {math}"));
            assert!(math.find(expected.last().expect("a line").as_str()).is_some_and(|at| at < derivations), "{tag} {paper:?}: the breakdowns, then the derivation lines");
            assert_eq!(document.blocks.iter().find(|block| block.heading == MATH).map(|block| block.look.name()), Some("math"), "{tag}: the derivation lines print in the math look");
            if let Ok(out) = std::env::var("PRINT_PF_BLOCKS_OUT") {
                std::fs::create_dir_all(&out).expect("the output dir is creatable");
                std::fs::write(Path::new(&out).join(format!("math-{tag}-{paper:?}.pdf")), &pdf).expect("the PDF writes");
            }
        }
    }
}

/// E3.5: the Math section is built from what page 1 is built from, not from page 1's printed blocks:
/// typeset alone (its title and blocks, no page 1 and no other section), it prints every breakdown
/// line and the derivation lines. Aldric and Elowen, Letter.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_math_pages_print_without_the_main_sheet() {
    for (tag, id) in [("math-alone-aldric", ALDRIC_ID), ("math-alone-elowen", ELOWEN_ID)] {
        let root = seeded(tag, id);
        let loaded = load_saved_character_at_root(&root).expect("the seed loads");
        let mut document = sheet_document_at_root(&root, &PrintRequest { paper: Paper::Letter, ..request(false, true, false) }).expect("the document builds");
        let at = document.blocks.iter().position(|block| block.id == "mathTitle").expect("the Math section prints");
        document.blocks.drain(..at);
        let typeset = crate::print::typst::typeset(&document).expect("the Math section typesets alone");
        assert!(typeset.warnings.is_empty(), "{tag}: no diagnostics: {:?}", typeset.warnings);
        let text = pdf_text(&typeset.pdf);
        let lines = page_one_breakdown_lines(&loaded);
        assert_in_order(&text, &["Math", lines[0].as_str()]);
        for line in lines {
            assert!(text.contains(line.as_str()), "{tag}: the Math section alone prints `{line}`: {text}");
        }
        assert!(text.contains(MATH) && text.contains("initiative.total"), "{tag}: then the derivation lines: {text}");
    }
}

/// E3.7 (`decisions.md §24.3.7`): the Progression section prints the Show Progression drawer's
/// content (`list_progression_ledger_at_root`, read as the drawer reads it) level by level, on pages
/// of its own under the title `Progression`, between Bio and Math: one entry per character level,
/// `Level <n> · <class> <class level>` (the drawer's heading), then the feats and spells the ledger holds at that
/// level, by the ledger's names. Elowen (Wizard 5) prints five entries, Aldric (Fighter 3) three.
/// Every option (until E4.1 the section prints with the `all` set only), Letter and A4.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_progression_prints_each_level() {
    for (tag, id, levels) in [("progression-elowen", ELOWEN_ID, 5), ("progression-aldric", ALDRIC_ID, 3)] {
        let root = seeded(tag, id);
        let ledger = crate::character_ledger::list_progression_ledger_at_root(&root).expect("the seed's ledger lists");
        assert_eq!(ledger.levels.len(), levels, "{tag}: the ledger holds {levels} levels");
        let feats: usize = ledger.levels.iter().map(|level| level.taken.feats.len()).sum();
        assert!(feats > 0, "{tag}: the ledger places a feat at some level, so the check below checks something: {ledger:?}");
        for paper in [Paper::Letter, Paper::A4] {
            let printed = PrintRequest { paper, ..request(true, true, true) };
            let document = sheet_document_at_root(&root, &printed).expect("the document builds");
            let titles: Vec<&str> = document.blocks.iter().filter(|block| block.look.name() == "section-title").map(|block| block.heading.as_str()).collect();
            assert_eq!(titles, ["Abilities and Feats", "Inventory", "Spellbook", "Bio", "Progression", "Math"], "{tag} {paper:?}: Progression sits between Bio and Math");

            let pdf = render(&root, &printed);
            let on_pages = pages_text(&pdf_text(&pdf), &document.title, page_count(&pdf));
            let opens = |title: &str| on_pages.iter().position(|page| page.starts_with(title)).unwrap_or_else(|| panic!("{tag} {paper:?}: `{title}` opens a page"));
            let (bio, progression, math) = (opens("Bio"), opens("Progression"), opens("Math"));
            assert!(bio < progression && progression < math, "{tag} {paper:?}: Bio (page {}), Progression (page {}), Math (page {})", bio + 1, progression + 1, math + 1);
            let text = on_pages[progression..math].join(" ");

            let entries: Vec<String> =
                ledger.levels.iter().map(|level| format!("Level {} · {} {}", level.character_level, super::core::class_name(&level.class_id), level.class_level)).collect();
            let mut starts = Vec::new();
            let mut from = 0;
            for entry in &entries {
                let at = text[from..].find(entry.as_str()).unwrap_or_else(|| panic!("{tag} {paper:?}: `{entry}` prints, after the level before it: {text}"));
                from += at + entry.len();
                starts.push(from);
            }
            for (at, level) in ledger.levels.iter().enumerate() {
                let end = starts.get(at + 1).map_or(text.len(), |next| next - entries[at + 1].len());
                let held = &text[starts[at]..end];
                for feat in &level.taken.feats {
                    assert!(held.contains(feat.name.as_str()), "{tag} {paper:?}: level {} prints its feat `{}`: {held}", level.character_level, feat.name);
                }
                for spell in &level.taken.spells {
                    assert!(held.contains(spell.id.as_str()), "{tag} {paper:?}: level {} prints its spell `{}`: {held}", level.character_level, spell.id);
                }
            }
            if let Ok(out) = std::env::var("PRINT_PF_BLOCKS_OUT") {
                std::fs::create_dir_all(&out).expect("the output dir is creatable");
                std::fs::write(Path::new(&out).join(format!("progression-{tag}-{paper:?}.pdf")), &pdf).expect("the PDF writes");
            }
        }
    }
}

/// A table line prints whole (E3.MC): the Actions table's line with words under it (a racial trait's
/// text) keeps its name, kind, value and first words as one run on one page, so a page break never
/// parts a line from its words and no words print against the captions repeated on the next page.
/// Elowen's A4 Actions table crosses page 3 to 4 at the Languages trait.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_a_table_line_keeps_its_words_on_its_page() {
    let unspaced = |text: &str| text.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    for (tag, id) in [("aldric", ALDRIC_ID), ("elowen", ELOWEN_ID)] {
        let root = seeded(&format!("line-whole-{tag}"), id);
        for paper in [Paper::Letter, Paper::A4] {
            let printed = PrintRequest { paper, ..request(false, false, false) };
            let document = sheet_document_at_root(&root, &printed).expect("the document builds");
            let text = unspaced(&pdf_text(&render(&root, &printed)));
            let block = document.blocks.iter().find(|block| block.id == "actions").expect("the Actions block");
            let mut lines = 0;
            for row in block.rows.iter().filter(|row| row.kind != "captions" && !row.notes.is_empty()) {
                let value = row.values.iter().filter(|value| !value.is_empty()).cloned().collect::<Vec<_>>().join(", ");
                let line = unspaced(&format!("{}{}{}{}", row.label, row.kind, value, row.notes[0]));
                assert!(text.contains(&line), "{tag} {paper:?}: `{}` prints with its words on one page: {line}", row.label);
                lines += 1;
            }
            assert!(lines > 0, "{tag} {paper:?}: the Actions table holds a line with words");
        }
    }
}

/// The ranks with no Skills panel total print their words on page 1 (E3.MC; found by the `.pcg`
/// population probe: PCGen's CodeMonkey and 35e_Bard hold Craft (Pottery) ranks). `skills.rs` sends
/// the line with no total; `SheetBlock::new` pads every row to one value, so the look must not take
/// the padded line for a skill line, which prints no words.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_ranks_with_no_panel_total_print_their_words() {
    use crate::print::model::{SheetBlock, SheetRow};
    const WORDS: &str = "Craft (Pottery): 1 ranks, total —";
    let unspaced = |text: &str| text.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    let root = seeded("no-panel-total", ALDRIC_ID);
    for paper in [Paper::Letter, Paper::A4] {
        let mut document = sheet_document_at_root(&root, &PrintRequest { paper, ..request(false, false, false) }).expect("the document builds");
        let at = document.blocks.iter().position(|block| block.id == "skills").expect("the Skills block");
        let mut rows = document.blocks[at].rows.clone();
        rows.push(SheetRow::new("Ranks with no Skills panel total:", Vec::<String>::new()).with_notes([WORDS.to_owned()]));
        let padded = SheetBlock::new("Skills", rows).rows;
        document.blocks[at].rows = padded;
        let typeset = crate::print::typst::typeset(&document).expect("the sheet typesets");
        assert!(typeset.warnings.is_empty(), "{paper:?}: Typst reports no diagnostics: {:?}", typeset.warnings);
        let text = unspaced(&pdf_text(&typeset.pdf));
        assert!(text.contains(&unspaced(WORDS)), "{paper:?}: the line's words print: {text}");
    }
}

/// The ids of the blocks under each section title, in print order, and the blocks before the first
/// title (Primary's).
fn sections_of(document: &crate::print::model::SheetDocument) -> (Vec<&str>, Vec<(&str, Vec<&str>)>) {
    let mut primary = Vec::new();
    let mut sections: Vec<(&str, Vec<&str>)> = Vec::new();
    for block in &document.blocks {
        if block.look.name() == "section-title" {
            sections.push((block.heading.as_str(), Vec::new()));
        } else if let Some((_, ids)) = sections.last_mut() {
            ids.push(block.id);
        } else {
            primary.push(block.id);
        }
    }
    (primary, sections)
}

/// Aldric's Notes tab text, stored through the bio save path (E3.6) in the test's own copy.
const ALDRIC_NOTES: &str = "Remember to take Whirlwind as the next feat.\nThe DM ruled a wand of cure light wounds recharges for 500 gp.";

fn with_notes(root: &Path, notes: &str) {
    let bio = CharacterBioDto { notes: notes.to_owned(), ..load_character_bio_at_root(root).expect("the bio loads") };
    save_character_bio_at_root(root, &bio).expect("the notes save");
}

/// E4.1 (`decisions.md §23.4`, §24.3.7, §24.9): each of the eight section boxes, ticked alone, prints
/// its own list and nothing else: Primary is page 1's blocks with no title; every other section is
/// its title (a page of its own) over its blocks. The eight come in box order. Aldric with a Notes
/// text, Letter and A4.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_each_section_is_a_list() {
    let root = seeded("section-lists", ALDRIC_ID);
    with_notes(&root, ALDRIC_NOTES);
    let page_one = ["portrait", "nameCampaign", "armorClass", "speed", "squareBlock", "weapons", "attack", "saves", "resistances", "conditionalBonuses", "abilities", "skills"];
    let expected: [(Section, Option<&str>, Vec<&str>); 8] = [
        (Section::Main, None, page_one.to_vec()),
        (Section::Feats, Some("Abilities and Feats"), vec!["feats", "chosenAbilities", "classFeatures", "actions", "spells", "custom", "pets"]),
        (Section::Inventory, Some("Inventory"), vec!["defense", "gear", "money"]),
        (Section::Spellbook, Some("Spellbook"), vec!["spellbook"]),
        (Section::Bio, Some("Bio"), vec!["languages", "characterDetails", "restAndRecovery"]),
        (Section::Progression, Some("Progression"), vec!["showProgression"]),
        (Section::Math, Some("Math"), vec!["initiativeMath", "savesMath", "skillsMath", "weaponsMath", "math"]),
        (Section::Notes, Some("Notes"), vec!["notes"]),
    ];
    for paper in [Paper::Letter, Paper::A4] {
        for (section, title, ids) in &expected {
            let tag = format!("aldric {section:?} alone {paper:?}");
            let printed = PrintRequest { paper, sections: Some(only(*section)), ..PrintRequest::default() };
            let document = sheet_document_at_root(&root, &printed).unwrap_or_else(|err| panic!("{tag}: the document builds: {err}"));
            let (primary, sections) = sections_of(&document);
            match title {
                None => assert_eq!((primary, sections), (ids.clone(), Vec::new()), "{tag}: page 1's blocks, no section title"),
                Some(title) => {
                    assert_eq!((primary, sections), (Vec::new(), vec![(*title, ids.clone())]), "{tag}: its title over its list, nothing else");
                    let pdf = render(&root, &printed);
                    let on_pages = pages_text(&pdf_text(&pdf), &document.title, page_count(&pdf));
                    assert!(on_pages[0].starts_with(title), "{tag}: `{title}` is the first text of page 1: {:?}", on_pages[0].chars().take(80).collect::<String>());
                }
            }
        }
        // Every box ticked: the eight in box order, each from a new page.
        let tag = format!("aldric every section {paper:?}");
        let every = PrintSections { main: true, feats: true, inventory: true, spellbook: true, bio: true, progression: true, math: true, notes: true };
        let document = sheet_document_at_root(&root, &PrintRequest { paper, sections: Some(every), ..PrintRequest::default() }).expect("the document builds");
        let (primary, sections) = sections_of(&document);
        assert_eq!(primary, page_one.to_vec(), "{tag}: page 1 first");
        let got: Vec<(Option<&str>, Vec<&str>)> = sections.into_iter().map(|(title, ids)| (Some(title), ids)).collect();
        let want: Vec<(Option<&str>, Vec<&str>)> = expected[1..].iter().map(|(_, title, ids)| (*title, ids.clone())).collect();
        assert_eq!(got, want, "{tag}: the sections in box order");
        for block in document.blocks.iter().filter(|block| block.look.name() == "section-title") {
            assert!(block.new_page, "{tag}: the {} title starts a page", block.heading);
        }
    }
}

/// E4.2 (`decisions.md §23.4`): the three option booleans are gone from `PrintRequest`. A request
/// without `sections` (one naming only the paper) prints the first-time ticks, Primary + Abilities
/// and Feats + Inventory; the old wire's `spellbook`/`math`/`bio` keys are ignored, never mapped.
#[test]
fn print_pf_blocks_absent_sections_print_the_first_time_three() {
    let root = seeded("absent-sections", ALDRIC_ID);
    let first_time = PrintSections { main: true, feats: true, inventory: true, ..PrintSections::default() };
    assert_eq!(PrintSections::FIRST_TIME, first_time, "the first-time ticks are 1+2+3");
    let paper_only = PrintRequest { paper: Paper::Letter, ..PrintRequest::default() };
    assert_eq!(paper_only.sections(), first_time, "a request naming only the paper");
    let document = sheet_document_at_root(&root, &paper_only).expect("the document builds");
    let titles: Vec<&str> = sections_of(&document).1.into_iter().map(|(title, _)| title).collect();
    assert_eq!(titles, vec!["Abilities and Feats", "Inventory"], "Primary, then sections 2 and 3");
    let wire: PrintRequest = serde_json::from_str(r#"{"paper":"letter","spellbook":true,"math":true,"bio":true}"#).expect("an old request still parses");
    assert_eq!((wire.sections, wire.sections()), (None, first_time), "the old boxes are ignored, not mapped");
    let wire: PrintRequest = serde_json::from_str(r#"{"paper":"a4","sections":{"main":true,"notes":true}}"#).expect("a sectioned request parses");
    assert_eq!(wire.sections(), PrintSections { main: true, notes: true, ..PrintSections::default() }, "the sections the dialog sent");
}

/// E4.1 (`decisions.md §23.4`): nothing ticked prints nothing; the request is refused by name.
#[test]
fn print_pf_blocks_no_section_is_refused() {
    let root = seeded("no-section", ALDRIC_ID);
    let nothing = PrintRequest { sections: Some(PrintSections::default()), ..PrintRequest::default() };
    let err = sheet_document_at_root(&root, &nothing).expect_err("nothing ticked is refused");
    assert!(err.starts_with("print.no_sections"), "refused by name: {err}");
    let err = render_sheet_pdf_at_root(&root, &nothing).expect_err("and no PDF is made");
    assert!(err.starts_with("print.no_sections"), "refused by name: {err}");
}

/// E4.1 (`decisions.md §24.9`): the Notes section prints only when its box is ticked: Aldric with a
/// stored Notes text, ticked: a page whose first text is `Notes`, then the text, then ruled lines;
/// unticked (and the first-time default, a request naming only the paper): no `Notes` title
/// anywhere. An empty Notes field, ticked, prints the title over a page to write on. Letter and A4.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_notes_section_prints_only_when_ticked() {
    let root = seeded("notes-section", ALDRIC_ID);
    with_notes(&root, ALDRIC_NOTES);
    let first_time = PrintSections { main: true, feats: true, inventory: true, ..PrintSections::default() };
    for paper in [Paper::Letter, Paper::A4] {
        let ticked = PrintRequest { paper, sections: Some(PrintSections { notes: true, ..first_time }), ..PrintRequest::default() };
        let document = sheet_document_at_root(&root, &ticked).expect("the document builds");
        let pdf = render(&root, &ticked);
        let on_pages = pages_text(&pdf_text(&pdf), &document.title, page_count(&pdf));
        let at = on_pages.iter().position(|page| page.starts_with("Notes")).unwrap_or_else(|| panic!("{paper:?}: `Notes` opens a page"));
        assert_eq!(at + 1, on_pages.len(), "{paper:?}: Notes is the last section, on the last page");
        let after = on_pages[at]["Notes".len()..].trim_start();
        assert!(after.starts_with("Remember to take Whirlwind as the next feat."), "{paper:?}: the text follows the title: {after}");
        assert!(after.contains("The DM ruled a wand of cure light wounds recharges for 500 gp."), "{paper:?}: every paragraph prints: {after}");

        for (tag, unticked) in [("first time", PrintRequest { paper, sections: Some(first_time), ..PrintRequest::default() }), ("paper only", PrintRequest { paper, ..PrintRequest::default() })] {
            let document = sheet_document_at_root(&root, &unticked).expect("the document builds");
            assert!(document.blocks.iter().all(|block| block.id != "notesTitle" && block.id != "notes"), "{tag} {paper:?}: no Notes section");
            let pdf = render(&root, &unticked);
            let text = pdf_text(&pdf);
            assert!(!text.contains("Remember to take Whirlwind"), "{tag} {paper:?}: the Notes text does not print");
            let on_pages = pages_text(&text, &document.title, page_count(&pdf));
            assert!(on_pages.iter().all(|page| !page.starts_with("Notes")), "{tag} {paper:?}: no page opens with `Notes`");
        }
    }
    let empty = seeded("notes-empty", ALDRIC_ID);
    let ticked = PrintRequest { paper: Paper::Letter, sections: Some(only(Section::Notes)), ..PrintRequest::default() };
    let document = sheet_document_at_root(&empty, &ticked).expect("the document builds");
    let pdf = render(&empty, &ticked);
    let on_pages = pages_text(&pdf_text(&pdf), &document.title, page_count(&pdf));
    assert_eq!(on_pages.len(), 1, "an empty Notes field prints one page to write on");
    assert!(on_pages[0].trim() == "Notes", "the page holds the title and its ruled lines only: {:?}", on_pages[0]);
}

/// The characters a PDF prints in a bold face: each bold font's ToUnicode map, read back.
fn bold_characters(pdf: &[u8]) -> std::collections::BTreeSet<char> {
    let document = lopdf::Document::load_mem(pdf).expect("the PDF parses");
    let mut printed = std::collections::BTreeSet::new();
    for object in document.objects.values() {
        let Ok(font) = object.as_dict() else { continue };
        let bold = font.get(b"BaseFont").and_then(|name| name.as_name()).is_ok_and(|name| String::from_utf8_lossy(name).contains("Bold"));
        let Ok(map) = font.get(b"ToUnicode").and_then(|map| map.as_reference()) else { continue };
        if !bold {
            continue;
        }
        let stream = document.get_object(map).and_then(|map| map.as_stream()).expect("a ToUnicode map is a stream");
        let cmap = String::from_utf8_lossy(&stream.decompressed_content().unwrap_or_else(|_| stream.content.clone())).into_owned();
        // Every `<glyph> <text>` pair: the second hex string is the UTF-16 text the glyph prints.
        for section in cmap.split("beginbfchar").skip(1) {
            let body = section.split("endbfchar").next().unwrap_or_default();
            let hexes: Vec<&str> = body.split(['<', '>']).map(str::trim).filter(|hex| !hex.is_empty()).collect();
            for pair in hexes.chunks(2).filter(|pair| pair.len() == 2) {
                let units: Vec<u16> = pair[1].as_bytes().chunks(4).filter_map(|unit| u16::from_str_radix(std::str::from_utf8(unit).ok()?, 16).ok()).collect();
                printed.extend(char::decode_utf16(units).filter_map(Result::ok));
            }
        }
    }
    printed
}

/// The Notes, Biography and campaign text is Markdown (the editor stores Markdown): the sheet
/// prints it as text, never as Typst code. `**word**` prints the word in bold with no asterisks;
/// a line `#import "x"` prints those characters; the "Import Errors" heading prints without its
/// `##` and its lines as a list. Aldric, the Notes section alone and the Bio section, Letter.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_notes_and_biography_print_their_markdown() {
    const MARKDOWN: &str = "## Import Errors\n\n- Wand of Frost: not in our books\n- Fireball: not on the class list\n\nI am **jinxed** today, *alas*.\n#import \"x\"\nSee [the map](https://example.org/map).";
    let root = seeded("notes-markdown", ALDRIC_ID);
    let notes_only = PrintRequest { paper: Paper::Letter, sections: Some(only(Section::Notes)), ..PrintRequest::default() };
    with_notes(&root, &MARKDOWN.replace("**jinxed**", "jinxed"));
    let plain_bold = bold_characters(&render(&root, &notes_only));
    with_notes(&root, MARKDOWN);
    let pdf = render(&root, &notes_only);
    if let Ok(out) = std::env::var("PRINT_PF_BLOCKS_OUT") {
        std::fs::create_dir_all(&out).expect("the output dir is creatable");
        std::fs::write(Path::new(&out).join("notes-markdown.pdf"), &pdf).expect("the PDF writes");
    }
    // The extracted text, its spaces dropped: the extractor spaces a change of face (`alas .`).
    let squeezed = |text: &str| text.split_whitespace().collect::<String>();
    let text = pdf_text(&pdf);
    for raw in ["**", "##", "-Wand", "-Fireball", "*alas*", "[themap]", "(https://"] {
        assert!(!squeezed(&text).contains(raw), "`{raw}` is Markdown, not printed text: {text}");
    }
    for printed in ["Import Errors• Wand of Frost: not in our books", "• Fireball: not on the class list", "I am jinxed today, alas.", "#import \"x\"", "See the map."] {
        assert!(squeezed(&text).contains(&squeezed(printed)), "`{printed}` prints: {text}");
    }
    let added: Vec<char> = bold_characters(&pdf).difference(&plain_bold).copied().collect();
    assert!(!added.is_empty() && added.iter().all(|letter| "jinxed".contains(*letter)), "the bold word adds its letters to the bold face, and only they: {added:?}");

    let bio = CharacterBioDto { biography: MARKDOWN.to_owned(), ..load_character_bio_at_root(&root).expect("the bio loads") };
    save_character_bio_at_root(&root, &bio).expect("the bio saves");
    let bio_only = PrintRequest { paper: Paper::Letter, sections: Some(only(Section::Bio)), campaigns: vec![CampaignNote { name: "Rise".to_owned(), description: "- **Sandpoint**".to_owned() }] };
    let text = pdf_text(&render(&root, &bio_only));
    for printed in ["Biography Import Errors • Wand of Frost", "#import \"x\"", "Rise • Sandpoint"] {
        assert!(squeezed(&text).contains(&squeezed(printed)), "the Bio page prints `{printed}`: {text}");
    }
    assert!(!text.contains("**") && !text.contains("##"), "the Bio page prints no Markdown marks: {text}");
}

/// A Custom record's description and the GM's rest and recovery text are Markdown too (the Custom
/// dialog's Markdown boxes): `**QXJZ**` in a Custom feat's description prints bold with no
/// asterisks, `- a` prints as a list item, and a rest override's `## Short rest` prints without its
/// `##`. Aldric, the Feats section alone and the Bio section, Letter.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_custom_record_and_rest_override_print_their_markdown() {
    let root = seeded("custom-rest-markdown", ALDRIC_ID);
    let feats_only = PrintRequest { paper: Paper::Letter, sections: Some(only(Section::Feats)), ..PrintRequest::default() };
    let with_record = |description: &str| {
        let record = crate::character_custom::CustomRecordDto { id: "vow".to_owned(), name: "Vow of Iron".to_owned(), description: description.to_owned(), ..Default::default() };
        let custom = crate::character_custom::CharacterCustomDto { feats: vec![record], ..load_character_custom_at_root(&root).unwrap_or_default() };
        save_character_custom_at_root(&root, &custom, AT).expect("the record saves");
    };
    const DESCRIPTION: &str = "I keep it **QXJZ** always.\n- a";
    with_record(&DESCRIPTION.replace("**QXJZ**", "QXJZ"));
    let plain_bold = bold_characters(&render(&root, &feats_only));
    with_record(DESCRIPTION);
    let document = sheet_document_at_root(&root, &feats_only).expect("the document builds");
    let custom = document.blocks.iter().find(|block| block.id == "custom").expect("the Custom block");
    let row = custom.rows.iter().find(|row| row.label == "Feat: Vow of Iron").unwrap_or_else(|| panic!("the record's row: {:?}", custom.rows));
    assert_eq!(row.markdown.iter().map(|line| line.kind).collect::<Vec<_>>(), ["paragraph", "item"], "the description is the row's Markdown: {row:?}");
    let pdf = render(&root, &feats_only);
    if let Ok(out) = std::env::var("PRINT_PF_BLOCKS_OUT") {
        std::fs::create_dir_all(&out).expect("the output dir is creatable");
        std::fs::write(Path::new(&out).join("custom-markdown.pdf"), &pdf).expect("the PDF writes");
    }
    let squeezed = |text: &str| text.split_whitespace().collect::<String>();
    let text = squeezed(&pdf_text(&pdf));
    assert!(text.contains("Feat:VowofIronIkeepitQXJZalways.•a"), "the description prints as text, its item as a list item: {text}");
    assert!(!text.contains("**") && !text.contains("-a"), "no Markdown mark prints: {text}");
    let added: Vec<char> = bold_characters(&pdf).difference(&plain_bold).copied().collect();
    assert!(!added.is_empty() && added.iter().all(|letter| "QXJZ".contains(*letter)), "the bold word adds its letters to the bold face, and only they: {added:?}");

    let custom = crate::character_custom::CharacterCustomDto { rest_text: Some("## Short rest\nSleep 8 hours.".to_owned()), ..load_character_custom_at_root(&root).expect("the custom loads") };
    save_character_custom_at_root(&root, &custom, AT).expect("the override saves");
    let bio_only = PrintRequest { paper: Paper::Letter, sections: Some(only(Section::Bio)), ..PrintRequest::default() };
    let text = pdf_text(&render(&root, &bio_only));
    let rest = &text[text.find("Rest and Recovery").unwrap_or_else(|| panic!("the rest block prints: {text}"))..];
    assert!(squeezed(rest).contains("ShortrestSleep8hours."), "the override prints: {rest}");
    assert!(!rest.contains("##"), "the heading prints without its `##`: {rest}");
}

/// The page-1 looks whose block titles print in the shared title box (SD-41 `decisions.md §34` (1)):
/// the 11 sections the operator named, in 9 look files (`square-block` holds Hit Points,
/// Initiative and Encumbrance, and its Conditions box, in the same style).
const TITLE_BOX_LOOKS: [&str; 9] = ["speed", "square-block", "abilities", "skills", "weapons", "attack", "saves", "conditional-bonuses", "resistances"];

/// SD-41 E4.2 (`decisions.md §34` (1)): every page-1 section title prints as one filled box with
/// white bold letters, the same fill and height for all 11 (Speed, Hit Points, Initiative,
/// Encumbrance, Abilities, Skills, Weapons, Attack, Saving Throws, Conditional Bonuses,
/// Resistances); no page-1 look keeps the old underline. Aldric and Elowen, Letter and A4.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_page1_every_section_title_is_a_filled_box() {
    const ELEVEN: [&str; 11] = ["Speed", "Hit Points", "Initiative", "Encumbrance", "Abilities", "Skills", "Weapons", "Attack", "Saving Throws", "Conditional Bonuses", "Resistances"];
    for look in TITLE_BOX_LOOKS {
        let (_, source) = crate::print::typst::LOOKS.iter().find(|(name, _)| *name == look).unwrap_or_else(|| panic!("the `{look}` look exists"));
        assert!(!source.contains("line(length") && !source.contains("underline"), "`{look}`: no underline under a title");
        assert!(source.contains("section-title("), "`{look}`: its titles call the shared `section-title`");
    }
    for (tag, id) in [("titles-aldric", ALDRIC_ID), ("titles-elowen", ELOWEN_ID)] {
        let root = seeded(tag, id);
        for paper in [Paper::Letter, Paper::A4] {
            let (document, _, _) = page_one_text(&root, paper, Vec::new());
            let boxes = crate::print::typst::look_metadata(&document, "section-title-box").expect("the sheet typesets");
            let titles: Vec<&str> = boxes.iter().filter_map(|fact| fact["title"].as_str()).collect();
            for title in ELEVEN {
                assert!(titles.contains(&title), "{tag} {paper:?}: `{title}` prints in the title box: {titles:?}");
            }
            let first = boxes.first().expect("a title box");
            for fact in &boxes {
                assert_eq!(fact["fill"], first["fill"], "{tag} {paper:?}: one fill for every title: {fact}");
                assert_eq!(fact["height"], first["height"], "{tag} {paper:?}: one height for every title: {fact}");
                assert_eq!(fact["text"], "white bold", "{tag} {paper:?}: white bold letters: {fact}");
            }
        }
    }
}

/// SD-41 E4.2 (`decisions.md §34` (2)): Resistances and Conditional Bonuses swap places on page 1:
/// the Resistances block sits under the Saving Throws, the Conditional Bonuses box under it.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_page1_resistances_precede_conditional_bonuses() {
    let root = seeded("swap-aldric", ALDRIC_ID);
    for paper in [Paper::Letter, Paper::A4] {
        let (document, one, _) = page_one_text(&root, paper, Vec::new());
        let ids: Vec<&str> = document.blocks.iter().map(|block| block.id).collect();
        let at = |id: &str| ids.iter().position(|b| *b == id).unwrap_or_else(|| panic!("{paper:?}: `{id}` on page 1: {ids:?}"));
        assert_eq!((at("saves") + 1, at("resistances") + 1), (at("resistances"), at("conditionalBonuses")), "{paper:?}: Saving Throws, Resistances, Conditional Bonuses: {ids:?}");
        assert_in_order(&one, &["Saving Throws", "Resistances", "Conditional Bonuses", "Abilities"]);
    }
}

/// SD-41 E4.2 (`decisions.md §34` (3)): the Conditional Bonuses box is an empty bordered box: the
/// bonuses the engine states print in it, no ruled write-in line is drawn, and the box keeps its
/// height (10 lines of 0.4 cm). Aldric (Bravery), Letter and A4.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_page1_conditional_box_has_no_ruled_lines() {
    let (_, source) = crate::print::typst::LOOKS.iter().find(|(name, _)| *name == "conditional-bonuses").expect("the look exists");
    assert!(!source.contains("bottom:"), "no ruled line (a bottom stroke) inside the box");
    let root = seeded("box-unruled", ALDRIC_ID);
    for paper in [Paper::Letter, Paper::A4] {
        let (document, one, _) = page_one_text(&root, paper, Vec::new());
        let (lines, _, height) = conditional_box(&document);
        assert_eq!(lines, 10, "{paper:?}: the box keeps its 10 lines' height");
        let ten = 10.0 * 0.4 / 2.54 * 72.0;
        assert!((height - ten).abs() < 0.5, "{paper:?}: the box is {ten} pt tall, {height} printed");
        assert!(one.contains("Bravery"), "{paper:?}: the printed bonus stays: {one}");
    }
}

/// SD-41 E4.3 (`decisions.md §34` (4)): the Skills print as a table whose alternate rows are filled
/// a light grey (`luma` ≥ 230, so a monochrome printer still reads the words on it): every second
/// skill line shaded, the others not. The look states its shade and its line counts
/// (`skills-look`). Aldric and Elowen, Letter and A4.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_page1_skills_alternate_rows_shaded() {
    for (tag, id) in [("skills-shade-aldric", ALDRIC_ID), ("skills-shade-elowen", ELOWEN_ID)] {
        let root = seeded(tag, id);
        for paper in [Paper::Letter, Paper::A4] {
            let (document, _, _) = page_one_text(&root, paper, Vec::new());
            let skills = document.blocks.iter().find(|block| block.id == "skills").expect("the Skills block");
            let lines = skills.rows.iter().filter(|row| row.values.first().is_some_and(|total| !total.is_empty())).count() as u64;
            let facts = crate::print::typst::look_metadata(&document, "skills-look").expect("the sheet typesets");
            let fact = facts.first().unwrap_or_else(|| panic!("{tag} {paper:?}: the skills look states its shading"));
            let shade = fact["shade"].as_u64().expect("a luma level");
            assert!((230..255).contains(&shade), "{tag} {paper:?}: a light grey that prints in black and white: {fact}");
            assert_eq!(fact["lines"].as_u64(), Some(lines), "{tag} {paper:?}: every skill line prints: {fact}");
            assert_eq!(fact["shaded"].as_u64(), Some(lines / 2), "{tag} {paper:?}: every second line is shaded: {fact}");
        }
    }
}

/// SD-41 E4.3 (`decisions.md §34` (5)): the Weapons print only real lines: no blank write-in line
/// and no empty box. The block is one header plus one line per engine weapon row (in hand →
/// carried → Unarmed), and the look prints exactly those lines (`weapons-look`). Aldric and
/// Elowen, Letter and A4.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_page1_weapons_has_no_blank_rows() {
    let (_, source) = crate::print::typst::LOOKS.iter().find(|(name, _)| *name == "weapons").expect("the look exists");
    assert!(!source.contains("write-line"), "no ruled write-in line in the Weapons look");
    for (tag, id) in [("weapons-blank-aldric", ALDRIC_ID), ("weapons-blank-elowen", ELOWEN_ID)] {
        let root = seeded(tag, id);
        let loaded = load_saved_character_at_root(&root).expect("the seed loads");
        for paper in [Paper::Letter, Paper::A4] {
            let (document, _, _) = page_one_text(&root, paper, Vec::new());
            let weapons = document.blocks.iter().find(|block| block.id == "weapons").expect("the Weapons block");
            assert_eq!(weapons.rows.len(), loaded.weapon_damage.len() + 1, "{tag} {paper:?}: one header and a line per engine weapon: {:?}", weapons.rows);
            let facts = crate::print::typst::look_metadata(&document, "weapons-look").expect("the sheet typesets");
            let fact = facts.first().unwrap_or_else(|| panic!("{tag} {paper:?}: the weapons look states its lines"));
            assert_eq!(fact["lines"].as_u64(), Some(loaded.weapon_damage.len() as u64), "{tag} {paper:?}: only the real lines print: {fact}");
            assert_eq!(fact["empty"].as_u64(), Some(0), "{tag} {paper:?}: no empty box: {fact}");
        }
    }
}

/// SD-41 E4.3 (`decisions.md §34` (6), §35 Q11): the Speed prints as a 2×2 grid, Land and Fly over
/// Swim and Climb; Climb prints the engine's `speed.climb` row when the response holds one (a
/// Vanara: 20 ft.), else "—" with no row behind it (Aldric, Human), never a made-up value.
/// Letter and A4.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_page1_speed_is_a_2x2_with_climb_dash() {
    use codex::saved_character::local_store::SavedCharacterStore;
    let vanara = seeded("speed-climb-vanara", ALDRIC_ID);
    let mut envelope = SavedCharacterStore::load(&vanara).expect("the seed's envelope loads");
    envelope.character_input.chosen.race_id = "race:vanara".to_owned();
    SavedCharacterStore::save(&envelope, &vanara).expect("the race saves");
    for (tag, root, climb) in [("vanara", vanara, "20 ft."), ("aldric", seeded("speed-climb-aldric", ALDRIC_ID), "—")] {
        let loaded = load_saved_character_at_root(&root).expect("the character loads");
        let held = loaded.explanations.iter().find(|row| row.id == "speed.climb");
        assert_eq!(held.map(|row| row.value), (climb != "—").then_some(20), "{tag}: the engine's speed.climb row");
        for paper in [Paper::Letter, Paper::A4] {
            let (document, one, pdf) = page_one_text(&root, paper, Vec::new());
            if let Ok(out) = std::env::var("PRINT_PF_BLOCKS_OUT") {
                std::fs::create_dir_all(&out).expect("the output dir is creatable");
                std::fs::write(Path::new(&out).join(format!("climb-{tag}-{paper:?}.pdf")), &pdf).expect("the PDF writes");
            }
            let speed = document.blocks.iter().find(|block| block.id == "speed").expect("the Speed block");
            let labels: Vec<&str> = speed.rows.iter().map(|row| row.label.as_str()).collect();
            assert_eq!(labels, ["Land", "Fly", "Swim", "Climb"], "{tag} {paper:?}: Land and Fly over Swim and Climb");
            let row = &speed.rows[3];
            assert_eq!(row.values, vec![climb.to_owned()], "{tag} {paper:?}: Climb");
            assert_eq!(row.derivation.is_some(), held.is_some(), "{tag} {paper:?}: the speed.climb row is behind Climb only when the engine states one");
            assert!(one.contains(&format!("Climb {climb}")), "{tag} {paper:?}: page 1 prints `Climb {climb}`: {one}");
            let facts = crate::print::typst::look_metadata(&document, "speed-look").expect("the sheet typesets");
            let fact = facts.first().unwrap_or_else(|| panic!("{tag} {paper:?}: the speed look states its grid"));
            assert_eq!((fact["columns"].as_u64(), fact["rows"].as_u64()), (Some(2), Some(2)), "{tag} {paper:?}: a 2×2 grid: {fact}");
        }
    }
}

/// SD-43 E2.4 (`decisions.md §8`): the Bio section ends with the Rest and Recovery block on a page
/// after the details page. A Wizard 5 / Elf prints the table's rows for every Pathfinder character
/// and the Wizard's rows, each with its book and page, and no other class's row; with the
/// `custom.json` override set, the override's words print instead of the table's (whole-text
/// replace, `decisions.md §30` Q-2.2). The expected rows are typed from the books here, not read
/// back from the table.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_rest_prints_the_wizard_elf_rows_after_the_bio_page_and_the_override_instead() {
    use codex::saved_character::local_store::SavedCharacterStore;
    let root = seeded("rest-wizard-elf", ELOWEN_ID);
    let mut envelope = SavedCharacterStore::load(&root).expect("the seed's envelope loads");
    envelope.character_input.chosen.race_id = "race:elf".to_owned();
    SavedCharacterStore::save(&envelope, &root).expect("the elf saves");
    let loaded = load_saved_character_at_root(&root).expect("the elf loads");
    assert_eq!(loaded.summary.race_id, "race:elf");
    assert!(loaded.summary.class_summary.split(',').any(|held| held.trim() == "class:wizard:5"), "a Wizard 5: {}", loaded.summary.class_summary);

    let printed = PrintRequest { paper: Paper::Letter, sections: Some(only(Section::Bio)), campaigns: Vec::new() };
    let document = sheet_document_at_root(&root, &printed).expect("the document builds");
    let ids: Vec<&str> = document.blocks.iter().map(|block| block.id).collect();
    assert_eq!(ids, ["bioTitle", "languages", "characterDetails", "restAndRecovery"], "the rest block closes the Bio section");
    let rest = &document.blocks[3];
    assert_eq!(rest.heading, "Rest and Recovery");
    let rows: Vec<(&str, Vec<&str>)> = rest.rows.iter().map(|row| (row.label.as_str(), row.notes.iter().map(String::as_str).collect())).collect();
    assert_eq!(
        rows,
        [
            ("Natural healing", vec!["With a full night's rest (8 hours of sleep or more), you recover 1 hit point per character level. Any significant interruption during your rest prevents you from healing that night.", "Core Rulebook, p.191"]),
            ("Healing ability damage", vec!["Temporary ability damage returns at the rate of 1 point per night of rest (8 hours) for each affected ability score.", "Core Rulebook, p.191"]),
            ("Wizard: rest", vec!["To prepare his daily spells, a wizard must first sleep for 8 hours.", "Core Rulebook, p.218"]),
            ("Wizard: preparation time", vec!["After resting, a wizard must study his spellbook to prepare any spells that day. If he wants to prepare all his spells, the process takes 1 hour.", "Core Rulebook, p.218"]),
        ],
        "the Pathfinder rows, then the Wizard's; an Elf has no race row and no other class's row prints"
    );

    let pdf = render(&root, &printed);
    if let Ok(out) = std::env::var("PRINT_PF_BLOCKS_OUT") {
        std::fs::create_dir_all(&out).expect("the output dir is creatable");
        std::fs::write(Path::new(&out).join("rest-wizard-elf-Letter.pdf"), &pdf).expect("the PDF writes");
    }
    let pages = page_count(&pdf);
    let on_pages = pages_text(&pdf_text(&pdf), &document.title, pages);
    let details = on_pages.iter().position(|page| page.starts_with("Bio Languages")).expect("the details page");
    let after = on_pages.iter().position(|page| page.starts_with("Rest and Recovery")).unwrap_or_else(|| panic!("a page opens with the rest block: {on_pages:?}"));
    assert!(after > details, "the rest block prints after the bio page");
    assert!(on_pages[after].contains("Core Rulebook, p.218"), "{}", on_pages[after]);
    // The Biography tab's command reads the same rows (one source, two surfaces).
    let command = super::rest::rest_text_at_root(&root).expect("the command reads");
    assert_eq!(command.rows.iter().map(|row| row.rule.as_str()).collect::<Vec<_>>(), rows.iter().map(|(rule, _)| *rule).collect::<Vec<_>>());
    assert_eq!((command.override_text, command.gap), (None, None));

    let house = "At the Rusty Dragon a night's rest restores every hit point.\nSpells are prepared at dawn.";
    let custom = crate::character_custom::CharacterCustomDto { rest_text: Some(house.to_owned()), ..load_character_custom_at_root(&root).expect("the custom loads") };
    save_character_custom_at_root(&root, &custom, AT).expect("the override saves");
    let document = sheet_document_at_root(&root, &printed).expect("the document builds");
    let rest = document.blocks.iter().find(|block| block.id == "restAndRecovery").expect("the rest block");
    let words: Vec<String> = rest.rows.iter().flat_map(|row| row.markdown.iter().map(|line| line.spans.iter().map(|span| span.text.as_str()).collect())).collect();
    assert_eq!(words, house.lines().collect::<Vec<_>>(), "the override replaces the table's text");
    assert!(rest.rows.iter().all(|row| row.notes.is_empty()), "the override prints as its Markdown only");
    let command = super::rest::rest_text_at_root(&root).expect("the command reads");
    assert_eq!((command.rows.len(), command.override_text.as_deref()), (0, Some(house)), "the command returns the override instead");
    let pdf = render(&root, &printed);
    if let Ok(out) = std::env::var("PRINT_PF_BLOCKS_OUT") {
        std::fs::write(Path::new(&out).join("rest-override-Letter.pdf"), &pdf).expect("the PDF writes");
    }
    let text = pdf_text(&pdf);
    assert!(text.contains("Spells are prepared at dawn.") && !text.contains("Core Rulebook, p.191"), "{text}");
}

/// SD-43 E3.11 (`decisions.md §20`): the abilities chosen on the Abilities tab's sub-tabs and the
/// favored class bonus print as text after the Feats block, each under its sub-tab's heading, in the
/// tab's order; each pick's name is the sub-tab's own Selected label (`list_ability_options_at_root`).
/// A Rogue 6 with three rogue talents, favored Rogue and a hit point at level 1.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_chosen_abilities_per_subtab_print_under_each_heading() {
    use crate::abilities::{add_ability_selection_at_root, list_ability_options_at_root};
    let root = seeded("chosen-abilities", ALDRIC_ID);
    crate::pf1_adapter::mutate_saved_character_at_root(&root, AT, |input| {
        input.chosen.class_levels = vec![codex::rules_core::character_input::CharacterClassLevel { class_id: "class:rogue".to_owned(), level: 6 }];
    })
    .expect("make Aldric a Rogue 6");
    let listed = list_ability_options_at_root(&root, "class_features").expect("Class Features options");
    let talents: Vec<(String, String)> =
        listed.options.iter().filter(|o| o.pool == "rogue_talent" && o.qualified).take(3).map(|o| (o.id.clone(), o.label.clone())).collect();
    assert_eq!(talents.len(), 3, "a Rogue 6 is offered three qualified rogue talents");
    for (id, _) in &talents {
        add_ability_selection_at_root(&root, "class_features", id, AT).expect("a rogue talent");
    }
    add_ability_selection_at_root(&root, "favored_class", "favored_class:class:rogue", AT).expect("favored Rogue");
    add_ability_selection_at_root(&root, "favored_class", "favored_class_bonus:core_rulebook:class_feature:favored_class_bonus_hit_point", AT)
        .expect("a hit point at level 1");
    let favored = list_ability_options_at_root(&root, "favored_class").expect("Favored Class options");
    let favored_labels: Vec<String> =
        favored.selected.iter().map(|id| favored.options.iter().find(|o| &o.id == id).map_or_else(|| id.clone(), |o| o.label.clone())).collect();
    assert_eq!(favored_labels.len(), 2, "favored Rogue and one bonus: {favored_labels:?}");

    let printed = PrintRequest { paper: Paper::Letter, ..request(false, false, false) };
    let document = sheet_document_at_root(&root, &printed).expect("the document builds");
    let ids: Vec<&str> = document.blocks.iter().map(|block| block.id).collect();
    let at = ids.iter().position(|id| *id == "chosenAbilities").unwrap_or_else(|| panic!("a chosenAbilities block prints: {ids:?}"));
    assert_eq!(ids[at - 1], "feats", "it follows the Feats block: {ids:?}");
    let block = &document.blocks[at];
    let labels: Vec<&str> = block.rows.iter().map(|row| row.label.as_str()).collect();
    let mut expected: Vec<&str> = vec!["Class Features"];
    expected.extend(talents.iter().map(|(_, label)| label.as_str()));
    expected.push("Favored Class Bonus");
    expected.extend(favored_labels.iter().map(String::as_str));
    assert_eq!(labels, expected, "each pick under its sub-tab's heading, the empty sub-tabs left out");
    assert!(block.rows.iter().all(|row| row.values.iter().all(String::is_empty)), "words only, no number: {:?}", block.rows);

    let pdf = render(&root, &printed);
    keep_pdf("chosen-abilities-rogue-6-Letter", &pdf);
    let text = pdf_text(&pdf);
    assert_in_order(&text, &["Feats", "Chosen Abilities", "Class Features"]);
    let chosen = text_between(&text, "Chosen Abilities", "Class Features Rogue level 6");
    assert_in_order(chosen, &expected);

    // Nothing chosen: the block says so.
    let seed = seeded("chosen-abilities-none", ELOWEN_ID);
    let document = sheet_document_at_root(&seed, &printed).expect("the document builds");
    let block = document.blocks.iter().find(|block| block.id == "chosenAbilities").expect("the block prints for every character");
    assert_eq!(block.rows.iter().map(|row| row.label.as_str()).collect::<Vec<_>>(), ["No ability is chosen on the Abilities tab."]);
}

/// The critical range Improved Critical widens is the one the weapon line prints and the weapons tab
/// reads (`WeaponDamageDto.criticalThreatRange`): Aldric's weapon, its feat chosen, reads its
/// doubled range on the load and on the printed Weapons line, the multiplier unchanged.
#[test]
#[ignore = "slow"]
fn print_pf_blocks_weapon_line_prints_the_range_improved_critical_doubles() {
    use codex::rules_core::character_input::SelectedChoice;
    use codex::saved_character::local_store::SavedCharacterStore;

    let root = seeded("critical-improved", ALDRIC_ID);
    let before = load_saved_character_at_root(&root).expect("the seed loads");
    let weapon = before.weapon_damage.iter().find(|weapon| !weapon.unarmed && weapon.critical_threat_range.is_some()).expect("the seed holds a weapon");
    let [low, high] = weapon.critical_threat_range.expect("a threat range");
    let key = weapon.weapon_record_key.clone().expect("the weapon resolves");
    let name = key.strip_prefix("item:").unwrap_or(&key).trim_end_matches(" (Base)").to_owned();

    let mut envelope = SavedCharacterStore::load(&root).expect("the seed's envelope loads");
    envelope.character_input.chosen.selected_feats.push("Improved Critical".to_owned());
    envelope.character_input.chosen.selected_choices.push(SelectedChoice {
        choice_set_id: "choice:improved_critical_target".to_owned(),
        selection_id: format!("weapon:{name}"),
    });
    SavedCharacterStore::save(&envelope, &root).expect("the character saves");

    let after = load_saved_character_at_root(&root).expect("the character loads");
    let widened = after.weapon_damage.iter().find(|held| held.weapon_item_id == weapon.weapon_item_id).expect("the same weapon");
    let doubled = 21 - 2 * (21 - low);
    assert_eq!(widened.critical_threat_range, Some([doubled, high]), "{name}: Improved Critical doubles {low}-{high}");
    assert_eq!(widened.critical_multiplier, weapon.critical_multiplier, "the multiplier is unchanged");

    let critical = format!("{doubled}-{high}/x{}", widened.critical_multiplier.expect("a multiplier"));
    let document = sheet_document_at_root(&root, &request(false, false, false)).expect("the document builds");
    let weapons = document.blocks.iter().find(|block| block.id == "weapons").expect("the Weapons block");
    assert!(weapons.rows.iter().any(|row| row.values.contains(&critical)), "the Weapons line prints {critical}: {:?}", weapons.rows);
    let text = pdf_text(&render(&root, &request(false, false, false)));
    assert!(text.contains(&critical), "the printed sheet reads {critical}");
}

/// A Custom tab grant's note prints on the math sheet row of the number it changed (`decisions.md
/// §19`): the feat count, an Abilities pool count, spells known, skill points, hit points and an
/// ability score, each one grant with the same note; the math row of that number prints the note, and
/// the grant's amount beside it. Aldric (a Fighter) holds five; a 1st-level Sorcerer the spells-known one.
#[test]
fn print_pf_blocks_a_grants_note_prints_on_the_math_row_of_the_number_it_changed() {
    use crate::character_custom::CustomGrantDto;
    use codex::saved_character::local_store::SavedCharacterStore;
    const NOTE: &str = "GM granted after the big fight";
    let grant = |id: &str, target: &str, value: i32| CustomGrantDto { id: id.to_owned(), label: format!("Boon {id}"), target: target.to_owned(), value, reason: NOTE.to_owned() };
    let with_grants = |root: &Path, grants: Vec<CustomGrantDto>| {
        let mut custom = load_character_custom_at_root(root).expect("custom loads");
        custom.grants.extend(grants);
        save_character_custom_at_root(root, &custom, AT).expect("the grants save");
    };
    let fighter = seeded("grant-note-aldric", ALDRIC_ID);
    with_grants(
        &fighter,
        vec![
            grant("feat", "feat_budget", 1),
            grant("pool", "ability_pool:traits", 1),
            grant("skill", "skill_points", 2),
            grant("hp", "hit_points", 3),
            grant("str", "ability:strength", 1),
        ],
    );
    let sorcerer = seeded("grant-note-sorcerer", ALDRIC_ID);
    let mut envelope = SavedCharacterStore::load(&sorcerer).expect("the seed's envelope loads");
    envelope.character_input.chosen.class_levels = vec![codex::rules_core::character_input::CharacterClassLevel { class_id: "class:sorcerer".to_owned(), level: 1 }];
    envelope.character_input.chosen.selected_feats.clear();
    envelope.character_input.chosen.selected_choices.extend(codex::rules_core::class_seeds::canonical_seeds_for("sorcerer", 1).0);
    SavedCharacterStore::save(&envelope, &sorcerer).expect("the class saves");
    with_grants(&sorcerer, vec![grant("known", "spells_known:sorcerer:1", 1)]);

    let mut missing: Vec<String> = Vec::new();
    for (root, target, label, amount) in [
        (&fighter, "feat count", "Feats · Feat slots", "+1"),
        (&fighter, "pool count", "Chosen Abilities · Traits picks", "+1"),
        (&fighter, "skill points", "Class Features · Chassis: Skill Points", "+2"),
        (&fighter, "hit points", "Hit Points · Max", "+3"),
        (&fighter, "ability score", "Abilities · Strength", "+1"),
        (&sorcerer, "spells known", "Spells · Level 1", "+1"),
    ] {
        let document = sheet_document_at_root(root, &request(false, true, false)).expect("the document builds");
        let math = document.blocks.iter().find(|block| block.heading == MATH).expect("the math block");
        let printed = math.rows.iter().find(|row| row.label == label).and_then(|row| row.notes.iter().find(|note| note.contains(NOTE)));
        match printed {
            Some(line) if line.contains(amount) => {}
            Some(line) => missing.push(format!("{target}: `{label}` prints the note without the amount {amount}: {line}")),
            None => missing.push(format!("{target}: no math row `{label}` prints the note")),
        }
    }
    assert!(missing.is_empty(), "{} of 6 targets do not print the note: {missing:#?}", missing.len());
    // On the PDF: the fighter's five rows and the sorcerer's one each print the note.
    for (root, name, rows) in [(&fighter, "grant-note-fighter-math", 5), (&sorcerer, "grant-note-sorcerer-math", 1)] {
        let pdf = render(root, &request(false, true, false));
        keep_pdf(name, &pdf);
        let text = pdf_text(&pdf);
        let math = &text[text.rfind(MATH).expect("the math lines print")..];
        assert!(math.matches(NOTE).count() >= rows, "{name}: the note prints on {rows} math rows at least: {math}");
    }
}
