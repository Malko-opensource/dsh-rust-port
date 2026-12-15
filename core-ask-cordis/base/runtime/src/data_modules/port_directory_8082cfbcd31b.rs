use crate::data_values::Declaration as D;

pub static DECLARATIONS: &[(&str, bool, bool, D)] = &[
    ("PREPARE_DIRECTORY", true, false, D::Text("\u{a}import fs from 'node:fs/promises';\u{a}import path from 'node:path';\u{a}async function main() {\u{a}  const [root, destination] = process.argv.slice(1);\u{a}  await fs.mkdir(path.dirname(root), { recursive: true });\u{a}  let created = false;\u{a}  try {\u{a}    await fs.mkdir(root);\u{a}    created = true;\u{a}  } catch (error) {\u{a}    if (error.code !== 'EEXIST' || !(await fs.stat(root)).isDirectory()) throw error;\u{a}  }\u{a}  if (created) await fs.writeFile(path.join(root, '.gitignore'), '*\\n', { flag: 'wx' });\u{a}  await fs.mkdir(path.dirname(destination), { recursive: true });\u{a}  await fs.mkdir(destination);\u{a}}\u{a}main().catch(error => { console.error(error.message); process.exitCode = 1; });\u{a}")),
];
