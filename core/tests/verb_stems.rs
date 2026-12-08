use kaz_morph::lexicon::{Lexicon, Transitivity};
use kaz_morph::{Analyzer, Pos, Voice};

#[test]
fn enriches_two_column_vocabularies_without_adding_senses_or_extra_roots() {
    let mut lex = Lexicon::from_tsv("оқы\tVerb\nбар\tVerb\nкөр\tVerb\nал\tConjunction");
    assert_eq!(lex.transitivity("оқы"), None);
    let classes =
        "оқы\tоқы\tV-IV\nоқы\tоқы\tV-TV\nбар\tбар\tV-IV\nкөр\tкөрін\tV-TV-PASS\nал\tал\tV-TV";
    lex.add_verb_stems(classes);
    lex.add_verb_stems(classes);
    assert_eq!(lex.transitivity("оқы"), Some(Transitivity::Both));
    assert_eq!(lex.transitivity("бар"), Some(Transitivity::Intransitive));
    assert_eq!(lex.transitivity("көр"), Some(Transitivity::Transitive));
    assert_eq!(lex.transitivity("ал"), None);
    assert_eq!(lex.lookup("оқы").unwrap().len(), 1);
    assert!(lex.lookup("көрін").is_none());
    let a = Analyzer::with_lexicon(lex);
    let rs = a.analyze("көрінді");
    assert_eq!(
        rs.iter()
            .filter(|r| r.lemma == "көр" && r.features.voice == Some(Voice::Passive))
            .count(),
        1
    );
    assert!(rs.iter().all(|r| r.lemma != "көрін"));
}

#[test]
fn alternate_stems_are_conditioned_and_use_the_configured_lemma() {
    let mut lex = Lexicon::from_tsv("тұмық\tVerb");
    lex.add_verb_stems("тұмық\tтұмқ\tV-IV\tbefore-vowel\nкөр\tкөрін\tV-TV-PASS");
    let a = Analyzer::with_lexicon(lex);
    for word in ["тұмқып", "тұмқу", "тұмқатын"] {
        assert!(
            a.analyze(word)
                .iter()
                .any(|r| r.lemma == "тұмық" && r.pos == Pos::Verb),
            "{word}"
        );
    }
    for word in ["тұмқ", "тұмққан", "көрінді"] {
        assert!(a.analyze(word).is_empty(), "{word}");
    }
}

#[test]
fn full_inventory_distinguishes_lexical_and_passive_only_records() {
    let a = Analyzer::full();
    assert!(a
        .analyze("тасымалдады")
        .iter()
        .any(|r| r.lemma == "тасымалда" && r.pos == Pos::Verb && r.features.voice.is_none()));
    for (word, lemma) in [("тасымалданды", "тасымалда"), ("айқынданды", "айқындан")]
    {
        assert!(
            a.analyze(word)
                .iter()
                .any(|r| r.lemma == lemma && r.features.voice == Some(Voice::Passive)),
            "{word}"
        );
    }
    assert!(a
        .analyze("айқындан")
        .iter()
        .all(|r| r.lemma != "айқындан" || r.features.voice == Some(Voice::Passive)));
}
