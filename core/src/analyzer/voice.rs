use super::Analyzer;
use crate::phonology;
use crate::types::{Features, MorphAnalysis, Voice};
use std::collections::HashSet;

fn can_have_inner_voice(stem: &str, followed_by_causative: bool) -> bool {
    stem.ends_with(['з', 'р', 'т']) || (followed_by_causative && stem.ends_with(['н', 'с']))
}

impl Analyzer {
    pub(super) fn try_bare_voice_chains(&self, word: &str, results: &mut Vec<MorphAnalysis>) {
        if !word.ends_with(['л', 'р', 'з', 'т']) {
            return;
        }
        for (base, marker) in self.voice_bases(word) {
            let Some(outer @ (Voice::Causative | Voice::Passive)) = marker else {
                continue;
            };
            let features = Features {
                voice: Some(outer),
                ..Features::default()
            };
            let start = results.len();
            self.try_inner_voices(word, base, outer, &features, results);
            if results.len() > start {
                let vowel = word[base.len()..].starts_with(phonology::is_vowel);
                self.push_voice_base(base, vowel, &features, results);
            }
        }
    }

    pub(super) fn try_inner_voices(
        &self,
        outer_stem: &str,
        stem: &str,
        outer: Voice,
        features: &Features,
        results: &mut Vec<MorphAnalysis>,
    ) {
        if !can_have_inner_voice(stem, outer == Voice::Causative) {
            return;
        }
        // Parse inwards. Interior causatives can repeat if either adjacent
        // derived stem is attested, as in жой-ғыз-дыр-ыл.
        let mut pending = vec![(stem, 0, self.lexicon.has_verb(outer_stem))];
        let mut seen = HashSet::new();
        while let Some((surface, causatives, outer_attested)) = pending.pop() {
            let before_causative = outer == Voice::Causative || causatives > 0;
            let known = self.lexicon.has_verb(surface);
            if before_causative && !known && !outer_attested {
                continue;
            }
            for (root, marker) in self.voice_bases(surface) {
                let Some(marker) = marker else { continue };
                let count = match marker {
                    Voice::Causative => causatives + 1,
                    Voice::Reflexive | Voice::Collective if before_causative && known => causatives,
                    _ => continue,
                };
                let vowel = surface[root.len()..].starts_with(phonology::is_vowel);
                let start = results.len();
                self.push_voice_base(root, vowel, features, results);
                for r in &mut results[start..] {
                    if marker != Voice::Causative {
                        r.features.inner_voices.push(marker);
                    }
                    r.features
                        .inner_voices
                        .extend(std::iter::repeat_n(Voice::Causative, count));
                    // Keep a direct lexical reading such as жаздыр + Passive first.
                    r.score = 0.35;
                }
                if marker == Voice::Causative
                    && can_have_inner_voice(root, true)
                    && seen.insert((root.len(), count, known))
                {
                    pending.push((root, count, known));
                }
            }
        }
    }
}
