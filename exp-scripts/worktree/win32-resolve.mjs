// Record path.win32.resolve(cwd, path) on this Node for the worktree identity port (drive-relative, UNC, device,
// dots, mixed separators). A relative path on another drive falls back to process.cwd(), recorded as `cwd`.
import path from 'node:path'

const cwds = ['C:\\repo', 'c:\\repo\\sub\\', '\\\\server\\share\\repo', 'C:/repo/x']
const paths = ['C:pool', 'c:pool\\x', 'C:', 'C:.', 'C:..\\up', 'D:pool', 'D:', 'D:\\abs', 'pool', '.\\pool', '..\\pool', '..\\..\\..\\..\\x',
  '\\rooted', '/rooted/x', 'C:\\abs\\.\\y\\..\\z', 'C:\\abs\\', 'a/b\\c', 'a\\\\b', '.worktrees\\feature', '.worktrees/../.worktrees/x',
  '\\\\other\\share', '\\\\other\\share\\x\\..\\..', '\\\\?\\C:\\long\\x', '\\\\.\\PHYSICALDRIVE0', '\\\\.\\C:\\x', '\\\\?\\UNC\\srv\\s\\x', '\\\\server', 'x\\.', 'x\\..', '...', 'a\\...\\b', '', '.']
const out = []
for (const cwd of cwds) for (const p of paths) out.push([cwd, p, path.win32.resolve(cwd, p)])
process.stdout.write(JSON.stringify({ node: process.version, cwd: process.cwd(), cases: out }))
