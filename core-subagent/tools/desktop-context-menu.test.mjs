import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { runInNewContext } from 'node:vm';
import ts from 'typescript';
import { contextMenuContractTarget, desktopContextMenu } from './desktop-context-menu.mjs';
import { primaryPath } from './desktop-window.mjs';

const read = path => readFileSync(new URL('../' + path, import.meta.url), 'utf8');

test('primary WebView edit menu uses the pinned Electron order and localized roles', () => {
  const original = read('upstream/adapters/' + primaryPath);
  const source = ts.createSourceFile(primaryPath, original, ts.ScriptTarget.Latest, true);
  let callback;
  function visit(node) {
    if (ts.isCallExpression(node) && node.expression.getText(source) === 'window.webContents.on'
        && node.arguments[0]?.getText(source) === "'context-menu'") callback = node.arguments[1].getText(source);
    ts.forEachChild(node, visit);
  }
  visit(source);
  const output = desktopContextMenu(original);
  assert.equal(output, read(contextMenuContractTarget));
  assert.throws(() => desktopContextMenu(original.replace("{ role: 'redo', enabled: editFlags.canRedo }", "{ role: 'undo', enabled: editFlags.canUndo }")), /behavior changed/);
  const template = [];
  const typescript = ts.transpileModule(`const handler = ${callback}`, { compilerOptions: { target: ts.ScriptTarget.ES2022 } }).outputText;
  const messages = Object.fromEntries(['undo', 'redo', 'cut', 'copy', 'paste', 'selectAll'].map(role => [role, `Label ${role}`]));
  const context = {
    Menu: { buildFromTemplate: rows => ({ popup: () => template.push(...rows) }) },
    currentDesktopLocale: () => ({ messages }), process: { platform: 'win32' }, window: {},
  };
  const handler = runInNewContext(typescript + '\nhandler', context);
  function assertMode(editable, selectionText, list) {
    template.length = 0;
    handler(undefined, { isEditable: editable, selectionText, editFlags: { canUndo: false, canCopy: true } });
    const sequence = template.map(item => item.role ?? null);
    const rows = list ? output.match(new RegExp(`const ${list}: [^\\n]+\\n([\\s\\S]*?)\\n\\];`))[1] : '';
    const rustOrder = Array.from(rows.matchAll(/MenuEntry::(?:Command\(MenuRole::(\w+)\)|Separator)/g), ([, role]) =>
      role ? role[0].toLowerCase() + role.slice(1) : null);
    assert.deepEqual(sequence, rustOrder);
    for (const { role, label, accelerator } of template) {
      assert.equal(accelerator, '');
      if (role) {
        assert.equal(label, messages[role]);
        assert.match(output, new RegExp(`=> messages\\.${role},`));
      }
    }
  }
  assertMode(true, '', 'EDITABLE');
  assertMode(false, 'selected', 'SELECTED');
  assertMode(false, '', null);
});
