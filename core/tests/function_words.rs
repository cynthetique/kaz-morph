use kaz_morph::{lexicon::Lexicon, Analyzer, Pos};

#[test]
fn packaged_function_words_keep_homonyms() {
    for analyzer in [Analyzer::small(), Analyzer::full()] {
        assert_eq!(analyzer.analyze("және")[0].pos, Pos::Conjunction);
        assert_eq!(analyzer.analyze("үшін")[0].pos, Pos::Postposition);
        let men = analyzer.analyze("мен");
        assert_eq!(men[0].pos, Pos::Pronoun);
        assert!(men.iter().any(|r| r.pos == Pos::Conjunction));
        assert!(men.iter().any(|r| r.pos == Pos::Postposition));
        let after = analyzer.analyze("соң");
        assert_eq!(after[0].pos, Pos::Noun);
        assert!(after.iter().any(|r| r.pos == Pos::Postposition));
    }
    let because = Analyzer::full().analyze("себебі");
    assert_eq!(because[0].lemma, "себеп");
    assert!(because.iter().any(|r| r.pos == Pos::Conjunction));
}

#[test]
fn custom_lexicon_controls_its_own_direct_readings() {
    let analyzer = Analyzer::with_lexicon(Lexicon::from_tsv("мен\tConjunction\nмен\tPronoun"));
    let readings = analyzer.analyze("мен");
    assert_eq!(readings[0].pos, Pos::Conjunction);
    assert_eq!(readings[0].score.to_bits(), readings[1].score.to_bits());
    assert!(analyzer.analyze("және").is_empty());
}
