import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import test from 'node:test';
import { Analyzer } from 'kaz-morph-wasm';
import init, { Analyzer as WebAnalyzer } from 'kaz-morph-wasm/web';

function checkAnalyzer(AnalyzerClass) {
    const analyzer = new AnalyzerClass();
    try {
        const isolated = analyzer.analyze('мен');
        const [, conjunction] = analyzer.analyzeTokens(['күн', 'мен', 'түн']);
        assert.equal(conjunction[0].pos, 'Conjunction');
        assert.ok(conjunction[0].score < isolated[0].score);
        assert.deepEqual(conjunction[0], isolated.find(r => r.pos === 'Conjunction'));
        const date = analyzer.analyzeTokens(['2007', 'жылы', 'мен', 'мектепке', 'бардым']);
        assert.equal(date[1][0].lemma, 'жыл');
        assert.equal(date[2][0].pos, 'Pronoun');
        const [request] = analyzer.analyzeTokens(['Кеше', 'гөр']);
        assert.equal(analyzer.analyze('кеше')[0].pos, 'Adverb');
        assert.deepEqual([request[0].lemma, request[0].verb_form], ['кеш', 'Converb']);

        const [, readings, punctuation] = analyzer.analyzeTokens(['жазып', 'алды', '.']);
        assert.equal(readings[0].lemma, 'ал');
        assert.equal(readings[0].tense, 'PastDefinite');
        assert.deepEqual(punctuation, []);

        const voiced = analyzer.analyze('жаздырылды');
        assert.equal(voiced[0].lemma, 'жаздыр');
        assert.deepEqual(voiced[0].voices, ['Passive']);
        const chain = voiced.find(r => r.lemma === 'жаз' && r.voices.length === 2);
        assert.equal(chain.voice, 'Passive');
        assert.deepEqual(chain.voices, ['Causative', 'Passive']);
        assert.deepEqual(analyzer.analyze('жуынды')[0].voices, ['Reflexive']);
        assert.deepEqual(analyzer.analyze('келетін')[0].voices, []);

        const [derived] = analyzer.analyze('жұмыссыздықтың');
        assert.deepEqual([derived.lemma, derived.pos, derived.case], ['жұмыссыздық', 'Noun', 'Genitive']);
        assert.deepEqual(derived.derivation, { base: 'жұмыссыз', suffix: 'дық' });
        assert.deepEqual(derived.derivation_steps, [
            { base: 'жұмыс', suffix: 'сыз' },
            { base: 'жұмыссыз', suffix: 'дық' },
        ]);
        assert.deepEqual(analyzer.analyze('сіз')[0].derivation_steps, []);

        for (const [word, form, expectedCase] of [
            ['келетін', 'HabitualParticiple', undefined],
            ['келудің', 'VerbalNoun', 'Genitive'],
        ]) {
            const [r] = analyzer.analyze(word);
            assert.deepEqual([r.lemma, r.pos, r.verb_form, r.case], ['кел', 'Verb', form, expectedCase]);
        }
    } finally {
        analyzer.free();
    }
}

test('Node imports the installed package by name', () => checkAnalyzer(Analyzer));

test('the web module loads its packaged WebAssembly binary', async () => {
    const moduleURL = import.meta.resolve('kaz-morph-wasm/web');
    const bytes = await readFile(new URL('kaz_morph_wasm_bg.wasm', moduleURL));
    await init({ module_or_path: bytes });
    checkAnalyzer(WebAnalyzer);
});
