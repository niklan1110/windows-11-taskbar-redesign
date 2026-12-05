//! Bar rectangle math: turn position/alignment/scale + monitor size into the
//! on-screen bar rect. The Tauri window factory consumes [`BarRect`].

use core_settings::{BarAlignment, BarPosition};

/// Unscaled bar thickness (Chrome Bloom bar height, prototype 72px slot).
pub const BAR_THICKNESS: f64 = 64.0;
/// Gap between the bar and the screen edge.
pub const BAR_MARGIN: f64 = 12.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MonitorSize {
    pub width: f64,
    pub height: f64,
}

impl MonitorSize {
    pub fn new(width: f64, height: f64) -> Self {
        Self { width, height }
    }
}

/// Screen-space rect of the bar window (origin top-left, logical pixels).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BarRect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// Everything the window factory needs to place one bar.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BarGeometry {
    pub position: BarPosition,
    pub alignment: BarAlignment,
    pub scale: f64,
    /// Unscaled bar length along its edge (icon slots + search pill + tray).
    pub content_length: f64,
}

impl BarGeometry {
    pub fn new(
        position: BarPosition,
        alignment: BarAlignment,
        scale: f64,
        content_length: f64,
    ) -> Self {
        Self {
            position,
            alignment,
            scale: scale.max(0.1),
            content_length: content_length.max(0.0),
        }
    }

    /// Compute the bar rect inside `monitor`, clamped to stay on screen.
    pub fn rect(&self, monitor: MonitorSize) -> BarRect {
        let thickness = (BAR_THICKNESS * self.scale).min(self.cross_axis(&monitor));
        let length = (self.content_length * self.scale)
            .min(self.main_axis(&monitor) - 2.0 * BAR_MARGIN)
            .max(0.0);

        if self.position == BarPosition::Top || self.position == BarPosition::Bottom {
            let x = self.cross_pos(self.main_axis(&monitor), length);
            let y = match self.position {
                BarPosition::Top => BAR_MARGIN,
                _ => (monitor.height - thickness - BAR_MARGIN).max(0.0),
            };
            BarRect {
                x,
                y,
                width: length,
                height: thickness,
            }
        } else {
            let y = self.cross_pos(self.main_axis(&monitor), length);
            let x = match self.position {
                BarPosition::Left => BAR_MARGIN,
                _ => (monitor.width - thickness - BAR_MARGIN).max(0.0),
            };
            BarRect {
                x,
                y,
                width: thickness,
                height: length,
            }
        }
    }

    /// Screen size along the bar's long axis.
    fn main_axis(&self, monitor: &MonitorSize) -> f64 {
        match self.position {
            BarPosition::Top | BarPosition::Bottom => monitor.width,
            BarPosition::Left | BarPosition::Right => monitor.height,
        }
    }

    /// Screen size along the bar's short axis.
    fn cross_axis(&self, monitor: &MonitorSize) -> f64 {
        match self.position {
            BarPosition::Top | BarPosition::Bottom => monitor.height,
            BarPosition::Left | BarPosition::Right => monitor.width,
        }
    }

    /// Coordinate along the long axis for a given alignment.
    fn cross_pos(&self, main_axis_size: f64, length: f64) -> f64 {
        match self.alignment {
            BarAlignment::Left => BAR_MARGIN,
            BarAlignment::Center => (main_axis_size - length) / 2.0,
            BarAlignment::Right => main_axis_size - length - BAR_MARGIN,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bottom(scale: f64, content: f64, alignment: BarAlignment) -> BarRect {
        BarGeometry::new(BarPosition::Bottom, alignment, scale, content)
            .rect(MonitorSize::new(1920.0, 1080.0))
    }

    #[test]
    fn bottom_center_1080p() {
        let r = bottom(1.0, 600.0, BarAlignment::Center);
        assert_eq!(r.width, 600.0);
        assert_eq!(r.height, BAR_THICKNESS);
        assert_eq!(r.x, (1920.0 - 600.0) / 2.0);
        assert_eq!(r.y, 1080.0 - BAR_THICKNESS - BAR_MARGIN);
    }

    #[test]
    fn scale_multiplies_thickness_and_length() {
        let r = bottom(1.5, 600.0, BarAlignment::Center);
        assert_eq!(r.width, 900.0);
        assert_eq!(r.height, BAR_THICKNESS * 1.5);
        assert_eq!(r.x, (1920.0 - 900.0) / 2.0);
    }

    #[test]
    fn alignments_anchor_correctly() {
        let l = bottom(1.0, 600.0, BarAlignment::Left);
        assert_eq!(l.x, BAR_MARGIN);
        let rr = bottom(1.0, 600.0, BarAlignment::Right);
        assert_eq!(rr.x, 1920.0 - 600.0 - BAR_MARGIN);
    }

    #[test]
    fn top_bar_anchors_to_top() {
        let g = BarGeometry::new(BarPosition::Top, BarAlignment::Center, 1.0, 600.0);
        let r = g.rect(MonitorSize::new(1920.0, 1080.0));
        assert_eq!(r.y, BAR_MARGIN);
    }

    #[test]
    fn left_vertical_bar_swaps_axes() {
        let g = BarGeometry::new(BarPosition::Left, BarAlignment::Center, 1.0, 400.0);
        let r = g.rect(MonitorSize::new(1920.0, 1080.0));
        assert_eq!(r.x, BAR_MARGIN);
        assert_eq!(r.y, (1080.0 - 400.0) / 2.0);
        assert_eq!(r.width, BAR_THICKNESS);
        assert_eq!(r.height, 400.0);
    }

    #[test]
    fn right_vertical_bar_anchors_to_right_edge() {
        let g = BarGeometry::new(BarPosition::Right, BarAlignment::Right, 1.0, 400.0);
        let r = g.rect(MonitorSize::new(1920.0, 1080.0));
        assert_eq!(r.x, 1920.0 - BAR_THICKNESS - BAR_MARGIN);
        assert_eq!(r.y, 1080.0 - 400.0 - BAR_MARGIN);
    }

    #[test]
    fn oversized_bar_clamps_inside_monitor() {
        let r = bottom(1.0, 99_000.0, BarAlignment::Center);
        assert_eq!(r.width, 1920.0 - 2.0 * BAR_MARGIN);
        assert!(r.x >= 0.0);
        let g = BarGeometry::new(BarPosition::Bottom, BarAlignment::Center, 99.0, 600.0);
        let r = g.rect(MonitorSize::new(1920.0, 1080.0));
        assert_eq!(r.height, 1080.0);
        assert!(r.y >= 0.0);
    }
}
