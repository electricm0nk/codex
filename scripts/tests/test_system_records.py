"""The last pass of a system book's run (`scripts/system_records.py`): after the writers, every record of the book is
finished from its PCGen rows. Product Identity names are redacted as whole words in every field of every record.

    python3 -m pytest scripts/tests/test_system_records.py -q

Every test builds its own small PCGen-shaped rows in a scratch folder; none reads the real data.
"""
import json, os, shutil, sys, tempfile, unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / "scripts"))
import system_records as R  # noqa: E402

MARK = R.MARKER


def write_record(root: Path, folder: str, stem: str, rec: dict) -> Path:
    p = root / folder / f"{stem}.json"
    p.parent.mkdir(parents=True, exist_ok=True)
    p.write_text(json.dumps(rec))
    return p


def record(name, key, tokens, path, line, desc=None, codex=False):
    return {"population": "in_scope", "completeness": "full" if desc else "chassis_only",
            "data": {"key": key, "name": name, "description": desc, "raw_tokens": tokens},
            "source": {"kind": "lst_token", "path": path, "line": line, "record_key": key},
            "license": "PI-REDACTED" if codex else "OGL", "pi_field": "name" if codex else None,
            "pi_marker": "redacted" if codex else None, "codex_generated_name": codex, "rename": None}


class F1OwnName(unittest.TestCase):
    """F1: a record renamed for `NAMEISPI:YES` holds its printed name nowhere: not in `description`, not in any token
    (`DESC:`, `PREMULT:...PRESUBCLASS:1,<name>`), not in the file name."""

    def test_a_renamed_record_keeps_its_name_nowhere(self):
        tmp = Path(tempfile.mkdtemp(prefix="sysrec_f1_"))
        try:
            corpus = tmp / "corpus"
            (corpus / "35e/pub/b").mkdir(parents=True)
            row = ("Vorlak\tNAMEISPI:YES\tDESC:Vorlak is the Keeper of the Ashen Hall\t"
                   "PREMULT:1,[!PRECLASS:1,Cleric=1],[PRESUBCLASS:1,Vorlak]")
            (corpus / "35e/pub/b/b_deities.lst").write_text(row + "\n")
            root = tmp / "out/35e_b"
            codex_name = "Codex-Named Unit (deity_35e_b_b_deities_lst_1)"
            toks = [{"key": "NAMEISPI", "value": "YES"}, {"key": "DESC", "value": "Vorlak is the Keeper of the Ashen Hall"},
                    {"key": "PREMULT", "value": "1,[!PRECLASS:1,Cleric=1],[PRESUBCLASS:1,Vorlak]"}]
            write_record(root, "deity", "codex_named_unit_deity_35e_b_b_deities_lst_1",
                         record(codex_name, codex_name, toks, "35e/pub/b/b_deities.lst", 1,
                                desc="Vorlak is the Keeper of the Ashen Hall", codex=True))
            units = [{"kind": "deity", "name": "Vorlak", "key": "Vorlak", "file": "b_deities.lst", "line": 1}]
            R.finish_book(str(root), str(corpus), units, R.Context())
            files = list(root.rglob("*.json"))
            self.assertEqual(len(files), 1)
            text = files[0].read_text()
            self.assertNotIn("Vorlak", text)
            rec = json.loads(text)
            self.assertIn(MARK, rec["data"]["description"])
            self.assertEqual(rec["data"]["raw_tokens"][2]["value"], f"1,[!PRECLASS:1,Cleric=1],[PRESUBCLASS:1,{MARK}]")
            self.assertIn("description", rec["pi_field"].split(","))
            self.assertIn("raw_tokens", rec["pi_field"].split(","))
            self.assertEqual(rec["license"], "PI-REDACTED")
        finally:
            shutil.rmtree(tmp, ignore_errors=True)

    def test_a_word_is_redacted_only_whole(self):
        self.assertEqual(R.redact_text("Vorlakus and Vorlak's way, (Vorlak)", ["Vorlak"]),
                         (f"Vorlakus and {MARK}'s way, ({MARK})", True))
        self.assertEqual(R.redact_text("nothing here", ["Vorlak"]), ("nothing here", False))
        # the longest name first: a name that holds another is redacted whole
        self.assertEqual(R.redact_text("Ascendant Vessani and Vessani", ["Vessani", "Ascendant Vessani"]),
                         (f"{MARK} and {MARK}", True))


