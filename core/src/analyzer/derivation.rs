use super::Analyzer;
use crate::phonology::{vowel_group, VowelGroup};
use crate::types::{Derivation, Pos};

pub(super) fn split_agent_suffix(lemma: &str) -> Option<(&str, &'static str)> {
    lemma
        .strip_suffix("шы")
        .map(|base| (base, "шы"))
        .or_else(|| lemma.strip_suffix("ші").map(|base| (base, "ші")))
}

impl Analyzer {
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
            self.try_verbal_noun(base, super::nominal::Declension::default(), &mut verbal_nouns);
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
