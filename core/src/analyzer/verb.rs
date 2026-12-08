use super::suffixes::{long_person_endings, stems_before_vowel, strip_gan, strip_negation};
use super::Analyzer;
use crate::lexicon::StemUse;
use crate::{phonology, types::*};

impl Analyzer {
    pub(super) fn try_verb(&self, word: &str, results: &mut Vec<MorphAnalysis>) {
        self.try_lexical_passive(word, &Features::default(), results);
        self.try_bare_voice_chains(word, results);
        self.try_short_agreement(word, results);
        self.try_present_future(word, results);

        let long_endings = long_person_endings().filter_map(|(ending, harmony, person, number)| {
            let stem = word.strip_suffix(ending)?;
            (phonology::vowel_group(stem) == Some(harmony)).then_some((
                stem,
                Some(person),
                Some(number),
            ))
        });
        for (marked, person, number) in long_endings.chain([(word, None, None)]) {
            let mut tenses = Vec::new();
            if let Some(stem) = strip_gan(marked) {
                tenses.push((stem, Some(Tense::PastNarrative)));
            }
            if person.is_some() {
                tenses.extend(self.strip_past_transitional(marked));
            }
            tenses.extend(self.strip_future_indefinite(marked));
            tenses.extend(self.strip_future_goal(marked));
            tenses.extend(self.strip_present_progressive(marked));
            for (stem, tense) in tenses {
                let features = Features {
                    number,
                    person,
                    tense,
                    ..Features::default()
                };
                self.try_verb_stem(
                    stem,
                    word[stem.len()..].starts_with(phonology::is_vowel),
                    &features,
                    results,
                );
            }
        }
        self.try_converb(word, results);
    }

    fn try_short_agreement(&self, word: &str, results: &mut Vec<MorphAnalysis>) {
        use Number::{Plural, Singular};
        use Person::{First, Second, SecondFormal};

        // In each pair the back-vowel spelling comes first. The unmarked third
        // person leaves both agreement fields empty, as in the existing past API.
        let endings = [
            (["", ""], None),
            (["м", "м"], Some((First, Singular))),
            (["ң", "ң"], Some((Second, Singular))),
            (["ңыз", "ңіз"], Some((SecondFormal, Singular))),
            (["қ", "к"], Some((First, Plural))),
            (["ңдар", "ңдер"], Some((Second, Plural))),
            (["ңыздар", "ңіздер"], Some((SecondFormal, Plural))),
        ];
        let markers = [
            (["ды", "ді"], Some(Tense::PastDefinite), None),
            (["ты", "ті"], Some(Tense::PastDefinite), None),
            (["са", "се"], None, Some(Mood::Conditional)),
        ];

        for (ending_forms, agreement) in endings {
            for (harmony, ending) in ending_forms.into_iter().enumerate() {
                let Some(before_ending) = word.strip_suffix(ending) else {
                    continue;
                };
                for (marker_forms, tense, mood) in markers {
                    let marker = marker_forms[harmony];
                    let Some(stem) = before_ending.strip_suffix(marker) else {
                        continue;
                    };
                    if !stem.is_empty() && phonology::is_valid_suffix(stem, marker) {
                        let (person, number) = agreement.unzip();
                        let features = Features {
                            number,
                            person,
                            tense,
                            mood,
                            ..Features::default()
                        };
                        self.try_verb_stem(stem, false, &features, results);
                    }
                }
            }
        }
    }

    pub(super) fn try_verb_stem(
        &self,
        inflected: &str,
        vowel_follows: bool,
        features: &Features,
        results: &mut Vec<MorphAnalysis>,
    ) {
        let negatives = strip_negation(inflected).map(|stem| (stem, true));
        for (voiced, negation) in negatives.into_iter().chain([(inflected, false)]) {
            let features = Features {
                negation,
                ..features.clone()
            };
            self.try_verb_voice(voiced, !negation && vowel_follows, &features, results);
        }
    }

    pub(super) fn try_verb_voice(
        &self,
        base: &str,
        vowel_follows: bool,
        features: &Features,
        results: &mut Vec<MorphAnalysis>,
    ) {
        self.try_lexical_passive(base, features, results);
        for (stem, voice) in self.voice_bases(base) {
            if voice == Some(Voice::Passive) && stem == "де" {
                continue; // The passive stem of де is делін.
            }
            let following = &base[stem.len()..];
            let can_voice = following
                .chars()
                .next()
                .map_or(vowel_follows, phonology::is_vowel);
            let features = Features {
                voice,
                ..features.clone()
            };
            self.push_voice_base(stem, can_voice, &features, results);
            if let Some(outer @ (Voice::Causative | Voice::Passive)) = voice {
                self.try_inner_voices(base, stem, outer, &features, results);
            }
        }
    }

    pub(super) fn push_voice_base(
        &self,
        stem: &str,
        vowel_follows: bool,
        features: &Features,
        results: &mut Vec<MorphAnalysis>,
    ) {
        if vowel_follows {
            for lemma in self.lexicon.verb_variants(stem, StemUse::BeforeVowel) {
                self.push_verb_reading(lemma, features, results);
            }
            for variant in stems_before_vowel(stem) {
                self.push_verb_reading(&variant, features, results);
            }
        } else {
            self.push_verb_reading(stem, features, results);
        }
    }

    fn try_lexical_passive(
        &self,
        stem: &str,
        features: &Features,
        results: &mut Vec<MorphAnalysis>,
    ) {
        for lemma in self.lexicon.verb_variants(stem, StemUse::Passive) {
            let passive = Features {
                voice: Some(Voice::Passive),
                ..features.clone()
            };
            results.push(verb_reading(lemma, &passive));
            self.try_inner_voices(stem, lemma, Voice::Passive, &passive, results);
        }
    }

    pub(super) fn push_verb_reading(
        &self,
        stem: &str,
        features: &Features,
        results: &mut Vec<MorphAnalysis>,
    ) {
        if let Some(entries) = self.lexicon.lookup(stem) {
            for entry in entries.iter().filter(|e| e.pos == Pos::Verb) {
                results.push(verb_reading(&entry.lemma, features));
            }
        }
    }
}

fn verb_reading(lemma: &str, features: &Features) -> MorphAnalysis {
    MorphAnalysis {
        lemma: lemma.to_owned(),
        pos: Pos::Verb,
        features: features.clone(),
        derivation: None,
        score: 0.6,
    }
}
