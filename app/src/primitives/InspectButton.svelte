<script module lang="ts">
export interface InspectButtonProps {
  /** Localized action label. */
  label: string
  /** Open the owning row's inspector record. */
  onClick: () => void
  /** Placement class from the owning row. */
  className?: string | undefined
}
</script>
<script lang="ts">
import clsx from 'clsx';
import { IconInspectOutlineRegular } from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import css from "../ported/packages/client/ui-primitives/src/client/InspectButton.module.css";
import { primaryClick } from "./control-dom.js";
let { label, onClick, className } = $props();
</script>
<button type="button" class={clsx(css.button, className)} onclick={primaryClick(onClick)}><IconInspectOutlineRegular></IconInspectOutlineRegular>{label}</button>
