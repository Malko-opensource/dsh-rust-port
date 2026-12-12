// @vitest-environment jsdom
import {expect,test} from 'vitest';
import {controlRendering} from '../../dsh-rust-port/tools/ui-test/experimental/rendering-clock.js';
test('probe',async()=>{
  const clock=controlRendering();
  const b=document.createElement('textarea');document.body.append(b);b.focus();
  expect(document.activeElement).toBe(b);
  b.disabled=true;
  await new Promise(r=>setTimeout(r,60));
  expect(document.activeElement).toBe(b);
  expect(clock.pending()).toBe(true);
  clock.frame();
  expect(document.activeElement).toBe(document.body);
  clock.restore();
});
