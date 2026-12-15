import { expect, it } from 'vitest';
import { parsePatch, applyHunks, PatchParseError } from './native-fs-patch.js';

it('retains UTF-16 path, content, and error details through the native API', () => {
  const path='a\ud800', removed='\udfff', inserted='new\ud800';
  const [update]=parsePatch(['*** Begin Patch','*** Update File: '+path,'-'+removed,'+'+inserted,'*** End Patch'].join('\r\r\n'));
  expect(update.path).toBe(path);
  expect(applyHunks(removed+'\n',update.hunks)).toEqual({ok:true,after:inserted+'\n'});
  expect(applyHunks('other\n',update.hunks).failure.pattern).toEqual([removed]);
  let error;
  try { parsePatch('*** Begin Patch\n*** Update File: '+path+'\n*** End Patch'); }
  catch (e) { error=e; }
  expect(error).toBeInstanceOf(PatchParseError);
  expect(error.reason).toBe("Update for '"+path+"' requires at least one hunk");
});

it('checks exact matches across the entire suffix before trying a folded candidate', () => {
  const [update]=parsePatch('*** Begin Patch\n*** Update File: x\n-a-b\n+chosen\n*** End Patch');
  expect(applyHunks('a\u2014b\na-b\n',update.hunks)).toEqual({ok:true,after:'a\u2014b\nchosen\n'});
});

it('retains stable order when an EOF match overlaps a previous replacement', () => {
  const [update]=parsePatch('*** Begin Patch\n*** Update File: x\n-b\n+one\n@@\n-b\n+two\n*** End of File\n*** End Patch');
  expect(applyHunks('a\nb\n',update.hunks)).toEqual({ok:true,after:'a\none\n'});
});
