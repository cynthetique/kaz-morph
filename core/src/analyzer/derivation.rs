use super::nominal::Declension;
use super::noun::{noun_harmony, plural_initial};
use super::suffixes::devoiced_stem;
use super::Analyzer;
use crate::phonology::{vowel_group, VowelGroup};
use crate::types::{Case, Derivation, MorphAnalysis, Pos, Possession};

const ATTRIBUTIVE: &[&str] = &["лы", "лі", "ды", "ді", "ты", "ті"];
const PRIVATIVE: &[&str] = &["сыз", "сіз"];
const NOMINAL: &[&str] = &["лық", "лік", "дық", "дік", "тық", "тік"];
const COMPOUND: &[&str] = &["шылық", "шілік"];
// A productive reading can coexist with a dictionary word or an inflected homonym.
const PRODUCTIVE_SCORE: f32 = 0.2;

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

fn split_alternating_suffix<'a>(
    lemma: &'a str,
    suffixes: &[&'static str],
) -> Option<(&'a str, &'static str)> {
    let (base, suffix) = split_suffix(lemma, suffixes)?;
    (plural_initial(base).is_some_and(|c| suffix.starts_with(c))
        && noun_harmony(base) == vowel_group(suffix))
    .then_some((base, suffix))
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
            'з' => split_suffix(lemma, PRIVATIVE)
                .filter(|(base, suffix)| noun_harmony(base) == vowel_group(suffix))?,
            'ы' | 'і' => split_alternating_suffix(lemma, ATTRIBUTIVE)?,
            _ => return None,
        };
        let senses = self.lexicon.lookup(base).unwrap_or_default();
        let noun = senses.iter().any(|e| e.pos == Pos::Noun);
        let parent = self.agent_derivation(base, noun);
        if !noun && parent.is_none() {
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
            parent: parent.map(Box::new),
        })
    }

    pub(super) fn try_derived_nominal(
        &self,
        surface: &str,
        last: char,
        endings: Declension<'_>,
        results: &mut Vec<MorphAnalysis>,
    ) {
        let possessive_vowel =
            endings.plural.is_empty() && endings.possessive.1.starts_with(['ы', 'і']);
        match last {
            'қ' | 'к' if !possessive_vowel => {
                self.try_lyq_suffix(surface, endings, results);
            }
            'ғ' | 'г' if possessive_vowel => {
                // достық → достығ-ымыз before a possessive vowel.
                if let Some(restored) = devoiced_stem(surface) {
                    self.try_lyq_suffix(&restored, endings, results);
                }
            }
            'з' | 'ы' | 'і' => {
                let Some(derivation) = self.adjective_derivation(surface) else {
                    return;
                };
                if !endings.fits(surface, noun_harmony(surface)) {
                    return;
                }
                results.push(MorphAnalysis {
                    lemma: surface.to_owned(),
                    pos: Pos::Adjective,
                    features: endings.features(),
                    derivation: Some(derivation),
                    score: PRODUCTIVE_SCORE,
                });
            }
            _ => {}
        }
    }

    fn try_lyq_suffix(
        &self,
        lemma: &str,
        endings: Declension<'_>,
        results: &mut Vec<MorphAnalysis>,
    ) {
        let Some((base, suffix)) = split_alternating_suffix(lemma, NOMINAL) else {
            return;
        };
        if !endings.fits(lemma, noun_harmony(lemma)) {
            return;
        }
        let lexical = self.lexicon.lookup(lemma).unwrap_or_default();
        let attested = |p| lexical.iter().any(|e| e.pos == p);
        let known_nominal = attested(Pos::Noun) || attested(Pos::Adjective);
        let (base, suffix) = self
            .compound_suffix(lemma, base, known_nominal)
            .unwrap_or((base, suffix));
        let senses = self.lexicon.lookup(base).unwrap_or_default();
        let has = |p| senses.iter().any(|e| e.pos == p);
        let agent = self.agent_derivation(base, has(Pos::Noun));
        let adjective = self.adjective_derivation(base);
        let from_noun = has(Pos::Noun) || agent.is_some();
        let from_adjective_or_numeral =
            has(Pos::Adjective) || adjective.is_some() || has(Pos::Numeral);
        if !from_noun && !from_adjective_or_numeral {
            return;
        }
        // жаздық can be a past verb, but жаздық-тар cannot. For a known
        // homonym such as бастық, keep only its attested nominal categories.
        let require_lexical_pos = suffix.starts_with(['д', 'т'])
            && has(Pos::Verb)
            && (endings.is_bare() || known_nominal);
        let features = endings.features();
        // From a noun, -лық can give a relational adjective or a noun.
        // Inflected forms favor the noun when neither reading is in the dictionary.
        let order = if endings.is_bare() {
            [Pos::Adjective, Pos::Noun]
        } else {
            [Pos::Noun, Pos::Adjective]
        };
        for pos in order {
            if require_lexical_pos && !attested(pos) {
                continue;
            }
            let parent = match pos {
                Pos::Adjective if COMPOUND.contains(&suffix) && !attested(pos) => continue,
                Pos::Adjective if from_noun => agent.as_ref(),
                Pos::Noun
                    if from_adjective_or_numeral
                        || attested(Pos::Noun)
                        || !attested(Pos::Adjective) =>
                {
                    adjective.as_ref().or(agent.as_ref())
                }
                _ => continue,
            };
            results.push(MorphAnalysis {
                lemma: lemma.to_owned(),
                pos,
                features: features.clone(),
                derivation: Some(Derivation {
                    base: base.to_owned(),
                    suffix,
                    parent: parent.cloned().map(Box::new),
                }),
                score: PRODUCTIVE_SCORE,
            });
        }
    }

    fn compound_suffix<'a>(
        &self,
        lemma: &'a str,
        intermediate: &str,
        attested: bool,
    ) -> Option<(&'a str, &'static str)> {
        let (root, suffix) = split_suffix(lemma, COMPOUND)?;
        if root.ends_with(['у', 'ю']) || noun_harmony(root) != vowel_group(suffix) {
            return None;
        }
        // In жұртшылық the suffix is indivisible even though жұртшы exists.
        // Elsewhere prefer a known agent (әнші → әншілік) over a longer suffix.
        let bound = matches!(
            root,
            "адам"
                | "жұрт"
                | "шығарма"
                | "құл"
                | "қазақ"
                | "қысым"
                | "кем"
                | "көп"
                | "ай"
        );
        if !bound
            && (!attested
                || self
                    .lexicon
                    .lookup(intermediate)
                    .is_some_and(|entries| entries.iter().any(|e| e.pos == Pos::Noun)))
        {
            return None;
        }
        self.lexicon
            .lookup(root)?
            .iter()
            .any(|e| matches!(e.pos, Pos::Noun | Pos::Adjective))
            .then_some((root, suffix))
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
            if entries.iter().any(|e| e.pos == Pos::Verb) || noun_harmony(base) != Some(harmony) {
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
            parent: None,
        })
    }
}
