//! Regression coverage for continuous flat vector panning.
use gpui_maps::{
    camera_control::{CameraController, CameraIntent, CameraTarget, MAX_ZOOM, MIN_ZOOM},
    render::{
        combined_tile_matrix,
        cover_plan::{repeated_cover, world_cameras},
        tile_in_frustum, Camera,
    },
};
use std::collections::HashSet;

fn flat(zoom: f64, width: f32, height: f32) -> CameraController {
    let camera = Camera {
        center_lon: 0.,
        center_lat: 0.,
        zoom,
        viewport_width_px: width,
        viewport_height_px: height,
        pitch: 0.,
        bearing: 0.,
        fov_y: Camera::DEFAULT_FOV_Y,
    };
    let mut view = CameraController::new(camera, MIN_ZOOM, MAX_ZOOM);
    view.set_world_copies(true);
    view.set_globe_enabled(false);
    view
}

// Check a horizontal scanline through the actual projected tile matrices,
// including high overzoom and several instances of a single z0 mesh.
fn check_scanline(c: &Camera, ceiling: u8) {
    let z = (c.zoom.floor() as u8).min(ceiling);
    let cover = repeated_cover(c, z);
    let n = 1u32 << z;
    let unique: HashSet<_> = cover.tiles.iter().collect();
    assert_eq!(unique.len(), cover.tiles.len());
    let mut spans = Vec::new();
    for tile in cover.tiles {
        assert!(tile.x < n && tile.y < n && tile.z == z);
        if tile.y != n / 2 {
            continue;
        }
        for world in world_cameras(c).filter(|w| tile_in_frustum(tile, w)) {
            let m = combined_tile_matrix(&world, tile, 4096.);
            let left = m.w_axis.x / m.w_axis.w;
            let right = (m.w_axis.x + m.x_axis.x * 4096000.) / m.w_axis.w;
            let (left, right) = (left.min(right), left.max(right));
            if right > -1. && left < 1. {
                spans.push((left, right));
            }
        }
    }
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut edge = -1.0f32;
    for (index, (left, right)) in spans.iter().enumerate() {
        let tolerance = 2.0 / c.viewport_width_px;
        assert!(
            *left <= edge + tolerance,
            "gap {edge} to {left} at {c:?} {spans:?}"
        );
        if index > 0 {
            assert!(*left >= edge - tolerance, "overlap {c:?} {spans:?}");
        }
        edge = *right;
    }
    assert!(edge >= 0.9999, "short cover {edge} at {c:?} {spans:?}");
}

#[test]
fn cross_both_directions_at_every_quarter_zoom() {
    for q in (MIN_ZOOM as i32 * 4)..=(MAX_ZOOM as i32 * 4) {
        let z = f64::from(q) / 4.;
        let world = 512. * 2f64.powf(z);
        let step = 360. * 16. / world;
        for sign in [-1., 1.] {
            let mut view = flat(z, 1200., (world * 0.8).min(780.) as f32);
            view.jump_to(CameraTarget {
                center: Some((sign * (180. - step / 2.), 0.)),
                ..Default::default()
            });
            assert!((view.camera().zoom - z).abs() < 1e-8);
            for i in 0..4 {
                let before = view.camera().center_lon;
                view.apply(CameraIntent::PanBy {
                    dx_px: -16. * sign as f32,
                    dy_px: 0.,
                    anchor_px: (600., 50.),
                });
                let c = view.camera();
                assert!((-180.0..180.0).contains(&c.center_lon));
                assert!(
                    ((c.center_lon - before - sign * step + 180.).rem_euclid(360.) - 180.).abs()
                        < 1e-7,
                    "z{z}: {before} -> {}",
                    c.center_lon
                );
                if i == 0 {
                    assert!(c.center_lon * sign < 0.);
                }
                check_scanline(c, 8);
                check_scanline(c, 20);
            }
        }
    }
}

#[test]
fn repeated_circuits_resize_and_opt_out() {
    let mut view = flat(2., 1200., 780.);
    for width in [1200., 3072., 6000., 1200.] {
        view.set_viewport(width, 780.);
        for _ in 0..64 {
            view.apply(CameraIntent::PanBy {
                dx_px: 128.,
                dy_px: 0.,
                anchor_px: (500., 390.),
            });
            check_scanline(view.camera(), 8);
        }
        assert!(view.camera().center_lon.abs() < 1e-7);
    }
    view.jump_to(CameraTarget {
        center: Some((179., 89.)),
        ..Default::default()
    });
    assert!(view.camera().center_lat < 85.);
    assert_eq!(view.camera().center_lon, 179.);
    view.set_world_copies(false);
    assert!(view.camera().center_lon < 100.);
}

#[test]
fn high_zoom_viewport_edges_do_not_lose_a_tile() {
    for z in 16..=20 {
        let mut view = flat(z as f64, 3072., 1728.);
        for pixel in -96..=96 {
            let lon = 180. + f64::from(pixel) * 360. / (512. * 2f64.powi(z));
            view.jump_to(CameraTarget {
                center: Some((lon, 0.)),
                ..Default::default()
            });
            check_scanline(view.camera(), 20);
            check_scanline(view.camera(), 8);
        }
    }
}

#[test]
fn globe_enabled_flat_regime_crosses_in_both_directions() {
    for q in 48..=80 {
        let zoom = f64::from(q) / 4.;
        let offset = 8. * 360. / (512. * 2f64.powf(zoom));
        for sign in [-1., 1.] {
            let mut view = flat(zoom, 3072., 1728.);
            view.set_globe_enabled(true);
            view.jump_to(CameraTarget {
                center: Some((sign * (180. - offset), 0.)),
                ..Default::default()
            });
            view.apply(CameraIntent::PanBy {
                dx_px: -16. * sign as f32,
                dy_px: 0.,
                anchor_px: (1536., 864.),
            });
            assert!(view.camera().center_lon * sign < 0.);
            check_scanline(view.camera(), 8);
        }
    }
}
