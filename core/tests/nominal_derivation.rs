use kaz_morph::lexicon::Lexicon;
use kaz_morph::{Analyzer, Case, Features, Number, Pos, Possession};

fn check(
    a: &Analyzer,
    word: &str,
    lemma: &str,
    pos: Pos,
    features: &Features,
    base: &str,
    suffix: &str,
) {
    let readings = a.analyze(word);
    let matches: Vec<_> = readings
        .iter()
        .filter(|r| r.lemma == lemma && r.pos == pos && r.features == *features)
        .collect();
    assert_eq!(matches.len(), 1, "{word}: {readings:?}");
    let step = matches[0].derivation.as_ref().unwrap();
    assert_eq!((step.base.as_str(), step.suffix), (base, suffix), "{word}");
}

#[test]
fn attributive_adjectives_select_the_suffix_from_the_noun() {
    let lex =
        Lexicon::from_tsv("тау\tNoun\nөнер\tNoun\nбілім\tNoun\nтұз\tNoun\nқанат\tNoun\nсүт\tNoun");
    for a in [Analyzer::with_lexicon(lex), Analyzer::full()] {
        for (word, base, suffix) in [
            ("таулы", "тау", "лы"),
            ("өнерлі", "өнер", "лі"),
            ("білімді", "білім", "ді"),
            ("тұзды", "тұз", "ды"),
            ("қанатты", "қанат", "ты"),
            ("сүтті", "сүт", "ті"),
        ] {
            check(
                &a,
                word,
                word,
                Pos::Adjective,
                &Features::default(),
                base,
                suffix,
            );
        }
        check(
            &a,
            "Таулылардың",
            "таулы",
            Pos::Adjective,
            &Features {
                number: Some(Number::Plural),
                case: Some(Case::Genitive),
                ..Features::default()
            },
            "тау",
            "лы",
        );
    }
}

#[test]
fn derivation_preserves_accusatives_and_existing_lexical_adjectives() {
    let a = Analyzer::full();
    let rs = a.analyze("сүтті");
    assert_eq!((rs[0].lemma.as_str(), rs[0].pos), ("сүтті", Pos::Adjective));
    assert!(rs.iter().any(|r| r.lemma == "сүт"
        && r.pos == Pos::Noun
        && r.features.case == Some(Case::Accusative)
        && r.derivation.is_none()));
    let lexical = Analyzer::with_lexicon(Lexicon::from_tsv("таулы\tAdjective"));
    assert!(lexical.analyze("таулы")[0].derivation.is_none());
}

#[test]
fn bare_accusatives_keep_the_vowel_after_n() {
    let a = Analyzer::full();
    for (lemma, bare, possessed) in [
        ("білімді", "білімдіні", "білімдісін"),
        ("қанатты", "қанаттыны", "қанаттысын"),
        ("күшті", "күштіні", "күштісін"),
        ("өнерлі", "өнерліні", "өнерлісін"),
        ("пайдалы", "пайдалыны", "пайдалысын"),
        ("қуатты", "қуаттыны", "қуаттысын"),
        ("сүтті", "сүттіні", "сүттісін"),
        ("таулы", "таулыны", "таулысын"),
    ] {
        let accusative = |word: &str, poss| {
            a.analyze(word).iter().any(|r| {
                r.lemma == lemma
                    && r.pos == Pos::Adjective
                    && r.features.case == Some(Case::Accusative)
                    && r.features.possession == poss
            })
        };
        assert!(!accusative(&format!("{lemma}н"), None), "{lemma}н");
        assert!(accusative(bare, None), "{bare}");
        assert!(accusative(possessed, Some(Possession::P3Sg)), "{possessed}");
    }
}

#[test]
fn a_genitive_does_not_invent_an_adjective_with_a_possessor() {
    let a = Analyzer::with_lexicon(Lexicon::from_tsv(
        "халық\tNoun\nсүт\tNoun\nсүтті\tAdjective",
    ));
    let genitive = a.analyze("халықтың");
    assert!(genitive
        .iter()
        .any(|r| r.lemma == "халық" && r.features.case == Some(Case::Genitive)));
    assert!(genitive.iter().all(|r| r.lemma != "халықты"));
    let homonym = a.analyze("сүттің");
    assert!(homonym
        .iter()
        .any(|r| r.lemma == "сүт" && r.features.case == Some(Case::Genitive)));
    assert!(homonym
        .iter()
        .any(|r| r.lemma == "сүтті" && r.features.possession == Some(kaz_morph::Possession::P2Sg)));
}

