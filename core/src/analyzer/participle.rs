use super::{nominal::Declension, suffixes::strip_gan, Analyzer};
use crate::phonology::{self, VowelGroup};
use crate::types::{Features, MorphAnalysis, VerbForm};

impl Analyzer {
    pub(super) fn try_participle(
        &self,
        form: &str,
        endings: Declension<'_>,
        results: &mut Vec<MorphAnalysis>,
    ) {
        if !form.ends_with('н') {
            return;
        }
        let (stem, kind, harmony) = if let Some(converb) = form.strip_suffix("тын") {
            (
                converb,
                VerbForm::HabitualParticiple,
                Some(VowelGroup::Back),
            )
        } else if let Some(converb) = form.strip_suffix("тін") {
            (
                converb,
                VerbForm::HabitualParticiple,
                Some(VowelGroup::Front),
            )
        } else if let Some(stem) = strip_gan(form) {
            (stem, VerbForm::PastParticiple, phonology::vowel_group(form))
        } else {
            return;
        };
        if !endings.fits(form, harmony) {
            return;
        }
        let features = Features {
            verb_form: Some(kind),
            ..endings.features()
        };
        if kind == VerbForm::PastParticiple {
            self.try_verb_stem(stem, false, &features, results);
        } else {
            // кел-е-тін, сөйле-й-тін and оқи-тын use the same stem as the vowel converb.
            self.try_vowel_converb_stem(stem, harmony, &features, results);
        }
    }
}
