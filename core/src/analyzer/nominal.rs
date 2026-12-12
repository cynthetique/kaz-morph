use super::noun::{case_fits, noun_harmony, plural_initial, vowel_final};
use super::Analyzer;
use crate::lexicon::CARDINALS;
use crate::phonology::{self, ConsonantClass, VowelGroup};
use crate::types::{Case, Features, MorphAnalysis, Number, Pos, Possession, VerbForm};

/// The endings stripped from a substantivized word, in surface order.
#[derive(Clone, Copy, Default)]
pub(super) struct Declension<'a> {
    pub(super) plural: &'a str,
    pub(super) possessive: (Option<Possession>, &'a str),
    pub(super) case: (Option<Case>, &'a str),
}

impl Declension<'_> {
    pub(super) fn is_bare(self) -> bool {
        self.plural.is_empty() && self.possessive.0.is_none() && self.case.0.is_none()
    }

    pub(super) fn required_harmony(self) -> Option<VowelGroup> {
        let case_ending = if self.case.0 == Some(Case::Instrumental) {
            ""
        } else {
            self.case.1
        };
        [self.plural, self.possessive.1, case_ending]
            .into_iter()
            .find_map(phonology::vowel_group)
    }

    pub(super) fn features(self) -> Features {
        Features {
            number: (!self.plural.is_empty()).then_some(Number::Plural),
            possession: self.possessive.0,
            case: self.case.0,
            ..Features::default()
        }
    }

    pub(super) fn fits(self, base: &str, harmony: Option<VowelGroup>) -> bool {
        let (poss, poss_ending) = self.possessive;
        let (case, case_ending) = self.case;
        let agrees =
            |ending: &str| phonology::vowel_group(ending).is_none_or(|g| Some(g) == harmony);
        let stem = if self.plural.is_empty() {
            base
        } else {
            if !plural_initial(base).is_some_and(|c| self.plural.starts_with(c))
                || !agrees(self.plural)
            {
                return false;
            }
            self.plural
        };
        if poss.is_some()
            && (vowel_final(stem) != poss_ending.starts_with(['м', 'ң', 'с'])
                || poss_ending.contains(['ұ', 'ү'])
                || !agrees(poss_ending))
        {
            return false;
        }
        let Some(c) = case else { return true };
        if c != Case::Instrumental && !agrees(case_ending) {
            return false;
        }
        if poss.is_some() {
            case_fits(poss_ending, case_ending, case, false)
        } else {
            plain_case_fits(stem, case_ending, c)
        }
    }
}

impl Analyzer {
    pub(super) fn try_pronoun_or_numeral(
        &self,
        lemma: &str,
        endings: Declension<'_>,
        results: &mut Vec<MorphAnalysis>,
    ) {
        let poss = endings.possessive.0;
        if endings.is_bare() {
            return; // Direct lexicon lookup handles the bare form.
        }
        let pos = if matches!(lemma, "кім" | "не" | "ешкім" | "әркім" | "өз") {
            Pos::Pronoun
        } else if CARDINALS.contains(&lemma) && (poss.is_none() || lemma == "бір") {
            Pos::Numeral
        } else {
            return;
        };
        if !self
            .lexicon
            .lookup(lemma)
            .is_some_and(|entries| entries.iter().any(|e| e.pos == pos))
            || !endings.fits(lemma, noun_harmony(lemma))
        {
            return;
        }
        let mut features = endings.features();
        if lemma == "өз" {
            let Some(person) = poss else { return };
            features.possession = Some(match (endings.plural.is_empty(), person) {
                (true, _) | (false, Possession::P1Pl) => person,
                (false, Possession::P2Sg) => Possession::P2Pl,
                (false, Possession::P2SgFormal) => Possession::P2PlFormal,
                (false, Possession::P3Sg) => Possession::P3Pl,
                _ => return,
            });
        }
        results.push(MorphAnalysis {
            lemma: lemma.to_owned(),
            pos,
            features,
            derivation: None,
            score: 0.35,
        });
    }
}

pub(super) fn append_verbs(results: &mut Vec<MorphAnalysis>, verbs: Vec<MorphAnalysis>) {
    let preceding = results.len();
    for mut verb in verbs {
        // Keep bare verbal nouns and their dative complements at their established rank.
        // Other endings are also productive on lexical nouns such as оқу 'education'.
        let f = &verb.features;
        let declined_action_noun = f.verb_form == Some(VerbForm::VerbalNoun)
            && (f.possession.is_some()
                || f.number.is_some()
                || !matches!(f.case, None | Some(Case::Dative)));
        // қанат-ы-н ‘its wing’ and қан-а-тын have different case boundaries.
        // Keep the nominal reading first until context can settle the ambiguity.
        let competing = results[..preceding].iter().filter(|r| {
            matches!(r.pos, Pos::Conjunction | Pos::Postposition)
                || (r.pos == Pos::Noun
                    && (declined_action_noun
                        || (r.features.case.is_some() && r.features.case != f.case)))
        });
        if let Some(score) = competing.map(|r| r.score).max_by(f32::total_cmp) {
            verb.score = verb.score.min(score);
        }
        results.push(verb);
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
