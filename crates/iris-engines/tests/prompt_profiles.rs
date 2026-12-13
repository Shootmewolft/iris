#![allow(clippy::unwrap_used, clippy::expect_used)]

use iris_domain::glossary::{GlossaryTerm, Rendering};
use iris_domain::language::{LanguageCode, LanguagePair};
use iris_domain::ports::{RequestKind, TranslateRequest};
use iris_domain::translation::PromptVersion;
use iris_engines::prompt::{ChatRole, PromptProfile, language_name};

fn request(text: &str) -> TranslateRequest {
    TranslateRequest {
        text: text.to_owned(),
        pair: LanguagePair::new(
            LanguageCode::parse("en").unwrap(),
            LanguageCode::parse("es").unwrap(),
        ),
        context: None,
        glossary: Vec::new(),
        kind: RequestKind::Paragraph,
        instruction: None,
    }
}

fn glossary() -> Vec<GlossaryTerm> {
    vec![
        GlossaryTerm::new("kernel", Rendering::Translate("núcleo".to_owned())).unwrap(),
        GlossaryTerm::new("Rust", Rendering::KeepOriginal).unwrap(),
    ]
}

fn single_user_prompt(profile: PromptProfile, request: &TranslateRequest) -> String {
    let messages = profile.messages(request);
    assert_eq!(messages.len(), 1);
    assert_eq!(messages[0].role, ChatRole::User);
    messages[0].content.clone()
}

#[test]
fn language_name_maps_known_codes_and_falls_back_to_code() {
    assert_eq!(
        language_name(&LanguageCode::parse("es").unwrap()),
        "Spanish"
    );
    assert_eq!(
        language_name(&LanguageCode::parse("en").unwrap()),
        "English"
    );
    assert_eq!(language_name(&LanguageCode::parse("xq").unwrap()), "xq");
}

#[test]
fn hymt_default_prompt_follows_model_card() {
    let prompt = single_user_prompt(PromptProfile::HyMt, &request("Hello world."));
    assert_eq!(
        prompt,
        "Translate the following text into Spanish. Note that you should only output the translated result without any additional explanation:\n\nHello world."
    );
}

#[test]
fn hymt_glossary_prompt_prefixes_reference_translations() {
    let mut request = request("The Rust kernel.");
    request.glossary = glossary();
    let prompt = single_user_prompt(PromptProfile::HyMt, &request);
    assert_eq!(
        prompt,
        "Reference the following translations:\nkernel translates to núcleo\nRust translates to Rust\n\nTranslate the following text into Spanish. Note that you should only output the translated result without any additional explanation:\n\nThe Rust kernel."
    );
}

#[test]
fn hymt_context_prompt_uses_background_information() {
    let mut request = request("It boots.");
    request.context = Some("El sistema arranca.".to_owned());
    let prompt = single_user_prompt(PromptProfile::HyMt, &request);
    assert_eq!(
        prompt,
        "[Background Information]\nEl sistema arranca.\n\nPlease translate the following text into Spanish, taking the provided background information into consideration.\n\n[Source Text]\nIt boots."
    );
}

#[test]
fn hymt_glossary_and_context_prompt_combines_both() {
    let mut request = request("The kernel boots.");
    request.context = Some("Antes.".to_owned());
    request.glossary = glossary();
    let prompt = single_user_prompt(PromptProfile::HyMt, &request);
    assert_eq!(
        prompt,
        "Reference the following translations:\nkernel translates to núcleo\nRust translates to Rust\n\n[Background Information]\nAntes.\n\nPlease translate the following text into Spanish, taking the provided background information into consideration.\n\n[Source Text]\nThe kernel boots."
    );
}

#[test]
fn hymt_blank_context_is_ignored() {
    let mut request = request("Hello world.");
    request.context = Some("   ".to_owned());
    let prompt = single_user_prompt(PromptProfile::HyMt, &request);
    assert!(prompt.starts_with("Translate the following text into Spanish."));
}

