use super::Analyzer;
use crate::types::{Case, MorphAnalysis, Pos, Possession, VerbForm};

impl Analyzer {
    /// Analyze one tokenized sentence, returning one list of readings per input token.
    /// Pass punctuation as separate tokens to preserve boundaries. The first reading
    /// is preferred in context. Each reading retains its original word-level score.
    ///
    /// ```
    /// use kaz_morph::Analyzer;
    ///
    /// let analyzer = Analyzer::full();
    /// let readings = analyzer.analyze_tokens(&["жазып", "алды", "."]);
    /// assert_eq!(readings[1][0].lemma, "ал");
    /// assert!(readings[2].is_empty());
    /// ```
    pub fn analyze_tokens(&self, tokens: &[&str]) -> Vec<Vec<MorphAnalysis>> {
        let mut sentence: Vec<_> = tokens.iter().map(|word| self.analyze(word)).collect();
        for i in 1..sentence.len() {
            prefer_request_converb(&mut sentence[i - 1], tokens[i]);
            let readings = &sentence[i];
            if readings.len() < 2 {
                continue;
            }
            let left = &sentence[i - 1];
            // In түстен кейін the ablative of түс follows a verb in the reading list.
            let has_case = |case| left.iter().any(|r| r.features.case == Some(case));
            let preferred = readings
                .iter()
                .position(|r| match (r.pos, r.lemma.as_str()) {
                    (Pos::Postposition, "соң") => {
                        has_case(Case::Ablative) || left.iter().any(is_bare_past_participle)
                    }
                    (Pos::Postposition, "кейін") => has_case(Case::Ablative),
                    (Pos::Postposition, "дейін") => has_case(Case::Dative),
                    (Pos::Noun, _) => year_in_date(r, &tokens[..i]),
                    (Pos::Conjunction, "мен") => {
                        let right = sentence.get(i + 1).and_then(|next| next.first());
                        // The right noun can carry the case of the whole group.
                        // A date on the left is a time adjunct in 2007 жылы мен ...
                        left.first().is_some_and(|prev| {
                            is_nominal(prev)
                                && prev.features.case.is_none()
                                && !year_in_date(prev, &tokens[..i - 1])
                        }) && right.is_some_and(is_nominal)
                    }
                    _ => false,
                });
            if let Some(index) = preferred {
                sentence[i][..=index].rotate_right(1);
            } else if left
                .iter()
                .any(|r| r.pos == Pos::Verb && r.features.verb_form == Some(VerbForm::Converb))
            {
                prefer_finite_auxiliary(&mut sentence[i]);
            }
        }
        sentence
    }
}

// In кеше гөр ("please forgive"), кеше is a converb of кеш.
fn prefer_request_converb(left: &mut [MorphAnalysis], next: &str) {
    if left.len() < 2 || left[0].pos != Pos::Adverb || next.to_lowercase() != "гөр" {
        return;
    }
    if let Some(index) = left
        .iter()
        .position(|r| r.features.verb_form == Some(VerbForm::Converb))
    {
        left[..=index].rotate_right(1);
    }
}

fn year_in_date(reading: &MorphAnalysis, preceding: &[&str]) -> bool {
    reading.lemma == "жыл"
        && reading.features.possession == Some(Possession::P3Sg)
        && reading.features.case.is_none()
        && reading.features.number.is_none()
        && preceding.last().is_some_and(|token| {
            token.len() == 4 && !token.starts_with('0') && token.bytes().all(|b| b.is_ascii_digit())
        })
}

fn is_nominal(reading: &MorphAnalysis) -> bool {
    reading.pos == Pos::Noun || reading.features.verb_form == Some(VerbForm::VerbalNoun)
}

fn prefer_finite_auxiliary(readings: &mut [MorphAnalysis]) {
    let Some(index) = readings.iter().position(|r| {
        r.pos == Pos::Verb
            && r.features.verb_form.is_none()
            && (r.features.tense.is_some() || r.features.mood.is_some())
            && matches!(
                r.lemma.as_str(),
                "ал" | "бер" | "бол" | "жат" | "жүр" | "кел" | "отыр" | "тұр" | "қал"
            )
    }) else {
        return;
    };
    if index == 0 {
        return;
    }
    // In алып келген, келген can still be a participle.
    let lemma = &readings[index].lemma;
    if readings
        .iter()
        .any(|r| r.pos == Pos::Verb && &r.lemma == lemma && r.features.verb_form.is_some())
    {
        return;
    }
    readings[..=index].rotate_right(1);
}

fn is_bare_past_participle(reading: &MorphAnalysis) -> bool {
    let f = &reading.features;
    f.verb_form == Some(VerbForm::PastParticiple)
        && f.case.is_none()
        && f.number.is_none()
        && f.possession.is_none()
}
