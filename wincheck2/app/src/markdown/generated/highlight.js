import { createHighlighterCoreSync, createCssVariablesTheme } from "shiki/core";
import { createJavaScriptRegexEngine, defaultJavaScriptRegexConstructor } from "shiki/engine/javascript";
import langTs from "@shikijs/langs/typescript";
import langBash from "@shikijs/langs/shellscript";
import langJson from "@shikijs/langs/json";
const LANGS = [langTs, langBash, langJson];
export function patchGoGrammar(grammars) {
    const go = grammars.find(grammar => grammar.name === 'go');
    const fields = go?.repository.struct_variables_types_fields;
    const patterns = fields?.patterns ?? [];
    const rules = patterns.filter(rule => typeof rule.match === 'string' && rule.match.includes('[^"/`\\s]+;?'));
    if (go === undefined || fields === undefined || rules.length !== 1) {
        throw new Error(`ui-primitives: expected exactly one Go struct-field rule to patch for worlpaker/go-syntax#25, found ${rules.length}; update or delete the patch`);
    }
    const repository = { ...go.repository };
    repository.struct_variables_types_fields = {
        ...fields,
        patterns: patterns.map(rule => rule === rules[0]
            ? { ...rule, match: '(?:(?<=\\{)([^/\\`"]*[^\\s/\\`"])\\s*(?=\\}))' }
            : rule),
    };
    return grammars.map(grammar => grammar === go ? { ...go, repository } : grammar);
}
const PERL_FIND_BEGIN = '(?<=[\\&({|~]|if|unless|^)\\s*((/))';
const PERL_FIND_WORDS = ['if', 'unless', 'split', 'grep', 'and', 'or', 'not', 'return', 'while', 'until'];
export function patchPerlGrammar(grammars) {
    const perl = grammars.find(grammar => grammar.name === 'perl');
    const rules = perl?.patterns.filter(rule => rule.begin === PERL_FIND_BEGIN) ?? [];
    if (perl === undefined || rules.length !== 1) {
        throw new Error(`ui-primitives: expected exactly one Perl match rule to patch, found ${rules.length}; update or delete the patch`);
    }
    const words = PERL_FIND_WORDS.flatMap(word => [`[^\\w$@%&>:-]${word}`, `^${word}`]).join('|');
    const begin = `(?<=[\\&({|~,!=]|=>|^|${words})\\s*((/))`;
    const patterns = perl.patterns.map(rule => rule === rules[0] ? { ...rule, begin } : rule);
    return grammars.map(grammar => grammar === perl ? { ...perl, patterns } : grammar);
}
const LAZY_GRAMMARS = new Map([
    ['python', () => import('@shikijs/langs/python')],
    ['ruby', () => import('@shikijs/langs/ruby')],
    ['go', async () => ({ default: patchGoGrammar((await import('@shikijs/langs/go')).default) })],
    ['rust', () => import('@shikijs/langs/rust')],
    ['java', () => import('@shikijs/langs/java')],
    ['c', () => import('@shikijs/langs/c')],
    ['cpp', () => import('@shikijs/langs/cpp')],
    ['csharp', () => import('@shikijs/langs/csharp')],
    ['kotlin', () => import('@shikijs/langs/kotlin')],
    ['swift', () => import('@shikijs/langs/swift')],
    ['php', () => import('@shikijs/langs/php')],
    ['yaml', () => import('@shikijs/langs/yaml')],
    ['toml', () => import('@shikijs/langs/toml')],
    ['ini', () => import('@shikijs/langs/ini')],
    ['markdown', () => import('@shikijs/langs/markdown')],
    ['mdx', () => import('@shikijs/langs/mdx')],
    ['html', () => import('@shikijs/langs/html')],
    ['css', () => import('@shikijs/langs/css')],
    ['scss', () => import('@shikijs/langs/scss')],
    ['less', () => import('@shikijs/langs/less')],
    ['sql', () => import('@shikijs/langs/sql')],
    ['xml', () => import('@shikijs/langs/xml')],
    ['lua', () => import('@shikijs/langs/lua')],
    ['bat', () => import('@shikijs/langs/bat')],
    ['powershell', () => import('@shikijs/langs/powershell')],
    ['fish', () => import('@shikijs/langs/fish')],
    ['dotenv', () => import('@shikijs/langs/dotenv')],
    ['log', () => import('@shikijs/langs/log')],
    ['csv', () => import('@shikijs/langs/csv')],
    ['diff', () => import('@shikijs/langs/diff')],
    ['http', () => import('@shikijs/langs/http')],
    ['rst', () => import('@shikijs/langs/rst')],
    ['latex', () => import('@shikijs/langs/latex')],
    ['bibtex', () => import('@shikijs/langs/bibtex')],
    ['asciidoc', () => import('@shikijs/langs/asciidoc')],
    ['r', () => import('@shikijs/langs/r')],
    ['julia', () => import('@shikijs/langs/julia')],
    ['dart', () => import('@shikijs/langs/dart')],
    ['scala', () => import('@shikijs/langs/scala')],
    ['clojure', () => import('@shikijs/langs/clojure')],
    ['erlang', () => import('@shikijs/langs/erlang')],
    ['elixir', () => import('@shikijs/langs/elixir')],
    ['haskell', () => import('@shikijs/langs/haskell')],
    ['fsharp', () => import('@shikijs/langs/fsharp')],
    ['vb', () => import('@shikijs/langs/vb')],
    ['perl', async () => ({ default: patchPerlGrammar((await import('@shikijs/langs/perl')).default) })],
    ['verilog', () => import('@shikijs/langs/verilog')],
    ['system-verilog', () => import('@shikijs/langs/system-verilog')],
    ['graphql', () => import('@shikijs/langs/graphql')],
    ['proto', () => import('@shikijs/langs/proto')],
    ['hcl', () => import('@shikijs/langs/hcl')],
    ['nix', () => import('@shikijs/langs/nix')],
    ['vue', () => import('@shikijs/langs/vue')],
    ['svelte', () => import('@shikijs/langs/svelte')],
    ['make', () => import('@shikijs/langs/make')],
    ['cmake', () => import('@shikijs/langs/cmake')],
    ['groovy', () => import('@shikijs/langs/groovy')],
]);
const LANG_ALIASES = new Map([
    ['typescript', 'typescript'],
    ['ts', 'typescript'],
    ['tsx', 'typescript'],
    ['javascript', 'typescript'],
    ['js', 'typescript'],
    ['jsx', 'typescript'],
    ['shellscript', 'shellscript'],
    ['bash', 'shellscript'],
    ['sh', 'shellscript'],
    ['shell', 'shellscript'],
    ['zsh', 'shellscript'],
    ['json', 'json'],
    ['jsonc', 'json'],
    ['py', 'python'],
    ['python', 'python'],
    ['rb', 'ruby'],
    ['ruby', 'ruby'],
    ['go', 'go'],
    ['rs', 'rust'],
    ['rust', 'rust'],
    ['java', 'java'],
    ['c', 'c'],
    ['cpp', 'cpp'],
    ['cs', 'csharp'],
    ['csharp', 'csharp'],
    ['kotlin', 'kotlin'],
    ['swift', 'swift'],
    ['php', 'php'],
    ['yaml', 'yaml'],
    ['yml', 'yaml'],
    ['toml', 'toml'],
    ['ini', 'ini'],
    ['md', 'markdown'],
    ['markdown', 'markdown'],
    ['mdx', 'mdx'],
    ['html', 'html'],
    ['css', 'css'],
    ['scss', 'scss'],
    ['less', 'less'],
    ['sql', 'sql'],
    ['xml', 'xml'],
    ['lua', 'lua'],
    ['bat', 'bat'],
    ['batch', 'bat'],
    ['powershell', 'powershell'],
    ['ps1', 'powershell'],
    ['ps', 'powershell'],
    ['fish', 'fish'],
    ['properties', 'ini'],
    ['dotenv', 'dotenv'],
    ['env', 'dotenv'],
    ['log', 'log'],
    ['csv', 'csv'],
    ['diff', 'diff'],
    ['patch', 'diff'],
    ['http', 'http'],
    ['rst', 'rst'],
    ['latex', 'latex'],
    ['tex', 'latex'],
    ['bibtex', 'bibtex'],
    ['bib', 'bibtex'],
    ['asciidoc', 'asciidoc'],
    ['adoc', 'asciidoc'],
    ['r', 'r'],
    ['julia', 'julia'],
    ['jl', 'julia'],
    ['dart', 'dart'],
    ['scala', 'scala'],
    ['clojure', 'clojure'],
    ['clj', 'clojure'],
    ['erlang', 'erlang'],
    ['erl', 'erlang'],
    ['elixir', 'elixir'],
    ['ex', 'elixir'],
    ['exs', 'elixir'],
    ['haskell', 'haskell'],
    ['hs', 'haskell'],
    ['fsharp', 'fsharp'],
    ['fs', 'fsharp'],
    ['fsi', 'fsharp'],
    ['fsx', 'fsharp'],
    ['vb', 'vb'],
    ['vbnet', 'vb'],
    ['perl', 'perl'],
    ['pl', 'perl'],
    ['pm', 'perl'],
    ['verilog', 'verilog'],
    ['v', 'verilog'],
    ['system-verilog', 'system-verilog'],
    ['systemverilog', 'system-verilog'],
    ['sv', 'system-verilog'],
    ['svh', 'system-verilog'],
    ['graphql', 'graphql'],
    ['gql', 'graphql'],
    ['proto', 'proto'],
    ['protobuf', 'proto'],
    ['hcl', 'hcl'],
    ['tf', 'hcl'],
    ['tfvars', 'hcl'],
    ['nix', 'nix'],
    ['vue', 'vue'],
    ['svelte', 'svelte'],
    ['make', 'make'],
    ['makefile', 'make'],
    ['mk', 'make'],
    ['cmake', 'cmake'],
    ['groovy', 'groovy'],
    ['gradle', 'groovy'],
]);
export function grammarForHint(lang) {
    return lang === undefined ? undefined : LANG_ALIASES.get(lang.toLowerCase());
}
export function supportsHighlighting(lang) {
    return grammarForHint(lang) !== undefined;
}
const cssVariablesTheme = createCssVariablesTheme({
    name: 'css-variables',
    variablePrefix: '--shiki-',
    fontStyle: true,
});
const regexEngine = createJavaScriptRegexEngine({
    forgiving: true,
    regexConstructor: pattern => defaultJavaScriptRegexConstructor(pattern, {
        lazyCompileLength: Number.POSITIVE_INFINITY,
    }),
});
const TOKENIZE_MAX_LINE_LENGTH = 1000;
let singleton;
const BOOT_GRAMMAR_WARMUPS = [
    { lang: 'typescript', code: 'const answer: number = 42' },
    { lang: 'shellscript', code: 'printf \'%s\\n\' "$HOME"' },
    { lang: 'json', code: '{"ready":true}' },
];
function createHighlighter() {
    const instance = createHighlighterCoreSync({
        themes: [cssVariablesTheme],
        langs: LANGS,
        engine: regexEngine,
    });
    for (const sample of BOOT_GRAMMAR_WARMUPS) {
        instance.codeToTokens(sample.code, {
            lang: sample.lang,
            theme: 'css-variables',
            tokenizeTimeLimit: 0,
        });
    }
    return instance;
}
function highlighter() {
    singleton ??= createHighlighter();
    return singleton;
}
const requested = new Set();
const listeners = new Set();
let loadCount = 0;
export function subscribeGrammarLoaded(listener) {
    listeners.add(listener);
    return () => { listeners.delete(listener); };
}
export function grammarLoadCount() {
    return loadCount;
}
function ensureGrammar(resolved) {
    const load = LAZY_GRAMMARS.get(resolved);
    if (load === undefined)
        return true;
    if (highlighter().getLoadedLanguages().includes(resolved))
        return true;
    if (!requested.has(resolved)) {
        requested.add(resolved);
        void load().then((mod) => {
            highlighter().loadLanguageSync(mod.default);
            loadCount += 1;
            for (const listener of listeners)
                listener();
        });
    }
    return false;
}
const warmupTimer = setTimeout(() => { highlighter(); }, 0);
warmupTimer.unref?.();
export function highlightToHtml(code, lang) {
    const resolved = grammarForHint(lang);
    if (resolved === undefined)
        return undefined;
    if (!ensureGrammar(resolved))
        return undefined;
    return highlighter().codeToHtml(code, {
        lang: resolved, theme: 'css-variables', tokenizeMaxLineLength: TOKENIZE_MAX_LINE_LENGTH,
    });
}
const DECORATION_BITS = [[4, 'underline'], [8, 'line-through']];
function spanStyle(token) {
    const style = { color: token.color };
    const bits = token.fontStyle ?? 0;
    if ((bits & 1) !== 0)
        style.fontStyle = 'italic';
    if ((bits & 2) !== 0)
        style.fontWeight = 'bold';
    const decorations = DECORATION_BITS.filter(([bit]) => (bits & bit) !== 0);
    if (decorations.length > 0)
        style.textDecoration = decorations.map(([, value]) => value).join(' ');
    return style;
}
function lineSpans(line) {
    const spans = [];
    let pendingWhitespace = '';
    for (const [index, token] of line.entries()) {
        if (/^\s+$/.test(token.content) && index + 1 < line.length) {
            pendingWhitespace += token.content;
            continue;
        }
        spans.push({ text: pendingWhitespace + token.content, style: spanStyle(token) });
        pendingWhitespace = '';
    }
    return spans;
}
export class StreamingHighlightSession {
    resolved;
    prefix = '';
    spans = [];
    state;
    lastCode;
    lastLang;
    lastResult;
    generation = 0;
    lastFrame;
    reset(resolved) {
        this.resolved = resolved;
        this.prefix = '';
        this.spans = [];
        this.state = undefined;
        this.generation += 1;
        this.lastFrame = undefined;
    }
    tokenize(resolved, text) {
        return highlighter().codeToTokensBase(text, {
            lang: resolved,
            theme: 'css-variables',
            tokenizeMaxLineLength: TOKENIZE_MAX_LINE_LENGTH,
            ...(this.state === undefined ? {} : { grammarState: this.state }),
        });
    }
    updateFrame(code, lang) {
        if (code === this.lastCode && lang === this.lastLang && this.lastFrame !== undefined) {
            return this.lastFrame;
        }
        this.lastCode = code;
        this.lastLang = lang;
        this.lastResult = undefined;
        const resolved = grammarForHint(lang);
        if (resolved === undefined || !ensureGrammar(resolved)) {
            this.reset(undefined);
            return undefined;
        }
        if (resolved !== this.resolved || !code.startsWith(this.prefix))
            this.reset(resolved);
        const firstNewLine = this.spans.length;
        const rest = code.slice(this.prefix.length);
        const lastNewline = rest.lastIndexOf('\n');
        if (lastNewline >= 0) {
            const grownEnd = rest[lastNewline - 1] === '\r' ? lastNewline - 1 : lastNewline;
            const tokens = this.tokenize(resolved, rest.slice(0, grownEnd));
            for (const line of tokens)
                this.spans.push(lineSpans(line));
            this.state = highlighter().getLastGrammarState(tokens);
            this.prefix = code.slice(0, this.prefix.length + lastNewline + 1);
        }
        this.lastFrame = {
            generation: this.generation,
            appended: this.spans.slice(firstNewLine),
            tail: this.tokenize(resolved, rest.slice(lastNewline + 1)).map(lineSpans),
        };
        return this.lastFrame;
    }
    update(code, lang) {
        if (code === this.lastCode && lang === this.lastLang && this.lastResult !== undefined) {
            return this.lastResult;
        }
        const frame = this.updateFrame(code, lang);
        if (frame === undefined)
            return undefined;
        this.lastResult = [...this.spans, ...frame.tail];
        return this.lastResult;
    }
}
export function highlightLines(code, lang) {
    const resolved = grammarForHint(lang);
    if (resolved === undefined)
        return undefined;
    if (!ensureGrammar(resolved))
        return undefined;
    const { tokens } = highlighter().codeToTokens(code, {
        lang: resolved, theme: 'css-variables', tokenizeMaxLineLength: TOKENIZE_MAX_LINE_LENGTH,
    });
    const last = tokens[tokens.length - 1];
    const lines = tokens.length > 1 && last !== undefined && last.length === 0
        ? tokens.slice(0, -1)
        : tokens;
    return lines.map(line => line.map(token => ({ text: token.content, style: { color: token.color } })));
}
