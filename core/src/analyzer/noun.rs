use super::{
    derivation::split_agent_suffix,
    nominal::Declension,
    suffixes::{
        case_stems, devoiced_stem, possessive_stems, split_plural, stems_before_vowel,
        strip_possessed_case,
    },
    Analyzer,
};
use crate::phonology;
use crate::types::*;
use std::borrow::Cow;

impl Analyzer {
    pub(super) fn try_nominals(
        &self,
        word: &str,
        results: &mut Vec<MorphAnalysis>,
        nonfinite: &mut Vec<MorphAnalysis>,
        derived: &mut Vec<MorphAnalysis>,
    ) {
        let cases = case_stems(word)
            .map(|(stem, case)| (stem, Some(case), false))
            .chain([(word, None, false)]);
        let possessed = strip_possessed_case(word).map(|(stem, case)| (stem, Some(case), true));
        for (without_case, case, requires_possession) in cases.chain(possessed) {
            let case_ending = &word[without_case.len()..];
            let regular_case = case.is_none_or(|c| noun_case_fits(without_case, c, case_ending));
            let case_harmony = if case == Some(Case::Instrumental) {
                None // -мен/-бен has the same vowel after front and back stems.
            } else {
                phonology::vowel_group(case_ending)
            };
            let after_poss = possessive_stems(without_case)
                .map(|(stem, person)| (stem, Some(person)))
                .chain([(without_case, None)])
                .chain(vowel_possessive(without_case).map(|(stem, person)| (stem, Some(person))));
            for (without_possession, poss) in after_poss {
                if requires_possession && poss.is_none() {
                    continue;
                }
                let poss_ending = &without_case[without_possession.len()..];
                let plural_split = split_plural(without_possession);
                for (base, plural) in plural_split.into_iter().chain([(without_possession, "")]) {
                    let endings = Declension {
                        plural,
                        possessive: (poss, poss_ending),
                        case: (case, case_ending),
                    };
                    self.try_pronoun_or_numeral(base, endings, results);
                    match base.chars().next_back() {
                        Some('н') => self.try_participle(base, endings, nonfinite),
                        Some('у' | 'ю') => self.try_verbal_noun(base, endings, nonfinite),
                        Some(last) => self.try_derived_nominal(base, last, endings, derived),
                        None => {}
                    }
                }
                let required_harmony = if poss.is_some() {
                    let poss_harmony = phonology::vowel_group(poss_ending);
                    if vowel_final(without_possession) != poss_ending.starts_with(['м', 'ң', 'с'])
                        || !case_fits(poss_ending, case_ending, case, false)
                        || poss_harmony.zip(case_harmony).is_some_and(|(p, c)| p != c)
                    {
                        continue;
                    }
                    poss_harmony.or(case_harmony)
                } else if !regular_case {
                    continue;
                } else {
                    None
                };
                let plural = plural_split
                    .filter(|(stem, ending)| {
                        (poss.is_none() || poss_ending.starts_with(['ы', 'і']))
                            && plural_fits(stem, ending)
                    })
                    .map(|(stem, _)| (stem, Some(Number::Plural)));
                for (stem, number) in plural.into_iter().chain([(without_possession, None)]) {
                    let agent = split_agent_suffix(stem).is_some();
                    let plural_ending = &without_possession[stem.len()..];
                    if (agent || linking_vowel_lemma(stem).is_some())
                        && poss.is_none()
                        && ((!plural_ending.is_empty() && !plural_ending.starts_with('л'))
                            || !case_fits("", case_ending, case, number.is_none()))
                    {
                        continue;
                    }
                    // New possessive parses can coincide with an established lexical or
                    // inflected reading, e.g. the postposition үшін and үш-і-н.
                    let fallback = !agent
                        && (requires_possession
                            || !regular_case
                            || poss_ending.starts_with(['м', 'ң'])
                            || !phonology::is_valid_suffix(without_possession, poss_ending)
                            || (poss.is_some() && !phonology::is_valid_suffix(stem, plural_ending)));
                    let features = Features {
                        number,
                        case,
                        possession: poss,
                        ..Features::default()
                    };
                    self.try_lookup_noun(stem, &features, required_harmony, fallback, results);
                }
            }
        }
    }

