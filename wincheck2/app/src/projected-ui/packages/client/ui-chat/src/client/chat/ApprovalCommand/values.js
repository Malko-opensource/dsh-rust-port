export function commandOf(call) {
    if (call === undefined)
        return undefined;
    try {
        const args = JSON.parse(call.argsRaw);
        const command = call.name === 'terminal_send' ? args.text : args.command;
        return typeof command === 'string' && command.length > 0 ? command : undefined;
    }
    catch {
        return undefined;
    }
}
