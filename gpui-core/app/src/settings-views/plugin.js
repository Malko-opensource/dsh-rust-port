import { resolveSlotLabel } from "../client-modules/packages/client/ui-slots/src/client/index.js";
import { createSnapshotStore } from "../ported/packages/client/store/src/index.ts";
import { closeTopModal } from "../primitives/modal-layer.ts";
import { compareGroupOrder } from "../ported/packages/client/ui-settings-general/src/client/group-order.ts";
import { createSettingsShellStore } from "../ported/packages/client/ui-settings-general/src/client/shell-store.ts";
import { SettingsRoot } from "./SettingsRoot/index.js";
import { DesktopUpdateBadge } from "./DesktopUpdateIndicator/index.js";
import { DesktopChannelSource } from "../ported/packages/client/ui-settings-general/src/client/desktop-channel-source.ts";
import { DesktopChannelRow, DesktopChannelToast } from "./DesktopChannelRow/index.js";
import { DesktopUpdateSource } from "../ported/packages/client/ui-settings-general/src/client/desktop-update-source.ts";
import { CloseLabel, HeaderContent, TriggerContent } from "./chrome/index.js";
import { GeneralSection } from "./GeneralSection/index.js";
import { SettingsSectionView } from "./SettingsSectionView/index.js";
import { GeneralGroup, DisplayGroup, InteractionGroup, NotificationsGroup, DataGroup, UpdatesGroup } from "./GeneralGroup/index.js";
import { CurrentVersionRow } from "./CurrentVersionRow/index.js";
import { DeveloperToolsRow } from "./DeveloperToolsRow/index.js";
import { SettingsDocumentAction } from "./SettingsDocumentAction/index.js";
import { SettingsDocumentStore } from "../client-modules/packages/client/ui-settings-general/src/client/settings-document-store.js";
import { HostReleasePrompt } from "./HostReleasePrompt/index.js";
import { en, ja, es, fr, de, ru, pt, zh } from "../ported/packages/client/ui-settings-general/src/client/locales.ts";
export { SettingsDocumentStore } from "../client-modules/packages/client/ui-settings-general/src/client/settings-document-store.js";
import { installAccountNotices } from '../account-views/notices.js';
const NS = 'settings';
export const inject = ['slots', 'locale', 'connection', 'remote', 'remote.settings', 'configForms', 'shortcuts', 'modules', 'remoteAccess'];
export function apply(ctx) {
    installAccountNotices(ctx);
    ctx.slots.inject('settings.general.group.display.item', () => ctx.slots.register({
        name: 'settings.general.group.display.item', id: 'developer-tools', order: 15, locale: NS,
        inject: () => ({
            hooks: { developerTools: ctx.configForms.developerTools.enabled },
            setEnabled: async (enabled) => {
                const settings = ctx.configForms.get('ui-settings');
                const previous = settings.getSnapshot().value?.enabled;
                const timestamp = Date.now();
                await ctx.configForms.developerTools.setEnabled(enabled);
                if (previous !== undefined && previous !== enabled && settings.getSnapshot().value?.enabled === enabled) {
                    ctx.get('productAnalytics')?.track('code_work_view_toggle', { is_enabled: enabled }, timestamp);
                }
            },
        }),
    }, DeveloperToolsRow));
    const inactiveChannel = createSnapshotStore({ failed: false });
    let channel;
    ctx.slots.inject('settings.general.group.updates.item', () => ctx.slots.register({
        name: 'settings.general.group.updates.item',
        id: 'current-version',
        order: 101,
        locale: NS,
        inject: () => {
            const desktopChannel = channel;
            return {
                hooks: { channel: desktopChannel?.store ?? inactiveChannel },
                ...(desktopChannel === undefined ? {} : { unlock: () => desktopChannel.select('nightly') }),
            };
        },
    }, CurrentVersionRow));
    ctx.effect(() => ctx.locale.register(NS, { zh, en, ja, es, fr, de, ru, pt }), 'ui-settings-general: dictionaries');
    const connection = ctx.get('connection');
    const carrier = globalThis.dshDesktop;
    const desktopUpdate = new DesktopUpdateSource(carrier?.protocolVersion === 1 ? carrier.updates : undefined);
    ctx.effect(() => () => { desktopUpdate.dispose(); }, 'ui-settings-general: desktop update carrier');
    const channelBridge = carrier?.protocolVersion === 1 ? carrier.updates?.channels : undefined;
    if (channelBridge !== undefined) {
        const desktopChannel = new DesktopChannelSource(channelBridge);
        channel = desktopChannel;
        ctx.effect(() => () => { desktopChannel.dispose(); }, 'ui-settings-general: desktop channel');
        ctx.slots.inject('settings.general.group.updates.item', () => ctx.slots.register({
            name: 'settings.general.group.updates.item', id: 'desktop-update-channel', order: 100, locale: NS,
            inject: () => ({ hooks: { channel: desktopChannel.store }, select: (value) => desktopChannel.select(value) }),
        }, DesktopChannelRow));
        ctx.slots.inject('shell.overlay', () => ctx.slots.register({
            name: 'shell.overlay', id: 'desktop-channel-toast', locale: NS,
            inject: () => ({ hooks: { channel: desktopChannel.store },
                dismiss: (sequence) => { desktopChannel.dismissNotice(sequence); }, openConfiguration: () => { desktopUpdate.open(); } }),
        }, DesktopChannelToast));
    }
    ctx.slots.inject('sidebar.toggle.badge', () => ctx.slots.register({
        name: 'sidebar.toggle.badge', locale: NS,
        inject: () => ({ hooks: { desktopUpdate: desktopUpdate.store, connectionState: connection.state } }),
    }, DesktopUpdateBadge));
    const t = ctx.locale.bind(NS);
    ctx.slots.inject('settings.general.group', () => ctx.slots.register({
        name: 'settings.general.group', id: 'general', order: 10,
        label: () => t('general.group.general'),
        children: { 'settings.general.item': { kind: 'list', scope: 'root' } },
    }, GeneralGroup));
    ctx.slots.inject('settings.general.group', () => ctx.slots.register({
        name: 'settings.general.group', id: 'display', order: 20,
        label: () => t('general.group.display'),
        children: { 'settings.general.group.display.item': { kind: 'list', scope: 'root' } },
    }, DisplayGroup));
    ctx.slots.inject('settings.general.group', () => ctx.slots.register({
        name: 'settings.general.group', id: 'interaction', order: 30,
        label: () => t('general.group.interaction'),
        children: { 'settings.general.group.interaction.item': { kind: 'list', scope: 'root' } },
    }, InteractionGroup));
    ctx.slots.inject('settings.general.group', () => ctx.slots.register({
        name: 'settings.general.group', id: 'notifications', order: 40,
        label: () => t('general.group.notifications'),
        children: { 'settings.general.group.notifications.item': { kind: 'list', scope: 'root' } },
    }, NotificationsGroup));
    ctx.slots.inject('settings.general.group', () => ctx.slots.register({
        name: 'settings.general.group', id: 'data', order: 50,
        label: () => t('general.group.data'),
        children: { 'settings.general.group.data.item': { kind: 'list', scope: 'root' } },
    }, DataGroup));
    ctx.slots.inject('settings.general.group', () => ctx.slots.register({
        name: 'settings.general.group', id: 'updates', order: 60,
        label: () => t('general.group.updates'),
        children: { 'settings.general.group.updates.item': { kind: 'list', scope: 'root' } },
    }, UpdatesGroup));
    const documentController = ctx.remote.$host.isLoopback
        ? new SettingsDocumentStore(ctx, ctx.configForms.describe())
        : undefined;
    const documentInjected = documentController === undefined
        ? undefined
        : () => ({
            controller: documentController,
            hooks: { snapshot: documentController.store },
        });
    ctx.effect(() => () => { documentController?.dispose(); }, 'ui-settings-general: document action directory');
    let rowsVersion = -1;
    let rowsRevision = -1;
    let rows = [];
    let onboardingVersion = -1;
    let onboardingSteps = [];
    const shellInjected = () => ({
        openDesktopUpdate: () => { desktopUpdate.open(); },
        reconnect: () => { connection.reconnect(); },
        hooks: {
            shortcuts: ctx.shortcuts.catalog,
            desktopUpdate: desktopUpdate.store,
            connectionState: connection.state,
            sections: {
                getSnapshot: () => {
                    const version = ctx.slots.getVersion('settings.section');
                    const revision = ctx.locale.getSnapshot().revision;
                    if (version !== rowsVersion || revision !== rowsRevision) {
                        rowsVersion = version;
                        rowsRevision = revision;
                        rows = ctx.slots.entries('settings.section')
                            .map(e => ({
                            id: e.options.id ?? '',
                            order: e.options.order ?? 0,
                            label: resolveSlotLabel(e.options.label) ?? '',
                        }))
                            .sort((a, b) => a.order - b.order);
                    }
                    return rows;
                },
                subscribe: (listener) => {
                    const offLedger = ctx.slots.subscribe('settings.section', listener);
                    const offLocale = ctx.locale.subscribe(listener);
                    return () => {
                        offLedger();
                        offLocale();
                    };
                },
            },
            onboardingSteps: {
                getSnapshot: () => {
                    const version = ctx.slots.getVersion('settings.onboarding');
                    if (version !== onboardingVersion) {
                        onboardingVersion = version;
                        onboardingSteps = ctx.slots.entries('settings.onboarding')
                            .map(e => ({
                            id: e.options.id ?? '',
                            order: e.options.order ?? 0,
                        }))
                            .sort((a, b) => a.order - b.order);
                    }
                    return onboardingSteps;
                },
                subscribe: listener => ctx.slots.subscribe('settings.onboarding', listener),
            },
        },
    });
    ctx.remoteAccess.whenAccess('settings/describe', () => ctx.slots.inject('sidebar.settings', () => {
        const shellHandle = createSettingsShellStore();
        const shellInstance = shellHandle.create();
        const shellStore = { ...shellHandle, create: () => shellInstance };
        const disposeCommand = ctx.shortcuts.register({
            id: 'settings.open', label: () => t('shortcut.open'), aliases: ['settings', 'preferences'],
            defaults: {
                'desktop:macos': { code: 'Comma', modifiers: ['primary'] },
                'desktop:windows': { code: 'Comma', modifiers: ['primary'] },
                'desktop:linux': { code: 'Comma', modifiers: ['primary'] },
                'web:macos': { code: 'Comma', modifiers: ['primary', 'alt'] },
                'web:windows': { code: 'Comma', modifiers: ['primary', 'alt'] },
            },
            regions: ['page', 'editable', 'terminal'], modals: ['settings'],
            resolve: ({ modal }) => {
                if (modal !== null && modal !== 'settings')
                    return { status: 'blocked', reason: 'modal' };
                return { status: 'handled', run: () => {
                        if (modal === 'settings')
                            closeTopModal(document);
                        else
                            shellInstance.actions.open();
                    } };
            },
        });
        const disposeSlot = ctx.slots.register({
            name: 'sidebar.settings',
            locale: NS,
            store: shellStore,
            children: {
                'settings.launcher': { kind: 'single', scope: 'root' },
                'settings.notice': { kind: 'single', scope: 'root' },
                'settings.trigger': { kind: 'single', scope: 'root' },
                'settings.header': { kind: 'single', scope: 'root' },
                'settings.action': { kind: 'list', scope: 'root' },
                'settings.close': { kind: 'single', scope: 'root' },
                'settings.section.icon': { kind: 'list', scope: 'root', inline: true },
                'settings.onboarding': { kind: 'list', scope: 'root' },
            },
            inject: shellInjected,
        }, SettingsRoot);
        return () => { disposeCommand(); disposeSlot(); };
    }));
    ctx.slots.inject('settings.trigger', () => ctx.slots.register({ name: 'settings.trigger', locale: NS }, TriggerContent));
    ctx.slots.inject('settings.header', () => ctx.slots.register({ name: 'settings.header', locale: NS }, HeaderContent));
    if (documentInjected !== undefined) {
        ctx.slots.inject('settings.action', () => ctx.slots.register({
            name: 'settings.action',
            id: 'open-document',
            order: 0,
            locale: NS,
            inject: documentInjected,
        }, SettingsDocumentAction));
    }
    ctx.slots.inject('settings.close', () => ctx.slots.register({ name: 'settings.close', locale: NS }, CloseLabel));
    ctx.slots.registerFactory({
        name: 'settings.section.view', scope: 'root',
        children: { 'settings.section': { kind: 'list', scope: 'root' } },
    }, SettingsSectionView);
    ctx.slots.inject('settings.section', () => ctx.slots.register({
        name: 'settings.section',
        id: 'general',
        order: 0,
        label: () => t('general.nav'),
        locale: NS,
        children: { 'settings.general.group': { kind: 'list', scope: 'root' } },
        inject: () => {
            const slots = ctx.slots;
            const locale = ctx.locale;
            let version = -1;
            let revision = -1;
            let groups = [];
            return { hooks: { groups: {
                        getSnapshot: () => {
                            const nextVersion = slots.getVersion('settings.general.group');
                            const nextRevision = locale.getSnapshot().revision;
                            if (version !== nextVersion || revision !== nextRevision) {
                                version = nextVersion;
                                revision = nextRevision;
                                groups = slots.entriesOfSlot('settings.general.group')
                                    .toSorted(compareGroupOrder)
                                    .map(entry => ({
                                    id: entry.options.id ?? '',
                                    label: resolveSlotLabel(entry.options.label) ?? '',
                                }));
                            }
                            return groups;
                        },
                        subscribe: (listener) => {
                            const offGroups = slots.subscribe('settings.general.group', listener);
                            const offLocale = locale.subscribe(listener);
                            return () => { offGroups(); offLocale(); };
                        },
                    } } };
        },
    }, GeneralSection));
    const releasePromptInjected = () => ({
        dismissRelease: () => { ctx.modules.entries.dismissRelease(); },
        reloadPage: () => { globalThis.location.reload(); },
        hooks: { releaseChange: ctx.modules.entries.releaseChange },
    });
    ctx.slots.inject('shell.overlay', () => ctx.slots.register({
        name: 'shell.overlay', id: 'host-release-change', locale: NS, inject: releasePromptInjected,
    }, HostReleasePrompt));
}