#[test]
fn attributive_endings_require_harmony_a_noun_base_and_valid_declension() {
    let a = Analyzer::with_lexicon(Lexicon::from_tsv(
        "тау\tNoun\nсүт\tNoun\nбілім\tNoun\nкел\tVerb\nқал\tNoun\nқал\tVerb",
    ));
    for word in [
        "тауды",
        "таути",
        "таулі",
        "сүтлы",
        "сүтты",
        "білімлі",
        "келді",
        "қалды",
        "таулыдар",
        "таулыды",
        "таулыныңға",
    ] {
        assert!(
            a.analyze(word).iter().all(|r| r.derivation.is_none()),
            "{word}"
        );
    }
    assert!(a
        .analyze("тауды")
        .iter()
        .any(|r| r.lemma == "тау" && r.features.case == Some(Case::Accusative)));
    assert!(a
        .analyze("қалды")
        .iter()
        .any(|r| r.lemma == "қал" && r.pos == Pos::Verb));
}

#[test]
fn privative_adjectives_take_nominal_endings_after_the_suffix() {
    let lex = Lexicon::from_tsv("жұмыс\tNoun\nсу\tNoun\nүй\tNoun\nкүш\tNoun\nзаң\tNoun");
    for a in [Analyzer::with_lexicon(lex), Analyzer::full()] {
        for (word, base, suffix) in [
            ("жұмыссыз", "жұмыс", "сыз"),
            ("сусыз", "су", "сыз"),
            ("заңсыз", "заң", "сыз"),
            ("үйсіз", "үй", "сіз"),
            ("күшсіз", "күш", "сіз"),
        ] {
            check(
                &a,
                word,
                word,
                Pos::Adjective,
                &Features::default(),
                base,
                suffix,
            );
        }
        check(
            &a,
            "Жұмыссыздардың",
            "жұмыссыз",
            Pos::Adjective,
            &Features {
                case: Some(Case::Genitive),
                number: Some(Number::Plural),
                ..Features::default()
            },
            "жұмыс",
            "сыз",
        );
        check(
            &a,
            "үйсіздерге",
            "үйсіз",
            Pos::Adjective,
            &Features {
                case: Some(Case::Dative),
                number: Some(Number::Plural),
                ..Features::default()
            },
            "үй",
            "сіз",
        );
    }
}

#[test]
fn privatives_do_not_replace_a_pronoun_or_personal_ending() {
    let a = Analyzer::full();
    assert_eq!(a.analyze("сіз")[0].pos, Pos::Pronoun);
    let rs = a.analyze("келесіз");
    assert!(rs
        .iter()
        .any(|r| r.lemma == "кел" && r.pos == Pos::Verb && r.derivation.is_none()));
    let lex = Lexicon::from_tsv("су\tNoun\nүй\tNoun\nкел\tVerb\nжұмыссыз\tAdjective");
    let a = Analyzer::with_lexicon(lex);
    for word in [
        "сыз",
        "сіз",
        "сусіз",
        "үйсыз",
        "келсіз",
        "бейтаныссыз",
        "жұмыссыз",
        "сусызлер",
        "үйсіздіңде",
    ] {
        assert!(
            a.analyze(word).iter().all(|r| r.derivation.is_none()),
            "{word}"
        );
    }
}

#[test]
fn nominal_suffixes_keep_the_derived_lemma_and_restore_final_stops() {
    let lex=Lexicon::from_tsv("қала\tNoun\nер\tNoun\nқоғам\tNoun\nбілім\tNoun\nдос\tNoun\nмемлекет\tNoun\nжақсы\tAdjective\nон\tNumeral");
    for a in [Analyzer::with_lexicon(lex), Analyzer::full()] {
        for (word, pos, base, suffix) in [
            ("қалалық", Pos::Adjective, "қала", "лық"),
            ("ерлік", Pos::Noun, "ер", "лік"),
            ("қоғамдық", Pos::Adjective, "қоғам", "дық"),
            ("білімдік", Pos::Adjective, "білім", "дік"),
            ("достық", Pos::Noun, "дос", "тық"),
            ("мемлекеттік", Pos::Adjective, "мемлекет", "тік"),
            ("жақсылық", Pos::Noun, "жақсы", "лық"),
            ("ондық", Pos::Noun, "он", "дық"),
        ] {
            check(&a, word, word, pos, &Features::default(), base, suffix);
        }
        check(
            &a,
            "достығымыз",
            "достық",
            Pos::Noun,
            &Features {
                possession: Some(Possession::P1Pl),
                ..Features::default()
            },
            "дос",
            "тық",
        );
        check(
            &a,
            "мемлекеттігіне",
            "мемлекеттік",
            Pos::Adjective,
            &Features {
                possession: Some(Possession::P3Sg),
                case: Some(Case::Dative),
                ..Features::default()
            },
            "мемлекет",
            "тік",
        );
        check(
            &a,
            "қалалықтардан",
            "қалалық",
            Pos::Noun,
            &Features {
                number: Some(Number::Plural),
                case: Some(Case::Ablative),
                ..Features::default()
            },
            "қала",
            "лық",
        );
    }
}