class F2BookList(unittest.TestCase):
    """F2: every name any row of the book, or of a book it needs, marks `NAMEISPI:YES` is redacted as a whole word in
    every record of the book: name, key, description, tokens and the record file name; a `LICENSE:` line that claims
    names of a kind asks for a PI review."""

    def scratch(self, tmp: Path) -> Path:
        corpus = tmp / "corpus"
        core = corpus / "35e/pub/core"
        core.mkdir(parents=True)
        (core / "core.pcc").write_text("CAMPAIGN:Core\nKEY:Core\nISOGL:YES\nDEITY:core_deities.lst\n")
        (core / "core_deities.lst").write_text("# Hidden\tNAMEISPI:YES\nOldOne\tNAMEISPI:YES\tDESC:old\n")
        book = corpus / "35e/pub/setting"
        book.mkdir(parents=True)
        (book / "setting.pcc").write_text(
            "CAMPAIGN:Setting\nISOGL:YES\nISLICENSED:YES\nPRECAMPAIGN:1,INCLUDES=Core\n"
            "LICENSE:All bold type Deity Names, Feat Names and Spell Names are Copyright Some House.\n"
            "SPELL:setting_spells.lst\nCLASS:setting_classes.lst\nRACE:setting_races.lst\n")
        (book / "setting_spells.lst").write_text(
            "Zandrel Gift\tNAMEISPI:YES\tSCHOOL:Evocation\n"
            "Wild Empathy (Zandrel)\tSCHOOL:Evocation\tDESC:as the Zandrel do, and the OldOne\n"
            "Fireball.MOD\tNAMEISPI:YES\tDESC:x\n")
        (book / "setting_classes.lst").write_text("CLASS:Blade of Sennoth\tNAMEISPI:YES\tHD:10\n")
        (book / "setting_races.lst").write_text("Zandrel\tNAMEISPI:YES\tKEY:Zandrel Key\tTYPE:Humanoid\n")
        return corpus

    def test_the_book_list_holds_its_own_and_its_needs_names(self):
        tmp = Path(tempfile.mkdtemp(prefix="sysrec_f2_"))
        try:
            corpus = self.scratch(tmp)
            names = R.book_pi_names(str(corpus), "35e/pub/setting/setting.pcc")
            self.assertEqual(sorted(names), sorted(["Zandrel Gift", "Fireball", "Blade of Sennoth", "Zandrel",
                                                    "Zandrel Key", "OldOne"]))
            note = R.license_notice(str(corpus), "35e/pub/setting/setting.pcc")
            self.assertEqual(note["islicensed"], "YES")
            self.assertEqual(note["pi_review"], "needed")
            self.assertEqual(R.license_notice(str(corpus), "35e/pub/core/core.pcc")["pi_review"], "not needed")
        finally:
            shutil.rmtree(tmp, ignore_errors=True)

    def test_every_record_and_file_name_is_redacted(self):
        tmp = Path(tempfile.mkdtemp(prefix="sysrec_f2r_"))
        try:
            corpus = self.scratch(tmp)
            root = tmp / "out/35e_setting"
            toks = [{"key": "SCHOOL", "value": "Evocation"}, {"key": "DESC", "value": "as the Zandrel do, and the OldOne"}]
            write_record(root, "spell_generic", "wild_empathy_zandrel",
                         record("Wild Empathy (Zandrel)", "Wild Empathy (Zandrel)", toks,
                                "35e/pub/setting/setting_spells.lst", 2, desc="as the Zandrel do, and the OldOne"))
            ctx = R.Context(pi_names=R.book_pi_names(str(corpus), "35e/pub/setting/setting.pcc"))
            R.finish_book(str(root), str(corpus), [], ctx)
            files = list(root.rglob("*.json"))
            self.assertEqual(len(files), 1)
            self.assertNotIn("zandrel", files[0].name)
            text = files[0].read_text()
            self.assertNotIn("Zandrel", text)
            self.assertNotIn("OldOne", text)
            rec = json.loads(text)
            self.assertEqual(rec["data"]["name"], f"Wild Empathy ({MARK})")
            self.assertEqual(rec["license"], "PI-REDACTED")
            self.assertIn("name", rec["pi_field"].split(","))
        finally:
            shutil.rmtree(tmp, ignore_errors=True)

    def test_a_manifest_is_redacted_in_names_and_ids(self):
        doc = {"kinds": {"race": {"excluded": {"x": ["35e_setting:race:zandrel", "35e_setting:race:zandrel_gift"]}}},
               "todo": [{"what": "Zandrel: not written"}]}
        out = R.redact_manifest(doc, ["Zandrel", "Zandrel Gift"])
        text = json.dumps(out)
        self.assertNotIn("zandrel", text.lower())

    def test_a_file_reference_keeps_its_file_name(self):
        doc = {"rows": {"mod_rows_not_merged": ["zandrel_feats.lst:30 Iron Will"]}, "todo": [{"where": "zandrel_feats.lst:4"}]}
        out = R.redact_manifest(doc, ["Zandrel"])
        self.assertEqual(out, doc)


