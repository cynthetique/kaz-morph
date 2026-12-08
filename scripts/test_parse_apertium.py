from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

from parse_apertium import parse_lexc, verb_stems


class VerbStemImport(unittest.TestCase):
    def test_classes_and_conditioned_spellings(self):
        with TemporaryDirectory() as tmp:
            source = Path(tmp) / "sample.lexc"
            source.write_text(
                "оқы:оқы V-TV ;\nоқы:оқы V-IV ;\nоқы:оқы V-TV ;\n"
                "көр:көрін V-TV-PASS ;\nқорық:қор%{y%}қ V-IV ;\n"
                "оқыт:оқыт V-TV ; ! Der/Caus\nкеп:v V-IV ;\n"
                "көр:көрен V-TV-PASS ; ! Err/Orth\nси:си V-IV ; ! Use/MT\n",
                encoding="utf-8",
            )
            self.assertEqual(verb_stems(source), sorted([
                ("оқы","оқы","V-IV"), ("оқы","оқы","V-TV"),
                ("көр","көрін","V-TV-PASS"), ("қорық","қорқ","V-IV","before-vowel"),
                ("оқыт","оқыт","V-TV","causative"), ("кеп","кеп","V-IV"),
            ]))
            self.assertEqual(parse_lexc(source).count(("оқы","Verb")), 1)


if __name__ == "__main__":
    unittest.main()
