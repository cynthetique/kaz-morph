mod noun;
mod nominal;
mod participle;
mod verb;
mod voice;
mod present_future;
mod adjective;
mod converb;
mod context;
mod derivation;
mod pronoun;
mod verbal_noun;
mod suffixes;

use crate::irregular;
use crate::lexicon::Lexicon;
use crate::types::*;
use std::borrow::Cow;
use std::sync::LazyLock;

static IRREGULAR_FORMS: LazyLock<Vec<irregular::IrregularForm>> =
    LazyLock::new(irregular::irregular_forms);

static SMALL_LEXICON: LazyLock<Lexicon> = LazyLock::new(Lexicon::built_in);
static FULL_LEXICON: LazyLock<Lexicon> = LazyLock::new(Lexicon::full);

/// A Kazakh morphological analyzer. Packaged dictionaries are loaded once and shared.
pub struct Analyzer {
    lexicon: Cow<'static, Lexicon>,
    function_word_score: f32,
}

impl Analyzer {
    /// Use the full packaged dictionary.
    pub fn new() -> Self {
        Self::full()
    }

    /// Use the small dictionary that was the default in 0.2.
    pub fn small() -> Self {
        Self::packaged(&SMALL_LEXICON)
    }

    /// Use the full packaged dictionary, equivalent to [`Self::new`].
    pub fn full() -> Self {
        Self::packaged(&FULL_LEXICON)
    }

    /// Use the supplied lexicon independently of the packaged dictionaries.
    pub fn with_lexicon(lexicon: Lexicon) -> Self {
        Self {
            lexicon: Cow::Owned(lexicon),
            function_word_score: 1.0,
        }
    }

    fn packaged(lexicon: &'static Lexicon) -> Self {
        // мен can be a pronoun; себебі can be a possessive noun.
        Self {
            lexicon: Cow::Borrowed(lexicon),
            function_word_score: 0.4,
        }
    }

    pub fn analyze(&self, word: &str) -> Vec<MorphAnalysis> {
        let word = word.to_lowercase();
        let mut results = Vec::new();

        // 1. Direct lexicon hit
        if let Some(entries) = self.lexicon.lookup(&word) {
            for e in entries {
                results.push(MorphAnalysis {
                    lemma: e.lemma.clone(),
                    pos: e.pos,
                    features: Features::default(),
                    derivation: if e.pos == Pos::Noun {
                        self.agent_derivation(&e.lemma, true)
                    } else {
                        None
                    },
                    score: match e.pos {
                        Pos::Conjunction | Pos::Postposition => self.function_word_score,
                        // не can also be the conjunction ‘or’.
                        Pos::Pronoun if word == "не" => self.function_word_score,
                        _ => 1.0,
                    },
                });
            }
        }

        // Nouns and substantivized verbs share their nominal endings.
        let mut nonfinite = Vec::new();
        let mut derived = Vec::new();
        self.try_nominals(&word, &mut results, &mut nonfinite, &mut derived);

        // 3. Verb suffix stripping
        self.try_verb(&word, &mut results);
        // Барған also has a finite reading with the same score.
        nominal::append_verbs(&mut results, nonfinite);

        // 4. Adjective (bare or substantivized)
        self.try_adjective(&word, &mut results);
        self.try_demonstrative(&word, &mut results);

        // 5. Adverbs
        if let Some(entries) = self.lexicon.lookup(&word) {
            for e in entries {
                if e.pos == Pos::Adverb {
                    results.push(MorphAnalysis {
                        lemma: e.lemma.clone(),
                        pos: Pos::Adverb,
                        features: Features::default(),
                        derivation: None,
                        score: 0.9,
                    });
                }
            }
        }

        // 6. Irregular forms
        for form in IRREGULAR_FORMS.iter() {
            if word == form.surface {
                results.push(MorphAnalysis {
                    lemma: form.lemma.to_string(),
                    pos: form.pos,
                    features: form.features.clone(),
                    derivation: None,
                    score: 1.0,
                });
            }
        }

        self.merge_derived_readings(&mut results, derived);
        results.sort_by(|a, b| b.score.total_cmp(&a.score));
        // Multiple paths may assign different scores to the same reading.
        for i in (1..results.len()).rev() {
            let candidate = &results[i];
            if results[..i].iter().any(|prior| {
                prior.lemma == candidate.lemma
                    && prior.pos == candidate.pos
                    && prior.features == candidate.features
                    && prior.derivation == candidate.derivation
            }) {
                results.remove(i);
            }
        }

        results
    }
}

impl Default for Analyzer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
