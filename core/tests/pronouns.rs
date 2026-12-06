use kaz_morph::lexicon::Lexicon;
use kaz_morph::{Analyzer, Case, Number, Pos};

#[test]
fn demonstratives_restore_their_lemma_and_case() {
    use Case::*;
    use Number::Plural;
    for a in [Analyzer::new(), Analyzer::full()] {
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
