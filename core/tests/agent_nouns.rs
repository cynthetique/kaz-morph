use kaz_morph::{lexicon::Lexicon, Analyzer, Case, Features, Number, Pos, Possession};

#[test]
fn keeps_the_derived_lemma_through_noun_inflection() {
    use Case::{Ablative, Accusative, Dative, Genitive, Instrumental, Locative};
    use Possession::{P1Pl, P1Sg, P2Sg, P2SgFormal, P3Sg};

    let cases = [
        ("жұмысшы", None, None, None),
        ("жұмысшыдан", Some(Ablative), None, None),
        ("жұмысшысынан", Some(Ablative), None, Some(P3Sg)),
        ("жұмысшымен", Some(Instrumental), None, None),
        ("жұмысшыңызбен", Some(Instrumental), None, Some(P2SgFormal)),
        ("Жұмысшыға", Some(Dative), None, None),
        ("жұмысшым", None, None, Some(P1Sg)),
        ("жұмысшыма", Some(Dative), None, Some(P1Sg)),
        ("жұмысшың", None, None, Some(P2Sg)),
        ("жұмысшыңызға", Some(Dative), None, Some(P2SgFormal)),
        ("жұмысшысын", Some(Accusative), None, Some(P3Sg)),
        ("жұмысшысында", Some(Locative), None, Some(P3Sg)),
        ("жұмысшылардың", Some(Genitive), Some(Number::Plural), None),
        (
            "жұмысшыларымызға",
            Some(Dative),
            Some(Number::Plural),
            Some(P1Pl),
        ),
    ];
    for analyzer in [Analyzer::small(), Analyzer::full()] {
        for (word, case, number, possession) in cases {
            let expected = Features {
                case,
                number,
                possession,
                ..Features::default()
            };
            let results = analyzer.analyze(word);
            let mut matching = results
                .iter()
                .filter(|r| r.pos == Pos::Noun && r.lemma == "жұмысшы" && r.features == expected);
            let reading = matching
                .next()
                .unwrap_or_else(|| panic!("{word}: {results:?}"));
            let d = reading.derivation.as_ref().unwrap();
            assert_eq!((d.base.as_str(), d.suffix), ("жұмыс", "шы"));
            assert!(matching.next().is_none(), "{word}: duplicate reading");
        }
        let results = analyzer.analyze("әншіме");
        assert!(results.iter().any(|r| r.lemma == "әнші"
            && r.features.case == Some(Dative)
            && r.features.possession == Some(P1Sg)
            && r.derivation
                .as_ref()
                .is_some_and(|d| d.base == "ән" && d.suffix == "ші")));
    }
}

#[test]
fn productive_readings_require_a_noun_base_and_the_right_spelling() {
    let analyzer = Analyzer::with_lexicon(Lexicon::from_tsv("подкаст\tNoun\nән\tNoun\nкел\tVerb"));
    let results = analyzer.analyze("подкастшыға");
    assert!(results.iter().any(|r| r.lemma == "подкастшы"
        && r.features.case == Some(Case::Dative)
        && r.derivation
            .as_ref()
            .is_some_and(|d| d.base == "подкаст" && d.suffix == "шы")));
    for word in [
        "подкастші",
        "әншы",
        "спортшы",
        "келші",
        "әншін",
        "әншіңа",
        "подкастшыды",
        "подкастшына",
        "подкастшыдар",
        "подкастшымға",
        "подкастшыбен",
        "әншіін",
    ] {
        assert!(
            analyzer
                .analyze(word)
                .iter()
                .all(|r| r.derivation.is_none()),
            "{word}"
        );
    }
    let lexical_only = Analyzer::with_lexicon(Lexicon::from_tsv("әнші\tNoun"));
    let results = lexical_only.analyze("әншіге");
    assert_eq!(results[0].lemma, "әнші");
    assert!(results[0].derivation.is_none());
}

#[test]
fn lexical_homonyms_and_deverbal_forms() {
    let analyzer = Analyzer::full();
    for word in [
        "қамшыға",
        "көрші",
        "енші",
        "шаршы",
        "қайшы",
        "тамшы",
        "жазушы",
        "оқушы",
    ] {
        let results = analyzer.analyze(word);
        assert!(results.iter().any(|r| r.pos == Pos::Noun), "{word}");
        assert!(
            results.iter().all(|r| r.derivation.is_none()),
            "{word}: {results:?}"
        );
    }
    for word in ["айтшы", "жазшы", "тарихші"] {
        assert!(
            analyzer
                .analyze(word)
                .iter()
                .all(|r| r.derivation.is_none()),
            "{word}"
        );
    }
    assert!(analyzer.analyze("тарихшы").iter().any(|r| r
        .derivation
        .as_ref()
        .is_some_and(|d| d.base == "тарих" && d.suffix == "шы")));
    assert!(analyzer
        .analyze("жұмысшы")
        .iter()
        .any(|r| r.lemma == "жұмысшы" && r.pos == Pos::Adjective && r.derivation.is_none()));
}