#[test]
fn compound_suffixes_do_not_introduce_an_agent() {
    let a = Analyzer::full();
    for (word, root, suffix, case, possession) in [
        ("адамшылыққа", "адам", "шылық", Some(Case::Dative), None),
        (
            "адамшылығын",
            "адам",
            "шылық",
            Some(Case::Accusative),
            Some(Possession::P3Sg),
        ),
        ("жұртшылық", "жұрт", "шылық", None, None),
        ("құлшылық", "құл", "шылық", None, None),
        (
            "шығармашылығы",
            "шығарма",
            "шылық",
            None,
            Some(Possession::P3Sg),
        ),
        ("айырмашылық", "айырма", "шылық", None, None),
        ("кемшілік", "кем", "шілік", None, None),
        (
            "бейбітшіліктің",
            "бейбіт",
            "шілік",
            Some(Case::Genitive),
            None,
        ),
    ] {
        let lemma = format!("{root}{suffix}");
        let rs = a.analyze(word);
        assert!(
            rs.iter().any(|r| r.lemma == lemma
                && r.pos == Pos::Noun
                && r.features.case == case
                && r.features.possession == possession),
            "{word}: {rs:?}"
        );
        for r in rs.iter().filter(|r| r.lemma == lemma) {
            assert!(
                r.derivation_steps()
                    .map(|d| (d.base.as_str(), d.suffix))
                    .eq([(root, suffix)]),
                "{word}: {r:?}"
            );
        }
    }
    let minimal =
        Analyzer::with_lexicon(Lexicon::from_tsv("адам\tNoun\nқұл\tNoun\nкем\tAdjective"));
    for word in ["адамшылық", "құлшылық", "кемшілік"] {
        let rs = minimal.analyze(word);
        assert_eq!(rs.len(), 1, "{word}: {rs:?}");
        assert_eq!(rs[0].pos, Pos::Noun);
        assert_eq!(rs[0].derivation_steps().count(), 1);
    }
    for word in [
        "адамшілік",
        "адамшылік",
        "құлшілігі",
        "кемшылық",
        "босшылық",
    ] {
        assert!(
            minimal.analyze(word).iter().all(|r| r.derivation.is_none()),
            "{word}"
        );
    }
}

#[test]
fn occupational_nouns_keep_the_agent_step() {
    let a = Analyzer::full();
    for (word, root, agent) in [
        ("әншілік", "ән", "әнші"),
        ("балықшылық", "балық", "балықшы"),
        ("егіншілік", "егін", "егінші"),
        ("басшылық", "бас", "басшы"),
    ] {
        let readings = a.analyze(word);
        let noun = readings
            .iter()
            .find(|r| r.pos == Pos::Noun && r.lemma == word)
            .unwrap();
        assert!(
            noun.derivation_steps()
                .map(|d| d.base.as_str())
                .eq([root, agent]),
            "{noun:?}"
        );
        assert!(
            readings.iter().all(|r| r
                .derivation
                .as_ref()
                .is_none_or(|d| !matches!(d.suffix, "шылық" | "шілік"))),
            "{word}"
        );
    }
}

