// Port of packages/client/ui-brand-official/src/client/index.ts @ 841f76d: the official DeepSeek Harness occupants, the
// profile-gated sidebar brand slots and the home whale frame layer. Same inject list, slots and ids as the original.
// The original's bundler inlines process.env.DSH_CLIENT_BUILD_PROFILE; where nothing defines it (no `process` in the
// browser), the build is not the official one.
import OfficialBrandMark from '../../projected-ui/packages/client/ui-brand-official/src/client/Brand/OfficialBrandMark.svelte';
import OfficialBrandName from '../../projected-ui/packages/client/ui-brand-official/src/client/Brand/OfficialBrandName.svelte';
import PixelWhale from './PixelWhale.svelte';

export const name = '@deepseek-ai/dsh-client-ui-brand-official';
/** Required services: the UI slot registry, and `theme`, whose owner publishes the `useTheme` prop the whale reads. */
export const inject = ['slots', 'theme'];

/** @returns {string | undefined} the client build profile the bundler defined, if any. */
function buildProfile() {
  try {
    return process.env.DSH_CLIENT_BUILD_PROFILE;
  } catch {
    return undefined;
  }
}

/**
 * Fill official sidebar artwork and frame the blank home with the whale decoration.
 * @param ctx - Client root context.
 */
export function apply(ctx) {
  ctx.slots.inject('conversation.hero.frame', () => ctx.slots.register({
    name: 'conversation.hero.frame',
    id: 'pixel-whale',
  }, PixelWhale));
  if (buildProfile() !== 'official') return;
  ctx.slots.inject('sidebar.brand.mark', () =>
    ctx.slots.inject('sidebar.brand.name', function* () {
      yield ctx.slots.register({ name: 'sidebar.brand.mark' }, OfficialBrandMark);
      yield ctx.slots.register({ name: 'sidebar.brand.name' }, OfficialBrandName);
    }));
}
