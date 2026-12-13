// Port of packages/client/ui-action-cards/src/client/registry.ts @ 841f76d: card bodies registered by action kind for
// the shared card frame.
//
// Svelte form of the original's React types:
// - A kind's `Body` is a Svelte component. It receives the frame props (proposal, decision, sessionId, summary,
//   fallback, Folded, act) and `t`, its own namespace's translator. `summary` and `fallback` are snippets the body
//   renders with {@render summary()}; `Folded` is the frame's FoldedText component.
// - A registered body's `render(props, t)` returns `{component, props}`, the Svelte form of the React element the
//   original's `createElement(Body, {...props, t})` returns; the frame mounts it as <component {...props} />.

/** Card bodies by action; the frame renders a dismiss-only fallback for an action without one. */
export class ActionCardRegistry {
  bodies = new Map();
  listeners = new Set();
  /** Current bodies by action; the snapshot changes on every registration change. */
  source = {
    getSnapshot: () => this.bodies,
    subscribe: (listener) => {
      this.listeners.add(listener);
      return () => { this.listeners.delete(listener); };
    },
  };

  /** @param ctx - Context whose effects own registered bodies. */
  constructor(ctx) {
    this.ctx = ctx;
  }

  /**
   * Register one kind's body. The caller holds the returned disposer inside its own `ctx.effect`, so the body lives
   * exactly as long as the plugin that contributed it.
   * @param descriptor - the kind's `action`, `locale` namespace and Svelte `Body`.
   * @returns idempotent disposer.
   * @throws when another body already serves the action.
   */
  register(descriptor) {
    const { action, locale, Body } = descriptor;
    const body = { locale, render: (props, t) => ({ component: Body, props: { ...props, t } }) };
    const dispose = this.ctx.effect(() => {
      if (this.bodies.has(action)) throw new Error(`action-cards: a body for "${action}" is already registered`);
      this.publish(new Map([...this.bodies, [action, body]]));
      return () => {
        const next = new Map(this.bodies);
        next.delete(action);
        this.publish(next);
      };
    }, `action-cards: body ${action}`);
    return () => { void dispose(); };
  }

  publish(bodies) {
    this.bodies = bodies;
    for (const listener of [...this.listeners]) listener();
  }
}
