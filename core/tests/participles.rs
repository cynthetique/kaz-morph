use kaz_morph::lexicon::Lexicon;
use kaz_morph::{Analyzer, Case, Features, Number, Pos, Possession, Tense, VerbForm, Voice};

fn check(a: &Analyzer, word: &str, lemma: &str, kind: VerbForm, features: &Features) {
    let expected = Features {
        verb_form: Some(kind),
        ..features.clone()
    };
    let rs = a.analyze(word);
    assert!(
        rs.iter()
            .any(|r| r.lemma == lemma && r.pos == Pos::Verb && r.features == expected),
        "{word}: {rs:?}"
    );
}

#[test]
fn habitual_marker_follows_the_vowel_converb() {
    let verbs = Lexicon::from_tsv("бар\tVerb\nкел\tVerb\nсөйле\tVerb\nқара\tVerb\nоқы\tVerb\nбекі\tVerb\nқой\tVerb\nқи\tVerb\nже\tVerb\nжап\tVerb\nқорық\tVerb\nжаз\tVerb");
    for a in [Analyzer::with_lexicon(verbs), Analyzer::full()] {
        for (word, lemma) in [
            ("Келетін", "кел"),
            ("баратын", "бар"),
            ("сөйлейтін", "сөйле"),
            ("қарайтын", "қара"),
            ("оқитын", "оқы"),
            ("бекитін", "бекі"),
            ("қоятын", "қой"),
            ("қиятын", "қи"),
            ("жейтін", "же"),
            ("жабатын", "жап"),
            ("қорқатын", "қорық"),
        ] {
            check(
                &a,
                word,
                lemma,
                VerbForm::HabitualParticiple,
                &Features::default(),
            );
        }
        check(
            &a,
            "жазылмайтынын",
            "жаз",
            VerbForm::HabitualParticiple,
            &Features {
                voice: Some(Voice::Passive),
                negation: true,
                possession: Some(Possession::P3Sg),
                case: Some(Case::Accusative),
                ..Features::default()
            },
        );
    }
}

#[test]
fn substantivized_participles_take_the_nominal_endings_in_order() {
    use Case::{Ablative, Accusative, Dative, Genitive, Instrumental, Locative};
    for a in [Analyzer::small(), Analyzer::full()] {
        for (base, kind) in [
            ("келетін", VerbForm::HabitualParticiple),
            ("келген", VerbForm::PastParticiple),
        ] {
            for (tail, number, possessive, case) in [
                ("нің", None, None, Genitive),
                ("ге", None, None, Dative),
                ("ді", None, None, Accusative),
                ("де", None, None, Locative),
                ("нен", None, None, Ablative),
                ("мен", None, None, Instrumental),
                ("дерден", Some(Number::Plural), None, Ablative),
                ("іме", None, Some(Possession::P1Sg), Dative),
                ("ін", None, Some(Possession::P3Sg), Accusative),
                (
                    "деріңізге",
                    Some(Number::Plural),
                    Some(Possession::P2SgFormal),
                    Dative,
                ),
            ] {
                check(
                    &a,
                    &format!("{base}{tail}"),
                    "кел",
                    kind,
                    &Features {
                        number,
                        possession: possessive,
                        case: Some(case),
                        ..Features::default()
                    },
                );
            }
        }
        check(
            &a,
            "бармағандарынан",
            "бар",
            VerbForm::PastParticiple,
            &Features {
                number: Some(Number::Plural),
                possession: Some(Possession::P3Sg),
                case: Some(Ablative),
                negation: true,
                ..Features::default()
            },
        );
    }
}

#[test]
fn faulty_markers_and_declensions_do_not_give_a_participle() {
    let a = Analyzer::with_lexicon(Lexicon::from_tsv(
        "кел\tVerb\nбар\tVerb\nоқы\tVerb\nжап\tVerb\nсөйле\tVerb\nжаз\tNoun",
    ));
    for word in [
        "баратін",
        "келетын",
        "келатын",
        "келйтін",
        "сөйлеетін",
        "оқыйтын",
        "жапатын",
        "келетінлер",
        "келетіннендер",
        "келетінімге",
        "келетініді",
        "келетіндар",
        "келетінбен",
        "келетініңда",
        "келгенніңнің",
        "жазатын",
        "келетінмін",
    ] {
        assert!(
            a.analyze(word).iter().all(|r| !matches!(
                r.features.verb_form,
                Some(VerbForm::HabitualParticiple | VerbForm::PastParticiple)
            )),
            "{word}"
        );
    }
    assert_eq!(
        a.analyze("барған")[0].features.tense,
        Some(Tense::PastNarrative)
    );
    let a = Analyzer::full();
    assert!(a
        .analyze("келгендерден")
        .iter()
        .any(|r| r.lemma == "келген" && r.pos == Pos::Noun));
}

#[test]
fn ambiguous_participles_retain_the_noun_or_conjunction() {
    let a = Analyzer::full();
    for (word, first_lemma, pos, verb_lemma, form) in [
        (
            "қанатын",
            "қанат",
            Pos::Noun,
            "қан",
            VerbForm::HabitualParticiple,
        ),
        (
            "өйткені",
            "өйткені",
            Pos::Conjunction,
            "өйт",
            VerbForm::PastParticiple,
        ),
    ] {
        let rs = a.analyze(word);
        assert_eq!((rs[0].lemma.as_str(), rs[0].pos), (first_lemma, pos));
        assert!(rs
            .iter()
            .any(|r| r.lemma == verb_lemma && r.features.verb_form == Some(form)));
    }
}