#[test]
fn ordered_steps_work_with_only_the_root_in_the_dictionary() {
    let lex = Lexicon::from_tsv("жұмыс\tNoun\nбілім\tNoun\nән\tNoun");
    for a in [Analyzer::with_lexicon(lex), Analyzer::full()] {
        for (word, lemma, case, poss, expected) in [
            (
                "ЖҰМЫССЫЗДЫҚТЫҢ",
                "жұмыссыздық",
                Some(Case::Genitive),
                None,
                [("жұмыс", "сыз"), ("жұмыссыз", "дық")],
            ),
            (
                "жұмыссыздығы",
                "жұмыссыздық",
                None,
                Some(Possession::P3Sg),
                [("жұмыс", "сыз"), ("жұмыссыз", "дық")],
            ),
            (
                "білімділік",
                "білімділік",
                None,
                None,
                [("білім", "ді"), ("білімді", "лік")],
            ),
            (
                "әншілік",
                "әншілік",
                None,
                None,
                [("ән", "ші"), ("әнші", "лік")],
            ),
        ] {
            let rs = a.analyze(word);
            let found: Vec<_> = rs
                .iter()
                .filter(|r| {
                    r.pos == Pos::Noun
                        && r.lemma == lemma
                        && r.features.case == case
                        && r.features.possession == poss
                })
                .collect();
            assert_eq!(found.len(), 1, "{word}: {rs:?}");
            let r = found[0];
            assert!(
                r.derivation_steps()
                    .map(|d| (d.base.as_str(), d.suffix))
                    .eq(expected),
                "{word}: {r:?}"
            );
            let last = r.derivation.as_ref().unwrap();
            assert_eq!((last.base.as_str(), last.suffix), expected[1]);
        }
    }
    let a = Analyzer::with_lexicon(Lexicon::from_tsv("жұмыссыз\tAdjective"));
    let rs = a.analyze("жұмыссыздықтың");
    assert!(rs.iter().any(|r| r.lemma == "жұмыссыздық"
        && r.derivation_steps()
            .map(|d| d.base.as_str())
            .eq(["жұмыссыз"])));
}

#[test]
fn noun_harmony_applies_to_derived_words_and_their_inflections() {
    let lex = Lexicon::from_tsv(
        "зиян\tNoun\nқиял\tNoun\nпияз\tNoun\nбанк\tNoun\nцифр\tNoun\nмұхит\tNoun",
    );
    for a in [Analyzer::with_lexicon(lex), Analyzer::full()] {
        for (word, base, suffix) in [
            ("зиянды", "зиян", "ды"),
            ("зиянсыз", "зиян", "сыз"),
            ("қиялсыз", "қиял", "сыз"),
            ("пиязды", "пияз", "ды"),
            ("қиялдық", "қиял", "дық"),
            ("банктік", "банк", "тік"),
            ("цифрлық", "цифр", "лық"),
            ("мұхиттық", "мұхит", "тық"),
        ] {
            check(
                &a,
                word,
                word,
                Pos::Adjective,
                &Features::default(),
                base,
                suffix,
            );
        }
        for (word, base, case) in [
            ("зиянды", "зиян", Case::Accusative),
            ("зиянның", "зиян", Case::Genitive),
            ("банктің", "банк", Case::Genitive),
            ("цифрға", "цифр", Case::Dative),
        ] {
            assert!(
                a.analyze(word).iter().any(|r| r.lemma == base
                    && r.pos == Pos::Noun
                    && r.features.case == Some(case)
                    && r.derivation.is_none()),
                "{word}"
            );
        }
        let rs = a.analyze("зиянсыздығы");
        assert!(
            rs.iter().any(|r| r.lemma == "зиянсыздық"
                && r.features.possession == Some(Possession::P3Sg)
                && r.derivation_steps()
                    .map(|s| (s.base.as_str(), s.suffix))
                    .eq([("зиян", "сыз"), ("зиянсыз", "дық")])),
            "{rs:?}"
        );
    }
}

#[test]
fn final_ya_takes_vowel_stem_case_endings() {
    let a = Analyzer::full();
    for (word, case) in [
        ("компанияны", Case::Accusative),
        ("компанияның", Case::Genitive),
        ("компанияға", Case::Dative),
    ] {
        assert!(
            a.analyze(word).iter().any(|r| {
                r.lemma == "компания" && r.pos == Pos::Noun && r.features.case == Some(case)
            }),
            "{word}"
        );
    }
    for word in [
        "компанияды",
        "компаниядың",
        "компанияна",
        "компанияні",
        "компанияге",
    ] {
        assert!(
            a.analyze(word).iter().all(|r| r.lemma != "компания"),
            "{word}"
        );
    }
}

#[test]
fn harmony_keeps_existing_nouns_and_verbal_nouns_distinct() {
    let a = Analyzer::full();
    for word in ["әмиянымды", "әмиянімді"] {
        assert!(
            a.analyze(word).iter().any(|r| r.lemma == "әмиян"
                && r.features.case == Some(Case::Accusative)
                && r.features.possession == Some(Possession::P1Sg)),
            "{word}"
        );
    }
    assert!(a
        .analyze("көмірсулар")
        .iter()
        .any(|r| r.lemma == "көмірсу" && r.features.number == Some(Number::Plural)));
    for word in ["көруіміз", "келуі", "жөндеуден"] {
        assert_eq!(
            a.analyze(word)[0].features.verb_form,
            Some(kaz_morph::VerbForm::VerbalNoun),
            "{word}"
        );
    }
}

