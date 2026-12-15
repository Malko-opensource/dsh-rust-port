type ControlContent = import('svelte').Snippet | string | number | bigint | boolean | null | undefined | readonly ControlContent[];
export type UserMessageBubbleProps = Omit<import('svelte/elements').HTMLAttributes<HTMLDivElement>, 'children'> & { className?: string; children?: ControlContent };
declare const component: import("svelte").Component<UserMessageBubbleProps>;
export default component;
