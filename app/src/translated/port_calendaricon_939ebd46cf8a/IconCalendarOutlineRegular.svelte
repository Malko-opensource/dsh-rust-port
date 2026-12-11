<script module lang="ts">
export interface CalendarIconProps {
    readonly className?: string | undefined;
}
</script>

<script lang="ts">
  let { className }: CalendarIconProps = $props();
</script>

<svg width="14" height="14" class={className} viewBox="0 0 14 14" fill="none" xmlns="http://www.w3.org/2000/svg" aria-hidden="true" stroke-width="1">
  <rect x="1.4" y="2.6" width="11.2" height="10" rx="1.6" stroke="currentColor"></rect>
  <path d="M1.4 5.6H12.6" stroke="currentColor"></path>
  <path d="M4.4 1.4V3.6M9.6 1.4V3.6" stroke="currentColor"></path>
</svg>
