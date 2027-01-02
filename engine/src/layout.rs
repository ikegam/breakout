//! The boards.
//!
//! One board per level, cycled. Each is exactly COLS x ROWS:
//!   #  brick        S  steel (never breaks)      .  empty
//!   o  the hollow inside of a cage               D  a door into it
//! A ball that gets through a door locks every cage: shutters drop over the
//! doors and items rain for a few seconds. Each board is built around its
//! cage, and puts the doors where its balls naturally end up:
//!   しょうめん  a wide front door at the end of an open avenue
//!   よこあな    side doors, reached by rattling up the chimneys along the walls
//!   うらぐち    the cage has no roof, so the way in is around the back
//!   ふたご      two cages, with doors below and into the shaft between them
//!   えんとつ    a tall narrow cage with a corked door
//!   きんこ      a vault wrapped in bricks, one door on each side
//!   たからばこ  bricks inside the cage: the board only clears from within
//!   にかいだて  two cages joined by a door, so one lock can lead to the next
//!   かざぐるま  four small cages, each with its doors facing a different way
//! A cage's hollow must be a rectangle, though bricks may stand inside it.

use crate::{cell_x, cell_y, COLS, PITCH_X, PITCH_Y, ROWS};

type Art = [&'static str; ROWS];

pub const LAYOUTS: [(&str, Art); 9] = [
    ("しょうめん", [
        "###SSSSSSS###",
        "###SoooooS###",
        "###SoooooS###",
        "###SoooooS###",
        "###SSDDDSS###",
        "####.....####",
        "####.....####",
        "####.....####",
        ".###.....###.",
        ".###.....###.",
        "..##.....##..",
        ".............",
    ]),
    ("よこあな", [
        ".SSSSSSSSSSS.",
        ".DoooooooooD.",
        ".DoooooooooD.",
        ".SSSSSSSSSSS.",
        ".###########.",
        ".###########.",
        ".###########.",
        ".###########.",
        "..#########..",
        "...#######...",
        ".....###.....",
        ".............",
    ]),
    ("うらぐち", [
        ".............",
        ".............",
        "...SDDDDDS...",
        "...SoooooS...",
        "...SoooooS...",
        "...SSSSSSS...",
        "..#########..",
        "..#########..",
        "..#########..",
        "..#########..",
        "...#######...",
        "....#####....",
    ]),
    ("ふたご", [
        "SSSSS...SSSSS",
        "SoooD...DoooS",
        "SoooD...DoooS",
        "SSDSS...SSDSS",
        "##.##...##.##",
        "##.#######.##",
        "#############",
        "##.#######.##",
        "##.#######.##",
        ".#..#####..#.",
        ".............",
        ".............",
    ]),
    ("えんとつ", [
        "####SSSSS####",
        "####SoooS####",
        "####SoooS####",
        "####SoooS####",
        "####SoooS####",
        "####SoooS####",
        "####SoooS####",
        "####SSDSS####",
        "####..#..####",
        ".###.....###.",
        "..##.....##..",
        ".............",
    ]),
    ("きんこ", [
        ".............",
        ".............",
        ".###########.",
        ".#SSSDDDSSS#.",
        ".#SoooooooS#.",
        "..DoooooooD..",
        ".#SoooooooS#.",
        ".#SSSDDDSSS#.",
        ".###########.",
        ".............",
        "..#.#.#.#.#..",
        ".#.#.#.#.#.#.",
    ]),
    ("たからばこ", [
        ".............",
        "..SSSSSSSSS..",
        "..SoooooooS..",
        "..So##o##oS..",
        "..So##o##oS..",
        "..SoooooooS..",
        "..SSSDDDSSS..",
        "#...........#",
        "##...###...##",
        "###.#####.###",
        ".###.....###.",
        "..##.....##..",
    ]),
    ("にかいだて", [
        "##SSSSSSSSS##",
        "##DoooooooD##",
        "##SoooooooS##",
        "##SSSSDSSSS##",
        "###SoooooS###",
        "###SoooooS###",
        "###SSDDDSS###",
        "####.....####",
        ".###.....###.",
        "..##.....##..",
        "...#.....#...",
        ".............",
    ]),
    ("かざぐるま", [
        "SSSSS###SSSSS",
        "SoooD...SoooS",
        "SoooD...SoooS",
        "SSSSS...SDDSS",
        "..##.....##..",
        ".####...####.",
        "..##.....##..",
        "SSDDS...SSSSS",
        "SoooS...DoooS",
        "SoooS...DoooS",
        "SSSSS...SSSSS",
        ".....###.....",
    ]),
];

#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Door {
    pub x: f64,
    pub y: f64,
}

