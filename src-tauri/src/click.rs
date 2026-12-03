//! Orta tık öykünmesi. Apple sürücüsü yalnızca sol/sağ tık gönderdiği için orta tık
//! iki hareketten biriyle üretilir:
//! - `Hold`: sol tuşu imleci oynatmadan bir süre basılı tutmak,
//! - `Alt`: Alt basılıyken sol tık.
//!
//! Bu modül Windows'tan bağımsız bir durum makinesidir; hook olayları buraya verir,
//! dönen eylemleri uygular.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Off,
    Hold,
    Alt,
}

impl Mode {
    pub fn parse(s: &str) -> Mode {
        match s {
            "hold" => Mode::Hold,
            "alt" => Mode::Alt,
            _ => Mode::Off,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    LeftDown { x: i32, y: i32, alt: bool },
    LeftUp,
    Move { x: i32, y: i32 },
    /// Basılı tutma süresi doldu.
    Timer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    StartTimer,
    CancelTimer,
    LeftDown,
    LeftClick,
    MiddleDown,
    MiddleUp,
    /// Alt bırakılınca menü çubuğu açılmasın diye etkisiz bir tuş gönder.
    MaskAlt,
}

/// Bu kadar pikselden fazla kıpırdarsa basılı tutma, sürüklemeye döner.
pub const MOVE_SLOP: i32 = 4;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum State {
    #[default]
    Idle,
    Pending { x: i32, y: i32 },
    Middle,
}

#[derive(Debug, Default)]
pub struct Emulator {
    state: State,
}

pub struct Outcome {
    /// Orijinal olay yutulsun mu?
    pub swallow: bool,
    pub actions: Vec<Action>,
}

impl Outcome {
    fn pass() -> Self {
        Self { swallow: false, actions: Vec::new() }
    }
    fn new(swallow: bool, actions: &[Action]) -> Self {
        Self { swallow, actions: actions.to_vec() }
    }
}

impl Emulator {
    /// Basılı tutma bekleniyor mu? (Hook fare hareketlerini yalnızca o zaman gönderir.)
    pub fn is_busy(&self) -> bool {
        self.state != State::Idle
    }

    /// `mode` yalnızca yeni bir basışta okunur; süren bir orta tık ayar değişse de düzgün biter.
    pub fn handle(&mut self, mode: Mode, ev: Event) -> Outcome {
        use Action::*;
        match (self.state, ev) {
            (State::Idle, Event::LeftDown { x, y, alt }) => match mode {
                Mode::Hold => {
                    self.state = State::Pending { x, y };
                    Outcome::new(true, &[StartTimer])
                }
                Mode::Alt if alt => {
                    self.state = State::Middle;
                    Outcome::new(true, &[MaskAlt, MiddleDown])
                }
                _ => Outcome::pass(),
            },
            (State::Pending { x, y }, Event::Move { x: mx, y: my }) => {
                if (mx - x).abs() > MOVE_SLOP || (my - y).abs() > MOVE_SLOP {
                    self.state = State::Idle;
                    Outcome::new(false, &[CancelTimer, LeftDown])
                } else {
                    Outcome::pass()
                }
            }
            (State::Pending { .. }, Event::LeftUp) => {
                self.state = State::Idle;
                Outcome::new(true, &[CancelTimer, LeftClick])
            }
            (State::Pending { .. }, Event::Timer) => {
                self.state = State::Middle;
                Outcome::new(false, &[MiddleDown])
            }
            (State::Middle, Event::LeftUp) => {
                self.state = State::Idle;
                Outcome::new(true, &[MiddleUp])
            }
            // Beklerken ikinci bir basış (olmamalı): yut, durumu koru.
            (State::Pending { .. } | State::Middle, Event::LeftDown { .. }) => Outcome::new(true, &[]),
            _ => Outcome::pass(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Action::*;

    fn down(alt: bool) -> Event {
        Event::LeftDown { x: 100, y: 100, alt }
    }

    #[test]
    fn off_passes_everything() {
        let mut e = Emulator::default();
        assert!(!e.handle(Mode::Off, down(true)).swallow);
        assert!(!e.handle(Mode::Off, Event::LeftUp).swallow);
        assert!(!e.is_busy());
    }

    #[test]
    fn quick_click_is_replayed_as_left_click() {
        let mut e = Emulator::default();
        let o = e.handle(Mode::Hold, down(false));
        assert!(o.swallow);
        assert_eq!(o.actions, vec![StartTimer]);
        let o = e.handle(Mode::Hold, Event::LeftUp);
        assert!(o.swallow);
        assert_eq!(o.actions, vec![CancelTimer, LeftClick]);
        assert!(!e.is_busy());
    }

    #[test]
    fn small_jitter_keeps_waiting_but_drag_becomes_left_down() {
        let mut e = Emulator::default();
        e.handle(Mode::Hold, down(false));
        assert!(e.handle(Mode::Hold, Event::Move { x: 103, y: 98 }).actions.is_empty());
        let o = e.handle(Mode::Hold, Event::Move { x: 110, y: 100 });
        assert!(!o.swallow);
        assert_eq!(o.actions, vec![CancelTimer, LeftDown]);
        // Sürüklemenin sonundaki bırakma olduğu gibi geçer.
        assert!(!e.handle(Mode::Hold, Event::LeftUp).swallow);
    }

    #[test]
    fn hold_becomes_middle_click() {
        let mut e = Emulator::default();
        e.handle(Mode::Hold, down(false));
        assert_eq!(e.handle(Mode::Hold, Event::Timer).actions, vec![MiddleDown]);
        // Orta tuş basılıyken hareket serbest (ör. otomatik kaydırma).
        assert!(e.handle(Mode::Hold, Event::Move { x: 300, y: 300 }).actions.is_empty());
        let o = e.handle(Mode::Hold, Event::LeftUp);
        assert!(o.swallow);
        assert_eq!(o.actions, vec![MiddleUp]);
    }

    #[test]
    fn stale_timer_is_ignored() {
        let mut e = Emulator::default();
        assert!(e.handle(Mode::Hold, Event::Timer).actions.is_empty());
    }

    #[test]
    fn alt_click_is_middle_click() {
        let mut e = Emulator::default();
        assert!(!e.handle(Mode::Alt, down(false)).swallow);
        assert!(!e.handle(Mode::Alt, Event::LeftUp).swallow);
        let o = e.handle(Mode::Alt, down(true));
        assert!(o.swallow);
        assert_eq!(o.actions, vec![MaskAlt, MiddleDown]);
        assert_eq!(e.handle(Mode::Alt, Event::LeftUp).actions, vec![MiddleUp]);
    }

    #[test]
    fn switching_mode_mid_press_still_releases_middle() {
        let mut e = Emulator::default();
        e.handle(Mode::Alt, down(true));
        assert_eq!(e.handle(Mode::Off, Event::LeftUp).actions, vec![MiddleUp]);
    }

    #[test]
    fn parse_modes() {
        assert_eq!(Mode::parse("hold"), Mode::Hold);
        assert_eq!(Mode::parse("alt"), Mode::Alt);
        assert_eq!(Mode::parse("x"), Mode::Off);
    }
}
