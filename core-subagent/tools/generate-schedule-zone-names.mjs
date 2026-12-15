import {readFileSync, writeFileSync} from 'node:fs';

const [timeZoneTable, output] = process.argv.slice(2);
if (!timeZoneTable || !output) {
  throw new Error('Provide the bundled tzdb tzname.rs path and the destination TSV.');
}
const names = new Set(['UTC', ...Intl.supportedValuesOf('timeZone')]);
for (const row of readFileSync(timeZoneTable, 'utf8').matchAll(/\(r"([^"]+)", \d+\.\.\d+\)/g)) {
  if (/^[A-Za-z][A-Za-z0-9_+.-]*(?:\/[A-Za-z0-9_+.-]+)+$/.test(row[1])) {
    names.add(row[1]);
  }
}
const rows = [];
for (const name of [...names].sort()) {
  try {
    const canonical = new Intl.DateTimeFormat('en-US', {timeZone: name}).resolvedOptions().timeZone;
    rows.push(`${name.toLowerCase()}\t${canonical}`);
  } catch (error) {
    if (!(error instanceof RangeError)) throw error;
  }
}
writeFileSync(output, `# Node ${process.versions.node} ICU ${process.versions.icu} tz ${process.versions.tz}\n${rows.join('\n')}\n`);
