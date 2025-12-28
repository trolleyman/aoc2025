use anyhow::{Context, Result, bail};
use std::path::Path;

type DialCode = i32;

pub const DIAL_MAX_CODE: DialCode = 100;

#[derive(Debug, PartialEq, Eq, Copy, Clone)]
pub struct Dial(DialCode);

impl Dial {
    pub fn new(code: DialCode) -> Self {
        Dial(Self::normalize_code(code))
    }

    fn normalize_code(code: DialCode) -> DialCode {
        code.rem_euclid(DIAL_MAX_CODE)
    }

    pub fn rotate(&self, dir: Direction, by: DialCode) -> Dial {
        self.rotate_clicks(dir, by).0
    }

    /// Rotates the dial by `by` in direction `dir`.
    ///
    /// Returns the new dial and the number of times the dial landed on 0.
    ///
    /// # Examples
    /// ```rust
    /// # use aoc2025::days::d1::{Dial, Direction};
    /// // 5 clicks for 5 rotations
    /// assert_eq!((Dial::new(50), 5), Dial::new(50).rotate_clicks(Direction::Right, 500));
    ///
    /// // If 0 is landed on, return 1 click
    /// assert_eq!((Dial::new(0), 1), Dial::new(50).rotate_clicks(Direction::Right, 50));
    ///
    /// // If 0 is turned from, don't count
    /// assert_eq!((Dial::new(50), 0), Dial::new(0).rotate_clicks(Direction::Right, 50));
    /// ```
    pub fn rotate_clicks(&self, dir: Direction, by: DialCode) -> (Dial, usize) {
        // println!("Rotating {} {:?} by {}", self, dir, by);
        let new_code = if dir == Direction::Left {
            self.0 - by
        } else {
            self.0 + by
        };
        let mut clicks = new_code.div_euclid(DIAL_MAX_CODE).abs() as usize;
        let new_dial = Dial::new(new_code);
        if by > 0 && dir == Direction::Left {
            if new_dial.0 == 0 {
                // landed on 0
                clicks += 1;
            } else if self.0 == 0 {
                // already on 0
                clicks -= 1;
            }
        };
        // println!(
        //     "New code: {} ({} clicks), New dial: {}",
        //     new_code, clicks, new_dial
        // );
        (new_dial, clicks)
    }
}

impl std::fmt::Display for Dial {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:02}", self.0)
    }
}

#[derive(Debug, PartialEq, Eq, Copy, Clone)]
pub enum Direction {
    Left,
    Right,
}

pub fn part1<P: AsRef<Path>>(path: P) -> Result<usize> {
    let mut dial = Dial::new(50);
    let mut clicks = 0;
    for line in crate::load_lines(path)? {
        let line = line?;
        let dir = match line.get(0..1) {
            Some("L") => Direction::Left,
            Some("R") => Direction::Right,
            Some(dir) => bail!("Invalid direction: {:?}", dir),
            None => bail!("Invalid format line: {:?}", line),
        };

        let num: DialCode = match line.get(1..) {
            Some(num) => num
                .parse()
                .with_context(|| format!("Failed to parse number: {:?}", num))?,
            None => bail!("Invalid format line: {:?}", line),
        };
        let new_dial = dial.rotate(dir, num);
        let click = new_dial.0 == 0;
        clicks += if click { 1 } else { 0 };
        println!(
            "{:<7 }: {} => {}{}",
            line,
            dial,
            new_dial,
            if click { " ***CLICK***" } else { "" }
        );
        dial = new_dial;
    }
    println!("Clicks: {}", clicks);
    Ok(clicks)
}

pub fn part2<P: AsRef<Path>>(path: P) -> Result<usize> {
    let mut dial = Dial::new(50);
    let mut clicks = 0;
    for line in crate::load_lines(path)? {
        let line = line?;
        let dir = match line.get(0..1) {
            Some("L") => Direction::Left,
            Some("R") => Direction::Right,
            Some(dir) => bail!("Invalid direction: {:?}", dir),
            None => bail!("Invalid format line: {:?}", line),
        };

        let num: DialCode = match line.get(1..) {
            Some(num) => num
                .parse()
                .with_context(|| format!("Failed to parse number: {:?}", num))?,
            None => bail!("Invalid format line: {:?}", line),
        };
        let (new_dial, new_clicks) = dial.rotate_clicks(dir, num);
        print!("{:<7 }: {} => {}", line, dial, new_dial);
        for _ in 0..new_clicks {
            print!(" ***CLICK***");
        }
        clicks += new_clicks;
        println!();
        dial = new_dial;
    }
    println!("Clicks: {}", clicks);
    Ok(clicks)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rotate_clicks() {
        // 5 clicks for 5 rotations
        assert_eq!(
            (Dial::new(50), 5),
            Dial::new(50).rotate_clicks(Direction::Right, 500)
        );
        assert_eq!(
            (Dial::new(50), 5),
            Dial::new(50).rotate_clicks(Direction::Left, 500)
        );

        // If 0 is landed on, return 1 click
        assert_eq!(
            (Dial::new(0), 1),
            Dial::new(50).rotate_clicks(Direction::Right, 50)
        );
        assert_eq!(
            (Dial::new(0), 1),
            Dial::new(50).rotate_clicks(Direction::Left, 50)
        );
        assert_eq!(
            (Dial::new(0), 2),
            Dial::new(50).rotate_clicks(Direction::Left, 150)
        );
        assert_eq!(
            (Dial::new(0), 2),
            Dial::new(50).rotate_clicks(Direction::Right, 150)
        );

        // If 0 is turned from, don't count
        assert_eq!(
            (Dial::new(50), 0),
            Dial::new(0).rotate_clicks(Direction::Right, 50)
        );
        assert_eq!(
            (Dial::new(50), 0),
            Dial::new(0).rotate_clicks(Direction::Left, 50)
        );
        assert_eq!(
            (Dial::new(50), 1),
            Dial::new(0).rotate_clicks(Direction::Left, 150)
        );
        assert_eq!(
            (Dial::new(50), 1),
            Dial::new(0).rotate_clicks(Direction::Right, 150)
        );
    }
}
