import { messageQuoteRanges, quoteTextOf } from "../../../../../../ported/packages/session/message-quotes/src/client/quote-text.ts";
export const quoteRule = {
    id: 'quote',
    order: -10,
    match(text, from) {
        for (const range of messageQuoteRanges(text)) {
            for (const start of [range.start - 2, range.start, range.end]) {
                if (start < from)
                    continue;
                if (start === range.start) {
                    return { id: 'quote', start, end: range.end, data: { text: quoteTextOf(text.slice(start, range.end)) } };
                }
                if (text.slice(start, start + 2) === '\n\n') {
                    return { id: 'text', start, end: start + 2, data: { text: '\n\n', display: ' ' } };
                }
            }
        }
        return undefined;
    },
};