class F3Mods(unittest.TestCase):
    """F3: a `.MOD` row of the same book (or of a book it needs) is merged into the record it changes: tokens add,
    `.CLEAR` forms clear; `description` is the first DESC that is real text, without its `|PRE...` parts."""

    def test_the_mod_text_is_merged_and_the_description_is_real_text(self):
        tmp = Path(tempfile.mkdtemp(prefix="sysrec_f3_"))
        try:
            corpus = tmp / "corpus"
            d = corpus / "35e/pub/b"
            d.mkdir(parents=True)
            (d / "b_spells.lst").write_text(
                "Fireball\tSCHOOL:Evocation\tCLASSES:Wizard=3\tDESC:(10)d6 fire.|!PRERULE:1,DisplayFullSpell\n"
                "# a comment\n"
                "Fireball.MOD\tDESC:A fireball spell is an explosion of flame.|PRERULE:1,DisplayFullSpell\n"
                "Light\tSCHOOL:Evocation\tCLASSES:Wizard=0\tDESC:.CLEAR\n")
            (corpus / "35e/pub/need").mkdir(parents=True)
            (corpus / "35e/pub/need/n_mod_spells.lst").write_text(
                "Fireball.MOD\tCLASSES:.CLEARALL\tCLASSES:Sorcerer=3\tSCHOOL:.CLEAR\tSCHOOL:Fire\n")
            root = tmp / "out/35e_b"
            lines = (d / "b_spells.lst").read_text().split("\n")
            for ln, stem in ((1, "fireball"), (4, "light")):
                toks = R.row_tokens(lines[ln - 1])
                write_record(root, "spell_generic", stem, record(stem.title(), stem.title(), toks,
                                                                   "35e/pub/b/b_spells.lst", ln, desc=R.desc_value(toks)))
            files = [("35e/pub/b/b_spells.lst", "SPELL"), ("35e/pub/need/n_mod_spells.lst", "SPELL")]
            ctx = R.Context(mods=R.mod_index(str(corpus), files))
            units = [{"kind": "spell", "name": "Fireball", "key": "Fireball", "file": "b_spells.lst", "line": 1},
                     {"kind": "spell", "name": "Light", "key": "Light", "file": "b_spells.lst", "line": 4}]
            R.finish_book(str(root), str(corpus), units, ctx)
            fb = json.loads((root / "spell_generic/fireball.json").read_text())
            self.assertEqual([(m["path"], m["line"]) for m in fb["data"]["mods"]],
                             [("35e/pub/b/b_spells.lst", 3), ("35e/pub/need/n_mod_spells.lst", 1)])
            eff = fb["data"]["effective_tokens"]
            self.assertIn({"key": "DESC", "value": "A fireball spell is an explosion of flame.|PRERULE:1,DisplayFullSpell"}, eff)
            self.assertEqual([t["value"] for t in eff if t["key"] == "CLASSES"], ["Sorcerer=3"])
            self.assertEqual([t["value"] for t in eff if t["key"] == "SCHOOL"], ["Fire"])
            self.assertEqual(fb["data"]["description"], "(10)d6 fire.")
            self.assertEqual(fb["completeness"], "full")
            # the cited row's own tokens stay verbatim
            self.assertEqual(fb["data"]["raw_tokens"], R.row_tokens(lines[0]))
            light = json.loads((root / "spell_generic/light.json").read_text())
            self.assertIsNone(light["data"]["description"])
            self.assertEqual(light["completeness"], "chassis_only")
        finally:
            shutil.rmtree(tmp, ignore_errors=True)

    def test_clear_forms(self):
        t = lambda k, v: {"key": k, "value": v}  # noqa: E731
        base = [t("CSKILL", "Alchemy|Climb"), t("PREVARGT", "x,1"), t("!PRECLASS", "1,Y"), t("SAB", "Poison"), t("SAB", "Bite")]
        out = R.apply_mod(base, [t("CSKILL", ".CLEAR.Alchemy"), t("PRE", ".CLEAR"), t("SAB", ".CLEAR.Poison"),
                                 t("TYPE", "New")])
        self.assertEqual(out, [t("CSKILL", "Climb"), t("SAB", "Bite"), t("TYPE", "New")])
        self.assertEqual(R.apply_mod(base[:1], [t("CSKILL", ".CLEAR")]), [])


