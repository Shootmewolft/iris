#![allow(clippy::unwrap_used, clippy::expect_used)]

use iris_domain::glossary::{GlossaryTerm, Rendering};
use iris_domain::language::{LanguageCode, LanguagePair};
use iris_domain::ports::{RequestKind, TranslateRequest};
use iris_engines::prompt::{
    InstructionsError, PromptOverrides, PromptProfile, generic_default_instructions,
    validate_instructions,
};

const CUSTOM: &str = "Translate from {source_lang} to {target_lang}, casual tone.\nGlossary: {glossary}\nContext: {context}";

fn request() -> TranslateRequest {
    TranslateRequest {
        text: "The kernel boots.".to_owned(),
        pair: LanguagePair::new(
            LanguageCode::parse("en").unwrap(),
            LanguageCode::parse("es").unwrap(),
        ),
        context: Some("El sistema arranca.".to_owned()),
        glossary: vec![
            GlossaryTerm::new("kernel", Rendering::Translate("núcleo".to_owned())).unwrap(),
        ],
        kind: RequestKind::Paragraph,
        instruction: None,
    }
}

fn custom() -> PromptOverrides {
    PromptOverrides {
        instructions: Some(CUSTOM.to_owned()),
        temperature: None,
        reader_request: None,
    }
}

#[test]
fn custom_generic_instructions_replace_the_default_header() {
    let messages = PromptProfile::Generic.messages_with(&request(), &custom());
    assert_eq!(
        messages[0].content,
        "Translate from English to Spanish, casual tone.\nGlossary: kernel = núcleo\nContext: El sistema arranca.\nText: The kernel boots."
    );
}

#[test]
fn custom_instructions_keep_the_table_and_reader_rules() {
    let mut table = request();
    table.kind = RequestKind::TableJson;
    table.instruction = Some("more formal".to_owned());
    let prompt = &PromptProfile::Generic.messages_with(&table, &custom())[0].content;
    assert!(
        prompt.contains("- The text is a JSON object of table cells"),
        "{prompt}"
    );
    assert!(
        prompt.contains("- Follow this request from the reader: more formal"),
        "{prompt}"
    );
    assert!(prompt.ends_with("Text: The kernel boots."), "{prompt}");
}

#[test]
fn without_overrides_the_prompt_and_version_are_unchanged() {
    let none = PromptOverrides::default();
    for profile in [PromptProfile::Generic, PromptProfile::HyMt] {
        assert_eq!(
            profile.messages_with(&request(), &none),
            profile.messages(&request())
        );
        assert_eq!(profile.version_with(&none), profile.version());
        assert_eq!(profile.sampling_with(&none), profile.sampling());
    }
}

#[test]
fn editing_the_instructions_changes_the_prompt_version_deterministically() {
    let generic = PromptProfile::Generic;
    let edited = generic.version_with(&custom());
    assert_ne!(edited, generic.version());
    assert_eq!(edited, generic.version_with(&custom()));
    let other = PromptOverrides {
        instructions: Some(format!("{CUSTOM}\nBe brief.")),
        temperature: None,
        reader_request: None,
    };
    assert_ne!(generic.version_with(&other), edited);
}

#[test]
fn restoring_the_default_instructions_restores_the_default_version() {
    let restored = PromptOverrides {
        instructions: Some(generic_default_instructions().to_owned()),
        temperature: None,
        reader_request: None,
    };
    let generic = PromptProfile::Generic;
    assert_eq!(generic.version_with(&restored), generic.version());
    assert_eq!(
        generic.messages_with(&request(), &restored),
        generic.messages(&request())
    );
}

#[test]
fn the_hymt_profile_ignores_custom_instructions() {
    let hymt = PromptProfile::HyMt;
    assert_eq!(hymt.version_with(&custom()), hymt.version());
    assert_eq!(
        hymt.messages_with(&request(), &custom()),
        hymt.messages(&request())
    );
}

#[test]
fn a_temperature_override_replaces_the_profile_default() {
    let overrides = PromptOverrides {
        instructions: None,
        temperature: Some(0.2),
        reader_request: None,
    };
    for profile in [PromptProfile::Generic, PromptProfile::HyMt] {
        let sampling = profile.sampling_with(&overrides);
        assert_eq!(sampling.temperature, 0.2);
        assert_eq!(sampling.top_p, profile.sampling().top_p);
    }
}

#[test]
fn instructions_must_keep_the_glossary_and_context_placeholders() {
    assert_eq!(validate_instructions(CUSTOM), Ok(()));
    assert_eq!(
        validate_instructions(generic_default_instructions()),
        Ok(())
    );
    assert_eq!(
        validate_instructions("Context: {context}"),
        Err(InstructionsError::MissingGlossary)
    );
    assert_eq!(
        validate_instructions("Glossary: {glossary}"),
        Err(InstructionsError::MissingContext)
    );
}

#[test]
fn instructions_reject_unknown_placeholders_and_blank_text() {
    assert_eq!(
        validate_instructions("{glossary} {context} {text}"),
        Err(InstructionsError::UnknownPlaceholder)
    );
    assert_eq!(validate_instructions("   "), Err(InstructionsError::Blank));
}

const READER_REQUEST: &str = "Use a formal register.";

fn with_reader_request() -> PromptOverrides {
    PromptOverrides {
        reader_request: Some(READER_REQUEST.to_owned()),
        ..PromptOverrides::default()
    }
}

#[test]
fn the_settings_request_reaches_the_fixed_hymt_prompt() {
    let prompt = &PromptProfile::HyMt.messages_with(&request(), &with_reader_request())[0].content;
    assert!(
        prompt.contains(
            "Additionally, follow this request from the reader: Use a formal register.\n"
        ),
        "{prompt}"
    );
    assert!(prompt.ends_with("The kernel boots."), "{prompt}");
}

#[test]
fn the_settings_request_comes_before_the_paragraph_request() {
    let mut paragraph = request();
    paragraph.instruction = Some("more formal".to_owned());
    let prompt = &PromptProfile::HyMt.messages_with(&paragraph, &with_reader_request())[0].content;
    assert!(
        prompt
            .contains("follow this request from the reader: Use a formal register. more formal\n"),
        "{prompt}"
    );
}

#[test]
fn the_settings_request_changes_the_hymt_prompt_version() {
    let plain = PromptProfile::HyMt.version_with(&PromptOverrides::default());
    let requested = PromptProfile::HyMt.version_with(&with_reader_request());
    assert_ne!(plain, requested);
    assert_eq!(plain, PromptProfile::HyMt.version());
}

#[test]
fn a_blank_settings_request_leaves_the_hymt_prompt_unchanged() {
    let blank = PromptOverrides {
        reader_request: Some("   ".to_owned()),
        ..PromptOverrides::default()
    };
    assert_eq!(
        PromptProfile::HyMt.messages_with(&request(), &blank),
        PromptProfile::HyMt.messages(&request())
    );
    assert_eq!(
        PromptProfile::HyMt.version_with(&blank),
        PromptProfile::HyMt.version()
    );
}

#[test]
fn the_generic_profile_ignores_the_settings_request() {
    let generic = PromptProfile::Generic;
    assert_eq!(
        generic.version_with(&with_reader_request()),
        generic.version()
    );
    assert_eq!(
        generic.messages_with(&request(), &with_reader_request()),
        generic.messages(&request())
    );
}
