// Replay stand-in for the original React DecoratorPortals (input/editor/DecoratorPortals.tsx): the ported chip nodes'
// faces are Svelte descriptors, which the product's decorator loop (decorator-mounts.svelte.js) mounts into their
// host elements, as the product's DecoratorPortals.svelte does inside the original React InputBar the replay renders.
import { useLayoutEffect } from 'react'
import type { ReactNode } from 'react'
import type { LexicalEditor } from 'lexical'
// @ts-expect-error -- product JS module
import { mountDecorators } from '../../../../app/src/composer/input/editor/decorator-mounts.svelte.js'

export function DecoratorPortals({ editor }: { readonly editor: LexicalEditor | null }): ReactNode {
  useLayoutEffect(() => (editor === null ? undefined : mountDecorators(editor)), [editor])
  return null
}
