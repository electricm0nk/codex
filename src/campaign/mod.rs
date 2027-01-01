//! Campaign snapshot types and local-folder persistence boundary.
//!
//! Campaigns aren't rules-computation, so this module lives as a sibling of
//! `saved_character` rather than under `rules_core` (SD-21 Epic 2
//! engine-shape addendum, 2026-07-18). `CampaignSnapshot`'s fields mirror
//! `apps/desktop/src/campaign/campaignModel.ts`'s `Campaign` +
//! `CampaignAssets` types 1:1, plus a `schema_version` added from day one
//! (per the `saved_character` precedent).

pub mod adventure_log;
pub mod characters;
pub mod folder;
pub mod frontmatter;
pub mod local_store;
pub mod maps;
pub mod migrate;
pub mod wiki;

use serde::{Deserialize, Serialize};

/// Persisted-artifact schema version for `CampaignSnapshot`. There is no
/// prior on-disk version to be back-compatible with — `campaign_config_json`
/// has never carried a schema version before this module existed — so this
/// starts at 1, matching the `saved_character` precedent of versioning from
/// day one rather than retrofitting later.
pub const CURRENT_CAMPAIGN_SCHEMA_VERSION: u16 = 1;

fn default_schema_version() -> u16 {
    CURRENT_CAMPAIGN_SCHEMA_VERSION
}

/// One invited campaign member. Mirrors `campaignModel.ts`'s `CampaignMember`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CampaignMember {
    pub email: String,
    #[serde(default)]
    pub invited: bool,
}

/// One markdown-backed asset (a resource, adventure-log entry, map, or wiki
/// page). Mirrors `campaignModel.ts`'s `MarkdownAsset`, dropping the
/// UI-local `id`/`updatedAt` bookkeeping fields that only matter to the
/// browser-side list rendering.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CampaignAsset {
    pub title: String,
    pub body: String,
}

/// The four markdown-backed asset lists. Mirrors `campaignModel.ts`'s
/// `CampaignAssets`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct CampaignAssets {
    #[serde(default)]
    pub resources: Vec<CampaignAsset>,
    #[serde(default)]
    pub adventure_log: Vec<CampaignAsset>,
    #[serde(default)]
    pub maps: Vec<CampaignAsset>,
    #[serde(default)]
    pub wiki: Vec<CampaignAsset>,
}

/// The full campaign snapshot: `campaignModel.ts`'s `Campaign` record plus
/// its `CampaignAssets`, as one persistable unit.
///
/// `party_character_ids` are keyed on the existing character-hub id space
/// (`SavedCharacterSummary`/`CharacterSummaryDto.character_id`, as already
/// used by `list_saved_characters`) — this module does not invent a new id
/// type for party membership.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CampaignSnapshot {
    /// Not present in `campaign_config_json` payloads written before this
    /// module existed, so a missing value on load defaults to the current
    /// version rather than failing to parse.
    #[serde(default = "default_schema_version")]
    pub schema_version: u16,
    pub id: String,
    pub name: String,
    pub rule_set_id: String,
    pub rule_set_label: String,
    pub description: String,
    #[serde(default)]
    pub members: Vec<CampaignMember>,
    #[serde(default)]
    pub party_character_ids: Vec<String>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(default)]
    pub assets: CampaignAssets,
}

/// `campaign.json`'s schema in a campaign folder (SD-42 `decisions.md §11`). Schema 1 is the
/// `.config/<name>.json` `CampaignSnapshot` above, read only by migration.
pub const CAMPAIGN_FOLDER_SCHEMA_VERSION: u16 = 2;

/// One campaign member by name (`decisions.md §13.1`): no email, no invite, no role.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FolderMember {
    pub name: String,
    pub added_at: String,
}

/// `campaign.json` at a campaign folder's root (schema 2). The files are the assets and
/// `Characters/` is the party, so neither is a field here.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CampaignFolderSnapshot {
    pub schema_version: u16,
    pub name: String,
    pub rule_set_id: String,
    pub rule_set_label: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub members: Vec<FolderMember>,
    pub created_at: String,
    pub updated_at: String,
    /// Show the in-game date column in the Adventure Log list. Off for a campaign saved without it.
    #[serde(default)]
    pub show_adventure_log_date: bool,
}

/// A schema-2 `campaign.json` plus the `.codex/nonce` it was read at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadedCampaignFolder {
    pub snapshot: CampaignFolderSnapshot,
    pub nonce: u64,
}

/// Flat error type for the campaign store, mirroring
/// `saved_character`'s `SavedCharacterStoreError`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CampaignStoreError {
    pub message: String,
}

/// Summary of one campaign, as returned by
/// `local_store::CampaignStore::list_all` without loading every asset body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CampaignSummary {
    pub id: String,
    pub name: String,
    pub rule_set_label: String,
    pub updated_at: String,
    pub party_size: usize,
    /// Directory name under the campaigns root this campaign lives in —
    /// callers need this to address a specific campaign for load/delete.
    pub folder_name: String,
}

