#![allow(clippy::unwrap_used)]

use std::collections::HashSet;

use iris_domain::engine::Tier;
use iris_models::catalog::{Catalog, CatalogError, License, ModelEngine, ModelRole};
use iris_models::download::DownloadOrigin;

const SHA256_HEX_LEN: usize = 64;
const HUGGING_FACE_PREFIX: &str = "https://huggingface.co/";
const RESOLVE_SEGMENT: &str = "/resolve/";

#[test]
fn embedded_catalog_entries_are_complete() {
    let catalog = Catalog::embedded().unwrap();
    let origin = DownloadOrigin::hugging_face();
    assert!(!catalog.models().is_empty());
    for model in catalog.models() {
        assert!(!model.files().is_empty(), "{}", model.id().as_str());
        assert!(!model.display_name().is_empty());
        for file in model.files() {
            assert!(file.size_bytes() > 0);
            assert_eq!(file.sha256().len(), SHA256_HEX_LEN);
            assert!(file.sha256().chars().all(|c| c.is_ascii_hexdigit()));
            let url = model.file_url(&origin, file);
            assert!(url.starts_with(HUGGING_FACE_PREFIX), "{url}");
            assert!(url.contains(RESOLVE_SEGMENT), "{url}");
            assert!(url.contains(model.revision()), "{url}");
        }
    }
}

#[test]
fn embedded_catalog_has_unique_ids_and_one_primary_per_tier() {
    let catalog = Catalog::embedded().unwrap();
    let ids: HashSet<_> = catalog.models().iter().map(|m| m.id().clone()).collect();
    assert_eq!(ids.len(), catalog.models().len());
    for tier in [Tier::Basic, Tier::Medium, Tier::High, Tier::Max] {
        let primaries = catalog
            .models()
            .iter()
            .filter(|m| m.tier() == tier && m.role() == ModelRole::Primary)
            .count();
        assert_eq!(primaries, 1, "{tier:?}");
    }
}

#[test]
fn embedded_catalog_maps_tiers_to_phase_zero_primaries() {
    let catalog = Catalog::embedded().unwrap();
    let primary = |tier: Tier| {
        catalog
            .models()
            .iter()
            .find(|m| m.tier() == tier && m.role() == ModelRole::Primary)
            .unwrap()
    };
    assert_eq!(primary(Tier::Basic).repo(), "Helsinki-NLP/opus-mt-en-es");
    assert_eq!(primary(Tier::Basic).engine(), ModelEngine::OpusMt);
    assert_eq!(primary(Tier::Medium).repo(), "tencent/Hy-MT2-1.8B-GGUF");
    assert_eq!(primary(Tier::High).repo(), "tencent/Hy-MT2-7B-GGUF");
    assert_eq!(primary(Tier::Max).files()[0].name(), "HY-MT2-7B-Q8_0.gguf");
    assert_eq!(primary(Tier::Medium).engine(), ModelEngine::Gguf);
}

#[test]
fn opus_mt_covers_only_english_to_spanish() {
    let catalog = Catalog::embedded().unwrap();
    let opus = catalog
        .models()
        .iter()
        .find(|m| m.engine() == ModelEngine::OpusMt)
        .unwrap();
    let en = iris_domain::language::LanguageCode::parse("en").unwrap();
    let es = iris_domain::language::LanguageCode::parse("es").unwrap();
    let pair = iris_domain::language::LanguagePair::new(en.clone(), es.clone());
    let reverse = iris_domain::language::LanguagePair::new(es, en);
    assert!(opus.supports(&pair));
    assert!(!opus.supports(&reverse));
    let hy = catalog
        .models()
        .iter()
        .find(|m| m.engine() == ModelEngine::Gguf)
        .unwrap();
    assert!(hy.supports(&reverse));
}

#[test]
fn attribution_is_required_only_for_cc_by() {
    assert!(License::CcBy4.requires_attribution());
    assert!(!License::Apache2.requires_attribution());
    assert!(!License::Mit.requires_attribution());
}

fn catalog_with(id: &str, file_name: &str, sha: &str, size: u64) -> String {
    format!(
        r#"
[[models]]
id = "{id}"
display_name = "Test"
tier = "Medium"
role = "primary"
engine = "gguf"
license = "Apache-2.0"
repo = "owner/repo"
revision = "0123456789abcdef0123456789abcdef01234567"
languages = {{ coverage = "multilingual" }}

[[models.files]]
name = "{file_name}"
size_bytes = {size}
sha256 = "{sha}"
"#
    )
}

const VALID_SHA: &str = "dc5f44fcf1fa496ee7ad725982c0c8c553a4de00259b53af84c4b89fb0c06699";

#[test]
fn rejects_file_names_that_escape_the_model_directory() {
    let raw = catalog_with("model", "../evil.gguf", VALID_SHA, 1);
    assert_eq!(
        Catalog::parse(&raw).unwrap_err(),
        CatalogError::InvalidFileName
    );
}

#[test]
fn rejects_unsafe_model_ids() {
    let raw = catalog_with("../model", "m.gguf", VALID_SHA, 1);
    assert_eq!(
        Catalog::parse(&raw).unwrap_err(),
        CatalogError::InvalidModelId
    );
}

#[test]
fn rejects_malformed_sha256() {
    let raw = catalog_with("model", "m.gguf", "abc", 1);
    assert_eq!(
        Catalog::parse(&raw).unwrap_err(),
        CatalogError::InvalidSha256
    );
}

#[test]
fn rejects_empty_files() {
    let raw = catalog_with("model", "m.gguf", VALID_SHA, 0);
    assert_eq!(Catalog::parse(&raw).unwrap_err(), CatalogError::EmptyFile);
}
