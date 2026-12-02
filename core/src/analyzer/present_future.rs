use super::suffixes::long_person_endings;
use super::Analyzer;
use crate::phonology::VowelGroup;
use crate::types::{Features, MorphAnalysis, Person, Tense};

impl Analyzer {
    pub(super) fn try_present_future(&self, word: &str, results: &mut Vec<MorphAnalysis>) {
        use VowelGroup::{Back, Front};

        let endings = long_person_endings()
            .map(|(ending, harmony, person, number)| (ending, harmony, person, Some(number)))
            .chain([
                ("ды", Back, Person::Third, None),
                ("ді", Front, Person::Third, None),
            ]);
        for (ending, harmony, person, number) in endings {
            let Some(before_ending) = word.strip_suffix(ending) else {
                continue;
            };
            let features = Features {
                number,
                person: Some(person),
                tense: Some(Tense::PresentDefinite),
                ..Features::default()
            };
            self.try_vowel_converb_stem(before_ending, Some(harmony), &features, results);
        }
    }
}