/// The rectangle of world space inside a cage's walls, and the doors into it.
#[derive(Clone, Debug)]
pub struct Cage {
    pub left: f64,
    pub right: f64,
    pub top: f64,
    pub bottom: f64,
    pub doors: Vec<Door>,
}

#[derive(Clone, Debug)]
pub struct Layout {
    pub name: &'static str,
    art: Art,
    pub cages: Vec<Cage>,
    /// Every cage's doors, in order.
    pub doors: Vec<Door>,
}

const SIDES: [(isize, isize); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

impl Layout {
    /// The cell at a row and column: '.' anywhere off the board.
    pub fn at(&self, row: isize, col: isize) -> u8 {
        if row < 0 || col < 0 {
            return b'.';
        }
        let line = self.art.get(row as usize).map(|line| line.as_bytes());
        line.and_then(|line| line.get(col as usize)).copied().unwrap_or(b'.')
    }

    /// Read a board: every patch of 'o' is one cage, and each 'D' touching it
    /// is one of its doors.
    fn parse(name: &'static str, art: Art) -> Layout {
        let mut layout = Layout { name, art, cages: Vec::new(), doors: Vec::new() };
        let mut seen = [[false; COLS]; ROWS];
        for row in 0..ROWS as isize {
            for col in 0..COLS as isize {
                if layout.at(row, col) != b'o' || seen[row as usize][col as usize] {
                    continue;
                }
                seen[row as usize][col as usize] = true;
                let mut stack = vec![(row, col)];
                let mut cells = Vec::new();
                while let Some((r, c)) = stack.pop() {
                    cells.push((r, c));
                    for (dr, dc) in SIDES {
                        let (r, c) = (r + dr, c + dc);
                        if layout.at(r, c) == b'o' && !seen[r as usize][c as usize] {
                            seen[r as usize][c as usize] = true;
                            stack.push((r, c));
                        }
                    }
                }
                let cage = layout.cage(&cells);
                layout.doors.extend(&cage.doors);
                layout.cages.push(cage);
            }
        }
        layout
    }

    fn cage(&self, cells: &[(isize, isize)]) -> Cage {
        let mut found: Vec<(isize, isize)> = Vec::new();
        for (r, c) in cells {
            for (dr, dc) in SIDES {
                let cell = (r + dr, c + dc);
                if self.at(cell.0, cell.1) == b'D' && !found.contains(&cell) {
                    found.push(cell);
                }
            }
        }
        let (mut top, mut bottom, mut left, mut right) = (isize::MAX, 0, isize::MAX, 0);
        for &(r, c) in cells {
            (top, bottom) = (top.min(r), bottom.max(r));
            (left, right) = (left.min(c), right.max(c));
        }
        Cage {
            left: cell_x(left as usize) - PITCH_X / 2.0,
            right: cell_x(right as usize) + PITCH_X / 2.0,
            top: cell_y(top as usize) + PITCH_Y / 2.0,
            bottom: cell_y(bottom as usize) - PITCH_Y / 2.0,
            doors: found.iter().map(|&(r, c)| Door { x: cell_x(c as usize), y: cell_y(r as usize) }).collect(),
        }
    }
}

pub fn all() -> Vec<Layout> {
    LAYOUTS.iter().map(|&(name, art)| Layout::parse(name, art)).collect()
}