    fn try_lookup_noun(
        &self,
        stem: &str,
        features: &Features,
        required_harmony: Option<phonology::VowelGroup>,
        fallback: bool,
        results: &mut Vec<MorphAnalysis>,
    ) {
        if stem.is_empty() {
            return;
        }

        let score = if fallback {
            POSSESSIVE_FALLBACK_SCORE
        } else {
            0.5
        };
        for (variant, score) in noun_stems(stem, features, score) {
            if let Some(required) = required_harmony {
                let harmony = if features.possession == Some(Possession::P3Sg)
                    && features.number.is_none()
                    && variant.ends_with("ль")
                {
                    Some(phonology::VowelGroup::Front) // медаль → медалін
                } else if linking_vowel_lemma(stem) == Some(variant.as_ref()) {
                    noun_harmony(stem) // факт-і-сі follows the linking vowel.
                } else {
                    noun_harmony(&variant)
                };
                // Both әмияным and әмиянім occur with possessive suffixes.
                let front_variant = variant == "әмиян"
                    && features.number.is_none()
                    && required == phonology::VowelGroup::Front;
                if harmony != Some(required) && !front_variant {
                    continue;
                }
            }
            let entry = self
                .lexicon
                .lookup(&variant)
                .and_then(|entries| entries.iter().find(|e| e.pos == Pos::Noun));
            let lemma = entry.map_or_else(|| variant.as_ref(), |e| e.lemma.as_str());
            let derivation = self.agent_derivation(lemma, entry.is_some());
            let score = match entry {
                Some(_) => score,
                None if variant == stem && derivation.is_some() => 0.3,
                None => continue,
            };
            results.push(MorphAnalysis {
                lemma: lemma.to_owned(),
                pos: Pos::Noun,
                features: features.clone(),
                derivation,
                score,
            });
        }
    }
}

const POSSESSIVE_FALLBACK_SCORE: f32 = 0.25;

// These loanword endings retain п before a vowel, unlike кітап → кітабы.
fn invariant_final_p(stem: &str) -> bool {
    stem.ends_with("ип") || stem.ends_with("скоп") || matches!(stem, "окоп" | "сироп")
}

fn noun_stems<'a>(surface: &'a str, features: &Features, score: f32) -> Vec<(Cow<'a, str>, f32)> {
    let mut stems = Vec::new();
    let before_possessive_vowel =
        features.possession.is_some() && features.number.is_none() && !vowel_final(surface);
    if before_possessive_vowel {
        if surface.ends_with('ь') {
            return stems; // The soft sign drops before the possessive vowel.
        }
        if invariant_final_p(surface) || matches!(surface, "сап" | "тарап") {
            stems.push((Cow::Borrowed(surface), score));
        } else {
            stems.extend(
                stems_before_vowel(surface)
                    .filter(|v| v.as_ref() == surface || !invariant_final_p(v))
                    .map(|v| (v, score)),
            );
        }
        if let Some(lemma) = reduced_lemma(surface) {
            stems.push((Cow::Borrowed(lemma), POSSESSIVE_FALLBACK_SCORE));
        }
        if surface.ends_with(phonology::is_consonant) {
            stems.push((Cow::Owned(format!("{surface}ь")), POSSESSIVE_FALLBACK_SCORE));
        }
    } else {
        stems.push((Cow::Borrowed(surface), score));
        if features.possession.is_none() {
            if let Some(lemma) = devoiced_stem(surface) {
                stems.push((Cow::Owned(lemma), score));
            }
        }
    }
    if features.case.is_some() || features.number.is_some() || features.possession.is_some() {
        if let Some(lemma) = linking_vowel_lemma(surface) {
            stems.push((Cow::Borrowed(lemma), POSSESSIVE_FALLBACK_SCORE));
        }
    }
    stems
}

// The high vowel drops in these stems before a vowel-initial possessive.
fn reduced_lemma(stem: &str) -> Option<&'static str> {
    Some(match stem {
        "ауз" => "ауыз",
        "әрп" => "әріп",
        "ерк" => "ерік",
        "ерн" => "ерін",
        "кәсіпорн" => "кәсіпорын",
        "көрк" => "көрік",
        "қалп" => "қалып",
        "қарн" => "қарын",
        "қауп" => "қауіп",
        "құлқ" => "құлық",
        "мойн" => "мойын",
        "мұрн" => "мұрын",
        "орн" => "орын",
        "халқ" => "халық",
        _ => return None,
    })
}

