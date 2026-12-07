use kaz_morph::{
    lexicon::Lexicon, Analyzer, Case, Features, Number, Pos, Possession, VerbForm, Voice,
};

fn verbal_noun(case: Option<Case>) -> Features {
    Features {
        case,
        verb_form: Some(VerbForm::VerbalNoun),
        ..Features::default()
    }
}

fn has_reading(a: &Analyzer, word: &str, lemma: &str, pos: Pos, features: &Features) -> bool {
    a.analyze(word)
        .iter()
        .any(|r| r.lemma == lemma && r.pos == pos && &r.features == features)
}

#[test]
fn suffix_and_dative_follow_the_verb_stem() {
    let cases = [
        ("бар", "бару", "баруға"),
        ("кел", "келу", "келуге"),
        ("де", "деу", "деуге"),
        ("оқы", "оқу", "оқуға"),
        ("бекі", "беку", "бекуге"),
        ("байы", "баю", "баюға"),
        ("қой", "қою", "қоюға"),
        ("сый", "сыю", "сыюға"),
        ("сүй", "сүю", "сүюге"),
        ("ки", "кию", "киюге"),
        ("қи", "қию", "қиюға"),
        ("жап", "жабу", "жабуға"),
        ("жау", "жауу", "жаууға"),
        ("қырқ", "қырқу", "қырқуға"),
        ("қорық", "қорқу", "қорқуға"),
        ("үрік", "үрку", "үркуге"),
        ("тауыс", "таусу", "таусуға"),
    ];
    let mut lexicon = Lexicon::new();
    for (lemma, _, _) in cases {
        lexicon.insert(lemma, Pos::Verb);
    }
    for analyzer in [Analyzer::with_lexicon(lexicon), Analyzer::full()] {
        for (lemma, bare, dative) in cases {
            for (word, case) in [(bare, None), (dative, Some(Case::Dative))] {
                assert!(
                    has_reading(&analyzer, word, lemma, Pos::Verb, &verbal_noun(case)),
                    "missing verbal noun of {lemma} for {word}"
                );
            }
        }
    }
}

#[test]
fn homographs_keep_their_lexemes() {
    let full = Analyzer::full();
    for (word, case) in [("бару", None), ("баруға", Some(Case::Dative))] {
        let noun = Features {
            case,
            ..Features::default()
        };
        assert!(has_reading(&full, word, "бару", Pos::Noun, &noun), "{word}");
        assert!(
            has_reading(&full, word, "бар", Pos::Verb, &verbal_noun(case)),
            "{word}"
        );
    }
    let only_tan = Analyzer::with_lexicon(Lexicon::from_tsv("тан\tVerb"));
    for (word, case) in [("тану", None), ("тануға", Some(Case::Dative))] {
        let features = verbal_noun(case);
        for lemma in ["тан", "таны"] {
            assert!(
                has_reading(&full, word, lemma, Pos::Verb, &features),
                "{word} from {lemma}"
            );
        }
        assert!(
            has_reading(&only_tan, word, "тан", Pos::Verb, &features),
            "{word}"
        );
        assert!(
            !has_reading(&only_tan, word, "таны", Pos::Verb, &features),
            "{word}"
        );
    }
    for lemma in ["жу", "жуы"] {
        assert!(
            has_reading(&full, "жуу", lemma, Pos::Verb, &verbal_noun(None)),
            "{lemma}"
        );
    }
}

#[test]
fn vowel_drop_requires_the_restored_lexeme() {
    let a = Analyzer::with_lexicon(Lexicon::from_tsv("тау\tVerb"));
    for (word, case) in [("таусу", None), ("таусуға", Some(Case::Dative))] {
        let plain = verbal_noun(case);
        let collective = Features {
            voice: Some(Voice::Collective),
            ..verbal_noun(case)
        };
        assert!(!has_reading(&a, word, "тауыс", Pos::Verb, &plain), "{word}");
        assert!(
            !has_reading(&a, word, "тау", Pos::Verb, &collective),
            "{word}"
        );
    }
}