#[test]
fn hymt_table_prompt_keeps_keys_and_returns_json() {
    let mut request = request(r#"{"c1":"Name","c2":"Price"}"#);
    request.kind = RequestKind::TableJson;
    let prompt = single_user_prompt(PromptProfile::HyMt, &request);
    assert_eq!(
        prompt,
        "Translate the following text into Spanish. The text is a JSON object of table cells: translate only its values, keep every key unchanged, and output only the JSON object without any additional explanation:\n\n{\"c1\":\"Name\",\"c2\":\"Price\"}"
    );
}

#[test]
fn hymt_table_prompt_with_context_keeps_keys_and_returns_json() {
    let mut request = request(r#"{"c1":"Name"}"#);
    request.kind = RequestKind::TableJson;
    request.context = Some("Tabla 1: precios".to_owned());
    let prompt = single_user_prompt(PromptProfile::HyMt, &request);
    assert_eq!(
        prompt,
        "[Background Information]\nTabla 1: precios\n\nPlease translate the following text into Spanish, taking the provided background information into consideration. The text is a JSON object of table cells: translate only its values, keep every key unchanged, and output only the JSON object.\n\n[Source Text]\n{\"c1\":\"Name\"}"
    );
}

#[test]
fn generic_default_prompt_fills_template() {
    let prompt = single_user_prompt(PromptProfile::Generic, &request("Hello world."));
    assert_eq!(
        prompt,
        "You are a professional translator of technical books.\nTranslate from English to Spanish, neutral academic register.\nRules:\n- Translate everything; do not summarize or omit.\n- Keep as-is: code, formulas, URLs, proper names.\n- Use this glossary: none\n- Return only the translation.\nContext (previous paragraph, already translated): none\nText: Hello world."
    );
}

#[test]
fn generic_glossary_prompt_lists_terms() {
    let mut request = request("The Rust kernel.");
    request.glossary = glossary();
    let prompt = single_user_prompt(PromptProfile::Generic, &request);
    assert!(prompt.contains("- Use this glossary: kernel = núcleo; Rust = Rust\n"));
}

#[test]
fn generic_context_prompt_includes_previous_paragraph() {
    let mut request = request("It boots.");
    request.context = Some("El sistema arranca.".to_owned());
    let prompt = single_user_prompt(PromptProfile::Generic, &request);
    assert!(prompt.ends_with(
        "Context (previous paragraph, already translated): El sistema arranca.\nText: It boots."
    ));
}

#[test]
fn generic_glossary_and_context_prompt_includes_both() {
    let mut request = request("The kernel boots.");
    request.context = Some("Antes.".to_owned());
    request.glossary = glossary();
    let prompt = single_user_prompt(PromptProfile::Generic, &request);
    assert!(prompt.contains("- Use this glossary: kernel = núcleo; Rust = Rust\n"));
    assert!(prompt.ends_with(
        "Context (previous paragraph, already translated): Antes.\nText: The kernel boots."
    ));
}

#[test]
fn generic_placeholders_inside_user_text_are_not_expanded() {
    let prompt = single_user_prompt(
        PromptProfile::Generic,
        &request("Use {context} and {glossary}."),
    );
    assert!(prompt.ends_with("Text: Use {context} and {glossary}."));
}

#[test]
fn generic_table_prompt_adds_json_rule() {
    let mut request = request(r#"{"c1":"Name"}"#);
    request.kind = RequestKind::TableJson;
    let prompt = single_user_prompt(PromptProfile::Generic, &request);
    assert!(prompt.contains(
        "- Return only the translation.\n- The text is a JSON object of table cells: translate only its values, keep every key unchanged, and return only the JSON object.\nContext"
    ));
    assert!(prompt.ends_with("Text: {\"c1\":\"Name\"}"));
}

#[test]
fn profiles_carry_their_own_prompt_version_and_sampling() {
    assert_eq!(PromptProfile::HyMt.version(), PromptVersion(1));
    assert_eq!(PromptProfile::Generic.version(), PromptVersion(1));

    let hymt = PromptProfile::HyMt.sampling();
    assert_eq!(hymt.temperature, 0.7);
    assert_eq!(hymt.top_p, 0.6);
    assert_eq!(hymt.top_k, 20);
    assert_eq!(hymt.repeat_penalty, Some(1.05));
    assert!(!hymt.disable_thinking);

    let generic = PromptProfile::Generic.sampling();
    assert_eq!(generic.temperature, 0.3);
    assert_eq!(generic.top_p, 0.8);
    assert_eq!(generic.top_k, 20);
    assert_eq!(generic.repeat_penalty, None);
    assert!(generic.disable_thinking);
}

#[test]
fn hymt_instruction_follows_reference_translations_and_precedes_the_task() {
    let mut request = request("The kernel boots.");
    request.glossary = glossary();
    request.instruction = Some("  more formal  ".to_owned());
    let prompt = single_user_prompt(PromptProfile::HyMt, &request);
    assert_eq!(
        prompt,
        "Reference the following translations:\nkernel translates to núcleo\nRust translates to Rust\n\nAdditionally, follow this request from the reader: more formal\n\nTranslate the following text into Spanish. Note that you should only output the translated result without any additional explanation:\n\nThe kernel boots."
    );
}

#[test]
fn hymt_blank_instruction_leaves_the_prompt_unchanged() {
    let mut request = request("Hello world.");
    request.instruction = Some("   ".to_owned());
    let prompt = single_user_prompt(PromptProfile::HyMt, &request);
    assert_eq!(
        prompt,
        "Translate the following text into Spanish. Note that you should only output the translated result without any additional explanation:\n\nHello world."
    );
}

#[test]
fn generic_instruction_is_added_as_the_last_rule() {
    let mut request = request("Hello world.");
    request.instruction = Some("keep the term {glossary} as is".to_owned());
    let prompt = single_user_prompt(PromptProfile::Generic, &request);
    assert_eq!(
        prompt,
        "You are a professional translator of technical books.\nTranslate from English to Spanish, neutral academic register.\nRules:\n- Translate everything; do not summarize or omit.\n- Keep as-is: code, formulas, URLs, proper names.\n- Use this glossary: none\n- Return only the translation.\n- Follow this request from the reader: keep the term {glossary} as is\nContext (previous paragraph, already translated): none\nText: Hello world."
    );
}

#[test]
fn generic_blank_instruction_leaves_the_prompt_unchanged() {
    let mut request = request("Hello world.");
    request.instruction = Some(String::new());
    let prompt = single_user_prompt(PromptProfile::Generic, &request);
    assert!(!prompt.contains("request from the reader"));
    assert!(prompt.ends_with("- Return only the translation.\nContext (previous paragraph, already translated): none\nText: Hello world."));
}
