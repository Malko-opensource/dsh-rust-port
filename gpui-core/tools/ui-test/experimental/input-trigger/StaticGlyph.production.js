import 'svelte/internal/init-operations';
import 'svelte/internal/disclose-version';
import * as $ from 'svelte/internal/client';

var root = $.from_svg(`<svg data-glyph="static" width="14" height="14" viewBox="0 0 16 16"><path d="M1 1H15"></path></svg>`);

export default function StaticGlyph($$anchor) {
	var svg = root();

	$.append($$anchor, svg);
}