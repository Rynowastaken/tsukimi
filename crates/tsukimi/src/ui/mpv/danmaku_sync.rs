use std::cell::Cell;

#[derive(Default)]
pub struct DanmakuSync {
    pending: Cell<bool>,
}

impl DanmakuSync {
    pub fn reset(&self) {
        self.pending.set(false);
    }

    pub fn begin_seek(&self) {
        self.pending.set(true);
    }

    pub fn observe_position(&self, time_millis: f64, seeking: bool) -> Option<f64> {
        if seeking || !self.pending.get() {
            return None;
        }

        self.reset();
        Some(time_millis)
    }

    pub fn finish_seek(&self, event_position: f64) -> Option<f64> {
        if !event_position.is_finite() || event_position < 0.0 {
            return None;
        }
        self.reset();
        Some(event_position)
    }
}

#[cfg(test)]
mod tests {
    use super::DanmakuSync;

    #[test]
    fn seek_completion_uses_mpv_position_over_a_stale_sample() {
        let sync = DanmakuSync::default();
        sync.begin_seek();
        assert_eq!(sync.observe_position(305_000.0, true), None);
        assert_eq!(sync.finish_seek(424_125.0), Some(424_125.0));
        assert_eq!(sync.observe_position(425_000.0, false), None);
    }

    #[test]
    fn can_seek_to_the_first_frame() {
        let sync = DanmakuSync::default();
        sync.begin_seek();
        assert_eq!(sync.finish_seek(0.0), Some(0.0));
    }

    #[test]
    fn waits_for_a_position_when_the_completion_has_none() {
        let sync = DanmakuSync::default();
        sync.begin_seek();
        assert_eq!(sync.observe_position(305_000.0, true), None);
        assert_eq!(sync.finish_seek(f64::NAN), None);
        assert_eq!(sync.observe_position(18_250.0, false), Some(18_250.0));
    }
}
