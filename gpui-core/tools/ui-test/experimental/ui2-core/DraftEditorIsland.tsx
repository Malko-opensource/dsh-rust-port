// Replay stand-in for the original React DraftEditor (input/editor/DraftEditor.tsx): the original React InputBar the
// editor specs render hosts the product's DraftEditor.svelte (with its ComposerContentEditable.svelte and
// DecoratorPortals.svelte) in a display:contents island, so the specs drive the Svelte editor surface: the root
// binding, editability, the placeholder, the claim hint and the chip faces. The InputBar's scrollRef points at the
// island's scrollport. The `conversation.input.placeholder` chain stays out of the island (React slot output cannot
// cross into Svelte): the placeholder is its fallback text.
import { useLayoutEffect, useRef } from 'react'
import type { ReactNode } from 'react'
// @ts-expect-error -- product Svelte component
import DraftEditorSvelte from '../../../../app/src/composer/input/editor/DraftEditor.svelte'
import { mountIsland } from './svelte-island.svelte.js'

type Island = ReturnType<typeof mountIsland>
const setRef = (ref: unknown, value: unknown): void => {
  if (typeof ref === 'function') ref(value)
  else if (ref !== null && typeof ref === 'object') (ref as { current: unknown }).current = value
}

export function DraftEditor({ scrollRef, renderSlotChain: _chain, ...props }: Record<string, unknown>): ReactNode {
  const host = useRef<HTMLDivElement | null>(null)
  const island = useRef<Island | null>(null)
  useLayoutEffect(() => {
    island.current = mountIsland(DraftEditorSvelte, host.current, { ...props, renderSlotChain: undefined })
    setRef(scrollRef, island.current.props.scrollElement)
    return () => {
      island.current?.destroy()
      island.current = null
      setRef(scrollRef, null)
    }
  }, [])
  useLayoutEffect(() => {
    island.current?.update(props)
    setRef(scrollRef, island.current?.props.scrollElement ?? null)
  })
  return <div ref={host} style={{ display: 'contents' }} />
}
