import { element } from "../elements.svelte.js";
import { classifyFileType, fileExtension } from "../../ported/packages/client/ui-primitives/src/client/file-classification.js";
import { isCodeFileType, isLinkCodeExtension } from "../../ported/packages/client/ui-primitives/src/client/code-file-types.ts";
import { siteGlyph } from "./SiteGlyph.js";
import { ICON_MEDIUM_STROKE, ICON_REGULAR_STROKE } from "../../ported/packages/client/ui-primitives/src/client/icons/artwork.ts";
import { CodeBracketsArtwork, FolderCloseArtwork, GlobeOutlineArtwork } from "./shared-artwork.js";
export function classifyLinkPath(path) {
    const type = classifyFileType(path);
    const extension = fileExtension(path);
    if (isCodeFileType(type))
        return isLinkCodeExtension(extension) ? 'code' : 'other';
    if (extension === '')
        return 'other';
    switch (type) {
        case 'code':
        case 'html': return 'code';
        case 'image': return 'image';
        case 'excel':
        case 'pdf':
        case 'ppt':
        case 'word': return 'document';
        case 'markdown':
        case 'other':
        case 'video': return 'other';
        default: return assertNever(type);
    }
}
const PhotoGlyph = ({ size, className, strokeWidth }) => (element("svg", { width: size, height: size, className: className, viewBox: "0 0 16 16", fill: "none", xmlns: "http://www.w3.org/2000/svg", "aria-hidden": "true", strokeWidth: strokeWidth },
    element("path", { vectorEffect: "non-scaling-stroke", d: "M12.4326 2.38086H3.56763C2.46306 2.38086 1.56763 3.27629 1.56763 4.38086V11.6192C1.56763 12.7237 2.46306 13.6192 3.56763 13.6192H12.4326C13.5372 13.6192 14.4326 12.7237 14.4326 11.6192V4.38086C14.4326 3.27629 13.5372 2.38086 12.4326 2.38086Z", stroke: "currentColor" }),
    element("path", { vectorEffect: "non-scaling-stroke", d: "M10.536 7.03286C11.1948 7.03286 11.7288 6.49884 11.7288 5.8401C11.7288 5.18136 11.1948 4.64734 10.536 4.64734C9.87728 4.64734 9.34326 5.18136 9.34326 5.8401C9.34326 6.49884 9.87728 7.03286 10.536 7.03286Z", stroke: "currentColor" }),
    element("path", { vectorEffect: "non-scaling-stroke", d: "M1.5979 9.28409L4.17738 7.37514C4.57462 7.08117 5.12701 7.12145 5.47741 7.46992L8.3322 10.309C8.6572 10.6323 9.1605 10.6931 9.5532 10.4566L10.8859 9.65399C11.2531 9.43289 11.7205 9.47039 12.0477 9.74729L14.2823 11.6379", stroke: "currentColor" })));
const PaperDocGlyph = ({ size, className, strokeWidth }) => (element("svg", { width: size, height: size, className: className, viewBox: "0 0 16 16", fill: "none", xmlns: "http://www.w3.org/2000/svg", "aria-hidden": "true", strokeWidth: strokeWidth },
    element("path", { vectorEffect: "non-scaling-stroke", d: "M3.51919 14.5069H12.4807C13.0679 14.5069 13.5438 14.031 13.5438 13.4438V5.97499C13.5438 5.68818 13.428 5.41352 13.2226 5.21341L9.71251 1.79459C9.51402 1.60124 9.24781 1.49304 8.97075 1.49304H3.51919C2.93204 1.49304 2.45605 1.96902 2.45605 2.55618V13.4438C2.45605 14.031 2.93203 14.5069 3.51919 14.5069Z", stroke: "currentColor" }),
    element("path", { vectorEffect: "non-scaling-stroke", d: "M8.90454 1.6095V4.87091C8.90454 5.45806 9.38051 5.93405 9.96768 5.93405H13.4953", stroke: "currentColor" }),
    element("path", { vectorEffect: "non-scaling-stroke", d: "M4.31152 8.7561H7.83046", stroke: "currentColor" }),
    element("path", { vectorEffect: "non-scaling-stroke", d: "M4.31152 11.3651H9.36598", stroke: "currentColor" })));
const PaperGlyph = ({ size, className, strokeWidth }) => (element("svg", { width: size, height: size, className: className, viewBox: "0 0 16 16", fill: "none", xmlns: "http://www.w3.org/2000/svg", "aria-hidden": "true", strokeWidth: strokeWidth },
    element("path", { vectorEffect: "non-scaling-stroke", d: "M3.75275 14.271H12.2473C12.7749 14.271 13.2027 13.8433 13.2027 13.3156V5.91732C13.2027 5.65958 13.0985 5.41276 12.9139 5.23293L9.59477 2.00011C9.4164 1.82636 9.17717 1.72913 8.9282 1.72913H3.75275C3.22511 1.72913 2.79736 2.15686 2.79736 2.68451V13.3156C2.79736 13.8433 3.22511 14.271 3.75275 14.271Z", stroke: "currentColor" }),
    element("path", { vectorEffect: "non-scaling-stroke", d: "M8.84888 1.83838V4.94133C8.84888 5.46896 9.2766 5.89671 9.80426 5.89671H13.157", stroke: "currentColor" })));
function assertNever(value) {
    throw new Error(`unreachable link icon kind: ${String(value)}`);
}
function LinkIconArtwork({ kind, href, size = 14, className, strokeWidth }) {
    switch (kind) {
        case 'url': return siteGlyph({ href, size, className }) ?? element(GlobeOutlineArtwork, { size: size, className: className, strokeWidth: strokeWidth });
        case 'folder': return element(FolderCloseArtwork, { size: size, className: className, strokeWidth: strokeWidth });
        case 'code': return element(CodeBracketsArtwork, { size: size, className: className, strokeWidth: strokeWidth });
        case 'image': return element(PhotoGlyph, { size: size, className: className, strokeWidth: strokeWidth });
        case 'document': return element(PaperDocGlyph, { size: size, className: className, strokeWidth: strokeWidth });
        case 'other': return element(PaperGlyph, { size: size, className: className, strokeWidth: strokeWidth });
        default: return assertNever(kind);
    }
}
export function LinkIconRegular(props) {
    return element(LinkIconArtwork, { ...props, strokeWidth: ICON_REGULAR_STROKE });
}
export function LinkIconMedium(props) {
    return element(LinkIconArtwork, { ...props, strokeWidth: ICON_MEDIUM_STROKE });
}
