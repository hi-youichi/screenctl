use anyhow::{Context, Result};
use image::{ImageFormat, RgbaImage, imageops};
use serde::Serialize;
use xcap::{Monitor, Window};

#[derive(Debug, Serialize)]
pub struct MonitorInfo {
    pub index: usize,
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

pub fn list_monitors() -> Result<Vec<MonitorInfo>> {
    Monitor::all()?
        .into_iter()
        .enumerate()
        .map(|(index, monitor)| {
            Ok(MonitorInfo {
                index,
                name: monitor.name()?,
                x: monitor.x()?,
                y: monitor.y()?,
                width: monitor.width()?,
                height: monitor.height()?,
            })
        })
        .collect()
}

pub fn screen(output: &str) -> Result<()> {
    let monitors = Monitor::all()?;
    let min_x = monitors
        .iter()
        .map(|monitor| monitor.x())
        .collect::<std::result::Result<Vec<_>, _>>()?
        .into_iter()
        .min()
        .context("no monitor available")?;
    let min_y = monitors
        .iter()
        .map(|monitor| monitor.y())
        .collect::<std::result::Result<Vec<_>, _>>()?
        .into_iter()
        .min()
        .context("no monitor available")?;
    let max_x = monitors
        .iter()
        .map(|monitor| Ok(monitor.x()? + monitor.width()? as i32))
        .collect::<Result<Vec<_>>>()?
        .into_iter()
        .max()
        .context("no monitor available")?;
    let max_y = monitors
        .iter()
        .map(|monitor| Ok(monitor.y()? + monitor.height()? as i32))
        .collect::<Result<Vec<_>>>()?
        .into_iter()
        .max()
        .context("no monitor available")?;
    let mut canvas = RgbaImage::new((max_x - min_x) as u32, (max_y - min_y) as u32);
    for monitor in monitors {
        let image = monitor.capture_image()?;
        imageops::overlay(
            &mut canvas,
            &image,
            (monitor.x()? - min_x) as i64,
            (monitor.y()? - min_y) as i64,
        );
    }
    canvas
        .save_with_format(output, ImageFormat::Png)
        .context("failed to save screenshot")?;
    println!("saved screenshot to {output}");
    Ok(())
}

pub fn window(
    title: Option<&str>,
    process: Option<&str>,
    id: Option<u64>,
    output: &str,
) -> Result<()> {
    let target_id = if let Some(id) = id {
        id
    } else {
        crate::window::list_windows()?
            .into_iter()
            .find(|item| {
                title.is_none_or(|wanted| item.title.contains(wanted))
                    && process.is_none_or(|wanted| {
                        item.process_name
                            .as_deref()
                            .is_some_and(|name| name.eq_ignore_ascii_case(wanted))
                    })
            })
            .map(|item| item.id)
            .context("no window matched the requested selector")?
    };
    let selected = Window::all()?
        .into_iter()
        .find(|item| item.id().ok() == Some(target_id as u32))
        .context("window was found but capture backend could not access it")?;
    if selected.is_minimized()? {
        anyhow::bail!("the selected window is minimized and cannot be captured");
    }
    selected
        .capture_image()?
        .save_with_format(output, ImageFormat::Png)
        .context("failed to save window screenshot")?;
    println!("saved window screenshot to {output}");
    Ok(())
}

pub fn monitor(index: usize, output: &str) -> Result<()> {
    let monitor = Monitor::all()?
        .into_iter()
        .nth(index)
        .context("monitor index out of range")?;
    monitor
        .capture_image()?
        .save(output)
        .context("failed to save screenshot")?;
    println!("saved monitor screenshot to {output}");
    Ok(())
}

pub fn region(x: i32, y: i32, width: u32, height: u32, output: &str) -> Result<()> {
    let monitor = Monitor::from_point(x, y).context("no monitor contains the region origin")?;
    let local_x = (x - monitor.x()?)
        .try_into()
        .context("region x is outside the monitor")?;
    let local_y = (y - monitor.y()?)
        .try_into()
        .context("region y is outside the monitor")?;
    monitor
        .capture_region(local_x, local_y, width, height)?
        .save(output)
        .context("failed to save screenshot")?;
    println!("saved region screenshot to {output}");
    Ok(())
}
