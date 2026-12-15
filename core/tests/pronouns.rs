use kaz_morph::lexicon::Lexicon;
use kaz_morph::{Analyzer, Case, Number, Pos, Possession};

#[test]
fn demonstratives_restore_their_lemma_and_case() {
    use Case::*;
    use Number::Plural;
    for a in [Analyzer::small(), Analyzer::full()] {
        for (word, lemma, number, case) in [
            ("БҰЛ", "бұл", None, None),
            ("бұ", "бұл", None, None),
            ("мұның", "бұл", None, Some(Genitive)),
            ("бұған", "бұл", None, Some(Dative)),
            ("мұны", "бұл", None, Some(Accusative)),
            ("мұнда", "бұл", None, Some(Locative)),
            ("мұнан", "бұл", None, Some(Ablative)),
            ("бұнымен", "бұл", None, Some(Instrumental)),
            ("бұлармен", "бұл", Some(Plural), Some(Instrumental)),
            ("солар", "сол", Some(Plural), None),
            ("соларға", "сол", Some(Plural), Some(Dative)),
            ("соныменен", "сол", None, Some(Instrumental)),
            ("осының", "осы", None, Some(Genitive)),
            ("осыған", "осы", None, Some(Dative)),
            ("осынан", "осы", None, Some(Ablative)),
            ("осылардың", "осы", Some(Plural), Some(Genitive)),
            ("мыналарды", "мына", Some(Plural), Some(Accusative)),
            ("анаған", "ана", None, Some(Dative)),
            ("мынау", "мынау", None, None),
            ("анау", "анау", None, None),
        ] {
            let readings = a.analyze(word);
            assert!(
                readings.iter().any(|r| r.lemma == lemma
                    && r.pos == Pos::Pronoun
                    && r.features.number == number
                    && r.features.case == case),
                "{word}: {readings:?}"
            );
        }
    }
}

#[test]
fn demonstratives_keep_lexical_homonyms() {
    let a = Analyzer::full();
    for (word, lemma, first_pos) in [
        ("сол", "сол", Pos::Adjective),
        ("осында", "осы", Pos::Adverb),
        ("ана", "ана", Pos::Noun),
    ] {
        let rs = a.analyze(word);
        assert_eq!(rs[0].pos, first_pos, "{word}");
        assert!(
            rs.iter().any(|r| r.pos == Pos::Pronoun && r.lemma == lemma),
            "{word}"
        );
    }
}

#[test]
fn demonstratives_require_a_licensed_stem_and_ending() {
    let mut lex = Lexicon::new();
    lex.insert("осы", Pos::Pronoun);
    lex.insert("бұл", Pos::Noun);
    let a = Analyzer::with_lexicon(lex);
    assert!(a.analyze("осыны").iter().any(|r| r.pos == Pos::Pronoun));
    for word in [
        "бұған",
        "соған",
        "бұлардың",
        "осыге",
        "осыға",
        "осыларғаға",
        "осылардыңыз",
    ] {
        assert!(
            a.analyze(word).iter().all(|r| r.pos != Pos::Pronoun),
            "{word}"
        );
    }
}

#[test]
fn interrogatives_and_reflexives_decline() {
    use Case::*;
    use Possession::*;
    for a in [Analyzer::small(), Analyzer::full()] {
        for (word, lemma, case, poss, number) in [
            ("кімнің", "кім", Some(Genitive), None, None),
            ("кімге", "кім", Some(Dative), None, None),
            ("кіммен", "кім", Some(Instrumental), None, None),
            (
                "кімдерден",
                "кім",
                Some(Ablative),
                None,
                Some(Number::Plural),
            ),
            ("ешкімді", "ешкім", Some(Accusative), None, None),
            ("әркімге", "әркім", Some(Dative), None, None),
            ("нені", "не", Some(Accusative), None, None),
            ("немен", "не", Some(Instrumental), None, None),
            ("несіне", "не", Some(Dative), Some(P3Sg), None),
            ("өзіме", "өз", Some(Dative), Some(P1Sg), None),
            ("өзіңізге", "өз", Some(Dative), Some(P2SgFormal), None),
            ("өзінде", "өз", Some(Locative), Some(P3Sg), None),
            ("өзінен", "өз", Some(Ablative), Some(P3Sg), None),
            ("өзіміздің", "өз", Some(Genitive), Some(P1Pl), None),
            (
                "өздеріңе",
                "өз",
                Some(Dative),
                Some(P2Pl),
                Some(Number::Plural),
            ),
            (
                "өздеріңізбен",
                "өз",
                Some(Instrumental),
                Some(P2PlFormal),
                Some(Number::Plural),
            ),
            ("өздері", "өз", None, Some(P3Pl), Some(Number::Plural)),
        ] {
            let rs = a.analyze(word);
            assert!(
                rs.iter().any(|r| r.lemma == lemma
                    && r.pos == Pos::Pronoun
                    && r.features.case == case
                    && r.features.possession == poss
                    && r.features.number == number),
                "{word}: {rs:?}"
            );
        }
    }
    let a = Analyzer::full();
    let ne = a.analyze("не");
    assert_eq!(ne[0].pos, Pos::Conjunction);
    assert!(ne.iter().any(|r| r.pos == Pos::Pronoun));
    let nobody = a.analyze("ешкім");
    assert!(nobody
        .iter()
        .any(|r| r.pos == Pos::Pronoun && r.lemma == "ешкім"));
    assert!(nobody
        .iter()
        .any(|r| r.pos == Pos::Noun && r.lemma == "ешкі"));
}

#[test]
fn pronoun_endings_require_the_right_base_and_allomorph() {
    let mut lex = Lexicon::new();
    lex.insert("кім", Pos::Pronoun);
    lex.insert("өз", Pos::Pronoun);
    lex.insert("не", Pos::Conjunction);
    let a = Analyzer::with_lexicon(lex);
    for word in [
        "нені",
        "кімлер",
        "кімдың",
        "кімгең",
        "кімна",
        "кімбен",
        "өзге",
        "өздерге",
        "өзімге",
        "өзінды",
        "өзүңе",
    ] {
        assert!(
            a.analyze(word).iter().all(|r| r.pos != Pos::Pronoun),
            "{word}"
        );
    }
    assert!(a
        .analyze("өзін")
        .iter()
        .any(|r| r.pos == Pos::Pronoun && r.features.possession == Some(Possession::P3Sg)));
}
