use minifb::{Key, KeyRepeat, MouseButton, MouseMode, Window, WindowOptions};
use std::hash::{BuildHasher, Hasher, RandomState};

const CELL: usize = 120;
const SIZE: usize = CELL * 3;
const BG: u32 = 0x1e1e2e;
const GRID: u32 = 0x585b70;
const X_COLOR: u32 = 0xf38ba8;
const O_COLOR: u32 = 0x89b4fa;
const TEXT: u32 = 0xcdd6f4;

const LINES: [[usize; 3]; 8] = [
    [0, 1, 2], [3, 4, 5], [6, 7, 8],
    [0, 3, 6], [1, 4, 7], [2, 5, 8],
    [0, 4, 8], [2, 4, 6],
];

// Smooth monospace text: 8-bit alpha sheets of ASCII 32..=126, made by data/make-font.sh
struct Font {
    alpha: &'static [u8],
    w: usize,
    h: usize,
}
const TITLE: Font = Font { alpha: include_bytes!("../data/font-title.gray"), w: 21, h: 42 };
const BODY: Font = Font { alpha: include_bytes!("../data/font-body.gray"), w: 12, h: 24 };

// (text, top y, font)
const ABOUT: [(&str, usize, Font); 6] = [
    ("Tic Tac Toe", 78, TITLE),
    (concat!("Version ", env!("CARGO_PKG_VERSION")), 130, BODY),
    ("For one or two players", 160, BODY),
    ("By Waqid", 190, BODY),
    ("C to switch opponent", 230, BODY),
    ("F1 to close", 256, BODY),
];

fn winning_line(b: &[char; 9]) -> Option<&'static [usize; 3]> {
    LINES
        .iter()
        .find(|l| b[l[0]] != ' ' && b[l[0]] == b[l[1]] && b[l[1]] == b[l[2]])
}

// Takes a win, else blocks one, else picks any empty square: beatable on purpose
fn computer_move(b: &[char; 9], random: usize) -> usize {
    let empty: Vec<usize> = (0..9).filter(|&i| b[i] == ' ').collect();
    for mark in ['O', 'X'] {
        for &i in &empty {
            let mut next = *b;
            next[i] = mark;
            if winning_line(&next).is_some() {
                return i;
            }
        }
    }
    empty[random % empty.len()]
}

// `zoom` is each mark's size in percent
fn pixel(b: &[char; 9], zoom: &[i32; 9], x: usize, y: usize) -> u32 {
    let (lx, ly) = (x % CELL, y % CELL);
    // 4px grid lines on inner cell borders only
    if (x > 0 && lx < 2) || (lx >= CELL - 2 && x < SIZE - 2) || (y > 0 && ly < 2) || (ly >= CELL - 2 && y < SIZE - 2) {
        return GRID;
    }
    let i = (y / CELL) * 3 + x / CELL;
    let (dx, dy) = ((lx as i32 - 60) * 100 / zoom[i], (ly as i32 - 60) * 100 / zoom[i]);
    match b[i] {
        'X' if dx.abs() <= 35 && dy.abs() <= 35 && ((dx - dy).abs() <= 8 || (dx + dy).abs() <= 8) => X_COLOR,
        'O' if (28 * 28..=38 * 38).contains(&(dx * dx + dy * dy)) => O_COLOR,
        _ => BG,
    }
}

fn fill(buf: &mut [u32], x: usize, y: usize, w: usize, h: usize, color: u32) {
    for row in y..y + h {
        buf[row * SIZE + x..][..w].fill(color);
    }
}

fn draw_confetti(buf: &mut [u32], frame: usize, color: u32) {
    for i in 0..80 {
        // pieces enter from the top at staggered times, then loop
        if let Some(fallen) = (frame * (2 + i % 3)).checked_sub(i * 97 % SIZE) {
            fill(buf, (i * i * 7 + i * 53) % (SIZE - 5), fallen % (SIZE - 8), 5, 8, color);
        }
    }
}

fn blend(bg: u32, fg: u32, alpha: u8) -> u32 {
    let a = alpha as u32;
    [16, 8, 0].iter().fold(0, |out, s| out | (((bg >> s & 255) * (255 - a) + (fg >> s & 255) * a) / 255) << s)
}

fn draw_text(buf: &mut [u32], text: &str, top: usize, font: &Font) {
    let left = (SIZE - text.len() * font.w) / 2;
    for (n, c) in text.bytes().enumerate() {
        let cell = &font.alpha[(c - b' ') as usize * font.w * font.h..][..font.w * font.h];
        for (i, &alpha) in cell.iter().enumerate() {
            let p = &mut buf[(top + i / font.w) * SIZE + left + n * font.w + i % font.w];
            *p = blend(*p, TEXT, alpha);
        }
    }
}

fn draw_about(buf: &mut [u32]) {
    fill(buf, 30, 60, 300, 240, GRID);
    fill(buf, 34, 64, 292, 232, BG);
    for (text, top, font) in &ABOUT {
        draw_text(buf, text, *top, font);
    }
}

