import unittest

from kaz_morph import Analyzer, MorphResult


FIELDS = (
    "lemma", "pos", "case", "number", "possession", "tense", "verb_form",
    "mood", "voice", "person", "negation", "score",
)


def fields(readings):
    return [tuple(getattr(r, name) for name in FIELDS) for r in readings]


class ContextTests(unittest.TestCase):
    def test_derived_lemma_keeps_case_and_ordered_steps(self):
        analyzer = Analyzer.full()
        r = analyzer.analyze("жұмыссыздықтың")[0]
        self.assertEqual((r.lemma, r.pos, r.case), ("жұмыссыздық", "Noun", "Genitive"))
        self.assertEqual((r.derivation.base, r.derivation.suffix), ("жұмыссыз", "дық"))
        self.assertEqual([(d.base, d.suffix) for d in r.derivation_steps],
                         [("жұмыс", "сыз"), ("жұмыссыз", "дық")])
        self.assertEqual(analyzer.analyze("сіз")[0].derivation_steps, [])

    def test_voice_chain_keeps_the_outer_voice_and_lexical_reading(self):
        analyzer = Analyzer.full()
        readings = analyzer.analyze("жаздырылды")
        self.assertEqual((readings[0].lemma, readings[0].voices), ("жаздыр", ["Passive"]))
        chain = next(r for r in readings if r.lemma == "жаз" and len(r.voices) == 2)
        self.assertEqual((chain.voice, chain.voices), ("Passive", ["Causative", "Passive"]))
        self.assertEqual(analyzer.analyze("жуынды")[0].voices, ["Reflexive"])
        self.assertEqual(analyzer.analyze("келетін")[0].voices, [])

    def test_nonfinite_forms_and_nominal_case(self):
        analyzer = Analyzer.full()
        for word, form, case in [
            ("келетін", "HabitualParticiple", None),
            ("келудің", "VerbalNoun", "Genitive"),
        ]:
            with self.subTest(word=word):
                reading = analyzer.analyze(word)[0]
                self.assertEqual(
                    (reading.lemma, reading.pos, reading.verb_form, reading.case),
                    ("кел", "Verb", form, case),
                )

    def test_agent_noun_exposes_its_base_and_suffix(self):
        analyzer = Analyzer.full()
        readings, punctuation = analyzer.analyze_tokens(["жұмысшыға", "."])
        noun = next(r for r in readings if r.pos == "Noun")
        self.assertEqual((noun.lemma, noun.case), ("жұмысшы", "Dative"))
        self.assertEqual((noun.derivation.base, noun.derivation.suffix), ("жұмыс", "шы"))
        self.assertEqual(punctuation, [])
        self.assertIsNone(analyzer.analyze("үшін")[0].derivation)

    def test_dictionary_selection(self):
        analyzer = Analyzer()
        self.assertEqual(Analyzer.small().analyze("тілші"), [])
        self.assertEqual(analyzer.analyze("тілші")[0].lemma, "тілші")
        self.assertEqual(fields(analyzer.analyze("тілші")), fields(Analyzer.full().analyze("тілші")))
        self.assertEqual(analyzer.analyze("кеше")[0].pos, "Adverb")

    def test_contextual_order(self):
        analyzer = Analyzer()
        isolated = analyzer.analyze("алды")
        self.assertEqual(isolated[0].pos, "Noun")
        left, following, punctuation = analyzer.analyze_tokens(("жазып", "алды", "."))
        self.assertEqual(fields(left), fields(analyzer.analyze("жазып")))
        self.assertEqual(punctuation, [])
        self.assertIsInstance(following[0], MorphResult)
        self.assertEqual((following[0].lemma, following[0].tense), ("ал", "PastDefinite"))
        self.assertCountEqual(fields(following), fields(isolated))

    def test_ranking_preserves_word_scores(self):
        a = Analyzer()
        isolated = a.analyze("мен")
        _, conjunction, _ = a.analyze_tokens(["күн", "мен", "түн"])
        self.assertEqual(conjunction[0].pos, "Conjunction")
        self.assertLess(conjunction[0].score, isolated[0].score)
        self.assertCountEqual(fields(conjunction), fields(isolated))
        date = a.analyze_tokens(["2007", "жылы", "мен", "мектепке", "бардым"])
        self.assertEqual((date[1][0].lemma, date[2][0].pos), ("жыл", "Pronoun"))

    def test_request_keeps_both_readings_of_keshe(self):
        a = Analyzer()
        yesterday = a.analyze("кеше")
        self.assertEqual(yesterday[0].pos, "Adverb")
        request = a.analyze_tokens(["Кеше", "гөр"])[0]
        self.assertEqual((request[0].lemma, request[0].verb_form), ("кеш", "Converb"))
        self.assertCountEqual(fields(request), fields(yesterday))

    def test_boundaries_and_participles(self):
        analyzer = Analyzer.full()
        self.assertEqual(analyzer.analyze_tokens([]), [])
        cases = (
            ["сақталып", "қалған"],
            ["жазып", ",", "алды"],
            ["жазып", "xyz", "алды"],
        )
        for tokens in cases:
            with self.subTest(tokens=tokens):
                self.assertEqual(
                    [fields(rs) for rs in analyzer.analyze_tokens(tokens)],
                    [fields(analyzer.analyze(t)) for t in tokens],
                )
        readings = Analyzer().analyze_tokens(["оқымаймын"])[0]
        negative = next(r for r in readings if r.lemma == "оқы")
        self.assertEqual(
            (negative.person, negative.number, negative.negation),
            ("First", "Singular", True),
        )

    def test_rejects_invalid_tokens(self):
        analyzer = Analyzer()
        for value in ("алды", ["алды", 1], None):
            with self.subTest(value=value), self.assertRaises(TypeError):
                analyzer.analyze_tokens(value)


if __name__ == "__main__":
    unittest.main()
