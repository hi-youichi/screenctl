use anyhow::{Context, Result};
use enigo::{Button, Coordinate, Direction, Enigo, Key, Keyboard, Mouse, Settings};
use serde::Deserialize;
use std::{
    fs, thread,
    time::{Duration, Instant},
};

use crate::{capture, window};

#[derive(Debug, Deserialize)]
pub struct Workflow {
    pub name: Option<String>,
    pub target: Option<Target>,
    pub steps: Vec<Step>,
    pub retry: Option<u32>,
    pub error_screenshot: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct Target {
    pub id: Option<u64>,
    pub title_contains: Option<String>,
    pub activate: Option<bool>,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum Step {
    Wait {
        wait: u64,
    },
    Activate {
        activate: bool,
    },
    Type {
        #[serde(rename = "type")]
        text: String,
    },
    Press {
        press: String,
    },
    Hotkey {
        hotkey: Vec<String>,
    },
    Click {
        click: ClickAction,
    },
    Screenshot {
        screenshot: ScreenshotAction,
    },
}

#[derive(Debug, Deserialize)]
pub struct ClickAction {
    pub x: i32,
    pub y: i32,
    pub button: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ScreenshotAction {
    pub path: String,
}

pub fn run(path: &str, dry_run: bool, timeout_ms: u64) -> Result<()> {
    let content =
        fs::read_to_string(path).with_context(|| format!("failed to read workflow: {path}"))?;
    let workflow: Workflow = serde_yaml::from_str(&content).context("invalid workflow YAML")?;
    let target = resolve_target(workflow.target.as_ref())?;
    if let Some(name) = &workflow.name {
        println!("running workflow: {name}");
    }
    if !dry_run
        && workflow
            .target
            .as_ref()
            .is_some_and(|item| item.activate.unwrap_or(false))
    {
        activate_target(target.as_ref())?;
    }
    let started = Instant::now();

    for (index, step) in workflow.steps.iter().enumerate() {
        if started.elapsed() > Duration::from_millis(timeout_ms) {
            anyhow::bail!("workflow exceeded timeout of {timeout_ms}ms");
        }
        println!("step {}: {step:?}", index + 1);
        if dry_run {
            continue;
        }
        let attempts = workflow.retry.unwrap_or(0).saturating_add(1);
        let mut last_error = None;
        for attempt in 0..attempts {
            match execute_step(step, target.as_ref(), started, timeout_ms) {
                Ok(()) => {
                    last_error = None;
                    break;
                }
                Err(error) => {
                    eprintln!(
                        "step {} attempt {} failed: {error:#}",
                        index + 1,
                        attempt + 1
                    );
                    last_error = Some(error);
                    if attempt + 1 < attempts {
                        thread::sleep(Duration::from_millis(100));
                    }
                }
            }
        }
        if let Some(error) = last_error {
            if let Some(path) = &workflow.error_screenshot
                && let Err(capture_error) = capture::screen(path)
            {
                eprintln!("failed to save error screenshot: {capture_error:#}");
            }
            return Err(error).with_context(|| format!("workflow step {} failed", index + 1));
        }
    }
    Ok(())
}

fn resolve_target(target: Option<&Target>) -> Result<Option<window::WindowInfo>> {
    let Some(target) = target else {
        return Ok(None);
    };
    let selected = window::list_windows()?.into_iter().find(|item| {
        target.id.is_none_or(|id| item.id == id)
            && target
                .title_contains
                .as_ref()
                .is_none_or(|title| item.title.contains(title))
    });
    selected
        .context("workflow target window was not found")
        .map(Some)
}

fn execute_step(
    step: &Step,
    target: Option<&window::WindowInfo>,
    started: Instant,
    timeout_ms: u64,
) -> Result<()> {
    match step {
        Step::Wait { wait } => {
            let elapsed = started.elapsed();
            let timeout = Duration::from_millis(timeout_ms);
            if elapsed >= timeout {
                anyhow::bail!("workflow exceeded timeout of {timeout_ms}ms");
            }
            thread::sleep(Duration::from_millis(*wait).min(timeout - elapsed));
        }
        Step::Activate { activate } if *activate => {
            let target = target.context("activate requires a workflow target")?;
            window::activate(target.id)?;
        }
        Step::Activate { .. } => {}
        Step::Type { text } => {
            activate_target(target)?;
            let mut input = Enigo::new(&Settings::default())?;
            input.text(text)?;
        }
        Step::Press { press } => {
            activate_target(target)?;
            let mut input = Enigo::new(&Settings::default())?;
            input.key(parse_key(press)?, Direction::Click)?;
        }
        Step::Hotkey { hotkey } => {
            activate_target(target)?;
            let mut input = Enigo::new(&Settings::default())?;
            let keys: Result<Vec<_>> = hotkey.iter().map(|key| parse_key(key)).collect();
            let keys = keys?;
            for key in &keys[..keys.len().saturating_sub(1)] {
                input.key(*key, Direction::Press)?;
            }
            if let Some(key) = keys.last() {
                input.key(*key, Direction::Click)?;
            }
            for key in keys[..keys.len().saturating_sub(1)].iter().rev() {
                input.key(*key, Direction::Release)?;
            }
        }
        Step::Click { click } => {
            activate_target(target)?;
            let (x, y) = window::resolve_point(target, click.x, click.y, target.is_some());
            let mut input = Enigo::new(&Settings::default())?;
            input.move_mouse(x, y, Coordinate::Abs)?;
            input.button(
                parse_button(click.button.as_deref().unwrap_or("left"))?,
                Direction::Click,
            )?;
        }
        Step::Screenshot { screenshot } => {
            let target = target.context("screenshot requires a workflow target")?;
            capture::window(Some(&target.title), None, Some(target.id), &screenshot.path)?;
        }
    }
    Ok(())
}

fn activate_target(target: Option<&window::WindowInfo>) -> Result<()> {
    if let Some(target) = target {
        window::activate(target.id)?;
    }
    Ok(())
}

fn parse_button(value: &str) -> Result<Button> {
    match value.to_ascii_lowercase().as_str() {
        "left" => Ok(Button::Left),
        "right" => Ok(Button::Right),
        "middle" => Ok(Button::Middle),
        _ => anyhow::bail!("unsupported mouse button: {value}"),
    }
}

fn parse_key(value: &str) -> Result<Key> {
    let lower = value.to_ascii_lowercase();
    Ok(match lower.as_str() {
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
        _ => anyhow::bail!("unsupported key: {value}"),
    })
}
