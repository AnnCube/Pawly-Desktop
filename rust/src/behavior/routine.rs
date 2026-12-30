use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Habit {
    Wander,
    Pause,
    SitDown,
    Bow,
    Paw,
    Face,
    Scratch,
    Lick,
    PlayToy,
    ChaseBall,
    Sleepy,
}
use Habit::*;
pub const HABITS: [Habit; 11] = [
    Wander, Pause, SitDown, Bow, Paw, Face, Scratch, Lick, PlayToy, ChaseBall, Sleepy,
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rule {
    pub weight: u32,
    pub seconds: f64,
}
pub type Routine = [Rule; HABITS.len()];
impl Habit {
    pub fn key(self) -> &'static str {
        match self {
            Wander => "walk",
            Pause => "pause",
            SitDown => "sit",
            Bow => "stretch",
            Paw => "paw",
            Face => "face",
            Scratch => "scratch",
            Lick => "lick",
            PlayToy => "toy",
            ChaseBall => "ball",
            Sleepy => "nap",
        }
    }
    pub fn default_rule(self) -> Rule {
        let (weight, seconds) = match self {
            Wander => (30, 3.),
            Pause => (12, 1.5),
            SitDown => (10, 3.),
            Bow => (6, 1.3),
            Paw | Face | Scratch | Lick => (5, 4.),
            PlayToy => (9, 17.),
            ChaseBall => (10, 10.),
            Sleepy => (3, 30.),
        };
        Rule { weight, seconds }
    }
    pub fn max_seconds(self) -> f64 {
        if self == Sleepy {
            600.
        } else {
            120.
        }
    }
    pub fn available(self, cat: bool, toy: bool, ball: bool, naps: bool) -> bool {
        match self {
            Paw | Face | Scratch | Lick => cat,
            PlayToy => toy,
            ChaseBall => ball,
            Sleepy => naps,
            _ => true,
        }
    }
    fn allowed(self, m: &Input) -> bool {
        self.available(m.cat != 0, m.toy != 0, m.has_ball != 0, m.sleep != 0)
    }
}

impl Behavior {
    pub(super) fn custom_relax(&mut self, f: &mut Frame, m: &Input, k: f64, rules: Routine) {
        use Activity as A;
        let now = self.clock;
        self.last_ball = (m.has_ball != 0).then_some(m.ball);
        if self.activity == A::None
            || now >= self.deadline
            || self.habit.is_some_and(|h| !h.allowed(m))
        {
            f.batting = 0;
            self.taps = 0;
            self.groom = 0;
            // Give the cat a moment to settle between actions, without drawing every frame.
            if self.activity != A::None && self.habit.take().is_some() {
                self.activity = A::Rest;
                self.deadline = now + self.random(0.3, 0.7);
                f.play(Idle);
                return;
            }
            let weights = HABITS.map(|h| {
                if h.allowed(m) {
                    rules[h as usize].weight
                } else {
                    0
                }
            });
            let total = weights.iter().sum::<u32>();
            let mut draw = self.random(0., total as f64) as u32;
            self.habit = HABITS.into_iter().find(|&h| {
                let weight = weights[h as usize];
                if draw < weight {
                    true
                } else {
                    draw -= weight;
                    false
                }
            });
            let Some(h) = self.habit else {
                self.activity = A::Rest;
                self.deadline = now + 0.5;
                f.play(Idle);
                return;
            };
            self.deadline = now + rules[h as usize].seconds;
            self.activity = match h {
                Wander => {
                    self.plan_walk(f, m, k, f64::INFINITY);
                    A::Stroll
                }
                PlayToy => A::Toy,
                ChaseBall => A::Yarn,
                Sleepy => A::Nap,
                Bow => A::Stretch,
                _ => {
                    self.groom = match h {
                        Paw => 1,
                        Face => 2,
                        Scratch => 3,
                        Lick => 4,
                        _ => 0,
                    };
                    A::Rest
                }
            };
            f.restart = 1;
        }
        match self.activity {
            A::Stroll => {
                if (self.destination - f.pos).len() <= 3. {
                    self.plan_walk(f, m, k, f64::INFINITY);
                }
                self.walk_or_watch(f, m, k);
            }
            A::Yarn => self.yarn(f, m, k),
            A::Toy => f.play(Play),
            A::Nap => f.play(Sleep),
            A::Stretch => f.play(Stretch),
            _ => {
                f.grooming = self.groom;
                f.gaze = 0.38 * (now * 1.7).sin();
                f.play(if self.habit == Some(SitDown) || self.groom != 0 {
                    Sit
                } else {
                    Idle
                });
            }
        }
    }
}