// объект-і-ні is accusative; объект-і-сі-н also marks possession.
fn linking_vowel_lemma(stem: &str) -> Option<&str> {
    stem.strip_suffix('і').filter(|base| base.ends_with("кт"))
}

pub(super) fn vowel_final(stem: &str) -> bool {
    stem.ends_with(|c| c == 'я' || (phonology::is_vowel(c) && !matches!(c, 'и' | 'у')))
}

pub(super) fn noun_harmony(stem: &str) -> Option<phonology::VowelGroup> {
    // A glide follows the last vowel in күйеу-і, but у is syllabic in көмірсу-лар.
    let base = stem
        .strip_suffix('у')
        .filter(|s| vowel_final(s))
        .unwrap_or(stem);
    harmony_override(base).or_else(|| phonology::vowel_group(base))
}

// These stems take a different vowel than the last simple vowel suggests.
fn harmony_override(stem: &str) -> Option<phonology::VowelGroup> {
    use phonology::VowelGroup::{Back, Front};
    if stem == "елу" || stem.ends_with("нк") {
        return Some(Front); // елуге, банктік
    }
    if matches!(stem, "тарих" | "ми" | "цифр" | "мұхит") {
        return Some(Back);
    }
    // In зиян and компания, я supplies the last vowel of the stem.
    let (_, tail) = stem.rsplit_once('я')?;
    phonology::vowel_group(tail).is_none().then_some(Back)
}

fn noun_case_fits(stem: &str, case: Case, ending: &str) -> bool {
    let Some(group) = harmony_override(stem) else {
        return phonology::is_valid_suffix(stem, ending);
    };
    Declension {
        case: (Some(case), ending),
        ..Declension::default()
    }
    .fits(stem, Some(group))
}

fn harmony_fits(stem: &str, ending: &str) -> bool {
    phonology::vowel_group(ending).is_none_or(|group| noun_harmony(stem) == Some(group))
}

pub(super) fn plural_initial(stem: &str) -> Option<char> {
    Some(match stem.trim_end_matches('ь').chars().next_back() {
        Some('р' | 'й' | 'у' | 'и' | 'я') => 'л',
        Some(c) if phonology::is_vowel(c) => 'л',
        Some('л' | 'м' | 'н' | 'ң' | 'з' | 'ж') => 'д',
        Some(_) => 'т',
        None => return None,
    })
}

fn plural_fits(stem: &str, ending: &str) -> bool {
    plural_initial(stem).is_some_and(|c| ending.starts_with(c)) && harmony_fits(stem, ending)
}

pub(super) fn case_fits(poss: &str, ending: &str, case: Option<Case>, bare_vowel: bool) -> bool {
    let third = matches!(poss, "сы" | "сі" | "ы" | "і");
    let nasal = poss.ends_with(['м', 'ң']);
    let vowel = third || bare_vowel;
    match case {
        Some(Case::Genitive) => ending.starts_with(if vowel || nasal { 'н' } else { 'д' }),
        Some(Case::Dative) if nasal => matches!(ending, "а" | "е"),
        Some(Case::Dative) if third => matches!(ending, "на" | "не"),
        Some(Case::Dative) => matches!(ending, "ға" | "ге"),
        Some(Case::Accusative) if third => ending == "н",
        Some(Case::Accusative) if vowel => matches!(ending, "ны" | "ні"),
        Some(Case::Accusative) => matches!(ending, "ды" | "ді"),
        Some(Case::Locative) => ending.starts_with(if third { 'н' } else { 'д' }),
        Some(Case::Ablative) => ending.starts_with(if third || nasal { 'н' } else { 'д' }),
        Some(Case::Instrumental) => {
            ending.starts_with(if poss.ends_with('з') { 'б' } else { 'м' })
        }
        None | Some(Case::Nominative) => true,
    }
}

fn vowel_possessive(word: &str) -> Option<(&str, Possession)> {
    [
        ("м", Possession::P1Sg),
        ("ң", Possession::P2Sg),
        ("мыз", Possession::P1Pl),
        ("міз", Possession::P1Pl),
        ("ңыз", Possession::P2SgFormal),
        ("ңіз", Possession::P2SgFormal),
    ]
    .into_iter()
    .find_map(|(suffix, poss)| {
        let stem = word.strip_suffix(suffix)?;
        vowel_final(stem).then_some((stem, poss))
    })
}
