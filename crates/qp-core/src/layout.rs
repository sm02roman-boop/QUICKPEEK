//! Where the preview window goes and how big it is.
//!
//! Sizes from the user and from images are logical pixels; screen areas and the
//! result are physical pixels.

use crate::settings::PreviewSize;

/// Height of the title bar and the information bar together.
pub const CHROME_HEIGHT: f64 = 84.0;
const MIN_WIDTH: f64 = 440.0;
const MIN_HEIGHT: f64 = 340.0;
/// The window used when there is no picture to fit.
const CARD: (f64, f64) = (520.0, 440.0);
/// The largest share of the screen the window may cover.
const SCREEN_SHARE: f64 = 0.9;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

/// The window for content of `content` size, centred in `work_area`.
///
/// A picture is shown at its own aspect ratio, never enlarged, and shrunk to
/// fit inside both `max_box` and the screen.
pub fn window_rect(
    content: Option<(u32, u32)>,
    max_box: PreviewSize,
    work_area: Rect,
    scale: f64,
) -> Rect {
    let scale = if scale.is_finite() && scale > 0.0 {
        scale
    } else {
        1.0
    };
    let screen_width = f64::from(work_area.width.max(1)) / scale;
    let screen_height = f64::from(work_area.height.max(1)) / scale;
    let limit_width = f64::from(max_box.width).min(screen_width * SCREEN_SHARE);
    let limit_height = f64::from(max_box.height).min(screen_height * SCREEN_SHARE);

    let (width, height) = match content {
        Some((width, height)) if width > 0 && height > 0 => {
            let (width, height) = (f64::from(width), f64::from(height));
            let room = (limit_height - CHROME_HEIGHT).max(1.0);
            let shrink = (limit_width / width).min(room / height).min(1.0);
            (width * shrink, height * shrink + CHROME_HEIGHT)
        }
        _ => CARD,
    };

    // Small content still needs a usable window, but never beyond the screen.
    let width = width.max(MIN_WIDTH).min(screen_width);
    let height = height.max(MIN_HEIGHT).min(screen_height);

    let width = (width * scale).round() as i32;
    let height = (height * scale).round() as i32;
    Rect {
        x: work_area.x + (work_area.width - width) / 2,
        y: work_area.y + (work_area.height - height) / 2,
        width,
        height,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Rect = Rect {
        x: 0,
        y: 0,
        width: 1920,
        height: 1040,
    };
    const BOX: PreviewSize = PreviewSize {
        width: 960,
        height: 720,
    };

    fn picture_ratio(rect: Rect, scale: f64) -> f64 {
        (f64::from(rect.width) / scale) / (f64::from(rect.height) / scale - CHROME_HEIGHT)
    }

    #[test]
    fn large_picture_is_shrunk_and_keeps_its_ratio() {
        let rect = window_rect(Some((6000, 4000)), BOX, SCREEN, 1.0);
        assert!(rect.width <= 960 && rect.height <= 720, "{rect:?}");
        assert!((picture_ratio(rect, 1.0) - 1.5).abs() < 0.01, "{rect:?}");
    }

    #[test]
    fn tall_picture_is_limited_by_height() {
        let rect = window_rect(Some((2000, 8000)), BOX, SCREEN, 1.0);
        assert_eq!(rect.height, 720);
        assert_eq!(rect.width, MIN_WIDTH as i32);
    }

    #[test]
    fn small_picture_is_not_enlarged_beyond_the_minimum_window() {
        let rect = window_rect(Some((32, 32)), BOX, SCREEN, 1.0);
        assert_eq!((rect.width, rect.height), (440, 340));
    }

    #[test]
    fn window_is_centred_on_a_second_monitor() {
        let left = Rect {
            x: -1280,
            y: 100,
            width: 1280,
            height: 700,
        };
        let rect = window_rect(None, BOX, left, 1.0);
        assert_eq!(rect.x, -1280 + (1280 - rect.width) / 2);
        assert_eq!(rect.y, 100 + (700 - rect.height) / 2);
    }

    #[test]
    fn high_dpi_scales_the_result() {
        let rect = window_rect(None, BOX, SCREEN, 1.5);
        assert_eq!((rect.width, rect.height), (780, 660));
    }

    #[test]
    fn the_window_always_fits_on_the_screen() {
        let tiny = Rect {
            x: 0,
            y: 0,
            width: 400,
            height: 300,
        };
        for content in [None, Some((1, 1)), Some((9000, 9000)), Some((0, 5))] {
            for scale in [1.0, 2.5, 0.0, f64::NAN] {
                let rect = window_rect(content, BOX, tiny, scale);
                assert!(
                    rect.width <= 400 && rect.height <= 300,
                    "{content:?} {scale} {rect:?}"
                );
                assert!(rect.x >= 0 && rect.y >= 0, "{rect:?}");
            }
        }
    }
}
