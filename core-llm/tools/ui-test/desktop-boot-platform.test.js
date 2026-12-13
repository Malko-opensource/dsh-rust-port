import {afterEach,expect,it,vi} from 'vitest';
import {invoke} from '@tauri-apps/api/core';
import {createDesktopEntry} from '../../app/src/main.js';

vi.mock('@tauri-apps/api/core',async original=>({...await original(),isTauri:()=>true,invoke:vi.fn()}));
afterEach(()=>{vi.unstubAllGlobals();vi.restoreAllMocks();vi.mocked(invoke).mockReset();document.body.replaceChildren();});

it.runIf(process.platform==='win32').each(['darwin','linux','win32'])('selects the primary Tauri bootstrap for %s without an injected bridge',async platform => {
  vi.stubGlobal('__DSH_BOOT_READY__',undefined);
  vi.stubGlobal('__DSH_BOOT__',undefined);
  vi.stubGlobal('__ModuleLoader__',undefined);
  vi.stubGlobal('dshDesktopBoot',undefined);
  const waiting=new Error('native graph fixture stopped');
  vi.mocked(invoke).mockImplementation(async name=>{
    if (name==='shortcuts_platform') return platform;
    if (name==='shell_module_bootstrap') throw waiting;
    throw Error('Unexpected command '+name);
  });
  vi.spyOn(console,'error').mockImplementation(()=>{});
  const container=document.createElement('main'), failed=vi.fn();
  const entry=createDesktopEntry(container);
  try {
    await entry.run(failed);
    expect(vi.mocked(invoke).mock.calls.map(([cmd])=>cmd)).toEqual(platform==='win32' ?
      ['shortcuts_platform'] : ['shortcuts_platform','shell_module_bootstrap']);
    if (platform==='win32') expect(failed.mock.calls[0]?.[0].message).toMatch(/bootstrap facade is missing/);
    else expect(failed).toHaveBeenCalledWith(waiting);
  } finally { await entry.dispose(); }
});
