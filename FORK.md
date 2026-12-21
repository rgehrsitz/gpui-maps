# Windows presentation and continuous flat vector maps

This fork tracks [swatmobility/gpui-maps](https://github.com/swatmobility/gpui-maps). The first changes build on e31a95c, version 0.9.1. Pin consumers to a tested Git revision. Merge upstream changes into a review branch and rerun the checks below before advancing the pin.

## Horizontal repetition

Call `map.set_world_copies(true)` before `map.set_globe_enabled(false)` to start a flat vector map. The default stays bounded. The camera keeps its longitude normalized and constrains latitude and minimum zoom to cover the viewport height. The width can span multiple worlds. Globe frames keep the spherical coverage algorithm. The flat regime of a globe-enabled map uses the same horizontal repetition when enabled.

The renderer visits neighboring worlds using equivalent cameras offset by whole turns. It fetches and caches canonical tiles once, then gives each visible copy a separate transform, including clipped fallback draws. This is limited to the vector basemap. Symbols, independent overlays, picking and raster layers need separate support. The world search is bounded to 32 neighbors per side and the existing tile budget still applies. Extreme pitch and mixed levels of detail need independent qualification.

## Windows presentation

The live window retains one color texture and matching depth view per GPU state. A size or format change replaces the pair. Explicit offscreen captures still allocate their own targets. A new render starts before the completed image is uploaded to GPUI so the background readback can overlap that upload. Only one readback is outstanding. An unchanged frame still paints the previous image.

On Windows a completed offscreen read requests one asynchronous client-area paint after GPUI refreshes the window. Only an installed image requests a native paint. The request leaves the map's dirty state alone so a stationary view can settle. Verify the last image after an isolated change, then leave the window idle and check that submissions stop.

A held pointer suppresses hover. Once its position has been drawn, the next GPU pass waits for input, a changed pose or other pending work. Test holding a drag still, resuming it and releasing it. The map should settle both during the hold and after any glide finishes.

## Frame overlays

Use `MapView::set_frame_overlay` to record an optional final pass against the current color target before readback. The host owns submission. Use the supplied logical camera, globe projection and scale for placement. The overlay owns its own world repetition, clipping and resource lifetime. Return true from `FrameOverlay::draw` while waiting for data that requires a repaint. Check that an idle camera displays asynchronously loaded content and stops requesting frames once work completes.

## Verification

Run `cargo test --locked --no-default-features --test world_copies`. The tests exercise the controller, tile selection, culling and projected tile edges. They use short viewports for negative zoom levels, preserving the vertical coverage constraint. Include visible Windows runs for both projections, repeated drags in both directions, resize and wheel zoom. Compare full-resolution panning at 3840 × 2160 with the same input and display conditions. Desktop updates and application presentation calls are distinct measurements.
