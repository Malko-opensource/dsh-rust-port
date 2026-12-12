# One-off: writes tools/ui-test/experimental/viewport-sizing.tmp.test.js, the original viewport-sizing spec with its own
# View.tsx mock (a Profiler around importOriginal) aimed at the Svelte View through the bridge, plus the swap mocks of
# client-ui-office-view.test.js. Run from the repo root; delete the generated file afterwards.
import os as _factory_os
# Parent folder of dsh-rust-port and dsh-rust-port-checks, from this file's location; run as text
# (python3 - / exec) it comes from DSH_FACTORY, which the calling shell script sets.
_factory_file = globals().get('__file__')
FACTORY = (_factory_os.path.realpath(_factory_os.path.join(_factory_os.path.dirname(_factory_os.path.abspath(_factory_file)), '../..'))
           if _factory_file and _factory_os.path.isfile(_factory_file) else _factory_os.environ['DSH_FACTORY'])
import re
T='tools/ui-test/experimental/'
O='../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/'
spec=open(f'{FACTORY}/dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/tests/viewport-sizing.client.spec.tsx').read()
view=open(T+'client-ui-office-view.test.js').read()
mocks='\n'.join(l for l in view.split('\n') if l.startswith('vi.mock(') and "client/View.tsx'" not in l)
spec=spec.replace("from '../src/",f"from '{O}src/").replace("from './helpers/",f"from '{O}tests/helpers/")
old=spec[spec.index("vi.mock('../src/client/View.tsx'"):spec.index("afterEach(")]
spec=spec.replace(old,f"""vi.mock('{O}src/client/View.tsx', async () => {{
  const {{ svelteInReact }} = await import('./office-bridge.svelte.js')
  const View = await svelteInReact((await import('../../../app/src/experimental/client-ui-office-frame-forwarding/View.svelte')).default, 'OfficeView')
  return {{ OfficeView: (props) => createElement(Profiler, {{ id: 'office', onRender: commits }}, createElement(View, props)) }}
}})
"""+mocks+"\n\n")
spec=spec.replace("import { act, fireEvent, screen } from '@testing-library/react'",f"import {{ act, fireEvent, screen }} from '{O}../../../node_modules/@testing-library/react'")
spec=spec.replace("// @vitest-environment jsdom","// @vitest-environment jsdom\nawait import('../../../../dsh-rust-port-checks/original-841f76d/scripts/test-dom-environment.ts')",1)
spec=spec.replace("import { Profiler } from 'react'","import { Profiler, createElement } from 'react'")
spec=re.sub(r"^import type .*\n","",spec,flags=re.M)
spec=spec.replace("] as const)","])").replace(" as HTMLElement","").replace("const settled: string[] = []","const settled = []")
open(T+'viewport-sizing.tmp.test.js','w').write(spec)