/// One campaign folder that could not be loaded as part of a listing, named
/// so a caller can report which entry is corrupt. Mirrors
/// `SavedCharacterListingError`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CampaignListingError {
    pub entry_name: String,
    pub message: String,
}

/// The result of listing every campaign under a campaigns-root directory.
/// One unreadable entry never fails the whole listing (mirrors
/// `SavedCharacterListing`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CampaignListing {
    pub campaigns: Vec<CampaignSummary>,
    pub unreadable_entries: Vec<CampaignListingError>,
}

/// A campaign snapshot plus the on-disk revision nonce it was loaded at —
/// pass `nonce` back into `local_store::CampaignStore::save_with_conflict_detection`
/// so a save based on a stale read can be detected as a conflict rather than
/// silently clobbering a write another device/process made in between.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadedCampaign {
    pub snapshot: CampaignSnapshot,
    pub nonce: u64,
}

/// Outcome of a conflict-aware save.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveOutcome {
    pub campaign_dir: std::path::PathBuf,
    /// The new nonce written by this save; the next
    /// `save_with_conflict_detection` call for this campaign should pass
    /// this value back as `expected_nonce`.
    pub nonce: u64,
    /// `Some(path)` if the on-disk state at save time didn't match
    /// `expected_nonce` — the previous on-disk contents were moved to this
    /// `conflicts/<timestamp>/` directory before the new snapshot was
    /// written as the active state (per `decisions.md` §7: local becomes
    /// active, both copies are preserved for manual DM review).
    pub conflict_dir: Option<std::path::PathBuf>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_snapshot() -> CampaignSnapshot {
        CampaignSnapshot {
            schema_version: CURRENT_CAMPAIGN_SCHEMA_VERSION,
            id: "campaign-1".to_owned(),
            name: "The Void Between".to_owned(),
            rule_set_id: "crb".to_owned(),
            rule_set_label: "Core Rulebook".to_owned(),
            description: "A test campaign.".to_owned(),
            members: vec![CampaignMember {
                email: "dm@example.com".to_owned(),
                invited: true,
            }],
            party_character_ids: vec!["character-1".to_owned(), "character-2".to_owned()],
            created_at: "2026-07-18T00:00:00Z".to_owned(),
            updated_at: "2026-07-18T00:00:00Z".to_owned(),
            assets: CampaignAssets {
                resources: vec![CampaignAsset {
                    title: "Primer".to_owned(),
                    body: "# Primer".to_owned(),
                }],
                adventure_log: vec![],
                maps: vec![],
                wiki: vec![],
            },
        }
    }

    #[test]
    fn serializes_camel_case_field_names_matching_campaign_model_ts() {
        let json = serde_json::to_value(sample_snapshot()).expect("serializes");
        assert_eq!(json["ruleSetId"], "crb");
        assert_eq!(json["ruleSetLabel"], "Core Rulebook");
        assert_eq!(json["partyCharacterIds"][0], "character-1");
        assert_eq!(json["createdAt"], "2026-07-18T00:00:00Z");
        assert_eq!(json["members"][0]["invited"], true);
        assert_eq!(json["assets"]["resources"][0]["title"], "Primer");
        assert_eq!(json["schemaVersion"], 1);
    }

    #[test]
    fn round_trips_through_json() {
        let snapshot = sample_snapshot();
        let json = serde_json::to_string(&snapshot).expect("serializes");
        let parsed: CampaignSnapshot = serde_json::from_str(&json).expect("deserializes");
        assert_eq!(parsed, snapshot);
    }

    #[test]
    fn deserializing_a_campaign_config_json_with_no_schema_version_or_assets_defaults_them() {
        // This is exactly the shape `campaignModel.ts` sends today via
        // `campaignConfigJson: JSON.stringify(campaign, null, 2)` — no
        // `schemaVersion` field (didn't exist yet) and no `assets` field
        // (assets travel separately in the request's `assets` field).
        let legacy_json = r#"{
            "id": "campaign-1",
            "name": "The Void Between",
            "ruleSetId": "crb",
            "ruleSetLabel": "Core Rulebook",
            "description": "A test campaign.",
            "members": [],
            "partyCharacterIds": [],
            "createdAt": "2026-07-18T00:00:00Z",
            "updatedAt": "2026-07-18T00:00:00Z"
        }"#;
        let parsed: CampaignSnapshot = serde_json::from_str(legacy_json).expect("deserializes");
        assert_eq!(parsed.schema_version, CURRENT_CAMPAIGN_SCHEMA_VERSION);
        assert_eq!(parsed.assets, CampaignAssets::default());
    }

    #[test]
    fn campaign_member_without_invited_deserializes_as_not_invited() {
        let json = r#"{"id":"c","name":"N","ruleSetId":"crb","ruleSetLabel":"Core","description":"","members":[{"email":"a@b.c"}],"partyCharacterIds":[],"createdAt":"t","updatedAt":"t"}"#;
        let parsed: CampaignSnapshot = serde_json::from_str(json).expect("deserializes");
        assert_eq!(parsed.members, vec![CampaignMember { email: "a@b.c".to_owned(), invited: false }]);
    }
}