#[test]
fn all_cases_follow_the_harmony_of_the_recovered_verb() {
    use Case::{Ablative, Accusative, Dative, Genitive, Instrumental, Locative};
    let lex = Lexicon::from_tsv("кел\tVerb\nбар\tVerb\nсүй\tVerb\nқой\tVerb");
    for a in [Analyzer::with_lexicon(lex), Analyzer::full()] {
        for (lemma, forms) in [
            (
                "кел",
                [
                    "келудің",
                    "келуге",
                    "келуді",
                    "келуде",
                    "келуден",
                    "келумен",
                ],
            ),
            (
                "бар",
                [
                    "барудың",
                    "баруға",
                    "баруды",
                    "баруда",
                    "барудан",
                    "барумен",
                ],
            ),
            (
                "сүй",
                ["сүюдің", "сүюге", "сүюді", "сүюде", "сүюден", "сүюмен"],
            ),
            (
                "қой",
                ["қоюдың", "қоюға", "қоюды", "қоюда", "қоюдан", "қоюмен"],
            ),
        ] {
            for (case, word) in [
                Genitive,
                Dative,
                Accusative,
                Locative,
                Ablative,
                Instrumental,
            ]
            .into_iter()
            .zip(forms)
            {
                assert!(
                    has_reading(&a, word, lemma, Pos::Verb, &verbal_noun(Some(case))),
                    "{word}"
                );
            }
        }
    }
}

#[test]
fn a_possessed_verbal_noun_keeps_its_case_and_verb_features() {
    use Case::{Ablative, Accusative, Dative, Genitive, Instrumental, Locative};
    use Possession::{P1Pl, P1Sg, P2Sg, P2SgFormal, P3Sg};
    let a = Analyzer::full();
    for (word, lemma, number, poss, case) in [
        ("келуім", "кел", None, Some(P1Sg), None),
        ("келуіме", "кел", None, Some(P1Sg), Some(Dative)),
        ("оқуыңды", "оқы", None, Some(P2Sg), Some(Accusative)),
        ("жоюына", "жой", None, Some(P3Sg), Some(Dative)),
        ("қиюында", "қи", None, Some(P3Sg), Some(Locative)),
        ("киюінің", "ки", None, Some(P3Sg), Some(Genitive)),
        (
            "сүюіңізбен",
            "сүй",
            None,
            Some(P2SgFormal),
            Some(Instrumental),
        ),
        ("жабуын", "жап", None, Some(P3Sg), Some(Accusative)),
        ("жаууын", "жау", None, Some(P3Sg), Some(Accusative)),
        (
            "келулерімізден",
            "кел",
            Some(Number::Plural),
            Some(P1Pl),
            Some(Ablative),
        ),
        (
            "сүюлерін",
            "сүй",
            Some(Number::Plural),
            Some(P3Sg),
            Some(Accusative),
        ),
        (
            "барулардың",
            "бар",
            Some(Number::Plural),
            None,
            Some(Genitive),
        ),
    ] {
        let expected = Features {
            number,
            possession: poss,
            ..verbal_noun(case)
        };
        assert!(
            has_reading(&a, word, lemma, Pos::Verb, &expected),
            "{word} {:?}",
            a.analyze(word)
        );
    }
    let passive_negative = Features {
        voice: Some(Voice::Passive),
        negation: true,
        possession: Some(P3Sg),
        ..verbal_noun(Some(Ablative))
    };
    assert!(has_reading(
        &a,
        "жазылмауынан",
        "жаз",
        Pos::Verb,
        &passive_negative
    ));
    let lexical = a.analyze("барудың");
    assert!(lexical
        .iter()
        .any(|r| r.lemma == "бару" && r.pos == Pos::Noun));
    assert!(lexical
        .iter()
        .any(|r| r.lemma == "бар" && r.features.verb_form == Some(VerbForm::VerbalNoun)));
}

