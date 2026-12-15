import { createHash } from 'node:crypto';
import ts from 'typescript';
import { primaryPath } from './desktop-window.mjs';
import { rustString } from './contracts.mjs';

export const contextMenuContractTarget = 'desktop/src/main_context_menu_contract.rs';

function menuCallback(tree) {
  const callbacks = [];
  function inspect(node) {
    if (ts.isCallExpression(node) && node.expression.getText(tree) === 'window.webContents.on'
        && node.arguments[0] && ts.isStringLiteral(node.arguments[0]) && node.arguments[0].text === 'context-menu') {
      callbacks.push(node.arguments[1]);
    }
    ts.forEachChild(node, inspect);
  }
  inspect(tree);
  const [callback] = callbacks;
  if (tree.parseDiagnostics.length || callbacks.length !== 1 || !callback || !ts.isArrowFunction(callback)
      || !ts.isBlock(callback.body)) throw Error('Missing pinned main-window context menu');
  const printer = ts.createPrinter({ removeComments: true, newLine: ts.NewLineKind.LineFeed });
  const code = printer.printNode(ts.EmitHint.Unspecified, callback, tree);
  if (createHash('sha256').update(code).digest('hex') !== '09bda14e7c6e12867b40691b9efee4383735356ed94b862c09b91fc57b0c3a9f') {
    throw Error('Pinned main-window context menu behavior changed');
  }
  return callback;
}

function entries(block) {
  const first = block.statements[0];
  return first.expression.arguments.map(entry => {
    const role = entry.properties.find(prop => prop.name.getText() === 'role');
    return role ? role.initializer.text : null;
  });
}

export function desktopContextMenu(source) {
  const tree = ts.createSourceFile(primaryPath, source.toString(), ts.ScriptTarget.Latest, true);
  const callback = menuCallback(tree);
  const branch = callback.body.statements[1];
  const editable = entries(branch.thenStatement);
  const selected = entries(branch.elseStatement.thenStatement);
  const roles = [...new Set([...editable, ...selected].filter(role => role !== null))];
  const variant = role => role[0].toUpperCase() + role.slice(1);
  const rows = list => list.map(role => '    ' + (role === null ? 'MenuEntry::Separator' : `MenuEntry::Command(MenuRole::${variant(role)})`) + ',').join('\n');
  return `// Generated from the pinned main-window edit context menu.
use ported_runtime::desktop_locale::DesktopMessages;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MenuRole {
${roles.map(role => '    ' + variant(role) + ',').join('\n')}
}

impl MenuRole {
    pub(crate) const fn name(self) -> &'static str {
        match self {
${roles.map(role => `            Self::${variant(role)} => ${rustString(role)},`).join('\n')}
        }
    }

    pub(crate) fn caption(self, messages: &DesktopMessages) -> &'static str {
        match self {
${roles.map(role => `            Self::${variant(role)} => messages.${role},`).join('\n')}
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MenuEntry {
    Command(MenuRole),
    Separator,
}

const EDITABLE: &[MenuEntry] = &[
${rows(editable)}
];
const SELECTED: &[MenuEntry] = &[
${rows(selected)}
];

pub(crate) fn entries(editable: bool, has_selection: bool) -> &'static [MenuEntry] {
    if editable {
        EDITABLE
    } else if has_selection {
        SELECTED
    } else {
        &[]
    }
}
`;
}
