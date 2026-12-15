//! Scroll pinning of the transcript (toolkit-free): the original's
//! `ScrollFollow` (packages/client/ui-chat/src/client/chat/use-scroll-follow.ts)
//! with the transcript's threshold (`FOLLOW_THRESHOLD + 1` = 25 px,
//! use-chat-reading.ts).
//!
//! The reader follows the tail while the scroll position is within the
//! threshold of the floor; moving away (a reader gesture) stops following,
//! moving back within it resumes; the owner's own send lands at the tail.
//! GPUI scrolls instantly, so the native smooth-scroll target of the
//! original (`animating`, `settle`, `interrupt`) has no counterpart: every
//! landing is the original's `instant` path.

/// `FOLLOW_THRESHOLD` (24) + 1.
pub const TRANSCRIPT_THRESHOLD: f32 = 25.0;

/// `ViewportMetrics`: the scroll offset, the floor (content height minus the
/// viewport height, at least 0) and the viewport height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Metrics {
    pub top: f32,
    pub floor: f32,
    pub height: f32,
}

impl Metrics {
    pub fn new(top: f32, content: f32, height: f32) -> Self {
        Metrics { top, floor: (content - height).max(0.0), height }
    }
}

#[derive(Clone, Debug)]
pub struct ScrollFollow {
    following: bool,
    threshold: f32,
    sampled_top: Option<f32>,
}

impl ScrollFollow {
    pub fn new(following: bool, threshold: f32) -> Self {
        ScrollFollow { following, threshold, sampled_top: None }
    }

    pub fn active(&self) -> bool {
        self.following
    }

    pub fn near_bottom(&self, metrics: Metrics) -> bool {
        (metrics.floor - metrics.top).abs() <= self.threshold
    }

    pub fn set_following(&mut self, active: bool) {
        self.following = active;
    }

    pub fn reset(&mut self) {
        self.set_following(false);
        self.sampled_top = None;
    }

    /// Observe the position. Only movement attributed to the reader (by
    /// default: the first sample, or a move of more than half a pixel since
    /// the last one) decides whether the tail is followed.
    pub fn sample(&mut self, metrics: Metrics, moved_by_reader: Option<bool>) -> bool {
        let moved = moved_by_reader.unwrap_or_else(|| self.sampled_top.is_none_or(|top| (metrics.top - top).abs() > 0.5));
        self.sampled_top = Some(metrics.top);
        if moved {
            self.following = self.near_bottom(metrics);
        }
        self.following
    }

    /// Land at `top` (clamped to the scroll range): the position to apply.
    pub fn jump(&mut self, metrics: Metrics, top: f32) -> f32 {
        let target = top.clamp(0.0, metrics.floor);
        self.sampled_top = Some(target);
        self.following = self.near_bottom(Metrics { top: target, ..metrics });
        target
    }

    /// Follow the tail: the position to apply (the floor).
    pub fn to_bottom(&mut self, metrics: Metrics) -> f32 {
        self.following = true;
        self.jump(metrics, metrics.floor)
    }

    /// After content changed: where to scroll, if anywhere. A following
    /// reader is kept at the (new) floor; a reading one stays put.
    pub fn after_growth(&mut self, metrics: Metrics) -> Option<f32> {
        (self.following && metrics.top != metrics.floor).then(|| self.to_bottom(metrics))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ui-chat/tests/scroll-follow.client.spec.ts: "keeps independent
    // thresholds and adopts only attributed reader movement".
    #[test]
    fn independent_thresholds_and_attributed_movement() {
        let mut outer = ScrollFollow::new(true, 25.0);
        let mut inner = ScrollFollow::new(true, 1.0);
        let metrics = Metrics { top: 380.0, floor: 400.0, height: 200.0 };
        assert!(outer.sample(metrics, Some(true)));
        assert!(!inner.sample(metrics, Some(true)));
        assert!(!inner.sample(Metrics { top: 400.0, ..metrics }, Some(false)));
        assert!(inner.sample(Metrics { top: 400.0, ..metrics }, Some(true)));
        inner.reset();
        assert!(!inner.active());
        assert!(inner.sample(Metrics { top: 400.0, ..metrics }, None));
        assert!(outer.active());
    }

    // The instant paths of "finishes native motion before following the
    // latest grown floor" (scrollport: 200 px high, content 600 → 800 px).
    #[test]
    fn follows_growth_until_the_reader_scrolls_away() {
        let mut follow = ScrollFollow::new(false, 1.0);
        let at = |top: f32, content: f32| Metrics::new(top, content, 200.0);
        assert_eq!(follow.to_bottom(at(0.0, 600.0)), 400.0);
        assert!(follow.active());
        // Growth keeps a following reader at the new floor.
        assert_eq!(follow.after_growth(at(400.0, 800.0)), Some(600.0));
        assert_eq!(follow.after_growth(at(600.0, 800.0)), None);
        // A reader scrolling up stops following; growth leaves them put.
        assert!(!follow.sample(at(300.0, 800.0), None));
        assert_eq!(follow.after_growth(at(300.0, 1000.0)), None);
        // An unattributed sample at the same position decides nothing.
        follow.set_following(true);
        assert!(follow.sample(at(300.0, 1000.0), None));
        // Back within the threshold: following again.
        let mut transcript = ScrollFollow::new(false, TRANSCRIPT_THRESHOLD);
        assert!(transcript.sample(at(776.0, 1000.0), None));
        assert!(!transcript.sample(at(774.0, 1000.0), None));
    }

    #[test]
    fn jumps_clamp_to_the_range() {
        let mut follow = ScrollFollow::new(true, 1.0);
        let metrics = Metrics::new(0.0, 100.0, 200.0);
        assert_eq!(metrics.floor, 0.0);
        assert_eq!(follow.jump(metrics, 50.0), 0.0);
        assert!(follow.active());
        assert_eq!(follow.jump(Metrics::new(0.0, 600.0, 200.0), -5.0), 0.0);
        assert!(!follow.active());
    }
}
