/// Part of speech.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Pos {
    Noun,
    Verb,
    Adjective,
    Adverb,
    Pronoun,
    Numeral,
    Conjunction,
    Postposition,
    Particle,
    Interjection,
}

/// Grammatical case (7 cases in Kazakh).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Case {
    Nominative,   // атау
    Genitive,     // ілік
    Dative,       // барыс
    Accusative,   // табыс
    Locative,     // жатыс
    Ablative,     // шығыс
    Instrumental, // көмектес
}

/// Grammatical number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Number {
    Singular,
    Plural,
}

/// Possessive agreement (8 forms).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Possession {
    P1Sg,       // менің — мой
    P2Sg,       // сенің — твой
    P2SgFormal, // сіздің — Ваш
    P3Sg,       // оның — его/её
    P1Pl,       // біздің — наш
    P2Pl,       // сендердің — ваш
    P2PlFormal, // сіздердің — Ваш (мн.)
    P3Pl,       // олардың — их
}

/// Person (verb conjugation).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Person {
    First,
    Second,
    SecondFormal,
    Third,
}

/// Tense and mood.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tense {
    PastDefinite,      // барды
    PastNarrative,     // барған
    PastTransitional,  // барыпсың
    PresentDefinite,   // барады
    PresentProgressive,// барда
    FutureIndefinite,  // барар
    FutureGoal,        // бармақ
    Imperative,        // бар!
}

/// Nonfinite form of a verb.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VerbForm {
    PastParticiple,
    Converb,           // барып, сөйлеп
    VerbalNoun,        // бару, келуге
    HabitualParticiple, // келетін, сөйлейтін
}

/// Grammatical mood expressed by an explicit marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Mood {
    Conditional, // барса
}

/// Verbal voice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Voice {
    Reflexive,  // -н-  тарану
    Passive,    // -л-  жазылу
    Collective, // -с-  табысу
    Causative,  // -тыр-/-гіз-  барғызу
}

/// Morphological features bundle.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Features {
    pub number: Option<Number>,
    pub case: Option<Case>,
    pub possession: Option<Possession>,
    pub person: Option<Person>,
    pub tense: Option<Tense>,
    pub verb_form: Option<VerbForm>,
    pub mood: Option<Mood>,
    /// Outermost voice marker.
    pub voice: Option<Voice>,
    /// Markers between the root and the outermost voice, in surface order.
    pub inner_voices: Vec<Voice>,
    pub negation: bool,
}

impl Features {
    /// All voice markers in order from the lexical stem outwards.
    pub fn voices(&self) -> impl Iterator<Item = Voice> + '_ {
        self.inner_voices.iter().copied().chain(self.voice)
    }
}

/// Result of morphological analysis.
#[derive(Debug, Clone, PartialEq)]
pub struct MorphAnalysis {
    pub lemma: String,
    pub pos: Pos,
    pub features: Features,
    /// The last word-forming step of a derived lemma.
    pub derivation: Option<Derivation>,
    /// Word-level ranking weight. Context may promote a lower-scored reading.
    pub score: f32,
}

/// A word-forming step, e.g. жұмыс + шы in жұмысшыға.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Derivation {
    pub base: String,
    pub suffix: &'static str,
    /// How the immediate base was formed, when it is itself a derived word.
    pub parent: Option<Box<Derivation>>,
}

impl MorphAnalysis {
    /// Word-forming steps from the root towards the lemma, before inflection.
    pub fn derivation_steps(&self) -> impl Iterator<Item = &Derivation> {
        let last = self.derivation.as_ref();
        let mut parents: Vec<_> =
            std::iter::successors(last.and_then(|d| d.parent.as_deref()), |d| {
                d.parent.as_deref()
            })
            .collect();
        parents.reverse();
        parents.into_iter().chain(last)
    }
}
