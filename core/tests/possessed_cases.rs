use kaz_morph::{lexicon::Lexicon, Analyzer, Case, Features, Number, Pos, Possession};

fn has_reading(
    analyzer: &Analyzer,
    word: &str,
    lemma: &str,
    case: Case,
    poss: Possession,
    number: Option<Number>,
) -> bool {
    let expected = Features {
        case: Some(case),
        possession: Some(poss),
        number,
        ..Features::default()
    };
    analyzer
        .analyze(word)
        .iter()
        .any(|r| r.lemma == lemma && r.pos == Pos::Noun && r.features == expected)
}

#[test]
fn case_follows_possessive_agreement() {
    use Case::{Ablative, Accusative, Dative, Genitive, Instrumental, Locative};
    use Possession::{P1Pl, P1Sg, P2Sg, P2SgFormal, P3Sg};
    let a = Analyzer::full();
    for (word, lemma, case, poss, number) in [
        ("Әкеме", "әке", Dative, P1Sg, None),
        ("үйіме", "үй", Dative, P1Sg, None),
        ("балаңа", "бала", Dative, P2Sg, None),
        ("үйіңе", "үй", Dative, P2Sg, None),
        ("балаңызға", "бала", Dative, P2SgFormal, None),
        ("әкемізге", "әке", Dative, P1Pl, None),
        ("кітабына", "кітап", Dative, P3Sg, None),
        ("кітабын", "кітап", Accusative, P3Sg, None),
        ("қаласында", "қала", Locative, P3Sg, None),
        ("кітабының", "кітап", Genitive, P3Sg, None),
        ("қаласынан", "қала", Ablative, P3Sg, None),
        ("қаласымен", "қала", Instrumental, P3Sg, None),
        ("әкеңнен", "әке", Ablative, P2Sg, None),
        ("анаңызбен", "ана", Instrumental, P2SgFormal, None),
        (
            "кітаптарын",
            "кітап",
            Accusative,
            P3Sg,
            Some(Number::Plural),
        ),
        ("үйлерінде", "үй", Locative, P3Sg, Some(Number::Plural)),
        ("мектептеріңе", "мектеп", Dative, P2Sg, Some(Number::Plural)),
        ("айларында", "ай", Locative, P3Sg, Some(Number::Plural)),
    ] {
        assert!(
            has_reading(&a, word, lemma, case, poss, number),
            "{word} → {lemma}: {:?}",
            a.analyze(word)
        );
    }
}

#[test]
fn competing_postpositions_keep_their_rank() {
    for a in [Analyzer::small(), Analyzer::full()] {
        for word in ["үшін", "Үшін"] {
            let readings = a.analyze(word);
            assert_eq!(
                (&*readings[0].lemma, readings[0].pos),
                ("үшін", Pos::Postposition)
            );
            assert_eq!(
                a.analyze_tokens(&["Қазақстан", word, "маңызды"])[1],
                readings
            );
        }
    }
    let full = Analyzer::full();
    assert!(has_reading(
        &full,
        "үшін",
        "үш",
        Case::Accusative,
        Possession::P3Sg,
        None
    ));
    assert_eq!(full.analyze("сайын")[0].pos, Pos::Postposition);
    assert_eq!(full.analyze("ретінде")[0].pos, Pos::Postposition);
}

#[test]
fn new_case_paths_require_the_right_possessive_and_lexical_stem() {
    use Case::{Accusative, Dative, Locative};
    use Possession::{P1Sg, P3Sg};
    let a = Analyzer::with_lexicon(Lexicon::from_tsv(
        "қала\tNoun\nқалам\tNoun\nбала\tNoun\nкітап\tNoun\nәке\tNoun\nүй\tNoun",
    ));
    for (word, lemma, case, poss) in [
        ("қаламға", "қала", Dative, P1Sg),
        ("кітабымға", "кітап", Dative, P1Sg),
        ("әкеіме", "әке", Dative, P1Sg),
        ("кітабыме", "кітап", Dative, P1Sg),
        ("қалаын", "қала", Accusative, P3Sg),
        ("үйсінде", "үй", Locative, P3Sg),
        ("қаласыда", "қала", Locative, P3Sg),
        ("қаласыны", "қала", Accusative, P3Sg),
        ("мектебін", "мектеп", Accusative, P3Sg),
    ] {
        assert!(!has_reading(&a, word, lemma, case, poss, None), "{word}");
    }
    assert!(a
        .analyze("қаламға")
        .iter()
        .any(|r| r.lemma == "қалам" && r.features.case == Some(Dative)));
    for word in ["балаға", "бала", "балан", "баланда", "үйнде"] {
        assert!(
            a.analyze(word)
                .iter()
                .all(|r| r.features.possession.is_none()),
            "{word}"
        );
    }
}

