use anyhow::{Result, anyhow};
use enigo::{Axis, Button, Coordinate, Direction, Enigo, Key, Keyboard as _, Mouse as _, Settings};

pub struct Mouse {
    inner: Enigo,
}

impl Mouse {
    pub fn new() -> Result<Self> {
        Ok(Self {
            inner: Enigo::new(&Settings::default())?,
        })
    }
    pub fn position(&self) -> Point {
        let (x, y) = self.inner.location().unwrap_or((0, 0));
        Point { x, y }
    }
    pub fn move_to(&mut self, x: i32, y: i32) -> Result<()> {
        self.inner.move_mouse(x, y, Coordinate::Abs)?;
        Ok(())
    }
    pub fn click(&mut self, button: &str) -> Result<()> {
        self.inner.button(parse_button(button)?, Direction::Click)?;
        Ok(())
    }
    pub fn double_click(&mut self, button: &str) -> Result<()> {
        let button = parse_button(button)?;
        self.inner.button(button, Direction::Click)?;
        std::thread::sleep(std::time::Duration::from_millis(50));
        self.inner.button(button, Direction::Click)?;
        Ok(())
    }
    pub fn button_down(&mut self, button: &str) -> Result<()> {
        self.inner.button(parse_button(button)?, Direction::Press)?;
        Ok(())
    }
    pub fn button_up(&mut self, button: &str) -> Result<()> {
        self.inner
            .button(parse_button(button)?, Direction::Release)?;
        Ok(())
    }
    pub fn scroll(&mut self, delta: i32) -> Result<()> {
        self.inner.scroll(delta, Axis::Vertical)?;
        Ok(())
    }
}

#[derive(Debug)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

pub struct Keyboard {
    inner: Enigo,
}

impl Keyboard {
    pub fn new() -> Result<Self> {
        Ok(Self {
            inner: Enigo::new(&Settings::default())?,
        })
    }
    pub fn type_text(&mut self, text: &str) -> Result<()> {
        self.inner.text(text)?;
        Ok(())
    }
    pub fn press(&mut self, key: &str) -> Result<()> {
        self.inner.key(parse_key(key)?, Direction::Click)?;
        Ok(())
    }
    pub fn key_down(&mut self, key: &str) -> Result<()> {
        self.inner.key(parse_key(key)?, Direction::Press)?;
        Ok(())
    }
    pub fn key_up(&mut self, key: &str) -> Result<()> {
        self.inner.key(parse_key(key)?, Direction::Release)?;
        Ok(())
    }
    pub fn hotkey(&mut self, keys: &[String]) -> Result<()> {
        let parsed: Result<Vec<_>> = keys.iter().map(|key| parse_key(key)).collect();
        let parsed = parsed?;
        for key in &parsed[..parsed.len().saturating_sub(1)] {
            self.inner.key(*key, Direction::Press)?;
        }
        if let Some(key) = parsed.last() {
            self.inner.key(*key, Direction::Click)?;
        }
        for key in parsed[..parsed.len().saturating_sub(1)].iter().rev() {
            self.inner.key(*key, Direction::Release)?;
        }
        Ok(())
    }
}

fn parse_button(value: &str) -> Result<Button> {
    match value.to_ascii_lowercase().as_str() {
        "left" => Ok(Button::Left),
        "right" => Ok(Button::Right),
        "middle" => Ok(Button::Middle),
        _ => Err(anyhow!("unsupported mouse button: {value}")),
    }
}

fn parse_key(value: &str) -> Result<Key> {
    let lower = value.to_ascii_lowercase();
    let key = match lower.as_str() {
        "enter" => Key::Return,
        "escape" | "esc" => Key::Escape,
        "tab" => Key::Tab,
        "backspace" => Key::Backspace,
        "delete" => Key::Delete,
        "space" => Key::Space,
        "up" => Key::UpArrow,
        "down" => Key::DownArrow,
        "left" => Key::LeftArrow,
        "right" => Key::RightArrow,
        "ctrl" | "control" => Key::Control,
        "shift" => Key::Shift,
        "alt" => Key::Alt,
        "win" | "meta" => Key::Meta,
        _ if lower.chars().count() == 1 => Key::Unicode(lower.chars().next().unwrap()),
        _ => return Err(anyhow!("unsupported key: {value}")),
    };
    Ok(key)
}
