use kaz_morph::lexicon::Lexicon;
use kaz_morph::{Analyzer, Case, Number, Pos, Possession};

#[test]
fn cardinals_have_lexical_and_case_readings() {
    use Case::*;
    let words = [
        ("нөл", "нөлге", Dative),
        ("бір", "бірдің", Genitive),
        ("екі", "екінің", Genitive),
        ("үш", "үшке", Dative),
        ("төрт", "төртті", Accusative),
        ("бес", "бестен", Ablative),
        ("алты", "алтыны", Accusative),
        ("жеті", "жетіге", Dative),
        ("сегіз", "сегізбен", Instrumental),
        ("тоғыз", "тоғызда", Locative),
        ("он", "оннан", Ablative),
        ("жиырма", "жиырмамен", Instrumental),
        ("отыз", "отыздың", Genitive),
        ("қырық", "қырыққа", Dative),
        ("елу", "елуге", Dative),
        ("алпыс", "алпыстан", Ablative),
        ("жетпіс", "жетпіспен", Instrumental),
        ("сексен", "сексеннен", Ablative),
        ("тоқсан", "тоқсанды", Accusative),
        ("жүз", "жүзге", Dative),
        ("мың", "мыңның", Genitive),
    ];
    for a in [Analyzer::small(), Analyzer::full()] {
        for (lemma, word, case) in words {
            assert!(
                a.analyze(lemma)
                    .iter()
                    .any(|r| r.lemma == lemma && r.pos == Pos::Numeral),
                "{lemma}"
            );
            assert!(
                a.analyze(word).iter().any(|r| r.lemma == lemma
                    && r.pos == Pos::Numeral
                    && r.features.case == Some(case)
                    && r.features.possession.is_none()),
                "{word}"
            );
        }
        for (word, lemma) in [("бірлердің", "бір"), ("елулердің", "елу")] {
            assert!(
                a.analyze(word).iter().any(|r| r.lemma == lemma
                    && r.pos == Pos::Numeral
                    && r.features.number == Some(Number::Plural)
                    && r.features.case == Some(Genitive)),
                "{word}"
            );
        }
    }
}

#[test]
fn one_keeps_its_possessive_before_case() {
    use Case::*;
    let a = Analyzer::full();
    for (word, case) in [
        ("бірі", None),
        ("бірінің", Some(Genitive)),
        ("біріне", Some(Dative)),
        ("бірін", Some(Accusative)),
        ("бірінде", Some(Locative)),
        ("бірінен", Some(Ablative)),
        ("бірімен", Some(Instrumental)),
    ] {
        let r = &a.analyze(word)[0];
        assert_eq!(
            (
                r.lemma.as_str(),
                r.pos,
                r.features.case,
                r.features.possession
            ),
            ("бір", Pos::Numeral, case, Some(Possession::P3Sg)),
            "{word}"
        );
    }
    assert!(a.analyze("бірімізге").iter().any(|r| r.lemma == "бір"
        && r.pos == Pos::Numeral
        && r.features.case == Some(Dative)
        && r.features.possession == Some(Possession::P1Pl)));
}

#[test]
fn cardinals_preserve_homonyms_and_reject_wrong_endings() {
    let a = Analyzer::full();
    for (word, case) in [("бірге", Case::Dative), ("бірден", Case::Ablative)] {
        let rs = a.analyze(word);
        assert_eq!(rs[0].pos, Pos::Adverb, "{word}");
        assert!(rs
            .iter()
            .any(|r| r.pos == Pos::Numeral && r.lemma == "бір" && r.features.case == Some(case)));
    }
    assert_eq!(a.analyze("үшін")[0].pos, Pos::Postposition);
    for pos in [Pos::Noun, Pos::Verb, Pos::Numeral] {
        assert!(a.analyze("жүз").iter().any(|r| r.pos == pos));
    }
    for word in [
        "екідер",
        "ондың",
        "үшге",
        "төртмен",
        "елуға",
        "бірна",
        "бірімге",
        "бірінге",
    ] {
        assert!(
            a.analyze(word).iter().all(|r| r.pos != Pos::Numeral),
            "{word}"
        );
    }
    let mut lex = Lexicon::new();
    lex.insert("бір", Pos::Noun);
    lex.insert("үш", Pos::Numeral);
    let a = Analyzer::with_lexicon(lex);
    assert!(a.analyze("бірі").iter().all(|r| r.pos != Pos::Numeral));
    assert!(a
        .analyze("үштен")
        .iter()
        .any(|r| r.pos == Pos::Numeral && r.features.case == Some(Case::Ablative)));
}