#[test]
fn declined_forms_reject_wrong_glide_endings_and_crossed_lemmas() {
    let a = Analyzer::full();
    for (word, lemma) in [
        ("келуның", "кел"),
        ("келунен", "кел"),
        ("келуні", "кел"),
        ("келупен", "кел"),
        ("баруден", "бар"),
        ("қиюдің", "қи"),
        ("киюдың", "ки"),
        ("сүюым", "сүй"),
        ("келусі", "кел"),
        ("келуімне", "кел"),
        ("келуімізпен", "кел"),
        ("келудар", "кел"),
        ("келулерымызға", "кел"),
        ("келуімніңде", "кел"),
        ("жапудың", "жап"),
        ("жаууын", "жап"),
        ("жабуын", "жау"),
        ("оқыудың", "оқы"),
        ("сүйудің", "сүй"),
    ] {
        assert!(
            !a.analyze(word).iter().any(|r| r.pos == Pos::Verb
                && r.lemma == lemma
                && r.features.verb_form == Some(VerbForm::VerbalNoun)),
            "{word} / {lemma}"
        );
    }
    let nouns_only = Analyzer::with_lexicon(Lexicon::from_tsv("келу\tNoun"));
    assert!(nouns_only
        .analyze("келудің")
        .iter()
        .all(|r| r.pos != Pos::Verb));
}

#[test]
fn nominal_and_progressive_homographs_keep_their_readings() {
    let a = Analyzer::full();
    let readings = a.analyze("оқуын");
    assert_eq!(
        (readings[0].lemma.as_str(), readings[0].pos),
        ("оқу", Pos::Noun)
    );
    assert!(readings.iter().any(|r| r.lemma == "оқы"
        && r.features.verb_form == Some(VerbForm::VerbalNoun)
        && r.features.case == Some(Case::Accusative)
        && r.features.possession == Some(Possession::P3Sg)));
    let readings = a.analyze("келуде");
    assert!(readings.iter().any(
        |r| r.lemma == "кел" && r.features.tense == Some(kaz_morph::Tense::PresentProgressive)
    ));
    assert!(readings.iter().any(|r| r.lemma == "кел"
        && r.features.verb_form == Some(VerbForm::VerbalNoun)
        && r.features.case == Some(Case::Locative)
        && r.features.tense.is_none()));
}

#[test]
fn negation_and_voice_precede_nominal_inflection() {
    let a = Analyzer::new();
    for (lemma, bare, dative, voice, negation) in [
        ("бар", "бармау", "бармауға", None, true),
        ("тан", "танбау", "танбауға", None, true),
        ("таны", "танымау", "танымауға", None, true),
        ("жаз", "жазылу", "жазылуға", Some(Voice::Passive), false),
        ("жаз", "жазылмау", "жазылмауға", Some(Voice::Passive), true),
        ("кел", "келісу", "келісуге", Some(Voice::Collective), false),
        ("жап", "жабылу", "жабылуға", Some(Voice::Passive), false),
    ] {
        for (word, case) in [(bare, None), (dative, Some(Case::Dative))] {
            let expected = Features {
                voice,
                negation,
                ..verbal_noun(case)
            };
            assert!(has_reading(&a, word, lemma, Pos::Verb, &expected), "{word}");
        }
    }
}

#[test]
fn excludes_crossed_stems_and_wrong_allomorphs() {
    let a = Analyzer::full();
    for (lemma, word) in [
        ("жап", "жауу"),
        ("жап", "жаууға"),
        ("жау", "жабу"),
        ("жау", "жабуға"),
        ("тан", "танымау"),
        ("таны", "танбау"),
        ("жап", "жапу"),
        ("жап", "жапылу"),
        ("кел", "келсу"),
        ("оқы", "оқыу"),
        ("сүй", "сүйу"),
        ("ки", "киу"),
        ("бар", "баруге"),
        ("кел", "келуға"),
        ("кел", "келуке"),
        ("сүй", "сүюға"),
        ("сый", "сыюге"),
    ] {
        let results = a.analyze(word);
        assert!(
            !results.iter().any(|r| r.lemma == lemma
                && r.pos == Pos::Verb
                && r.features.verb_form == Some(VerbForm::VerbalNoun)),
            "unexpected verbal noun of {lemma} for {word}: {results:?}"
        );
    }
}
