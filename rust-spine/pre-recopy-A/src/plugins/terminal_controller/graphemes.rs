//! Extended grapheme clusters of UAX #29 (`Intl.Segmenter` with `granularity: 'grapheme'`), from the ICU property
//! data the crate already carries: Grapheme_Cluster_Break, Extended_Pictographic and Indic_Conjunct_Break.
use icu_properties::props::{
    ExtendedPictographic, GraphemeClusterBreak as Gcb, IndicConjunctBreak as InCb,
};
use icu_properties::{CodePointMapData, CodePointSetData};

/// Split `text` into its extended grapheme clusters, in order.
pub fn graphemes(text: &str) -> Vec<&str> {
    let gcb = CodePointMapData::<Gcb>::new();
    let incb = CodePointMapData::<InCb>::new();
    let pictographic = CodePointSetData::new::<ExtendedPictographic>();
    let mut out = Vec::new();
    let mut start = 0;
    let mut previous: Option<Gcb> = None;
    // GB11: after `ExtPict Extend*`; `zwj_after_pict` once a ZWJ follows such a run.
    let mut pict_run = false;
    let mut zwj_after_pict = false;
    // GB12/13: regional indicators seen since the last break, within the current run.
    let mut ri_count = 0usize;
    // GB9c: `Consonant [Extend Linker]*` seen, and whether a Linker is among them.
    let mut consonant_run = false;
    let mut linker_seen = false;
    for (index, c) in text.char_indices() {
        let class = gcb.get(c);
        let conjunct = incb.get(c);
        let is_pict = pictographic.contains(c);
        let join = match previous {
            None => true,
            Some(before) => !breaks(
                before,
                class,
                zwj_after_pict && is_pict,
                ri_count,
                consonant_run && linker_seen && conjunct == InCb::Consonant,
            ),
        };
        if !join && previous.is_some() {
            out.push(&text[start..index]);
            start = index;
        }
        // Update the GB11 state.
        if is_pict {
            pict_run = true;
            zwj_after_pict = false;
        } else if class == Gcb::Extend && pict_run && !zwj_after_pict {
            // ExtPict Extend*: the run continues.
        } else if class == Gcb::ZWJ && pict_run && !zwj_after_pict {
            zwj_after_pict = true;
            pict_run = false;
        } else {
            pict_run = false;
            zwj_after_pict = false;
        }
        // Update the GB12/13 state.
        if class == Gcb::RegionalIndicator {
            ri_count = if join { ri_count + 1 } else { 1 };
        } else {
            ri_count = 0;
        }
        // Update the GB9c state.
        if conjunct == InCb::Consonant {
            consonant_run = true;
            linker_seen = false;
        } else if consonant_run && conjunct == InCb::Linker {
            linker_seen = true;
        } else if consonant_run && conjunct == InCb::Extend {
        } else {
            consonant_run = false;
            linker_seen = false;
        }
        previous = Some(class);
    }
    if previous.is_some() {
        out.push(&text[start..]);
    }
    out
}

/// Whether a boundary falls between `before` and `after` (GB3–GB999).
fn breaks(
    before: Gcb,
    after: Gcb,
    pictographic_join: bool,
    ri_count: usize,
    conjunct_join: bool,
) -> bool {
    use Gcb as G;
    let control = |class: Gcb| matches!(class, G::Control | G::CR | G::LF);
    if before == G::CR && after == G::LF {
        return false; // GB3
    }
    if control(before) || control(after) {
        return true; // GB4, GB5
    }
    match (before, after) {
        (G::L, G::L | G::V | G::LV | G::LVT) => return false, // GB6
        (G::LV | G::V, G::V | G::T) => return false,          // GB7
        (G::LVT | G::T, G::T) => return false,                // GB8
        _ => {}
    }
    if matches!(after, G::Extend | G::ZWJ) {
        return false; // GB9
    }
    if after == G::SpacingMark {
        return false; // GB9a
    }
    if before == G::Prepend {
        return false; // GB9b
    }
    if conjunct_join {
        return false; // GB9c
    }
    if before == G::ZWJ && pictographic_join {
        return false; // GB11
    }
    if before == G::RegionalIndicator && after == G::RegionalIndicator && ri_count % 2 == 1 {
        return false; // GB12, GB13
    }
    true // GB999
}
