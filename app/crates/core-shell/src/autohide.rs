//! Auto-hide state machine (§3.1): the bar slides off-edge and a thin
//! reveal zone brings it back. Time-free and deterministic — the caller
//! pumps pointer samples in; a `Reveal`/`Hide` event maps to a window slide.
//! The fullscreen-game policy (F8) is just `force_hide()` from the caller.

use core_settings::BarPosition;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AutoHideState {
    Hidden,
    Revealed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AutoHideEvent {
    Reveal,
    Hide,
}

pub struct AutoHide {
    edge: BarPosition,
    /// Reveal zone width beyond the bar's resting edge (px).
    threshold: f64,
    /// Bar thickness once revealed (px) — the pointer may roam freely inside.
    thickness: f64,
    state: AutoHideState,
}

impl AutoHide {
    pub fn new(edge: BarPosition, threshold: f64, thickness: f64) -> Self {
        Self {
            edge,
            threshold: threshold.max(0.0),
            thickness,
            state: AutoHideState::Hidden,
        }
    }

    pub fn state(&self) -> AutoHideState {
        self.state
    }

    /// Distance from the bar's edge of the screen, given a pointer sample.
    fn edge_distance(&self, pointer: (f64, f64), monitor: super::geometry::MonitorSize) -> f64 {
        match self.edge {
            BarPosition::Bottom => monitor.height - pointer.1,
            BarPosition::Top => pointer.1,
            BarPosition::Right => monitor.width - pointer.0,
            BarPosition::Left => pointer.0,
        }
    }

    /// Feed one pointer sample. Returns the transition, if any.
    ///
    /// Hidden → Revealed when the pointer enters the reveal zone
    /// (`distance <= threshold`); Revealed → Hidden when it leaves the bar
    /// plus threshold (hysteresis, so the bar never flickers under the
    /// pointer while it is being used).
    pub fn pointer_moved(
        &mut self,
        pointer: (f64, f64),
        monitor: super::geometry::MonitorSize,
    ) -> Option<AutoHideEvent> {
        let distance = self.edge_distance(pointer, monitor);
        match self.state {
            AutoHideState::Hidden if distance <= self.threshold => {
                self.state = AutoHideState::Revealed;
                Some(AutoHideEvent::Reveal)
            }
            AutoHideState::Revealed if distance > self.thickness + self.threshold => {
                self.state = AutoHideState::Hidden;
                Some(AutoHideEvent::Hide)
            }
            _ => None,
        }
    }

    /// Fullscreen-game safety (F8): hide regardless of pointer position.
    pub fn force_hide(&mut self) -> Option<AutoHideEvent> {
        match self.state {
            AutoHideState::Revealed => {
                self.state = AutoHideState::Hidden;
                Some(AutoHideEvent::Hide)
            }
            AutoHideState::Hidden => None,
        }
    }

    /// Reveal regardless of pointer (e.g. global hotkey).
    pub fn force_reveal(&mut self) -> Option<AutoHideEvent> {
        match self.state {
            AutoHideState::Hidden => {
                self.state = AutoHideState::Revealed;
                Some(AutoHideEvent::Reveal)
            }
            AutoHideState::Revealed => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::MonitorSize;

    fn bottom() -> AutoHide {
        AutoHide::new(BarPosition::Bottom, 8.0, 64.0)
    }

    const SCREEN: MonitorSize = MonitorSize {
        width: 1920.0,
        height: 1080.0,
    };

    #[test]
    fn reveals_at_edge_and_hides_after_hysteresis() {
        let mut ah = bottom();
        assert_eq!(ah.state(), AutoHideState::Hidden);
        // mid-screen: stays hidden
        assert_eq!(ah.pointer_moved((960.0, 500.0), SCREEN), None);
        // pointer enters the 8px reveal zone at the bottom edge
        assert_eq!(
            ah.pointer_moved((960.0, 1075.0), SCREEN),
            Some(AutoHideEvent::Reveal)
        );
        assert_eq!(ah.state(), AutoHideState::Revealed);
        // roaming inside the bar: no event
        assert_eq!(ah.pointer_moved((960.0, 1030.0), SCREEN), None);
        // just past thickness + threshold: still revealed
        assert_eq!(ah.pointer_moved((960.0, 1010.0), SCREEN), None);
        // far above the bar: hides
        assert_eq!(
            ah.pointer_moved((960.0, 500.0), SCREEN),
            Some(AutoHideEvent::Hide)
        );
        assert_eq!(ah.state(), AutoHideState::Hidden);
    }

    #[test]
    fn no_double_transitions() {
        let mut ah = bottom();
        assert_eq!(
            ah.pointer_moved((0.0, 1079.0), SCREEN),
            Some(AutoHideEvent::Reveal)
        );
        assert_eq!(ah.pointer_moved((100.0, 1079.0), SCREEN), None);
        assert_eq!(ah.force_reveal(), None);
        assert_eq!(
            ah.pointer_moved((0.0, 10.0), SCREEN),
            Some(AutoHideEvent::Hide)
        );
        assert_eq!(ah.force_hide(), None);
    }

    #[test]
    fn top_edge_uses_inverted_distance() {
        let mut ah = AutoHide::new(BarPosition::Top, 8.0, 64.0);
        assert_eq!(ah.pointer_moved((500.0, 900.0), SCREEN), None);
        assert_eq!(
            ah.pointer_moved((500.0, 2.0), SCREEN),
            Some(AutoHideEvent::Reveal)
        );
    }

    #[test]
    fn fullscreen_policy_forces_hide() {
        let mut ah = bottom();
        ah.force_reveal();
        assert_eq!(ah.force_hide(), Some(AutoHideEvent::Hide));
        assert_eq!(ah.state(), AutoHideState::Hidden);
        // pointer at the edge still reveals again afterwards
        assert_eq!(
            ah.pointer_moved((960.0, 1079.0), SCREEN),
            Some(AutoHideEvent::Reveal)
        );
    }
}
