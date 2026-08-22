use std::time::Instant;

pub struct FrameTimer {
    frame_rate: u32,
    last_frame_gen_at: Instant,
    alpha: f32,
}

impl Default for FrameTimer {
    fn default() -> Self {
        Self {
            last_frame_gen_at: Instant::now(),
            frame_rate: 0,
            alpha: 0.05,
        }
    }
}

impl FrameTimer {
    pub fn new(alpha: f32) -> Self {
        Self {
            alpha,
            ..Default::default()
        }
    }

    pub fn tick(&mut self) -> u32 {
        let now = Instant::now();
        let duration = now.duration_since(self.last_frame_gen_at);
        let raw_fps = 10u128.pow(9) / duration.as_nanos();

        if self.frame_rate == 0 {
            self.frame_rate = raw_fps as u32;
        } else {
            self.frame_rate = ((self.alpha * raw_fps as f32) + (1.0 - self.alpha) * self.frame_rate as f32) as u32;
        }

        self.last_frame_gen_at = now;

        self.frame_rate
    }
}
