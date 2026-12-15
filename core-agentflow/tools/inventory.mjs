import { execFileSync } from 'node:child_process';
import { parseModule } from './language.mjs';

// Read blobs at the requested revision. Local edits and untracked files are excluded.
function inventory(repo, revision, folders) {
  const git = args => execFileSync('git', ['-C', repo, ...args], { encoding: 'utf8', maxBuffer: 32 * 1024 * 1024 });
  const commit = git(['rev-parse', '--verify', '--end-of-options', revision + '^{commit}']).trim();
  const paths = git(['ls-tree', '-r', '-z', '--name-only', commit, '--', ...folders]).split('\0')
    .filter(path => path.includes('/src/') && path.endsWith('.ts') && !path.endsWith('.d.ts'));
  const modules = paths.map(path => {
    const source = git(['cat-file', 'blob', commit + ':' + path]);
    try {
      const module = parseModule(path, source);
      const exports = [...module.constants, ...module.functions].filter(item => item.exported).map(item => item.name);
      return { path, status: exports.length ? 'supported' : 'no-public-values', exports };
    } catch (error) {
      return { path, status: 'unsupported', diagnostic: error.message };
    }
  });
  return { revision: commit, folders, modules };
}

try {
  const [repo, revision, ...folders] = process.argv.slice(2);
  if (!repo || !revision || !folders.length) throw new Error('usage: npm run inventory -- upstream-repo commit package-directory [...]');
  console.log(JSON.stringify(inventory(repo, revision, folders), null, 2));
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