class G2NoDoubleMerge(unittest.TestCase):
    """G2: when the same change reaches a record twice (two `.MOD` rows with the same token, or a `.MOD` that repeats
    a token of the row), `effective_tokens` holds that token once; tokens that differ are all kept."""

    def test_an_exact_twin_token_is_held_once(self):
        tmp = Path(tempfile.mkdtemp(prefix="sysrec_g2_"))
        try:
            corpus = tmp / "corpus"
            d = corpus / "35e/pub/b"
            d.mkdir(parents=True)
            (d / "b_spells.lst").write_text(
                "Transformation\tSCHOOL:Transmutation\tBONUS:COMBAT|AC|4|TYPE=NaturalArmor.STACK\tDESC:You become.\n"
                "Transformation.MOD\tBONUS:COMBAT|AC|4|TYPE=NaturalArmor.STACK\tDESC:Long text.\n")
            (d / "b2_spells.lst").write_text(
                "Transformation.MOD\tDESC:Long text.\tBONUS:COMBAT|AC|2|TYPE=NaturalArmor.STACK\n")
            root = tmp / "out/35e_b"
            line = (d / "b_spells.lst").read_text().split("\n")[0]
            toks = R.row_tokens(line)
            write_record(root, "spell_generic", "transformation",
                         record("Transformation", "Transformation", toks, "35e/pub/b/b_spells.lst", 1, desc="You become."))
            files = [("35e/pub/b/b_spells.lst", "SPELL"), ("35e/pub/b/b2_spells.lst", "SPELL")]
            units = [{"kind": "spell", "name": "Transformation", "key": "Transformation", "file": "b_spells.lst", "line": 1}]
            R.finish_book(str(root), str(corpus), units, R.Context(mods=R.mod_index(str(corpus), files)))
            eff = json.loads((root / "spell_generic/transformation.json").read_text())["data"]["effective_tokens"]
            self.assertEqual([t["value"] for t in eff if t["key"] == "BONUS"],
                             ["COMBAT|AC|4|TYPE=NaturalArmor.STACK", "COMBAT|AC|2|TYPE=NaturalArmor.STACK"])
            self.assertEqual([t["value"] for t in eff if t["key"] == "DESC"], ["You become.", "Long text."])
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


