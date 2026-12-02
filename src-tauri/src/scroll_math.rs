//! Kaydırma dönüşümünün Windows'tan bağımsız, test edilebilir kısmı.

/// Hız çarpanı ve yön tersine çevirme. Küçük deltalar (ör. 0.5x hızda 1)
/// kaybolmasın diye kesirli kalan bir sonraki olaya taşınır.
#[derive(Default, Debug)]
pub struct Scaler {
    remainder: f32,
}

impl Scaler {
    pub fn scale(&mut self, delta: i32, speed: f32, invert: bool) -> i32 {
        let signed = if invert { -delta } else { delta };
        // Yön değişince eski kalan yeni yöne sızmasın.
        if (self.remainder > 0.0 && signed < 0) || (self.remainder < 0.0 && signed > 0) {
            self.remainder = 0.0;
        }
        let exact = signed as f32 * speed + self.remainder;
        let out = exact.trunc();
        self.remainder = exact - out;
        out as i32
    }
}

/// Toplam deltayı birkaç tick'e yayar. Yeni olay gelirse kalan miktara eklenir
/// ve sayaç yeniden başlar; böylece hızlı art arda kaydırmalarda hiçbir şey kaybolmaz.
#[derive(Default, Debug)]
pub struct Smoother {
    pending: i32,
    steps_left: u32,
}

impl Smoother {
    pub fn push(&mut self, delta: i32, steps: u32) {
        self.pending += delta;
        self.steps_left = steps.max(1);
    }

    pub fn is_idle(&self) -> bool {
        self.pending == 0
    }

    /// Bu tick'te gönderilecek miktar. Başta büyük, sona doğru küçük adımlar
    /// (kalanın 1/steps_left'i) yumuşak bir yavaşlama hissi verir.
    pub fn tick(&mut self) -> i32 {
        if self.pending == 0 {
            self.steps_left = 0;
            return 0;
        }
        // pending * 2 / (n + 1): adımlar doğrusal olarak küçülür, son adımda kalan biter.
        let steps = self.steps_left.max(1) as i32;
        let mut step = self.pending * 2 / (steps + 1);
        if step == 0 {
            step = self.pending.signum();
        }
        self.pending -= step;
        self.steps_left = self.steps_left.saturating_sub(1);
        if self.steps_left == 0 && self.pending != 0 {
            step += self.pending;
            self.pending = 0;
        }
        step
    }
}

/// Aygıt yolu, donanım kimliği veya örnek kimliği Magic Mouse 2'ye mi ait?
/// Bluetooth: `..._VID&0001004c_PID&0269...` (Apple BT vendor 0x004C),
/// USB (kablo ile şarjda): `VID_05AC&PID_0269`.
pub fn is_magic_mouse_id(id: &str) -> bool {
    let id = id.to_ascii_lowercase();
    let pid = id.contains("pid&0269") || id.contains("pid_0269");
    let vid = id.contains("vid&0001004c")
        || id.contains("vid&0002004c")
        || id.contains("vid&000205ac")
        || id.contains("vid&000105ac")
        || id.contains("vid_004c")
        || id.contains("vid_05ac");
    pid && vid
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scaler_identity() {
        let mut s = Scaler::default();
        assert_eq!(s.scale(120, 1.0, false), 120);
        assert_eq!(s.scale(-30, 1.0, false), -30);
    }

    #[test]
    fn scaler_inverts() {
        let mut s = Scaler::default();
        assert_eq!(s.scale(120, 1.0, true), -120);
    }

    #[test]
    fn scaler_keeps_fractions() {
        let mut s = Scaler::default();
        let total: i32 = (0..4).map(|_| s.scale(1, 0.5, false)).sum();
        assert_eq!(total, 2);
    }

    #[test]
    fn scaler_resets_remainder_on_direction_change() {
        let mut s = Scaler::default();
        assert_eq!(s.scale(1, 0.5, false), 0);
        assert_eq!(s.scale(-1, 0.5, false), 0);
        assert_eq!(s.scale(-1, 0.5, false), -1);
    }

    #[test]
    fn smoother_preserves_total() {
        for (delta, steps) in [(120, 15), (-120, 15), (7, 15), (360, 4), (1, 1), (-5, 50)] {
            let mut sm = Smoother::default();
            sm.push(delta, steps);
            let mut total = 0;
            let mut ticks = 0;
            while !sm.is_idle() {
                total += sm.tick();
                ticks += 1;
                assert!(ticks <= steps as usize + 1, "çok fazla tick: {delta} {steps}");
            }
            assert_eq!(total, delta, "delta={delta} steps={steps}");
        }
    }

    #[test]
    fn smoother_merges_new_input() {
        let mut sm = Smoother::default();
        sm.push(120, 10);
        let first = sm.tick();
        sm.push(120, 10);
        let mut total = first;
        while !sm.is_idle() {
            total += sm.tick();
        }
        assert_eq!(total, 240);
    }

    #[test]
    fn smoother_decelerates() {
        let mut sm = Smoother::default();
        sm.push(240, 8);
        let a = sm.tick();
        let mut last = a;
        while !sm.is_idle() {
            last = sm.tick();
        }
        assert!(a > last, "ilk adım {a}, son adım {last}");
    }

    #[test]
    fn magic_mouse_ids() {
        assert!(is_magic_mouse_id(r"\\?\hid#{00001124-0000-1000-8000-00805f9b34fb}_vid&0001004c_pid&0269&col01#9&2"));
        assert!(is_magic_mouse_id(r"BTHENUM\{00001124-0000-1000-8000-00805f9b34fb}_VID&0001004C_PID&0269"));
        assert!(is_magic_mouse_id(r"USB\VID_05AC&PID_0269&MI_01"));
        assert!(!is_magic_mouse_id(r"HID\VID_046D&PID_C52B&MI_01"));
        // Magic Trackpad 2 (0x0265) eşleşmemeli.
        assert!(!is_magic_mouse_id(r"BTHENUM\{00001124}_VID&0001004C_PID&0265"));
    }
}
