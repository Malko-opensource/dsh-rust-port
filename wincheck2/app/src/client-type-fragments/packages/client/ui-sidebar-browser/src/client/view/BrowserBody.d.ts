/// <reference types="react" preserve="true" />
import type { InjectFace, PropsLocale, PropsRuntime, PropsStore } from "../../../../../../../client-modules/packages/client/ui-slots/src/client/index.js";
import type { BrowserInjected } from "../../../../../../../client-types/packages/client/ui-sidebar-browser/src/client/browser/BrowserController.js";
import type { BrowserStore } from "../../../../../../../client-types/packages/client/ui-sidebar-browser/src/client/browser/store.js";
export type BrowserBodyProps = PropsRuntime<'sidebar.right.pane.tab'> & PropsStore<BrowserStore> & PropsLocale<'sidebarBrowser'> & InjectFace<BrowserInjected>;
export {};