class G3Screen(unittest.TestCase):
    """G3: `_` is a word break; a marked row's names are its identity, `KEY:`, `OUTPUTNAME:` and the identity without
    a trailing ` (...)`; a token's key and a path field are never redacted."""

    def test_an_underscore_is_a_word_break_in_text_and_file_names(self):
        self.assertTrue(R.redact_text("Favored Bonus__Saffron_Road", ["Saffron Road"])[1])
        self.assertTrue(R.redact_text("favored-bonus-saffron-road", ["Saffron Road"])[1])
        self.assertFalse(R.redact_text("Saffronroads", ["Saffron Road"])[1])
        # any mark between the words of a name (the gate's rule): a TYPE value `Exotic.Ostrevan.Wheelgun.Pistol`
        self.assertEqual(R.redact_text("Exotic.Ostrevan.Wheelgun.Pistol", ["Ostrevan Wheelgun"])[0],
                         f"Exotic.{MARK}.Pistol")
        tmp = Path(tempfile.mkdtemp(prefix="sysrec_g3a_"))
        try:
            root = tmp / "out/35e_b"
            write_record(root, "class_feature_generic", "favored_bonus_saffron_road_2",
                         record("Favored Bonus__Saffron_Road", "Favored Bonus__Saffron_Road", [], "35e/pub/b/b.lst", 1))
            R.finish_book(str(root), str(tmp), [], R.Context(pi_names=["Saffron Road"]))
            names = [p.name for p in root.rglob("*.json")]
            self.assertEqual(len(names), 1)
            self.assertNotIn("saffron", names[0])
            self.assertNotIn("Saffron", (root / "class_feature_generic" / names[0]).read_text())
        finally:
            shutil.rmtree(tmp, ignore_errors=True)

    def test_a_marked_row_names_its_outputname_and_its_name_without_the_paren_part(self):
        names = R.pi_row_names("To Hear the Song of Our Queen (Ivvel)", ["NAMEISPI:YES", "OUTPUTNAME:Ostrevan Whelgun [NAME]"])
        self.assertIn("To Hear the Song of Our Queen (Ivvel)", names)
        self.assertIn("To Hear the Song of Our Queen", names)
        self.assertIn("Ostrevan Whelgun [NAME]", names)
        self.assertNotIn("[NAME]", R.pi_row_names("X\tOUTPUTNAME:[NAME]".split("\t")[0], ["OUTPUTNAME:[NAME]"]))
        tmp = Path(tempfile.mkdtemp(prefix="sysrec_g3b_"))
        try:
            (tmp / "35e/pub/b").mkdir(parents=True)
            (tmp / "35e/pub/b/b_eq.lst").write_text(
                "Ostrevan Wheelgun (Pistol)\tNAMEISPI:YES\tOUTPUTNAME:Ostrevan Whelgun [NAME]\tTYPE:Weapon\n")
            marks = R.file_pi_marks(str(tmp / "35e/pub/b/b_eq.lst"), "35e/pub/b/b_eq.lst")
            self.assertEqual(marks["Ostrevan Wheelgun"], {("35e/pub/b/b_eq.lst", 1)})
            root = tmp / "out/35e_b"
            write_record(root, "equipment_generic", "ostrevan_wheelgun_pistol_buckler",
                         record("Ostrevan Wheelgun Pistol/Buckler", "Ostrevan Wheelgun Pistol/Buckler",
                                [{"key": "OUTPUTNAME", "value": "Ostrevan Whelgun [NAME]"}], "35e/pub/b/b_eq.lst", 2))
            R.finish_book(str(root), str(tmp), [], R.Context(pi_names=list(marks)))
            texts = [p.name + p.read_text() for p in root.rglob("*.json")]
            self.assertEqual(len(texts), 1)
            self.assertNotIn("ostrevan", texts[0].lower())
        finally:
            shutil.rmtree(tmp, ignore_errors=True)

    def test_a_token_key_and_a_path_are_never_redacted(self):
        rec = record("Proficiency", "Proficiency", [{"key": "PROFICIENCY", "value": "WEAPON|Proficiency"}],
                     "35e/pub/proficiency/proficiency.lst", 3)
        rec["data"]["mods"] = [{"path": "35e/pub/proficiency/proficiency_mods.lst", "line": 4,
                                "raw_tokens": [{"key": "PROFICIENCY", "value": "x"}]}]
        rec["data"]["copy_of"] = {"key": "Proficiency", "path": "35e/pub/proficiency/proficiency.lst", "line": 1}
        R.redact_record(rec, ["Proficiency"])
        self.assertEqual(rec["data"]["raw_tokens"], [{"key": "PROFICIENCY", "value": f"WEAPON|{MARK}"}])
        self.assertEqual(rec["data"]["mods"][0]["raw_tokens"][0]["key"], "PROFICIENCY")
        self.assertEqual(rec["data"]["mods"][0]["path"], "35e/pub/proficiency/proficiency_mods.lst")
        self.assertEqual(rec["data"]["copy_of"]["path"], "35e/pub/proficiency/proficiency.lst")
        self.assertEqual(rec["source"]["path"], "35e/pub/proficiency/proficiency.lst")
        self.assertEqual(rec["data"]["copy_of"]["key"], MARK)
        m = R.redact_manifest({"rows": {"x": ["oskaru_feats.lst:30 Oskaru Grace"]}, "path": "35e/oskaru/n.pcc",
                               "todo": [{"command": "sed -n '3p' \"$PCGEN_CORPUS_ROOT/35e/oskaru/oskaru_feats.lst\""}]},
                              ["Oskaru"])
        self.assertEqual(m["rows"]["x"], [f"oskaru_feats.lst:30 {MARK} Grace"])
        self.assertEqual(m["path"], "35e/oskaru/n.pcc")
        self.assertIn("35e/oskaru/oskaru_feats.lst", m["todo"][0]["command"])


