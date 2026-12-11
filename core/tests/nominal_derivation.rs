use kaz_morph::lexicon::Lexicon;
use kaz_morph::{Analyzer, Case, Features, Number, Pos};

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
