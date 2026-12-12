import * as r from './lifted-repeat.ts'
const cap = (f) => { try { return f() } catch (e) { return 'ERR ' + e.message } }
console.log(JSON.stringify({
  gentle: r.GENTLE_REMINDER,
  detailed: r.detailedReminder('read_file', 5, '{"a":1}'),
  canon: r.canonicalize({b: [ {d: 1, c: 2} ], a: 'x', 'é': 1, 'Z': null}),
  preview: [r.previewArguments('x'.repeat(20), 10), r.previewArguments('😀'.repeat(6), 5), r.previewArguments('abc', 10)],
  thresholds: [cap(() => r.validateThresholds([3,5,8])), cap(() => r.validateThresholds([])), cap(() => r.validateThresholds([5,3])), cap(() => r.validateThresholds([0])), cap(() => r.validateThresholds([1.5]))],
  wildcard: [r.wildcardToRegExp('mcp__*').test('mcp__x'), r.wildcardToRegExp('a.b').test('axb'), r.wildcardToRegExp('read').test('read_file')],
}))
