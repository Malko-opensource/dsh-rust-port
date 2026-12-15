import { createHash } from 'node:crypto';
import ts from 'typescript';
import { rustString } from './contracts.mjs';

export const platformMetadataSource = 'packages/account/deepseek-account/src/client-metadata.ts';
export const platformMetadataTarget = 'runtime/src/platform_client_metadata.rs';

const supported = new Map([
  ['mergePlatformCookies', '76cc780450ff249d125766badde43d464a3eceeb1c9d62e71389f6d2484a9f1c'],
  ['desktopClientHeaders', 'e39594808a9eb22d828acfd2d0c66682b0fc0857b01d19a15ac5f3be7ae42f06'],
  ['platformClientHeaders', '7a1fe51c9b9ef261443cf0796539574693c56f10d9cdafd196497a00cb98b33b'],
  ['platformWireLocale', 'fdf5429d1d470cf80af4325594985dfd18fb44ecde262162a544f2c987ffd9ea'],
]);

function literals(node) {
  const values = [];
  function visit(n) {
    if (ts.isStringLiteral(n)) values.push(n.text);
    ts.forEachChild(n, visit);
  }
  visit(node);
  return values;
}

export function platformMetadataContract(source) {
  const tree = ts.createSourceFile(platformMetadataSource, source.toString(), ts.ScriptTarget.Latest, true);
  if (tree.parseDiagnostics.length) throw Error('Invalid Platform client metadata');
  const printer = ts.createPrinter({ removeComments: true, newLine: ts.NewLineKind.LineFeed });
  const functions = new Map();
  for (const node of tree.statements) {
    if (ts.isImportDeclaration(node) && node.importClause?.isTypeOnly) continue;
    const name = ts.isFunctionDeclaration(node) && node.name?.text;
    if (!supported.has(name) || functions.has(name)) throw Error('Unsupported Platform metadata declaration: ' + name);
    const digest = createHash('sha256').update(printer.printNode(ts.EmitHint.Unspecified, node, tree)).digest('hex');
    if (digest !== supported.get(name)) throw Error('Platform metadata behavior changed: ' + name);
    functions.set(name, node);
  }
  if (functions.size !== supported.size) throw Error('Missing Platform metadata function');
  const [platformKey, , windows, mac] = literals(functions.get('desktopClientHeaders').body).map(rustString);
  const [bundleKey, emptyBundle, , web, versionKey, localeKey, offsetKey] = literals(functions.get('platformClientHeaders').body).map(rustString);
  const [zh, chinese, english] = literals(functions.get('platformWireLocale').body).map(rustString);
  const [separator, assign] = literals(functions.get('mergePlatformCookies').body);
  return `// Generated from the pinned Platform metadata and cookie functions.
use crate::{js_text, wire::WireText};
use indexmap::IndexMap;
use std::borrow::Cow;

#[derive(Clone, Copy, Eq, PartialEq)]
pub enum DesktopPlatform {
    Windows,
    MacOs,
}

pub fn desktop_client_headers(platform: Option<DesktopPlatform>) -> Option<(&'static str, &'static str)> {
    platform.map(|platform| (${platformKey}, match platform {
        DesktopPlatform::Windows => ${windows},
        DesktopPlatform::MacOs => ${mac},
    }))
}

pub fn platform_wire_locale(locale: &str) -> &'static str {
    let language = locale.split(['-', '_']).next().unwrap_or_default();
    if language.eq_ignore_ascii_case(${zh}) { ${chinese} } else { ${english} }
}

pub fn platform_client_headers<'a>(
    platform: Option<DesktopPlatform>, version: &'a str, locale: &str, offset_seconds: i32,
) -> [(&'static str, Cow<'a, str>); 5] {
    let (platform_key, platform_value) = desktop_client_headers(platform).unwrap_or((${platformKey}, ${web}));
    [
        (${bundleKey}, Cow::Borrowed(${emptyBundle})),
        (platform_key, Cow::Borrowed(platform_value)),
        (${versionKey}, Cow::Borrowed(version)),
        (${localeKey}, Cow::Borrowed(platform_wire_locale(locale))),
        (${offsetKey}, Cow::Owned(offset_seconds.to_string())),
    ]
}

pub fn merge_platform_cookies(base: &WireText, deployment: &WireText) -> WireText {
    const SEPARATOR: u16 = ${separator.charCodeAt(0)};
    const ASSIGN: u16 = ${assign.charCodeAt(0)};
    let mut cookies = IndexMap::new();
    for header in [base, deployment] {
        for pair in header.0.split(|&unit| unit == SEPARATOR) {
            if let Some(index) = pair.iter().position(|&unit| unit == ASSIGN).filter(|&index| index > 0) {
                cookies.insert(js_text::trim(&pair[..index]), js_text::trim(&pair[index + 1..]));
            }
        }
    }
    let mut result = Vec::new();
    for (index, (name, value)) in cookies.into_iter().enumerate() {
        if index > 0 {
            result.extend_from_slice(&[SEPARATOR, u16::from(b' ')]);
        }
        result.extend_from_slice(name);
        result.push(ASSIGN);
        result.extend_from_slice(value);
    }
    WireText(result)
}
`;
}
