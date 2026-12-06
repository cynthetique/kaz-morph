use super::noun::{case_fits, noun_harmony, plural_fits, vowel_final};
use super::suffixes::split_plural;
use super::Analyzer;
use crate::lexicon::CARDINALS;
use crate::phonology::{self, ConsonantClass};
use crate::types::{Case, Features, MorphAnalysis, Number, Pos, Possession};

impl Analyzer {
    pub(super) fn try_pronoun_or_numeral(
        &self,
        stem: &str,
        (poss, poss_ending): (Option<Possession>, &str),
        (case, case_ending): (Option<Case>, &str),
        results: &mut Vec<MorphAnalysis>,
    ) {
        for (lemma, plural) in split_plural(stem).into_iter().chain([(stem, "")]) {
            if plural.is_empty() && poss.is_none() && case.is_none() {
                continue; // Direct lexicon lookup handles the bare form.
            }
            let pos = if matches!(lemma, "кім" | "не" | "ешкім" | "әркім" | "өз") {
                Pos::Pronoun
            } else if CARDINALS.contains(&lemma) && (poss.is_none() || lemma == "бір") {
                // The partitive бірі ‘one of them’ retains its possessor in the oblique cases.
                Pos::Numeral
            } else {
                continue;
            };
            if !plural.is_empty() && !plural_fits(lemma, plural) {
                continue;
            }
            if !self
                .lexicon
                .lookup(lemma)
                .is_some_and(|entries| entries.iter().any(|e| e.pos == pos))
            {
                continue;
            }
            let possession = if lemma == "өз" {
                let Some(person) = poss else { continue };
                match (plural.is_empty(), person) {
                    (true, _) | (false, Possession::P1Pl) => Some(person),
                    (false, Possession::P2Sg) => Some(Possession::P2Pl),
                    (false, Possession::P2SgFormal) => Some(Possession::P2PlFormal),
                    (false, Possession::P3Sg) => Some(Possession::P3Pl),
                    _ => continue,
                }
            } else {
                poss
            };
            let harmony = noun_harmony(lemma);
            if poss.is_some()
                && (vowel_final(stem) != poss_ending.starts_with(['м', 'ң', 'с'])
                    || poss_ending.contains(['ұ', 'ү'])
                    || phonology::vowel_group(poss_ending).is_some_and(|g| Some(g) != harmony))
            {
                continue;
            }
            if let Some(c) = case {
                if c != Case::Instrumental
                    && phonology::vowel_group(case_ending).is_some_and(|g| Some(g) != harmony)
                {
                    continue;
                }
                let allowed = if poss.is_some() {
                    case_fits(poss_ending, case_ending, case, false)
                } else {
                    plain_case_fits(stem, case_ending, c)
                };
                if !allowed {
                    continue;
                }
            }
            results.push(MorphAnalysis {
                lemma: lemma.to_owned(),
                pos,
                features: Features {
                    case,
                    possession,
                    number: (!plural.is_empty()).then_some(Number::Plural),
                    ..Features::default()
                },
                derivation: None,
                score: 0.35,
            });
        }
    }
}

fn plain_case_fits(stem: &str, ending: &str, case: Case) -> bool {
    let Some(last) = stem.chars().next_back() else {
        return false;
    };
    let consonant = phonology::classify_consonant(last);
    let voiceless = consonant == Some(ConsonantClass::Voiceless);
    let nasal = matches!(last, 'м' | 'н' | 'ң');
    let vowel = vowel_final(stem);
    let initial = match case {
        Case::Genitive if vowel || nasal => 'н',
        Case::Accusative if vowel => 'н',
        Case::Ablative if nasal => 'н',
        Case::Genitive | Case::Accusative | Case::Locative | Case::Ablative => {
            if voiceless {
                'т'
            } else {
                'д'
            }
        }
        Case::Dative if voiceless => return ending.starts_with(['қ', 'к']),
        Case::Dative => return ending.starts_with(['ғ', 'г']),
        Case::Instrumental if voiceless => 'п',
        Case::Instrumental if consonant == Some(ConsonantClass::Voiced) => 'б',
        Case::Instrumental => 'м',
        Case::Nominative => return ending.is_empty(),
    };
    ending.starts_with(initial)
}
