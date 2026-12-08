use crate::types::*;
use crate::phonology;
use super::Analyzer;

const LOCATIVE: &[&str] = &["да", "де", "та", "те"];
const PLURAL: &[&str] = &["лар", "лер", "дар", "дер", "тар", "тер"];

pub(super) fn split_plural(word: &str) -> Option<(&str, &str)> {
    PLURAL.iter().find_map(|&ending| {
        word.strip_suffix(ending)
            .filter(|s| !s.is_empty())
            .map(|s| (s, ending))
    })
}

pub(super) fn case_stems(word: &str) -> impl Iterator<Item = (&str, Case)> {
    const ENDINGS: &[(&[&str], Case)] = &[
        (&["менен", "бенен", "пенен"], Case::Instrumental),
        (&["мен", "бен", "пен"], Case::Instrumental),
        (&["ның", "нің", "дың", "дің", "тың", "тің"], Case::Genitive),
        (&["дан", "ден", "тан", "тен", "нан", "нен"], Case::Ablative),
        (LOCATIVE, Case::Locative),
        (&["ға", "ге", "қа", "ке", "на", "не"], Case::Dative),
        (&["ны", "ні", "ды", "ді", "ты", "ті"], Case::Accusative),
    ];
    split_endings(word, ENDINGS)
}