fn main() {
    let mut window = Window::new("Tic Tac Toe", SIZE, SIZE, WindowOptions::default())
        .expect("failed to open window");
    window.set_target_fps(60);

    let mut buf = vec![BG; SIZE * SIZE];
    let mut b = [' '; 9];
    let mut player = 'X';
    let mut over = false;
    let mut was_down = false;
    let mut redraw = true;
    let mut about = false;
    let mut vs_computer = false;
    let mut thinking = 0; // frames the computer has waited
    let mut frame = 0; // since the win

    while window.is_open() {
        let down = window.get_mouse_down(MouseButton::Left);
        let click = down && !was_down;
        let f1 = window.is_key_pressed(Key::F1, KeyRepeat::No);
        if f1 || (about && (click || window.is_key_pressed(Key::Escape, KeyRepeat::No))) {
            about = !about;
            redraw = true;
        } else if !about && window.is_key_pressed(Key::C, KeyRepeat::No) {
            vs_computer = !vs_computer;
            thinking = 0;
            redraw = true;
        } else if vs_computer && player == 'O' && !over && !about {
            thinking += 1;
            if thinking == 30 {
                b[computer_move(&b, RandomState::new().build_hasher().finish() as usize)] = 'O';
                (player, thinking) = ('X', 0);
                redraw = true;
            }
        } else if click {
            redraw = true;
            if over {
                (b, player, over, frame) = ([' '; 9], 'X', false, 0);
            } else if let Some((mx, my)) = window.get_mouse_pos(MouseMode::Discard) {
                let i = (my as usize / CELL).min(2) * 3 + (mx as usize / CELL).min(2);
                if b[i] == ' ' {
                    b[i] = player;
                    player = if player == 'X' { 'O' } else { 'X' };
                }
            }
        }
        let line = winning_line(&b);
        if redraw {
            let status = match line {
                _ if about => "About Tic Tac Toe".to_string(),
                Some(l) if vs_computer => {
                    let who = if b[l[0]] == 'X' { "You win" } else { "Computer wins" };
                    format!("{who}! Click to restart (F1: About)")
                }
                Some(l) => format!("{} wins! Click to restart (F1: About)", b[l[0]]),
                None if !b.contains(&' ') => "Draw! Click to restart (F1: About)".to_string(),
                None if vs_computer => {
                    let who = if player == 'X' { "Your" } else { "Computer's" };
                    format!("{who} turn (C: 2 players, F1: About)")
                }
                None => format!("{player}'s turn (C: vs computer, F1: About)"),
            };
            over = line.is_some() || !b.contains(&' ');
            window.set_title(&status);
        }
        let celebrating = line.is_some() && !about;
        if redraw || celebrating {
            redraw = false;
            let mut zoom = [100; 9];
            for &i in line.into_iter().flatten() {
                zoom[i] = 115 - (frame as i32 % 60 - 30).abs() / 2; // 100% to 115% and back each second
            }
            for (n, p) in buf.iter_mut().enumerate() {
                *p = pixel(&b, &zoom, n % SIZE, n / SIZE);
            }
            if let Some(l) = line {
                draw_confetti(&mut buf, frame, if b[l[0]] == 'X' { X_COLOR } else { O_COLOR });
            }
            if about {
                draw_about(&mut buf);
            }
            frame += celebrating as usize;
        }
        was_down = down;
        window.update_with_buffer(&buf, SIZE, SIZE).unwrap();
    }
}

#[test]
fn detects_winner() {
    assert_eq!(winning_line(&['X', 'X', 'X', ' ', ' ', ' ', ' ', ' ', ' ']), Some(&[0, 1, 2]));
    assert_eq!(winning_line(&['O', ' ', ' ', ' ', 'O', ' ', ' ', ' ', 'O']), Some(&[0, 4, 8]));
    assert_eq!(winning_line(&['X', 'O', 'X', 'X', 'O', 'O', 'O', 'X', 'X']), None);
    assert_eq!(winning_line(&[' '; 9]), None);
}

#[test]
fn computer_wins_then_blocks_then_picks_empty() {
    // both sides can win: take the win at 5, not the block at 2
    assert_eq!(computer_move(&['X', 'X', ' ', 'O', 'O', ' ', 'X', ' ', ' '], 0), 5);
    assert_eq!(computer_move(&['X', 'X', ' ', ' ', 'O', ' ', ' ', ' ', ' '], 0), 2);
    let b = ['X', ' ', ' ', ' ', ' ', ' ', ' ', ' ', ' '];
    assert!((0..20).chain([usize::MAX]).all(|random| b[computer_move(&b, random)] == ' '));
    assert_eq!(computer_move(&['X', 'O', 'X', 'X', 'O', 'O', 'O', 'X', ' '], 7), 8);
}

#[test]
fn draws_marks() {
    let mut b = [' '; 9];
    (b[0], b[4]) = ('X', 'O');
    assert_eq!(pixel(&b, &[100; 9], 60, 60), X_COLOR); // X center
    assert_eq!(pixel(&b, &[100; 9], 180 + 33, 180), O_COLOR); // O ring
    assert_eq!(pixel(&b, &[100; 9], 180, 180), BG); // O hole
    assert_eq!(pixel(&b, &[100; 9], 120, 10), GRID);
}

#[test]
fn zoom_grows_marks() {
    let mut b = [' '; 9];
    b[4] = 'O';
    assert_eq!(pixel(&b, &[100; 9], 180 + 42, 180), BG);
    assert_eq!(pixel(&b, &[115; 9], 180 + 42, 180), O_COLOR);
}

#[test]
fn confetti_falls_and_stays_in_bounds() {
    let mut buf = vec![BG; SIZE * SIZE];
    for frame in 0..2000 {
        draw_confetti(&mut buf, frame, X_COLOR);
    }
    assert!(buf[SIZE * (SIZE - 20)..].contains(&X_COLOR));
}

#[test]
fn about_text_is_drawable() {
    for (text, _, font) in &ABOUT {
        assert_eq!(font.alpha.len(), 95 * font.w * font.h);
        assert!(text.bytes().all(|c| (b' '..=b'~').contains(&c)), "unsupported character in {text}");
        assert!(text.len() * font.w <= 292, "{text} overflows the panel");
    }
    assert_eq!((blend(BG, TEXT, 0), blend(BG, TEXT, 255)), (BG, TEXT));
    let mut buf = vec![BG; SIZE * SIZE];
    draw_about(&mut buf);
    assert!(buf.contains(&TEXT));
}
