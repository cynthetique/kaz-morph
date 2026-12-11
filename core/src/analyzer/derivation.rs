use super::nominal::Declension;
use super::noun::{noun_harmony, plural_initial};
use super::Analyzer;
use crate::phonology::{vowel_group, VowelGroup};
use crate::types::{Case, Derivation, MorphAnalysis, Pos, Possession};

const ATTRIBUTIVE: &[&str] = &["лы", "лі", "ды", "ді", "ты", "ті"];
const PRIVATIVE: &[&str] = &["сыз", "сіз"];

fn split_suffix<'a>(lemma: &'a str, suffixes: &[&'static str]) -> Option<(&'a str, &'static str)> {
    suffixes.iter().find_map(|&suffix| {
        let base = lemma.strip_suffix(suffix)?;
        (!base.is_empty()).then_some((base, suffix))
    })
}

impl Analyzer {
    pub(super) fn merge_derived_readings(
        &self,
        results: &mut Vec<MorphAnalysis>,
        derived: Vec<MorphAnalysis>,
    ) {
        let established = results.len();
        for candidate in derived {
            if self.resegments_genitive(&candidate, &results[..established]) {
                continue;
            }
            let mut found = false;
            for r in results.iter_mut().filter(|r| {
                r.pos == candidate.pos
                    && r.lemma == candidate.lemma
                    && r.features == candidate.features
            }) {
                if r.derivation.is_none() {
                    r.derivation.clone_from(&candidate.derivation);
                }
                found |= r.derivation == candidate.derivation;
            }
            if !found {
                results.push(candidate);
            }
        }
    }

    fn resegments_genitive(&self, candidate: &MorphAnalysis, existing: &[MorphAnalysis]) -> bool {
        let f = &candidate.features;
        if candidate.pos != Pos::Adjective
            || f.possession != Some(Possession::P2Sg)
            || f.number.is_some()
            || f.case.is_some()
        {
            return false;
        }
        let Some(step) = &candidate.derivation else {
            return false;
        };
        // халық-тың is a genitive. A competing split as -ты-ң needs an attested
        // adjective, as in сүтті-ң from сүтті.
        existing.iter().any(|r| {
            r.pos == Pos::Noun && r.lemma == step.base && r.features.case == Some(Case::Genitive)
        }) && !self
            .lexicon
            .lookup(&candidate.lemma)
            .is_some_and(|es| es.iter().any(|e| e.pos == Pos::Adjective))
    }
}

pub(super) fn split_agent_suffix(lemma: &str) -> Option<(&str, &'static str)> {
    lemma
        .strip_suffix("шы")
        .map(|base| (base, "шы"))
        .or_else(|| lemma.strip_suffix("ші").map(|base| (base, "ші")))
}

impl Analyzer {
    fn adjective_derivation(&self, lemma: &str) -> Option<Derivation> {
        let (base, suffix) = match lemma.chars().next_back()? {
            'з' => split_suffix(lemma, PRIVATIVE)?,
            'ы' | 'і' => {
                let (base, suffix) = split_suffix(lemma, ATTRIBUTIVE)?;
                if !plural_initial(base).is_some_and(|c| suffix.starts_with(c)) {
                    return None;
                }
                (base, suffix)
            }
            _ => return None,
        };
        if noun_harmony(base) != vowel_group(suffix) {
            return None;
        }
        let senses = self.lexicon.lookup(base)?;
        if !senses.iter().any(|e| e.pos == Pos::Noun) {
            return None;
        }
        // -ды/-ті can also mark past tense. For a noun/verb homonym require
        // lexical evidence for the adjective before proposing that reading.
        if suffix.starts_with(['д', 'т'])
            && senses.iter().any(|e| e.pos == Pos::Verb)
            && !self
                .lexicon
                .lookup(lemma)
                .is_some_and(|es| es.iter().any(|e| e.pos == Pos::Adjective))
        {
            return None;
        }
        Some(Derivation {
            base: base.to_owned(),
            suffix,
        })
    }

    pub(super) fn try_derived_nominal(
        &self,
        lemma: &str,
        endings: Declension<'_>,
        results: &mut Vec<MorphAnalysis>,
    ) {
        if let Some(derivation) = self.adjective_derivation(lemma) {
            if endings.fits(lemma, noun_harmony(lemma)) {
                results.push(MorphAnalysis {
                    lemma: lemma.to_owned(),
                    pos: Pos::Adjective,
                    features: endings.features(),
                    derivation: Some(derivation),
                    score: 0.2,
                });
            }
        }
    }

    pub(super) fn agent_derivation(&self, lemma: &str, attested: bool) -> Option<Derivation> {
        let (base, suffix) = split_agent_suffix(lemma)?;
        // These nouns end in the same letters as agent nouns: e.g. қамшы 'whip'.
        if matches!(
            lemma,
            "қамшы" | "тамшы" | "қайшы" | "көрші" | "енші" | "шаршы"
        ) {
            return None;
        }
        let entries = self.lexicon.lookup(base)?;
        if !entries.iter().any(|e| e.pos == Pos::Noun) {
            return None;
        }
        if !attested {
            let (harmony, alternate) = if suffix == "шы" {
                (VowelGroup::Back, "ші")
            } else {
                (VowelGroup::Front, "шы")
            };
            // A verb can take the request particle -шы/-ші (e.g. жазшы).
            if entries.iter().any(|e| e.pos == Pos::Verb) || vowel_group(base) != Some(harmony) {
                return None;
            }
            // Attested loanword spelling takes precedence: тарихшы.
            if self
                .lexicon
                .lookup(&format!("{base}{alternate}"))
                .is_some_and(|entries| entries.iter().any(|e| e.pos == Pos::Noun))
            {
                return None;
            }
        }
        // Deverbal -ушы/-уші has a separate analysis (оқы → оқушы).
        if base.ends_with(['у', 'ю']) {
            let mut verbal_nouns = Vec::new();
            self.try_verbal_noun(
                base,
                super::nominal::Declension::default(),
                &mut verbal_nouns,
            );
            if !verbal_nouns.is_empty() {
                return None;
            }
        }
        Some(Derivation {
            base: base.to_owned(),
            suffix,
        })
    }
}
