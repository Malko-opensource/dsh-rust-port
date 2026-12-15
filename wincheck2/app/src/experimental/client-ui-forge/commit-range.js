// Port of client-ui-forge/src/commit-range.ts (rangeStart): where a run of consecutive commits starts.

/**
 * Find the first commit of a range in a list ordered oldest first.
 * @returns the range's first commit, 'missing' when an end is not listed or the ends are reversed, or 'not-linear'
 * when a commit of the run does not have the one listed before it as its first parent.
 */
export function rangeStart(commits, range) {
  const first = commits.findIndex(commit => commit.sha === range.from);
  const last = commits.findIndex(commit => commit.sha === range.to);
  const start = commits[first];
  if (start === undefined || last < first) return 'missing';
  for (let index = first + 1; index <= last; index++) {
    if (commits[index]?.parent !== commits[index - 1]?.sha) return 'not-linear';
  }
  return start;
}
