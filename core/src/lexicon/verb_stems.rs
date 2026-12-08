use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Transitivity {
    Transitive,
    Intransitive,
    Both,
}

#[derive(Debug, Clone)]
pub(super) struct VerbClass {
    pub(super) transitivity: Transitivity,
    pub(super) has_lexical_stem: bool,
    pub(super) regular_passive: bool,
    pub(super) causative: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StemUse {
    BeforeVowel,
    Passive,
}

#[derive(Default, Debug, Clone)]
pub(super) struct VerbStems {
    pub(super) classes: HashMap<String, VerbClass>,
    alternants: HashMap<String, Vec<(String, StemUse)>>,
}

impl VerbStems {
    pub(super) fn extend(&mut self, data: &str) {
        for line in data.lines() {
            let mut fields = line.trim().split('\t');
            let (Some(lemma), Some(surface), Some(class)) =
                (fields.next(), fields.next(), fields.next())
            else {
                continue;
            };
            if lemma.is_empty() || surface.is_empty() || lemma.starts_with('#') {
                continue;
            }
            let transitivity = match class {
                "V-TV" | "V-TV-PASS" | "V-TV-NOPASS" | "V-TV-CAUS" | "V-TV-REFL" => {
                    Transitivity::Transitive
                }
                "V-IV" | "V-IV-REFL" | "V-IV-COOP" => Transitivity::Intransitive,
                _ => continue,
            };
            let info = self.classes.entry(lemma.to_owned()).or_insert(VerbClass {
                transitivity,
                has_lexical_stem: false,
                regular_passive: false,
                causative: false,
            });
            if info.transitivity != transitivity {
                info.transitivity = Transitivity::Both;
            }
            info.has_lexical_stem |= class != "V-TV-PASS";
            info.regular_passive |= matches!(class, "V-TV" | "V-TV-CAUS" | "V-TV-REFL");
            let mut kind = (class == "V-TV-PASS").then_some(StemUse::Passive);
            info.causative |= class == "V-TV-CAUS";
            for flag in fields {
                match flag {
                    "before-vowel" => kind = Some(StemUse::BeforeVowel),
                    "causative" => info.causative = true,
                    _ => {}
                }
            }
            if let Some(kind) = kind {
                if !surface.chars().all(char::is_alphabetic) {
                    continue;
                }
                let forms = self.alternants.entry(surface.to_owned()).or_default();
                if !forms.iter().any(|(l, k)| l == lemma && *k == kind) {
                    forms.push((lemma.to_owned(), kind));
                }
            }
        }
    }

    pub(super) fn variants(&self, surface: &str, kind: StemUse) -> impl Iterator<Item = &str> {
        self.alternants
            .get(surface)
            .into_iter()
            .flatten()
            .filter(move |(_, k)| *k == kind)
            .map(|(lemma, _)| lemma.as_str())
    }
}
