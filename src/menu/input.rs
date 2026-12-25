use super::*;

#[derive(Default)]
pub struct State {
    pub(super) confirming: bool,
    pub(super) selection: u32,
    pub(super) tab: u32,
    pub(super) line: u32,
}

#[derive(Clone, Copy)]
pub(super) struct Rows {
    pub count: usize,
    pub first: f32,
    pub gap: f32,
    pub right: f32,
}

pub(super) fn rows(mode: Mode, confirming: bool) -> Rows {
    let (count, first, gap, right) = match mode {
        Mode::Title => (5, 577., 68., 730.),
        Mode::Pause if confirming => (2, 560., 78., 745.),
        Mode::Pause => (5, 411., 85., 745.),
        Mode::Death => (2, 607., 85., 710.),
        Mode::Upgrade => (3, 455., 143., 1798.),
        _ => (0, 0., 1., 0.),
    };
    Rows {
        count,
        first,
        gap,
        right,
    }
}
impl Rows {
    pub fn y(self, row: usize) -> f32 {
        self.first + self.gap * row as f32
    }
    fn hit(self, point: Vec2) -> Option<usize> {
        if !(100.0..self.right).contains(&point.x) {
            return None;
        }
        let offset = (point.y - self.first) / self.gap;
        let index = offset.round();
        ((0.0..self.count as f32).contains(&index) && (offset - index).abs() < 0.49)
            .then_some(index as usize)
    }
}

pub(super) fn on_footer(mouse: Vec2, x: f32, width: f32) -> bool {
    (963.0..1050.).contains(&mouse.y) && (x - 10.0..x + width).contains(&mouse.x)
}

fn log(s: &mut Session, mouse: Vec2, click: bool, back: bool, mut lr: i32) {
    if back || click && on_footer(mouse, 1640., 172.) {
        s.log_open = false;
        return;
    }
    if click {
        if on_footer(mouse, 108., 179.) {
            lr = -1;
        }
        if on_footer(mouse, 303., 179.) {
            lr = 1;
        }
        if (108.0..567.).contains(&mouse.x) && (341.0..887.).contains(&mouse.y) {
            crate::story::select_page(&mut s.game, ((mouse.y - 341.) / 91.) as usize);
        }
    }
    if lr != 0 {
        crate::story::turn_page(&mut s.game, lr.signum());
    }
}

pub(super) fn tab_hit(mouse: Vec2) -> Option<usize> {
    if !(137.0..224.).contains(&mouse.y) || mouse.x < TAB_START {
        return None;
    }
    let tab = ((mouse.x - TAB_START) / TAB_WIDTH) as usize;
    (tab < GUIDE.len()).then_some(tab)
}

// The six small marks are direct shortcuts. Anywhere else on the
// district selector, the left and right halves work like the arrows.
fn district_choice(id: u8, change: i32, click: bool, mouse: Vec2) -> u8 {
    let mut dir = change;
    if click && (435.0..533.).contains(&mouse.y) && (100.0..754.).contains(&mouse.x) {
        if mouse.x >= MARK_START {
            return ((mouse.x - MARK_START) / MARK_STEP) as u8;
        }
        dir = if mouse.x < 458. { -1 } else { 1 };
    }
    (i32::from(id) + dir).rem_euclid(6) as u8
}

fn start(s: &mut Session, intro: bool) {
    s.start(intro);
    s.game.haunt.reduced = !s.flash;
}

