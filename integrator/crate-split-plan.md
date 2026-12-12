# Runtime crate split plan (integrator, 2026-12-11)

Facts: ported-runtime = 166 modules, ~180k lines; one 73-module dependency cycle (~114k lines);
39 modules (~22k lines) sit below the cycle. lib.rs is hand-maintained; generators only write sub-module mod.rs.

Steps (at the first integration):
1. Turn runtime/ into a Cargo workspace.
2. crates/dsh-base: the 39 below-cycle modules; ported-runtime re-exports them with `pub use`
   so existing `crate::` paths keep resolving.
3. One crate per experimental package: crates/dsh-exp-<pkg> (depends on dsh-base / ported-runtime only as needed).
4. crates/dsh-cli for the sdk_cli front door.
5. Break the 73-module cycle later (not part of the first integration).
After the split: add adapter-map entries, run port:all regeneration, diff against the pre-regeneration snapshot, commit.