class F11ClassLines(unittest.TestCase):
    """F11: a class record holds the class's other `CLASS:` lines, its numbered level lines and its `SUBCLASS` lines
    as raw tokens with their line numbers (`data.class_lines`); a class `.MOD` keeps the level lines under it."""

    def test_the_class_block_is_in_the_record(self):
        tmp = Path(tempfile.mkdtemp(prefix="sysrec_f11_"))
        try:
            corpus = tmp / "corpus"
            d = corpus / "35e/pub/b"
            d.mkdir(parents=True)
            (d / "b_classes.lst").write_text(
                "CLASS:Fighter\tHD:10\tTYPE:Base.PC\n"
                "CLASS:Fighter\tSTARTSKILLPTS:2\n"
                "# levels\n"
                "1\tBONUS:ABILITYPOOL|Fighter Feat|1\n"
                "SUBCLASS:Brute\tCOST:0\n"
                "SUBCLASSLEVEL:1\tBONUS:VAR|Rage|1\n"
                "CLASS:Wizard\tHD:4\n"
                "1\tCAST:3\n"
                "CLASS:Fighter.MOD\tHD:12\n"
                "2\tBONUS:ABILITYPOOL|Fighter Feat|1\n")
            root = tmp / "out/35e_b"
            lines = (d / "b_classes.lst").read_text().split("\n")
            for ln, stem in ((1, "fighter"), (7, "wizard")):
                write_record(root, "class_generic", stem, record(stem.title(), stem.title(), R.row_tokens(lines[ln - 1]),
                                                                   "35e/pub/b/b_classes.lst", ln))
            ctx = R.Context(mods=R.mod_index(str(corpus), [("35e/pub/b/b_classes.lst", "CLASS")]))
            units = [{"kind": "class", "name": "Fighter", "key": "Fighter", "file": "b_classes.lst", "line": 1},
                     {"kind": "class", "name": "Wizard", "key": "Wizard", "file": "b_classes.lst", "line": 7}]
            R.finish_book(str(root), str(corpus), units, ctx)
            f = json.loads((root / "class_generic/fighter.json").read_text())["data"]
            self.assertEqual([(c["line"], c["head"]) for c in f["class_lines"]],
                             [(2, "CLASS:Fighter"), (4, "1"), (5, "SUBCLASS:Brute"), (6, "SUBCLASSLEVEL:1")])
            self.assertEqual(f["class_lines"][1]["raw_tokens"], [{"key": "BONUS", "value": "ABILITYPOOL|Fighter Feat|1"}])
            self.assertEqual(f["mods"][0]["line"], 9)
            self.assertEqual([c["line"] for c in f["mods"][0]["class_lines"]], [10])
            w = json.loads((root / "class_generic/wizard.json").read_text())["data"]
            self.assertEqual([c["line"] for c in w["class_lines"]], [8])
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