pub fn tick(s: &mut Session, i: &Input) {
    let mode = s.mode;
    let moved = i.mouse != s.last_cursor;
    s.last_cursor = i.mouse;
    let mouse = i.mouse * Vec2::new(1920., 1080.);
    let click = i.pressed("LMB");
    let back = i.pressed("ESC") || i.pressed("TAB") || i.pressed("RMB");
    let delta =
        |positive: &str, negative: &str| i.pressed(positive) as i32 - i.pressed(negative) as i32;
    let lr = (delta("RIGHT", "LEFT") + delta("D", "A")).signum();
    let vertical = (delta("DOWN", "UP") + delta("S", "W")).signum();
    let accept = i.pressed("ENTER") || i.pressed("SPACE");
    if mode == Mode::Pause && s.log_open {
        log(s, mouse, click, back || i.pressed("C"), lr);
        return;
    }
    if crate::archive::Archive::update(s, i, lr, mouse) {
        return;
    }
    let footer = |x, w| click && on_footer(mouse, x, w);
    if !s.menu_state.confirming {
        if footer(SOUND, 235.) && !i.pressed("M") {
            s.mute = !s.mute;
        }
        if i.pressed("V") || footer(EFFECTS, 370.) {
            s.flash = !s.flash;
            s.game.haunt.reduced = !s.flash;
        }
    }
    if mode == Mode::Brief {
        let cases = guide::cases(s.guide_page);
        if back || footer(LEFT, 175.) {
            s.enter(s.prev);
            return;
        }
        // Zero keeps focus on the page. Enter then returns to the
        // previous menu, as it does on pages without case links.
        let hit = guide::case_hit(s.guide_page, mouse);
        if vertical != 0 && !cases.is_empty() {
            let n = cases.len() as i32;
            let pos = if s.choice == 0 && vertical < 0 {
                0
            } else {
                s.choice as i32 - 1
            };
            s.choice = (pos + vertical).rem_euclid(n) as usize + 1;
        } else if moved || click {
            s.choice = hit.map_or(0, |i| i + 1);
        }
        if accept || (click && hit.is_some()) {
            if s.choice == 0 {
                s.enter(s.prev);
            } else {
                s.archive = Default::default();
                s.archive.index = cases[s.choice - 1];
                s.archive.open = true;
                if !s.mute {
                    s.audio.select(false);
                }
            }
            return;
        }
        let count = GUIDE.len() as i32;
        let mut next = (s.guide_page as i32 + lr).rem_euclid(count) as usize;
        if click && let Some(index) = tab_hit(mouse) {
            next = index;
        }
        if let Some(index) = GUIDE.iter().position(|(key, _)| i.pressed(key)) {
            next = index;
        }
        if next != s.guide_page {
            s.guide_page = next;
            s.choice = 0;
            s.menu_state.tab = s.frame;
        }
        return;
    }
    let confirming = s.menu_state.confirming;
    let list = rows(mode, confirming);
    if list.count == 0 {
        return;
    }
    let before = s.choice;
    s.choice = (s.choice as i32 + vertical).rem_euclid(list.count as i32) as usize;
    let mut picked = false;
    if (click || (moved && vertical == 0 && !accept))
        && let Some(row) = list.hit(mouse)
    {
        s.choice = row;
        picked = click;
    }
    if s.choice != before {
        s.menu_state.selection = s.frame;
    }
    let chosen = accept || picked || footer(LEFT, 215.);
    match mode {
        Mode::Title => {
            if s.choice != 1 {
                let next = district_choice(s.district, lr, click, mouse);
                if next != s.district {
                    s.district = next;
                    s.menu_state.line = s.frame;
                }
            }
            if chosen {
                match s.choice {
                    0..=2 => start(s, true),
                    3 => s.enter(Mode::Brief),
                    _ => s.quit = true,
                }
            }
        }
        Mode::Pause if confirming => {
            if back || chosen {
                s.menu_state.confirming = false;
                if chosen && !back && s.choice == 1 {
                    s.save();
                    s.enter(Mode::Title);
                } else {
                    s.choice = 0;
                    s.menu_state.selection = s.frame;
                }
            }
        }
        Mode::Pause => {
            if back {
                s.enter(Mode::Play);
            } else if i.pressed("C") || (chosen && s.choice == 2) {
                s.log_open = true;
            } else if s.choice == 3 {
                let step = if picked && mouse.x < 583. {
                    -1
                } else if chosen {
                    1
                } else {
                    lr
                };
                s.sen = ((s.sen * 10.).round() + step as f32).clamp(3., 25.) * 0.1;
            } else if chosen {
                match s.choice {
                    0 => s.enter(Mode::Play),
                    1 => s.enter(Mode::Brief),
                    4 => {
                        s.menu_state.confirming = true;
                        s.choice = 0;
                        s.menu_state.selection = s.frame;
                    }
                    _ => (),
                }
            }
        }
        Mode::Death if s.age > 24 && (chosen || back) => {
            if back || s.choice == 1 {
                s.enter(Mode::Title)
            } else {
                start(s, false)
            }
        }
        Mode::Upgrade => {
            let number = ["1", "2", "3"].iter().position(|key| i.pressed(key));
            if chosen || number.is_some() {
                s.game.choose(number.unwrap_or(s.choice));
                s.effects = Default::default();
                s.opened = 0.;
                s.enter(Mode::Play);
            }
        }
        _ => (),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn station_shortcuts_and_wrapping_agree() {
        for index in 0..6 {
            let x = MARK_START + MARK_STEP * (index as f32 + 0.5);
            assert_eq!(district_choice(1, 0, true, Vec2::new(x, 482.)), index);
        }
        assert_eq!(district_choice(0, 0, true, Vec2::new(297., 482.)), 5);
        assert_eq!(district_choice(5, 0, true, Vec2::new(624., 482.)), 0);
        assert_eq!(district_choice(0, -1, false, Vec2::ZERO), 5);
        assert_eq!(district_choice(5, 1, false, Vec2::ZERO), 0);
    }
    #[test]
    fn drawn_rows_and_tabs_match_pointer_targets() {
        for mode in [Mode::Title, Mode::Pause, Mode::Upgrade, Mode::Death] {
            for confirming in [true, false] {
                let list = rows(mode, confirming);
                for row in 0..list.count {
                    for x in [121., list.right - 1.] {
                        assert_eq!(list.hit(Vec2::new(x, list.y(row))), Some(row));
                    }
                }
                assert_eq!(list.hit(Vec2::new(150., list.first - list.gap)), None);
                assert_eq!(list.hit(Vec2::new(list.right + 1., list.first)), None);
            }
        }
        for index in 0..GUIDE.len() {
            let x = TAB_START + (index as f32 + 0.5) * TAB_WIDTH;
            assert_eq!(tab_hit(Vec2::new(x, 179.)), Some(index));
        }
    }
}
