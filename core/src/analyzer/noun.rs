use super::{
    derivation::split_agent_suffix,
    suffixes::{strip_plural, strip_possessed_case},
    Analyzer,
};
use crate::phonology;
use crate::types::*;

impl Analyzer {
    pub(super) fn try_noun(&self, word: &str, results: &mut Vec<MorphAnalysis>) {
        let cases = self
            .strip_case(word)
            .into_iter()
            .chain([(word, None)])
            .map(|(stem, case)| (stem, case, false));
        let possessed = strip_possessed_case(word).map(|(stem, case)| (stem, Some(case), true));
        for (without_case, case, requires_possession) in cases.chain(possessed) {
            let mut after_poss = self.strip_possessive(without_case);
            after_poss.push((without_case, None));
            if let Some((stem, poss)) = agent_possessive(without_case) {
                after_poss.push((stem, Some(poss)));
            }

            for (without_possession, poss) in after_poss {
                let plural =
                    strip_plural(without_possession).map(|stem| (stem, Some(Number::Plural)));
                for (stem, number) in plural.into_iter().chain([(without_possession, None)]) {
                    if split_agent_suffix(stem).is_some() {
                        if !valid_agent_endings(
                            &without_possession[stem.len()..],
                            &without_case[without_possession.len()..],
                            &word[without_case.len()..],
                            case,
                        ) {
                            continue;
                        }
                    } else if requires_possession {
                        continue;
                    }
                    self.try_lookup_noun(stem, case, poss, number, results);
                }
            }
        }
    }

    fn try_lookup_noun(
        &self,
        stem: &str,
        case: Option<Case>,
        poss: Option<Possession>,
        number: Option<Number>,
        results: &mut Vec<MorphAnalysis>,
    ) {
        if stem.is_empty() {
            return;
        }

        for variant in self.stem_variants(stem) {
            let entry = self
                .lexicon
                .lookup(&variant)
                .and_then(|entries| entries.iter().find(|e| e.pos == Pos::Noun));
            let lemma = entry.map_or(variant.as_str(), |e| &e.lemma);
            let derivation = self.agent_derivation(lemma, entry.is_some());
            let score = if entry.is_some() {
                let suffix_len = stem.len().abs_diff(variant.len());
                (suffix_len as f32).mul_add(0.05, 0.5)
            } else if variant == stem && derivation.is_some() {
                0.3
            } else {
                continue;
            };
            results.push(MorphAnalysis {
                lemma: lemma.to_owned(),
                pos: Pos::Noun,
                features: Features {
                    number,
                    case,
                    possession: poss,
                    ..Features::default()
                },
                derivation,
                score,
            });
        }
    }
}

// Harmony was checked while stripping the suffixes. Check their consonants at
// the vowel-final boundary and after plural and possessive agreement.
fn valid_agent_endings(plural: &str, poss: &str, ending: &str, case: Option<Case>) -> bool {
    if !plural.is_empty() && !plural.starts_with('л') {
        return false;
    }
    if !poss.is_empty() {
        let fits = if plural.is_empty() {
            poss.starts_with(['м', 'ң', 'с'])
        } else {
            poss.starts_with(['ы', 'і'])
        };
        if !fits {
            return false;
        }
    }
    let third = matches!(poss, "сы" | "сі" | "ы" | "і");
    let nasal = poss.ends_with(['м', 'ң']);
    let vowel = third || (plural.is_empty() && poss.is_empty());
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

fn agent_possessive(word: &str) -> Option<(&str, Possession)> {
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
        split_agent_suffix(stem)?;
        phonology::is_valid_suffix(stem, suffix).then_some((stem, poss))
    })
}
