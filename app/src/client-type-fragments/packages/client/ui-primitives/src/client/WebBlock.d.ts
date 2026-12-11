/// <reference types="mdast-util-math" preserve="true" />
/// <reference types="react" preserve="true" />
/// <reference types="react" preserve="true" />
import type { MarkdownLabels } from "./markdown/render.js";
export interface WebSourceView {
    /** The source URL; becomes a safe external link when it is http(s). */
    url: string;
    /** The source title; when absent the URL's hostname labels the link. */
    title?: string | undefined;
    /** A short excerpt or summary shown under the link. */
    snippet?: string | undefined;
    /** Publication/crawl timestamp, a provider-supplied string shown under the link. */
    publishedAt?: string | undefined;
}
export interface WebSearchBlockProps {
    kind: 'search';
    /** Localized chrome supplied by the owning render site. */
    labels: WebBlockLabels;
    /** The provider-generated answer, rendered as markdown above the sources. */
    answer?: string | undefined;
    /** The cited sources, in provider order. */
    sources: WebSourceView[];
    /** True when the tool cut the source list to its result cap. */
    truncated: boolean;
    /** Extra class merged onto the wrapper (callers position; this component draws). */
    className?: string | undefined;
}
export interface WebFetchBlockProps {
    kind: 'fetch';
    /** Localized chrome supplied by the owning render site. */
    labels: WebBlockLabels;
    /** The final URL after allowed redirects; becomes a safe external link when http(s). */
    url: string;
    /** HTTP status code of the fetched response. */
    statusCode: number;
    /** True when the provider or the output cap cut the fetched content. */
    truncated: boolean;
    /** Extra class merged onto the wrapper (callers position; this component draws). */
    className?: string | undefined;
}
export type WebBlockProps = WebSearchBlockProps | WebFetchBlockProps;
export interface WebBlockLabels {
    noResults: string;
    sourcesTruncated: string;
    http: string;
    contentTruncated: string;
    markdown: MarkdownLabels;
}
export {};
