use kaz_morph::{lexicon::Lexicon, Analyzer, MorphAnalysis, Pos, Tense, VerbForm};

fn assert_promoted(
    analyzer: &Analyzer,
    tokens: &[&str],
    position: usize,
    matches: impl Fn(&MorphAnalysis) -> bool,
) {
    let mut expected = analyzer.analyze(tokens[position]);
    let index = expected.iter().position(matches).unwrap();
    assert!(index > 0, "{tokens:?}");
    let promoted = expected.remove(index);
    expected.insert(0, promoted);
    assert_eq!(
        analyzer.analyze_tokens(tokens)[position],
        expected,
        "{tokens:?}"
    );
}

#[test]
fn a_matching_case_selects_the_postposition() {
    let a = Analyzer::full();
    for pair in [
        ["түстен", "кейін"],
        ["Содан", "кейін"],
        ["съезінен", "кейін"],
        ["келуден", "кейін"],
        ["сөйлегеннен", "КЕЙІН"],
        ["жұмыстан", "соң"],
        ["келген", "соң"],
        ["кешке", "дейін"],
        ["бүгінге", "дейін"],
        ["мектепке", "Дейін"],
    ] {
        assert_promoted(&a, &pair, 1, |r| r.pos == Pos::Postposition);
    }
}

#[test]
fn a_temporal_clause_can_be_followed_by_a_personal_pronoun() {
    let a = Analyzer::full();
    let readings = a.analyze_tokens(&["қалған", "соң", "мен", "алдыңызды"]);
    assert_eq!(readings[1][0].pos, Pos::Postposition);
    assert_eq!(readings[2], a.analyze("мен"));
}

#[test]
fn case_government_is_local_and_directional() {
    let a = Analyzer::full();
    for pair in [
        ["мектептен", "дейін"],
        ["үйге", "кейін"],
        ["үй", "кейін"],
        ["үйге", "соң"],
        ["келгенді", "соң"],
        ["мектептен", "кейіннен"],
        ["сабақтан", "үшін"],
    ] {
        assert_eq!(
            a.analyze_tokens(&pair),
            pair.map(|w| a.analyze(w)),
            "{pair:?}"
        );
    }
    for between in [".", ",", "", "xyz"] {
        let tokens = ["сабақтан", between, "кейін"];
        assert_eq!(a.analyze_tokens(&tokens), tokens.map(|w| a.analyze(w)));
    }
    let lexicon = Lexicon::from_tsv("үй\tNoun\nкейін\tAdverb\nкейін\tNoun");
    let a = Analyzer::with_lexicon(lexicon);
    assert_eq!(a.analyze_tokens(&["үйден", "кейін"])[1], a.analyze("кейін"));
}

#[test]
fn promotes_the_auxiliary_after_an_ambiguous_converb() {
    let analyzer = Analyzer::full();
    let left = analyzer.analyze("Алып");
    assert_ne!(left[0].features.verb_form, Some(VerbForm::Converb));
    assert!(left
        .iter()
        .any(|r| r.features.verb_form == Some(VerbForm::Converb)));

    let mut expected = analyzer.analyze("қалдық");
    let index = expected
        .iter()
        .position(|r| r.lemma == "қал" && r.features.tense == Some(Tense::PastDefinite))
        .unwrap();
    assert!(index >= 2);
    let auxiliary = expected.remove(index);
    expected.insert(0, auxiliary);

    assert_eq!(
        analyzer.analyze_tokens(&["Алып", "қалдық"]),
        [left, expected]
    );
}

#[test]
fn context_stops_at_the_next_token_or_sentence_boundary() {
    let analyzer = Analyzer::full();
    let ordinary = analyzer.analyze("алды");
    assert_eq!(ordinary[0].pos, Pos::Noun);
    let phrase = analyzer.analyze_tokens(&["жазып", "алды"]);
    assert_eq!(phrase[1][0].lemma, "ал");
    assert_eq!(phrase[1][0].features.tense, Some(Tense::PastDefinite));

    for between in [",", "xyz", "негізін"] {
        let tokens = ["жазып", between, "алды"];
        assert_eq!(
            analyzer.analyze_tokens(&tokens),
            tokens.map(|t| analyzer.analyze(t))
        );
    }
    assert_eq!(
        analyzer.analyze_tokens(&["жазып"]),
        [analyzer.analyze("жазып")]
    );
    assert_eq!(analyzer.analyze_tokens(&["алды"]), [ordinary]);
    assert!(analyzer.analyze_tokens(&[]).is_empty());
}

#[test]
fn preserves_competing_participles_and_verbs_outside_the_auxiliary_list() {
    let analyzer = Analyzer::full();
    for tokens in [
        ["сақталып", "қалған"],
        ["айдалып", "келген"],
        ["аңдап", "басты"],
    ] {
        assert_eq!(
            analyzer.analyze_tokens(&tokens),
            tokens.map(|t| analyzer.analyze(t))
        );
    }
}

#[test]
fn context_uses_the_supplied_lexicon() {
    let analyzer = Analyzer::with_lexicon(Lexicon::from_tsv("жаз\tVerb\nалды\tNoun"));
    let tokens = ["жазып", "алды"];
    assert_eq!(
        analyzer.analyze_tokens(&tokens),
        tokens.map(|t| analyzer.analyze(t))
    );
}
