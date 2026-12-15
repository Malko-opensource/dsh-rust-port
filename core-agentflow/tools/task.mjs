import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { root } from './convert.mjs';

const ledger = JSON.parse(readFileSync(resolve(root, 'inventory/all-files.json'), 'utf8'));
const path = process.argv[2];
const row = ledger.files.find(item => item.path === path);
if (!row) {
  console.error('usage: npm run task -- <exact upstream path from inventory/all-files.json>');
  process.exitCode = 1;
} else {
  console.log(JSON.stringify({ revision: ledger.revision, ...row,
    review: row.ruleIds.map(id => ({ id, ...ledger.rules[id] }))
  }, null, 2));
}
