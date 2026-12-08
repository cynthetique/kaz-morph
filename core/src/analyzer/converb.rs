use super::suffixes::{stems_before_vowel, verb_harmony, VOWEL_DROP};
use super::Analyzer;
use crate::lexicon::StemUse;
use crate::phonology::{self, VowelGroup};
use crate::types::{Features, MorphAnalysis, VerbForm};

// These lexemes change their stem specifically before -(ы/і)п.
const ALTERNATIONS: &[(&str, &str)] = &[
    ("жауып", "жап"),
    ("тауып", "тап"),
    ("теуіп", "теп"),
    ("кеуіп", "кеп"),
    ("сеуіп", "сеп"),
    ("шауып", "шап"),
    ("қауып", "қап"),
];

// Additional spellings coexist with the regular forms.
const VARIANTS: &[(&str, &str)] = &[
    ("ап", "ал"),
    ("боп", "бол"),
    ("кеп", "кел"),
    ("қап", "қал"),
    ("сап", "сал"),
    ("қып", "қыл"),
    ("ғып", "қыл"),
    ("қайтіп", "қайт"),
];

impl Analyzer {
    pub(super) fn try_converb(&self, word: &str, results: &mut Vec<MorphAnalysis>) {
        let features = Features {
            verb_form: Some(VerbForm::Converb),
            ..Features::default()
        };
        let Some(before_p) = word.strip_suffix('п') else {
            let start = results.len();
            self.try_vowel_converb_stem(word, None, &features, results);
            // Үйіне also has a possessive dative, and тарта is a postposition.
            for reading in &mut results[start..] {
                reading.score = 0.35;
            }
            return;
        };
        for &(surface, lemma) in ALTERNATIONS.iter().chain(VARIANTS) {
            if word == surface {
                self.push_verb_reading(lemma, &features, results);
            }
        }

        let long = before_p
            .strip_suffix('ы')
            .map(|s| (s, VowelGroup::Back))
            .or_else(|| before_p.strip_suffix('і').map(|s| (s, VowelGroup::Front)));
        let long_stem = long
            .filter(|(stem, harmony)| verb_harmony(stem) == Some(*harmony))
            .map(|(stem, _)| stem);
        if let Some(stem) = long_stem {
            for lemma in self.lexicon.verb_variants(stem, StemUse::BeforeVowel) {
                self.push_verb_reading(lemma, &features, results);
            }
            for &(short, lemma) in VOWEL_DROP {
                if stem == short {
                    self.push_verb_reading(lemma, &features, results);
                }
            }
        }
        // таны-п and тан-ып have different stems but the same surface.
        if before_p.chars().next_back().is_some_and(converb_vowel) {
            self.try_verb_voice(before_p, false, &features, results);
        }
        let Some(stem) = long_stem else { return };
        let Some(last) = stem.chars().next_back() else {
            return;
        };
        if converb_vowel(last) {
            return;
        }
        for base in stems_before_vowel(stem) {
            if !has_alternation(&base) {
                self.try_verb_voice(&base, false, &features, results);
            }
        }
    }

    /// -а/-е/-й occurs both on its own and before present-future agreement.
    pub(super) fn try_vowel_converb_stem(
        &self,
        form: &str,
        ending_harmony: Option<VowelGroup>,
        features: &Features,
        results: &mut Vec<MorphAnalysis>,
    ) {
        use VowelGroup::{Back, Front};

        let Some((offset, marker)) = form.char_indices().next_back() else {
            return;
        };
        let marker_harmony = match marker {
            'а' | 'я' => Some(Back),
            'е' => Some(Front),
            'й' | 'и' => None,
            _ => return,
        };
        if marker_harmony
            .zip(ending_harmony)
            .is_some_and(|(m, e)| m != e)
        {
            return;
        }
        let required = marker_harmony.or(ending_harmony);
        let base = &form[..offset];
        let Some(last) = base.chars().next_back() else {
            return;
        };
        let mut analyze = |stem: &str, vowel_follows: bool| {
            if verb_harmony(stem).is_some_and(|h| required.is_none_or(|expected| h == expected)) {
                self.try_verb_stem(stem, vowel_follows, features, results);
            }
        };
        match marker {
            'й' if converb_vowel(last) && !matches!(last, 'ы' | 'і') => analyze(base, false),
            // оқы + й → оқи; бекі + й → беки.
            'и' => {
                analyze(&format!("{base}ы"), false);
                analyze(&format!("{base}і"), false);
            }
            'я' => {
                if last == 'и' {
                    analyze(base, false); // қи → қия
                }
                analyze(&format!("{base}й"), false); // қой → қоя
            }
            'а' | 'е' => {
                if converb_vowel(last) || (marker == 'а' && matches!(last, 'й' | 'и')) {
                    return;
                }
                let after_vowel = base.chars().rev().nth(1).is_some_and(phonology::is_vowel);
                if !after_vowel || phonology::devoiced_to_voiced(last).is_none() {
                    analyze(base, true); // жап → жаба, қырқ → қырқа
                }
                match base {
                    "қорқ" => analyze("қорық", false),
                    "үрк" => analyze("үрік", false),
                    _ => {}
                }
            }
            _ => {}
        }
    }
}

fn converb_vowel(c: char) -> bool {
    c == 'я' || (phonology::is_vowel(c) && !matches!(c, 'и' | 'у'))
}

fn has_alternation(stem: &str) -> bool {
    ALTERNATIONS
        .iter()
        .chain(VOWEL_DROP)
        .any(|&(_, lemma)| lemma == stem)
}
