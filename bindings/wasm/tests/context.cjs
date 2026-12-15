const assert = require('node:assert/strict');
const test = require('node:test');
const { Analyzer } = require(process.env.KAZ_MORPH_WASM_PKG || '../pkg');

test('agent nouns retain their lemma and case', (t) => {
    const analyzer = Analyzer.full();
    t.after(() => analyzer.free());
    const [readings] = analyzer.analyzeTokens(['жұмысшыға']);
    const noun = readings.find(r => r.pos === 'Noun');
    assert.equal(noun.lemma, 'жұмысшы');
    assert.equal(noun.case, 'Dative');
    assert.deepEqual(noun.derivation, { base: 'жұмыс', suffix: 'шы' });
    assert.equal(Object.hasOwn(analyzer.analyze('үшін')[0], 'derivation'), false);
});

test('context promotes an existing reading and keeps token positions', (t) => {
    const analyzer = Analyzer.full();
    t.after(() => analyzer.free());

    const isolated = analyzer.analyze('алды');
    const auxiliary = isolated.find(r => r.lemma === 'ал' && r.tense === 'PastDefinite');
    assert.ok(auxiliary);
    assert.equal(isolated[0].pos, 'Noun');
    assert.deepEqual(analyzer.analyzeTokens(['жазып', 'алды', '.']), [
        analyzer.analyze('жазып'),
        [auxiliary, ...isolated.filter(r => r !== auxiliary)],
        [],
    ]);
    assert.deepEqual(analyzer.analyzeTokens([]), []);
    for (const tokens of [['жазып', ',', 'алды'], ['сақталып', 'қалған']]) {
        assert.deepEqual(analyzer.analyzeTokens(tokens), tokens.map(word => analyzer.analyze(word)));
    }
});

test('the default dictionary matches full() and small() keeps the former vocabulary', (t) => {
    const analyzer = new Analyzer();
    const small = Analyzer.small();
    const full = Analyzer.full();
    t.after(() => { analyzer.free(); small.free(); full.free(); });
    const noun = r => r.lemma === 'сарапшы' && r.pos === 'Noun';
    assert.equal(small.analyzeTokens(['сарапшы'])[0].some(noun), false);
    assert.equal(full.analyzeTokens(['сарапшы'])[0].some(noun), true);
    assert.deepEqual(analyzer.analyze('сарапшы'), full.analyze('сарапшы'));
    assert.equal(analyzer.analyze('кеше')[0].pos, 'Adverb');
});

test('analyzeTokens rejects invalid input without losing the analyzer', (t) => {
    const analyzer = new Analyzer();
    t.after(() => analyzer.free());
    for (const invalid of ['алды', { 0: 'алды', length: 1 }, null, ['алды', 42]]) {
        assert.throws(() => analyzer.analyzeTokens(invalid), TypeError);
    }
    assert.deepEqual(analyzer.analyzeTokens(['жауды']), [analyzer.analyze('жауды')]);
});