#[test]
fn crossed_harmony_cannot_license_an_outer_suffix() {
    let a = Analyzer::full();
    for word in [
        "зиянді",
        "зиянсіз",
        "зиянсіздік",
        "зиянсіздігі",
        "зиянділік",
        "қиялсіз",
        "қиялдік",
        "пиязді",
        "банктық",
        "банктыққа",
        "цифрлік",
        "цифрлі",
        "цифрліктен",
        "мұхиттік",
    ] {
        let rs = a.analyze(word);
        assert!(rs.iter().all(|r| r.derivation.is_none()), "{word}: {rs:?}");
    }
    for (word, root) in [
        ("зиянді", "зиян"),
        ("зияннің", "зиян"),
        ("банктың", "банк"),
        ("цифрге", "цифр"),
    ] {
        assert!(
            a.analyze(word)
                .iter()
                .all(|r| r.lemma != root || r.pos != Pos::Noun),
            "{word}"
        );
    }
}

#[test]
fn nominal_endings_disambiguate_past_tense_homonyms() {
    let lex = Lexicon::from_tsv("жаз\tVerb\nжаз\tNoun\nкел\tVerb");
    for a in [Analyzer::with_lexicon(lex), Analyzer::full()] {
        let past = a.analyze("жаздық");
        assert_eq!(past[0].lemma, "жаз");
        assert_eq!(past[0].features.tense, Some(kaz_morph::Tense::PastDefinite));
        assert!(past.iter().all(|r| r.derivation.is_none()));

        for (word, number, case, possession) in [
            ("жаздықтар", Some(Number::Plural), None, None),
            (
                "жаздықтарды",
                Some(Number::Plural),
                Some(Case::Accusative),
                None,
            ),
            ("жаздықтың", None, Some(Case::Genitive), None),
            ("жаздыққа", None, Some(Case::Dative), None),
            ("жаздығы", None, None, Some(Possession::P3Sg)),
        ] {
            check(
                &a,
                word,
                "жаздық",
                Pos::Adjective,
                &Features {
                    number,
                    case,
                    possession,
                    ..Features::default()
                },
                "жаз",
                "дық",
            );
        }
        for word in [
            "келдіктер",
            "жаздықлар",
            "жаздықға",
            "жаздықтыға",
            "жаздығтар",
        ] {
            let rs = a.analyze(word);
            assert!(rs.iter().all(|r| r.derivation.is_none()), "{word}: {rs:?}");
        }
    }
}

#[test]
fn past_homonyms_keep_attested_nominal_categories() {
    let a = Analyzer::full();
    for (word, lemma) in [
        ("бастығы", "бастық"),
        ("бастығына", "бастық"),
        ("ашықтығында", "ашықтық"),
    ] {
        let rs = a.analyze(word);
        assert!(
            rs.iter().any(|r| r.lemma == lemma && r.pos == Pos::Noun),
            "{word}"
        );
        assert!(
            rs.iter()
                .all(|r| r.lemma != lemma || r.pos != Pos::Adjective),
            "{word}"
        );
    }
}

#[test]
fn nominal_derivation_rejects_bad_boundaries_and_preserves_finite_verbs() {
    let a = Analyzer::with_lexicon(Lexicon::from_tsv(
        "кел\tVerb\nжаз\tVerb\nжаз\tNoun\nдос\tNoun\nжұмыс\tNoun\nмемлекет\tNoun\nқала\tNoun",
    ));
    for word in [
        "келдік",
        "жаздық",
        "досдық",
        "достік",
        "мемлекетлық",
        "қалатық",
        "жұмыссіздық",
        "жұмыссызлік",
        "жұмыссыздықнан",
        "достықымыз",
        "достығқа",
        "достығтар",
        "достықға",
        "достықлар",
        "лық",
    ] {
        assert!(
            a.analyze(word).iter().all(|r| r.derivation.is_none()),
            "{word}: {:?}",
            a.analyze(word)
        );
    }
    assert!(a
        .analyze("келдік")
        .iter()
        .any(|r| r.pos == Pos::Verb && r.lemma == "кел"));
    let lexical = Analyzer::with_lexicon(Lexicon::from_tsv("жұмыссыздық\tNoun"));
    assert!(lexical.analyze("жұмыссыздықтың")[0].derivation.is_none());
    assert_eq!(Analyzer::full().analyze("үшін")[0].pos, Pos::Postposition);
}
