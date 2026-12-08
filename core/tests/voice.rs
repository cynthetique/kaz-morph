use kaz_morph::lexicon::Lexicon;
use kaz_morph::{Analyzer, Pos, Tense, VerbForm, Voice};

fn voice(a: &Analyzer, word: &str, lemma: &str, expected: Voice) -> bool {
    a.analyze(word)
        .iter()
        .any(|r| r.lemma == lemma && r.pos == Pos::Verb && r.features.voice == Some(expected))
}

#[test]
fn passive_and_reflexive_n_keep_their_lexical_conditions() {
    let a = Analyzer::full();
    for (word, lemma) in [
        ("алынды", "ал"),
        ("бөлінді", "бөл"),
        ("сайланды", "сайла"),
        ("жоспарланып", "жоспарла"),
        ("сайлануыңызбен", "сайла"),
    ] {
        assert!(voice(&a, word, lemma, Voice::Passive), "{word}");
    }
    assert!(!voice(&a, "сөйлеген", "сөйле", Voice::Passive));
    let first = &a.analyze("алынды")[0];
    assert_eq!(
        (
            first.lemma.as_str(),
            first.features.voice,
            first.features.tense
        ),
        ("ал", Some(Voice::Passive), Some(Tense::PastDefinite))
    );
    assert!(voice(&a, "алынды", "ал", Voice::Reflexive));
    assert!(voice(&a, "жуынды", "жу", Voice::Reflexive));
    assert!(!voice(&a, "жуынды", "жу", Voice::Passive));
    assert!(voice(&a, "жуылды", "жу", Voice::Passive));
    assert!(!voice(&a, "алылды", "ал", Voice::Passive));
    assert!(!voice(&a, "сайлалмады", "сайла", Voice::Passive));
    let rs = a.analyze("алынбаған");
    assert!(rs.iter().any(|r| r.lemma == "ал"
        && r.features.verb_form == Some(VerbForm::PastParticiple)
        && r.features.voice == Some(Voice::Passive)
        && r.features.negation));
}

#[test]
fn only_classified_roots_license_the_additional_passive() {
    let mut lex = Lexicon::from_tsv("ал\tVerb\nкел\tVerb");
    assert!(voice(
        &Analyzer::with_lexicon(lex.clone()),
        "алынды",
        "ал",
        Voice::Reflexive
    ));
    lex.add_verb_stems("ал\tал\tV-TV\nкел\tкел\tV-IV");
    let a = Analyzer::with_lexicon(lex);
    assert!(voice(&a, "алынды", "ал", Voice::Passive));
    assert!(!voice(&a, "келінді", "кел", Voice::Passive));
    assert!(!voice(&a, "салынды", "сал", Voice::Passive));
}

#[test]
fn explicit_passive_stems_work_without_licensing_a_regular_passive() {
    let mut lex = Lexicon::from_tsv("қабылда\tVerb");
    lex.add_verb_stems("қабылда\tқабылда\tV-TV-NOPASS\nқабылда\tқабылдан\tV-TV-PASS");
    let a = Analyzer::with_lexicon(lex);
    assert!(voice(&a, "қабылданды", "қабылда", Voice::Passive));
    assert!(!voice(&a, "қабылдалды", "қабылда", Voice::Passive));
}

#[test]
fn lexical_causatives_require_a_verb_and_a_matching_suffix() {
    let a = Analyzer::full();
    assert_eq!(a.analyze("оқытты")[0].lemma, "оқыт");
    for (word, lemma) in [
        ("оқытты", "оқы"),
        ("танытатын", "таны"),
        ("өсірді", "өс"),
        ("келтірді", "кел"),
    ] {
        assert!(voice(&a, word, lemma, Voice::Causative), "{word}");
    }
    let mut lex = Lexicon::from_tsv("ай\tVerb\nайт\tVerb\nөс\tVerb\nоқы\tVerb");
    lex.add_verb_stems("айт\tайт\tV-TV\nөсыр\tөсыр\tV-TV\tcausative");
    let a = Analyzer::with_lexicon(lex);
    assert!(!voice(&a, "айтты", "ай", Voice::Causative));
    assert!(!voice(&a, "өсырды", "өс", Voice::Causative));
    assert!(!voice(&a, "оқытты", "оқы", Voice::Causative));
}