fn split_endings<'a, T: Copy + 'static>(
    word: &'a str,
    table: &'static [(&'static [&'static str], T)],
) -> impl Iterator<Item = (&'a str, T)> {
    table.iter().flat_map(move |&(endings, tag)| {
        endings.iter().filter_map(move |ending| {
            word.strip_suffix(ending)
                .filter(|s| !s.is_empty())
                .map(|s| (s, tag))
        })
    })
}

pub(super) fn strip_plural(word: &str) -> Option<&str> {
    let (stem, ending) = split_plural(word)?;
    phonology::is_valid_suffix(stem, ending).then_some(stem)
}

/// Case allomorphs licensed only by a preceding possessive ending.
pub(super) fn strip_possessed_case(word: &str) -> Option<(&str, Case)> {
    [
        ("нда", Case::Locative),
        ("нде", Case::Locative),
        ("н", Case::Accusative),
        ("а", Case::Dative),
        ("е", Case::Dative),
    ]
    .into_iter()
    .find_map(|(suffix, case)| {
        word.strip_suffix(suffix)
            .filter(|s| !s.is_empty())
            .map(|s| (s, case))
    })
}

/// Possessive endings with a linking vowel, plus the third-person -сы/-сі.
pub(super) fn possessive_stems(word: &str) -> impl Iterator<Item = (&str, Possession)> {
    const ENDINGS: &[(&[&str], Possession)] = &[
        (&["ымыз", "іміз", "ұмыз", "үміз"], Possession::P1Pl),
        (&["ыңыз", "іңіз", "ұңыз", "үңіз"], Possession::P2SgFormal),
        (&["ың", "ің", "ұң", "үң"], Possession::P2Sg),
        (&["сы", "сі"], Possession::P3Sg),
        (&["ы", "і"], Possession::P3Sg),
        (&["ым", "ім"], Possession::P1Sg),
    ];
    split_endings(word, ENDINGS)
}

pub(super) fn strip_gan(word: &str) -> Option<&str> {
    use phonology::VowelGroup::{Back, Front};

    let markers = [
        ("ған", Back, false),
        ("ген", Front, false),
        ("қан", Back, true),
        ("кен", Front, true),
    ];
    markers
        .into_iter()
        .find_map(|(suffix, harmony, after_voiceless)| {
            let stem = word.strip_suffix(suffix)?;
            if verb_harmony(stem)? != harmony {
                return None;
            }
            let voiceless = takes_voiceless_suffix(stem.chars().next_back()?);
            (voiceless == after_voiceless).then_some(stem)
        })
}

#[allow(clippy::unused_self)]
impl Analyzer {
    pub(super) fn strip_case<'a>(&self, word: &'a str) -> Vec<(&'a str, Option<Case>)> {
        case_stems(word)
            .filter(|(stem, _)| phonology::is_valid_suffix(stem, &word[stem.len()..]))
            .map(|(stem, case)| (stem, Some(case)))
            .collect()
    }

    pub(super) fn strip_possessive<'a>(&self, word: &'a str) -> Vec<(&'a str, Option<Possession>)> {
        possessive_stems(word)
            .filter(|(stem, _)| phonology::is_valid_suffix(stem, &word[stem.len()..]))
            .map(|(stem, person)| (stem, Some(person)))
            .collect()
    }

    pub(super) fn strip_past_transitional<'a>(&self, word: &'a str) -> Vec<(&'a str, Option<Tense>)> {
        self.strip_tense_suffix(word, &["ып", "іп", "п"], Tense::PastTransitional)
    }

    pub(super) fn strip_future_indefinite<'a>(&self, word: &'a str) -> Vec<(&'a str, Option<Tense>)> {
        self.strip_tense_suffix(word, &["ар", "ер", "р"], Tense::FutureIndefinite)
    }

    pub(super) fn strip_future_goal<'a>(&self, word: &'a str) -> Vec<(&'a str, Option<Tense>)> {
        self.strip_tense_suffix(word, &["мақ", "мек", "бақ", "бек", "пақ", "пек"], Tense::FutureGoal)
    }

    pub(super) fn strip_present_progressive<'a>(&self, word: &'a str) -> Vec<(&'a str, Option<Tense>)> {
        self.strip_tense_suffix(word, &["уда", "уде", "юда", "юде"], Tense::PresentProgressive)
    }

    pub(super) fn strip_tense_suffix<'a>(
        &self,
        word: &'a str,
        suffixes: &[&str],
        tense: Tense,
    ) -> Vec<(&'a str, Option<Tense>)> {
        let mut results = Vec::new();
        for sfx in suffixes {
            if let Some(stem) = word.strip_suffix(sfx) {
                if !stem.is_empty() && phonology::is_valid_suffix(stem, sfx) {
                    results.push((stem, Some(tense)));
                }
            }
        }
        results
    }

    fn causative_bases<'a>(&self, word: &'a str) -> impl Iterator<Item = (&'a str, bool)> {
        let lexical = word.ends_with(['т', 'р', 'з']) && self.lexicon.causative_stem(word);
        let long = ["тыр", "тір", "дыр", "дір", "ғыз", "гіз", "қыз", "кіз"]
            .into_iter()
            .filter_map(move |suffix| {
                let stem = word.strip_suffix(suffix)?;
                if stem.is_empty() {
                    return None;
                }
                let productive = phonology::is_valid_suffix(stem, suffix);
                ((productive || lexical) && verb_harmony(stem) == phonology::vowel_group(suffix))
                    .then_some((stem, productive))
            });
        // Short causatives are lexically selected: оқы-т, өс-ір. A final т alone
        // does not make an arbitrary dictionary word a causative.
        let short = ["т", "ыр", "ір", "ар", "ер"]
            .into_iter()
            .filter_map(move |suffix| {
                if !lexical {
                    return None;
                }
                let stem = word.strip_suffix(suffix)?;
                let last = stem.chars().next_back()?;
                let valid = if suffix == "т" {
                    verb_vowel(last) || matches!(last, 'й' | 'л' | 'р')
                } else {
                    !verb_vowel(last) && verb_harmony(stem) == phonology::vowel_group(suffix)
                };
                valid.then_some((stem, false))
            });
        long.chain(short)
    }

    pub(super) fn voice_bases<'a>(&self, word: &'a str) -> Vec<(&'a str, Option<Voice>)> {
        let table: &[(&[&str], Voice)] = &[
            (&["ын", "ін"], Voice::Reflexive),
            (&["ыл", "іл"], Voice::Passive),
            (&["ыс", "іс"], Voice::Collective),
            (&["н"], Voice::Reflexive),
            (&["л"], Voice::Passive),
            (&["с"], Voice::Collective),
        ];

        let mut results = Vec::new();
        let mut lexical = Vec::new();
        for (stem, productive) in self.causative_bases(word) {
            let candidates = if productive {
                &mut results
            } else {
                &mut lexical
            };
            candidates.push((stem, Some(Voice::Causative)));
        }
        for (suffixes, voice) in table {
            for sfx in *suffixes {
                if let Some(stem) = word.strip_suffix(sfx) {
                    if !valid_voice_suffix(stem, sfx) {
                        continue;
                    }
                    if matches!(voice, Voice::Reflexive | Voice::Passive) {
                        let regular = self.lexicon.regular_passive(stem);
                        if *voice == Voice::Passive && regular == Some(false) {
                            continue;
                        }
                        if regular == Some(true) && lateral_passive_stem(stem) {
                            if *voice == Voice::Passive {
                                continue;
                            } // ал-ын, not *ал-ыл
                            results.push((stem, Some(Voice::Passive)));
                        }
                    }
                    results.push((stem, Some(*voice)));
                }
            }
        }
        // оқыт 'teach' is itself a lemma. Keep it ahead of the additional оқы-т reading.
        results.push((word, None));
        results.extend(lexical);
        results
    }
}

