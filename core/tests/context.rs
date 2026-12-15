use kaz_morph::{lexicon::Lexicon, Analyzer, MorphAnalysis, Pos, Possession, Tense, VerbForm};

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
fn yesterday_and_the_request_to_forgive_have_different_readings() {
    let a = Analyzer::new();
    assert_eq!(a.analyze("кеше")[0].pos, Pos::Adverb);
    for pair in [["Кеше", "гөр"], ["кеше", "ГӨР"]] {
        assert_promoted(&a, &pair, 0, |r| {
            r.lemma == "кеш" && r.features.verb_form == Some(VerbForm::Converb)
        });
    }
    let words = ["өзің", "кеше", "гөр"];
    assert_promoted(&a, &words, 1, |r| {
        r.features.verb_form == Some(VerbForm::Converb)
    });
    for right in ["көрдім", "көр", ".", "xyz"] {
        assert_eq!(a.analyze_tokens(&["кеше", right])[0], a.analyze("кеше"));
    }
    let separated = a.analyze_tokens(&["кеше", ",", "гөр"]);
    assert_eq!(separated[0], a.analyze("кеше"));
    let small = Analyzer::small();
    assert_eq!(
        small.analyze_tokens(&["кеше", "гөр"])[0],
        small.analyze("кеше")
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
fn men_joins_nominals_including_a_verbal_noun() {
    assert_promoted(
        &Analyzer::new(),
        &["бала", "мен", "әке"],
        1,
        |r| r.pos == Pos::Conjunction,
    );
    let a = Analyzer::full();
    for words in [
        ["күн", "мен", "түн"],
        ["күн", "мен", "түннің"],
        ["анам", "мен", "әкем"],
        ["абдырау", "мен", "абыржу"],
        ["абыржу", "МЕН", "абдырау"],
    ] {
        assert_promoted(&a, &words, 1, |r| r.pos == Pos::Conjunction);
    }

    let tokens = [
        "Парламентте",
        "мен",
        "сөз",
        "сөйлегеннен",
        "кейін",
        "абдырау",
        "мен",
        "абыржу",
        "болды",
        ".",
    ];
    let sentence = a.analyze_tokens(&tokens);
    assert_eq!(sentence[1], a.analyze("мен"));
    assert_eq!(sentence[1][0].pos, Pos::Pronoun);
    assert_eq!(sentence[4][0].pos, Pos::Postposition);
    assert_eq!(sentence[6][0].pos, Pos::Conjunction);
}

#[test]
fn men_needs_two_neighbors_and_an_unmarked_left_nominal() {
    let a = Analyzer::full();
    for tokens in [
        &["Мен", "оқушы"][..],
        &["күн", "мен"],
        &["күнді", "мен", "түн"],
        &["үйде", "мен", "кітап"],
        &["күн", "мен", "келдім"],
        &["күн", ",", "мен", "түн"],
        &["күн", "мен", ".", "түн"],
        &["күн", "мен", "xyz"],
        &["xyz", "мен", "түн"],
    ] {
        let index = tokens
            .iter()
            .position(|w| matches!(*w, "мен" | "Мен"))
            .unwrap();
        assert_eq!(
            a.analyze_tokens(tokens)[index],
            a.analyze("мен"),
            "{tokens:?}"
        );
    }
    let lexicon = Lexicon::from_tsv("күн\tNoun\nмен\tPronoun\nмен\tPostposition\nтүн\tNoun");
    let a = Analyzer::with_lexicon(lexicon);
    assert_eq!(
        a.analyze_tokens(&["күн", "мен", "түн"])[1],
        a.analyze("мен")
    );
}

#[test]
fn dates_select_the_possessed_form_of_year() {
    let a = Analyzer::full();
    assert_eq!(a.analyze("жылы")[0].pos, Pos::Adjective);
    for pair in [["1899", "жылы"], ["2007", "ЖЫЛЫ"], ["2026", "жылы"]] {
        assert_promoted(&a, &pair, 1, |r| {
            r.lemma == "жыл"
                && r.pos == Pos::Noun
                && r.features.possession == Some(Possession::P3Sg)
                && r.features.case.is_none()
        });
    }
}

#[test]
fn a_date_before_men_does_not_turn_the_subject_into_a_conjunction() {
    let tokens = ["2007", "жылы", "мен", "мектепке", "бардым"];
    for analyzer in [
        Analyzer::full(),
        Analyzer::with_lexicon(Lexicon::from_tsv(
            "жыл\tNoun\nмен\tPronoun\nмен\tConjunction\nмектеп\tNoun",
        )),
    ] {
        let readings = analyzer.analyze_tokens(&tokens);
        assert_eq!(readings[1][0].lemma, "жыл");
        assert_eq!(readings[2][0].pos, Pos::Pronoun);
    }
}

#[test]
fn year_context_requires_an_adjacent_year_and_the_exact_form() {
    let a = Analyzer::full();
    for pair in [
        ["жылы", "су"],
        ["өте", "жылы"],
        ["00", "жылы"],
        ["0000", "жылы"],
        ["999", "жылы"],
        ["12000", "жылы"],
        ["+123", "жылы"],
        ["2О24", "жылы"],
        ["1997-", "жылы"],
        ["2007", "жылын"],
        ["2007", "жылдары"],
    ] {
        assert_eq!(
            a.analyze_tokens(&pair),
            pair.map(|w| a.analyze(w)),
            "{pair:?}"
        );
    }
    let text = ["2007", ",", "жылы"];
    assert_eq!(a.analyze_tokens(&text), text.map(|w| a.analyze(w)));
    let a = Analyzer::with_lexicon(Lexicon::from_tsv("жылы\tAdjective\nжылы\tAdverb"));
    assert_eq!(a.analyze_tokens(&["2007", "жылы"])[1], a.analyze("жылы"));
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
