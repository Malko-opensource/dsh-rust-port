const baseComposerChildren = {
    'conversation.input.attachments': { kind: 'single', scope: 'session-maybe' },
    'conversation.input.overlay': { kind: 'list', scope: 'session' },
    'conversation.input.permission': { kind: 'single', scope: 'session' },
    'conversation.input.left': { kind: 'list', scope: 'session' },
    'conversation.input.plan': { kind: 'single', scope: 'session' },
    'conversation.input.right': { kind: 'list', scope: 'session' },
    'conversation.input.model': { kind: 'single', scope: 'session' },
    'conversation.input.activity': { kind: 'single', scope: 'session' },
    'conversation.composer.dock': { kind: 'list', scope: 'session' },
};
export const inputBarChildren = {
    ...baseComposerChildren,
    'conversation.input.placeholder': { kind: 'chain', scope: 'session', inline: true },
};
