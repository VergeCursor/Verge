//! A detent adds travel to one running gesture. Preserve subpixel travel in
//! the accumulator until iPadOS can consume a nonzero wheel count.
pub(super) const PERIOD_US: u64 = 8_333;
const FRAMES: usize = 36;
const GRACE: usize = 10;
#[derive(Debug)]
pub(super) struct Wheel {
    frames: [f64; FRAMES],
    carry: f64,
    direction: f64,
    left: usize,
    pub(super) open: bool,
    pub(super) started: bool,
}
impl Default for Wheel {
    fn default() -> Self {
        Self {
            frames: [0.; FRAMES],
            carry: 0.,
            direction: 0.,
            left: 0,
            open: false,
            started: false,
        }
    }
}
impl Wheel {
    pub(super) fn push(&mut self, d: f64) -> bool {
        if d == 0. || !d.is_finite() {
            return false;
        }
        let begin = !self.open;
        if self.direction * d < 0. {
            self.frames.fill(0.);
            self.carry = 0.;
        }
        self.direction = d.signum();
        self.open = true;
        // Smooth attack, then a longer deceleration with zero terminal velocity.
        // Integrate over each frame, so a full impulse always sums to one.
        let curve = |t: f64| t * t * (6. - 8. * t + 3. * t * t);
        let mut prev = 0.;
        for (i, slot) in self.frames.iter_mut().enumerate() {
            let end = curve((i + 1) as f64 / FRAMES as f64);
            *slot += d * (end - prev);
            prev = end;
        }
        self.left = FRAMES + GRACE;
        begin
    }
    pub(super) fn step(&mut self) -> Option<(u8, i8)> {
        if !self.open {
            return None;
        }
        if self.left == 0 {
            self.open = false;
            return std::mem::take(&mut self.started).then_some((4, 0));
        }
        self.left -= 1;
        let travel = self.frames[0];
        self.frames.rotate_left(1);
        self.frames[FRAMES - 1] = 0.;
        if travel == 0. {
            return None;
        }
        let continuous = travel.clamp(-120., 120.);
        if continuous != travel {
            self.frames[0] += travel - continuous;
            self.left = self.left.max(GRACE + 1);
        }
        self.carry += continuous;
        let raw = self.carry.round().clamp(-120., 120.);
        // A zero begin is indistinguishable from an empty gesture to some
        // receivers. Keep both axes in sync and retain fractional movement.
        if raw == 0. {
            return None;
        }
        self.carry -= raw;
        let phase = if self.started { 2 } else { 1 };
        self.started = true;
        Some((phase, raw as i8))
    }
}
#[test]
fn no_empty_scroll_begins_or_updates() {
    for d in [3.6, 36., 61.2, 144., -61.2, -36.] {
        let mut w = Wheel::default();
        w.push(d);
        let frames: Vec<_> = (0..FRAMES + GRACE + 1).filter_map(|_| w.step()).collect();
        assert_eq!(frames[0].0, 1);
        assert_eq!(frames.last(), Some(&(4, 0)));
        assert!(
            frames[..frames.len() - 1]
                .iter()
                .all(|f| f.1.signum() == d.signum() as i8)
        );
        assert_eq!(
            frames.iter().map(|f| f.1 as i32).sum::<i32>(),
            d.round() as i32
        );
        assert!(!w.open);
    }
}
#[test]
fn wheel_response() {
    for spacing in [1, 4, 8, 12, 16, 20, 22, 32, 42] {
        let mut w = Wheel::default();
        let mut events = Vec::new();
        for i in 0..10 * spacing + 60 {
            if i < 10 * spacing && i % spacing == 0 {
                assert_eq!(w.push(-36.), i == 0);
            }
            if let Some(e) = w.step() {
                events.push(e);
            }
        }
        assert_eq!(events.first().unwrap().0, 1);
        assert_eq!(events.last(), Some(&(4, 0)));
        assert!(
            events[1..events.len() - 1]
                .iter()
                .all(|&(p, d)| p == 2 && d < 0)
        );
        assert_eq!(events.iter().map(|e| e.1 as i32).sum::<i32>(), -360);
    }
}
#[test]
fn reverse_mid_swipe() {
    let mut w = Wheel::default();
    w.push(72.);
    assert_eq!((0..FRAMES).find_map(|_| w.step()).unwrap().0, 1);
    assert!(!w.push(-36.));
    let (p, d) = (0..FRAMES).find_map(|_| w.step()).unwrap();
    assert_eq!(p, 2);
    assert!(d < 0);
}
