pub mod gpu;

pub mod animation;
pub mod behavior;
pub mod rig;

#[cfg(test)]
mod tests {
    use super::*;
    use behavior::{Action, Behavior, Frame, Input, Point};
    use std::mem::size_of;
    #[test]
    fn engine_data_layout() {
        assert_eq!(size_of::<Point>(), 16);
        assert_eq!(size_of::<Input>(), 144);
        assert_eq!(size_of::<Frame>(), 160);
        assert_eq!(size_of::<animation::Pose>(), 168);
        assert_eq!(size_of::<animation::Params>(), 68);
        assert_eq!(size_of::<animation::Spot>(), 20);
        assert_eq!(size_of::<rig::Geometry>(), 8480);
    }
    fn sample(x: f64, y: f64) -> Input {
        Input {
            cursor: Point { x, y },
            dt: 1. / 60.,
            size: 0.72,
            volume: -1.,
            cat: 1,
            roam: 1,
            ..Default::default()
        }
    }
    #[test]
    fn far_press_never_changes_the_chase() {
        let mut cat = Behavior::new(33);
        let mut control = Behavior::new(33);
        let mut input = sample(2300., 400.);
        for tick in 0..120 {
            let expected = control.step(&input);
            input.buttons = 1;
            input.clicks = i32::from(tick == 0);
            let f = cat.step(&input);
            assert_eq!(
                (f.pos.x, f.pos.y, f.action, f.cue),
                (
                    expected.pos.x,
                    expected.pos.y,
                    expected.action,
                    expected.cue
                )
            );
            input.buttons = 0;
            input.clicks = 0;
        }
    }
    #[test]
    fn sprint_brakes_only_for_a_real_turn() {
        let mut cat = Behavior::new(43);
        cat.jump(Point { x: 0., y: 0. });
        for i in 1..=60 {
            cat.step(&sample(i as f64 * 25., 0.));
        }
        for i in 0..10 {
            assert_eq!(cat.step(&sample(1500. - (i % 2) as f64 * 8., 0.)).skid, 0.)
        }
        let before = cat.step(&sample(1500., 0.));
        let after = cat.step(&sample(100., 0.));
        assert!(after.skid > 0.9 && after.pos.x > before.pos.x);
    }
    #[test]
    fn stretch_finishes_at_host_precision() {
        let mut cat = Behavior::new(91);
        let mut m = sample(400., 400.);
        let mut seen = false;
        let mut action = Action::Idle;
        for _ in 0..60 * 90 {
            let f = cat.step(&m);
            if action == Action::Stretch && f.action != action {
                return;
            }
            if f.action != action || f.restart != 0 {
                m.elapsed = 0.;
            }
            action = f.action;
            m.elapsed += m.dt;
            if action == Action::Stretch {
                seen = true;
                m.elapsed = m.elapsed.min(1.3_f32 as f64)
            }
        }
        panic!("no completed stretch, started={seen}")
    }
    #[test]
    fn invalid_delta_is_rejected_without_advancing() {
        let mut input = sample(999., 300.);
        input.dt = 0.;
        let mut cat = Behavior::new(42);
        let before = cat.position();
        cat.step(&input);
        assert_eq!(cat.position().x, before.x);
        assert_eq!(cat.step(&sample(400., 400.)).pos.x, 400.);
    }
}

#[cfg(test)]
mod braking_tests {
    use super::behavior::{Behavior, Input, Point};
    fn reverse(fps: u32, speed: f64, room: f64) -> (f64, f64) {
        let mut cat = Behavior::new(43);
        let mut m = Input {
            dt: 1. / fps as f64,
            size: 0.95,
            volume: -1.,
            cat: 1,
            roam: 1,
            min: Point {
                x: -2000.,
                y: -800.,
            },
            max: Point { x: 5000., y: 800. },
            ..Default::default()
        };
        cat.jump(Point::default());
        let mut start = 0.;
        for i in 1..=fps {
            m.cursor.x = speed * i as f64 * m.dt;
            start = cat.step(&m).pos.x;
        }
        let mut peak = start;
        m.max.x = start + room;
        m.cursor.x = 0.;
        let mut duration = 0.;
        for _ in 0..fps {
            let f = cat.step(&m);
            assert!(f.pos.x <= m.max.x + 1e-6);
            peak = peak.max(f.pos.x);
            if f.skid > 0. {
                duration += m.dt;
            }
        }
        (peak - start, duration)
    }
    #[test]
    fn high_speed_reversal() {
        for fps in [30, 60, 120] {
            let (slow, _) = reverse(fps, 600., 5000.);
            let (distance, duration) = reverse(fps, 1500., 5000.);
            let (fast, _) = reverse(fps, 2200., 5000.);
            assert!(slow < distance && distance < fast);
            println!("{fps} fps: {slow:.1} / {distance:.1} / {fast:.1} px; {duration:.3} s");
            assert!((309.0..=322.0).contains(&distance));
            assert!((0.53..=0.58).contains(&duration));
            let (limited, _) = reverse(fps, 1500., 50.);
            assert!((limited - 50.).abs() < 1e-6);
        }
    }
}