#[test]
fn restores_the_noun_at_the_possessive_boundary() {
    use Case::{Accusative, Dative, Locative};
    use Possession::{P1Sg, P3Sg};
    let a = Analyzer::full();
    for (word, lemma, case, poss) in [
        ("халқын", "халық", Accusative, P3Sg),
        ("қалпында", "қалып", Locative, P3Sg),
        ("аяғында", "аяқ", Locative, P3Sg),
        ("аузыма", "ауыз", Dative, P1Sg),
        ("орнында", "орын", Locative, P3Sg),
        ("әрпін", "әріп", Accusative, P3Sg),
        ("қаупін", "қауіп", Accusative, P3Sg),
        ("моделін", "модель", Accusative, P3Sg),
        ("медалін", "медаль", Accusative, P3Sg),
        ("күйеуін", "күйеу", Accusative, P3Sg),
        ("тарихында", "тарих", Locative, P3Sg),
        ("резиденциясында", "резиденция", Locative, P3Sg),
        ("принципін", "принцип", Accusative, P3Sg),
        ("микроскопын", "микроскоп", Accusative, P3Sg),
    ] {
        assert!(
            has_reading(&a, word, lemma, case, poss, None),
            "{word}: {:?}",
            a.analyze(word)
        );
    }
    // A plural boundary keeps the stop: кітап-тар-ы-н.
    assert!(!has_reading(
        &a,
        "кітабтарын",
        "кітап",
        Accusative,
        P3Sg,
        Some(Number::Plural)
    ));
    for (word, lemma) in [
        ("кітапын", "кітап"),
        ("жүрекін", "жүрек"),
        ("принцибін", "принцип"),
        ("күйеуын", "күйеу"),
        ("модельін", "модель"),
    ] {
        assert!(
            !has_reading(&a, word, lemma, Accusative, P3Sg, None),
            "{word}"
        );
    }

    let empty = Analyzer::with_lexicon(Lexicon::new());
    assert!(empty.analyze("халқын").is_empty());
    assert!(empty.analyze("моделін").is_empty());
    assert!(!has_reading(
        &a,
        "жұмысшыларұмызға",
        "жұмысшы",
        Dative,
        Possession::P1Pl,
        Some(Number::Plural)
    ));
    assert!(!has_reading(
        &a,
        "үйдерінде",
        "үй",
        Locative,
        P3Sg,
        Some(Number::Plural)
    ));
}

#[test]
fn ordinary_noun_cases_work_with_the_small_and_custom_lexicons() {
    let small = Analyzer::small();
    for (word, lemma, case, person) in [
        ("әкеме", "әке", Case::Dative, Possession::P1Sg),
        ("кітабын", "кітап", Case::Accusative, Possession::P3Sg),
        ("қаласында", "қала", Case::Locative, Possession::P3Sg),
    ] {
        let readings = small.analyze(word);
        assert_eq!(
            (readings[0].lemma.as_str(), readings[0].pos),
            (lemma, Pos::Noun)
        );
        assert_eq!(
            (readings[0].features.case, readings[0].features.possession),
            (Some(case), Some(person))
        );
    }
    let custom = Analyzer::with_lexicon(Lexicon::from_tsv("арт\tNoun"));
    assert!(has_reading(
        &custom,
        "артында",
        "арт",
        Case::Locative,
        Possession::P3Sg,
        None
    ));
}

#[test]
fn loanword_linking_vowel_is_distinct_from_possession() {
    let a = Analyzer::with_lexicon(Lexicon::from_tsv("объект\tNoun"));
    let plain = a.analyze("объектіні");
    assert!(plain.iter().any(|r| r.lemma == "объект"
        && r.pos == Pos::Noun
        && r.features.case == Some(Case::Accusative)
        && r.features.possession.is_none()));
    assert!(!has_reading(
        &a,
        "объектіні",
        "объект",
        Case::Accusative,
        Possession::P3Sg,
        None
    ));
    assert!(has_reading(
        &a,
        "объектісін",
        "объект",
        Case::Accusative,
        Possession::P3Sg,
        None
    ));
}