class H7SingleValueTokens(unittest.TestCase):
    """H7: a single-value token (SOURCEPAGE, SIZE, FACE, REACH, COST, WT, TARGETAREA, RANGE, MOVE) that a `.MOD` or a
    `.COPY=` row sets again replaces the earlier value in the effective tokens; any other token adds."""

    def test_a_later_single_value_replaces_the_earlier(self):
        base = [{"key": "SIZE", "value": "M"}, {"key": "COST", "value": "2"}, {"key": "BONUS", "value": "a"},
                {"key": "SOURCEPAGE", "value": "p.10"}, {"key": "MOVE", "value": "Walk,30"}]
        got = R.apply_mod(base, [{"key": "SIZE", "value": "L"}, {"key": "BONUS", "value": "b"},
                                 {"key": "SOURCEPAGE", "value": "p.12"}, {"key": "MOVE", "value": "Walk,20"}])
        self.assertEqual(got, [{"key": "COST", "value": "2"}, {"key": "BONUS", "value": "a"},
                               {"key": "SIZE", "value": "L"}, {"key": "BONUS", "value": "b"},
                               {"key": "SOURCEPAGE", "value": "p.12"}, {"key": "MOVE", "value": "Walk,20"}])
        self.assertEqual(set(R.SINGLE_VALUE), {"SOURCEPAGE", "SIZE", "FACE", "REACH", "COST", "WT", "TARGETAREA",
                                               "RANGE", "MOVE"})



class M1DerivedSingleValueTokens(unittest.TestCase):
    """M1: the single-value tokens are read from `scripts/single_value_tokens.tsv`, derived from the PCGen Java
    source (`scripts/derive_single_value_tokens.py`); a `.MOD` row's value of such a token replaces the base row's,
    by the tag of the row (a token single for RACE is not single for an ability)."""

    def test_a_race_mod_row_replaces_cr_and_racetype(self):
        base = [{"key": "RACETYPE", "value": "Monstrous Humanoid"}, {"key": "CR", "value": "2"},
                {"key": "HANDS", "value": "2"}, {"key": "TYPE", "value": "Giant"}]
        mod = [{"key": "RACETYPE", "value": "Humanoid"}, {"key": "CR", "value": "3"}, {"key": "TYPE", "value": "X"}]
        got = R.apply_mod(base, mod, tag="RACE")
        self.assertEqual([t for t in got if t["key"] == "CR"], [{"key": "CR", "value": "3"}])
        self.assertEqual([t for t in got if t["key"] == "RACETYPE"], [{"key": "RACETYPE", "value": "Humanoid"}])
        self.assertEqual(len([t for t in got if t["key"] == "TYPE"]), 2)  # TYPE takes many

    def test_the_tag_decides(self):
        got = R.apply_mod([{"key": "CR", "value": "2"}], [{"key": "CR", "value": "3"}], tag="ABILITY")
        self.assertEqual(len(got), 2)  # CR is a RACE/TEMPLATE token only
        got = R.apply_mod([{"key": "KEY", "value": "a"}], [{"key": "KEY", "value": "b"}], tag="ABILITY")
        self.assertEqual(got, [{"key": "KEY", "value": "b"}])  # a global single-value token

    def test_the_list_is_read_from_the_derived_file(self):
        rows = R.single_value_rows()
        self.assertIn(("RACE", "CR"), rows)
        self.assertIn(("*", "SOURCELONG"), rows)
        self.assertNotIn(("*", "TYPE"), rows)
        for t in ("HANDS", "LEGS", "LEVELADJUSTMENT", "XTRASKILLPTSPERLVL", "HITDIE", "RACETYPE"):
            self.assertIn(("RACE", t), rows)
        text = (REPO / "scripts" / "single_value_tokens.tsv").read_text()
        self.assertIn("python3 scripts/derive_single_value_tokens.py", text.splitlines()[1])


if __name__ == "__main__":
    unittest.main()
