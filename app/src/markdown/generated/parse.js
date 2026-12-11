import { recoverLocalImages } from "./local-image-syntax.js";
import { fromMarkdown } from "mdast-util-from-markdown";
import { gfmFromMarkdown } from "mdast-util-gfm";
import { mathFromMarkdown } from "mdast-util-math";
import { gfm } from "micromark-extension-gfm";
import { math } from "micromark-extension-math";
import { cjkFriendlyStrong } from "./cjkFriendlyStrong.js";
import { mathCompatibility } from "./mathCompatibility.js";
import { windowsPathDestinations } from "./windows-path-destinations.js";
const gfmOptions = { singleTilde: false };
export function parseGfm(text) {
    return recoverLocalImages(fromMarkdown(text, {
        extensions: [gfm(gfmOptions), cjkFriendlyStrong()],
        mdastExtensions: [gfmFromMarkdown(), windowsPathDestinations()],
    }), text);
}
export function parseGfmWithMath(text) {
    return recoverLocalImages(fromMarkdown(text, {
        extensions: [gfm(gfmOptions), cjkFriendlyStrong(), mathCompatibility(), math()],
        mdastExtensions: [gfmFromMarkdown(), mathFromMarkdown(), windowsPathDestinations()],
    }), text);
}
