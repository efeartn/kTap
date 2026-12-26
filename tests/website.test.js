'use strict';

const { test } = require('node:test');
const assert = require('node:assert/strict');
const { readFileSync, existsSync } = require('node:fs');
const path = require('node:path');
const parse = require('../docs/dsl.js');
const docs = path.join(__dirname, '..', 'docs');
const html = readFileSync(path.join(docs, 'index.html'), 'utf8');

test('every sample produces its expected nominal duration', () => {
  const templates = Array.from(
    html.matchAll(/data-dsl=(?:"([^"]+)"|'([^']+)')/g),
    match => match[1] ?? match[2]
  );
  assert.deepEqual(templates.map(sample => parse(sample).totalMs), [375, 305, 460, 230, 265]);
});

test('Type text supports quoted arrows, escapes, and validates limits', () => {
  const parsed = parse('Type "a -> b\\n\\"ok\\"" (delay 20ms) -> Press Enter');
  assert.equal(parsed.steps.length, 2);
  assert.equal(parsed.steps[0].kind, 'TYPE');
  assert.equal(parsed.steps[0].ops, 11);
  assert.equal(parsed.totalMs, 245);
  assert.equal(parse('Type "Hello"').totalMs, 75);
  for (const expression of [
    'Type ""',
    'Type "unterminated',
    'Type "bad\\x"',
    'Type "ok" (delay 5001ms)',
    `Type "${'a'.repeat(501)}"`
  ]) assert.throws(() => parse(expression), Error, expression);
});

test('key shorthand, click variants and nested timing match kTap', () => {
  const result = parse('1 -> Press [Ctrl+C] -> KeyDown [Shift] -> KeyUp [Shift] -> Repeat 2 { DoubleClick Right -> MouseDown -> Button   Up }');
  assert.equal(result.steps[0].kind, 'KEY');
  assert.equal(result.steps[1].title, 'Press [Ctrl+C]');
  assert.equal(result.totalMs, 230);
  assert.equal(parse('DoubleClick Right at (80, 20) (hold 120ms)').totalMs, 280);
  assert.equal(parse('Scroll left 3').steps[0].meta, 'Horizontal');
  assert.equal(parse('Wait 3600s').totalMs, 3600000);
});

test('reject invalid recipes before enabling the CLI copy action', () => {
  for (const expression of [
    'Press Unknown', 'Ctrl+control', 'Ctrl+Alt+Shift+Win+S', 'Wait 3601s',
    'Wait 30ms ±600001ms', 'Click (hold 60001ms)', 'Move (32768, 5)',
    'Scroll 0', 'Scroll -1001', 'Repeat 0 { Click }', 'Click }', 'Repeat 2 {'
  ]) assert.throws(() => parse(expression), Error, expression);
});

test('navigation anchors and local site files resolve', () => {
  const ids = Array.from(html.matchAll(/\bid="([^"]+)"/g), m => m[1]);
  assert.equal(ids.length, new Set(ids).size);
  for (const [, id] of html.matchAll(/href="#([^"]+)"/g)) assert.ok(ids.includes(id), id);
  const app = readFileSync(path.join(docs, 'app.js'), 'utf8');
  for (const [, file] of (html + app).matchAll(/(?:src: '|src="|href=")([\w./-]+\.(?:js|css|png))/g)) {
    assert.ok(existsSync(path.join(docs, file)), file);
  }
});