fn verb_vowel(c: char) -> bool {
    c == 'я' || (phonology::is_vowel(c) && !matches!(c, 'и' | 'у'))
}

fn lateral_passive_stem(stem: &str) -> bool {
    let mut chars = stem.chars().rev();
    match chars.next() {
        Some('л') => true,
        Some(last) if verb_vowel(last) => chars.next() == Some('л'),
        _ => false,
    }
}

fn valid_voice_suffix(stem: &str, suffix: &str) -> bool {
    let Some(last) = stem.chars().next_back() else {
        return false;
    };
    let ends_in_vowel = verb_vowel(last);
    match suffix.chars().next() {
        Some('ы') => !ends_in_vowel && verb_harmony(stem) == Some(phonology::VowelGroup::Back),
        Some('і') => !ends_in_vowel && verb_harmony(stem) == Some(phonology::VowelGroup::Front),
        _ => ends_in_vowel,
    }
}

pub(super) fn long_person_endings(
) -> impl Iterator<Item = (&'static str, phonology::VowelGroup, Person, Number)> {
    use phonology::VowelGroup::{Back, Front};
    use Number::{Plural, Singular};
    use Person::{First, Second, SecondFormal};

    [
        (["мын", "мін"], First, Singular),
        (["сың", "сің"], Second, Singular),
        (["сыз", "сіз"], SecondFormal, Singular),
        (["мыз", "міз"], First, Plural),
        (["сыңдар", "сіңдер"], Second, Plural),
        (["сыздар", "сіздер"], SecondFormal, Plural),
    ]
    .into_iter()
    .flat_map(|([back, front], person, number)| {
        [(back, Back, person, number), (front, Front, person, number)]
    })
}

// Stem spellings before vowel suffixes. Keep the lexical root for lookup.
pub(super) const VOWEL_DROP: &[(&str, &str)] =
    &[("қорқ", "қорық"), ("үрк", "үрік"), ("таус", "тауыс")];

pub(super) fn stems_before_vowel(surface: &str) -> impl Iterator<Item = std::borrow::Cow<'_, str>> {
    use std::borrow::Cow;
    let mut chars = surface.char_indices().rev();
    let last = chars.next();
    let after_vowel = chars.next().is_some_and(|(_, c)| c == 'я' || phonology::is_vowel(c));
    let stop_voices =
        after_vowel && last.is_some_and(|(_, c)| phonology::devoiced_to_voiced(c).is_some());
    let literal = (!surface.is_empty() && !stop_voices).then_some(Cow::Borrowed(surface));
    let restored = after_vowel.then(|| devoiced_stem(surface)).flatten().map(Cow::Owned);
    literal.into_iter().chain(restored)
}

pub(super) fn devoiced_stem(surface: &str) -> Option<String> {
    let (offset, last) = surface.char_indices().next_back()?;
    let stop = phonology::voiced_to_devoiced(last)?;
    let mut lemma = surface[..offset].to_owned();
    lemma.push(stop);
    Some(lemma)
}

pub(super) fn verb_harmony(stem: &str) -> Option<phonology::VowelGroup> {
    use phonology::VowelGroup::Back;
    // жи and қи have a back vowel concealed by the spelling и.
    if matches!(stem, "жи" | "қи") {
        return Some(Back);
    }
    stem.chars()
        .rev()
        .find_map(|c| match c {
            'у' | 'и' => None,
            'я' => Some(Back),
            _ => phonology::classify_vowel(c),
        })
        .or_else(|| phonology::vowel_group(stem))
}

pub(super) fn strip_negation(word: &str) -> Option<&str> {
    ["ма", "ме", "ба", "бе", "па", "пе"]
        .into_iter()
        .find_map(|suffix| {
            let stem = word.strip_suffix(suffix)?;
            (negative_suffix(stem) == Some(suffix)).then_some(stem)
        })
}

fn takes_voiceless_suffix(last: char) -> bool {
    matches!(last, 'б' | 'в' | 'г' | 'д')
        || phonology::classify_consonant(last) == Some(phonology::ConsonantClass::Voiceless)
}

fn negative_suffix(stem: &str) -> Option<&'static str> {
    let endings = match stem.chars().last()? {
        'м' | 'н' | 'ң' | 'з' | 'ж' => ["ба", "бе"],
        c if takes_voiceless_suffix(c) => ["па", "пе"],
        'л' | 'р' | 'й' | 'я' => ["ма", "ме"],
        c if phonology::is_vowel(c) => ["ма", "ме"],
        _ => return None,
    };
    Some(match verb_harmony(stem)? {
        phonology::VowelGroup::Back => endings[0],
        phonology::VowelGroup::Front => endings[1],
    })
}
