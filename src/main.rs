use anyhow::Result;
use clap::{Parser, Subcommand};
use screenctl::{capture, input, script, window};

#[derive(Debug, Parser)]
#[command(
    name = "screenctl",
    version,
    about = "Screen capture and desktop automation CLI"
)]
struct Cli {
    #[arg(long, global = true)]
    json: bool,

    #[arg(long, global = true)]
    dry_run: bool,

    #[arg(long, global = true, default_value_t = 5_000)]
    timeout: u64,

    #[arg(
        long,
        global = true,
        help = "Activate this window before input operations"
    )]
    window_id: Option<u64>,

    #[arg(long, global = true, help = "Select a window by title substring")]
    window_title: Option<String>,

    #[arg(long, global = true, help = "Select a window by executable name")]
    window_process: Option<String>,

    #[arg(
        long,
        global = true,
        help = "Interpret mouse coordinates relative to the target window"
    )]
    relative_window: bool,

    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// List available monitors.
    Monitor {
        #[command(subcommand)]
        command: MonitorCommand,
    },
    /// Capture a screen, monitor, window, or region.
    Capture {
        #[command(subcommand)]
        command: CaptureCommand,
    },
    /// List and inspect desktop windows.
    Window {
        #[command(subcommand)]
        command: WindowCommand,
    },
    /// Move and click the mouse.
    Mouse {
        #[command(subcommand)]
        command: MouseCommand,
    },
    /// Type text or send keyboard keys.
    Keyboard {
        #[command(subcommand)]
        command: KeyboardCommand,
    },
    /// Execute a YAML automation workflow.
    Run { file: String },
}

#[derive(Debug, Subcommand)]
enum MonitorCommand {
    List,
}

#[derive(Debug, Subcommand)]
enum CaptureCommand {
    Screen {
        #[arg(short, long)]
        output: String,
    },
    Window {
        #[arg(long)]
        title: Option<String>,
        #[arg(long)]
        process: Option<String>,
        #[arg(long)]
        id: Option<u64>,
        #[arg(short, long)]
        output: String,
    },
    Monitor {
        #[arg(short, long)]
        index: usize,
        #[arg(short, long)]
        output: String,
    },
    Region {
        #[arg(long)]
        x: i32,
        #[arg(long)]
        y: i32,
        #[arg(long)]
        width: u32,
        #[arg(long)]
        height: u32,
        #[arg(short, long)]
        output: String,
    },
}

#[derive(Debug, Subcommand)]
enum WindowCommand {
    List,
    Info {
        #[arg(long)]
        title: Option<String>,
        #[arg(long)]
        process: Option<String>,
        #[arg(long)]
        id: Option<u64>,
    },
    Activate {
        #[arg(long)]
        id: u64,
    },
}

#[derive(Debug, Subcommand)]
enum MouseCommand {
    Position,
    Move {
        #[arg(long)]
        x: i32,
        #[arg(long)]
        y: i32,
    },
    Click {
        #[arg(long, default_value = "left")]
        button: String,
        #[arg(long)]
        x: Option<i32>,
        #[arg(long)]
        y: Option<i32>,
    },
    DoubleClick {
        #[arg(long, default_value = "left")]
        button: String,
    },
    ButtonDown {
        #[arg(long, default_value = "left")]
        button: String,
    },
    ButtonUp {
        #[arg(long, default_value = "left")]
        button: String,
    },
    Drag {
        #[arg(long)]
        from_x: i32,
        #[arg(long)]
        from_y: i32,
        #[arg(long)]
        to_x: i32,
        #[arg(long)]
        to_y: i32,
        #[arg(long, default_value_t = 250)]
        duration: u64,
        #[arg(long, default_value = "left")]
        button: String,
    },
    Scroll {
        #[arg(long)]
        delta: i32,
    },
}

#[derive(Debug, Subcommand)]
enum KeyboardCommand {
    Type { text: String },
    Press { key: String },
    KeyDown { key: String },
    KeyUp { key: String },
    Hotkey { keys: Vec<String> },
}

fn main() -> Result<()> {
    window::initialize_dpi();
    tracing_subscriber::fmt()
        .with_env_filter("screenctl=info")
        .init();
    let cli = Cli::parse();

    if cli.dry_run {
        println!("dry-run: {:?}", cli.command);
        return Ok(());
    }

    match cli.command {
        Command::Monitor {
            command: MonitorCommand::List,
        } => {
            let monitors = capture::list_monitors()?;
            output(&monitors, cli.json)?;
        }
        Command::Capture { command } => match command {
            CaptureCommand::Screen { output: path } => capture::screen(&path)?,
            CaptureCommand::Monitor {
                index,
                output: path,
            } => capture::monitor(index, &path)?,
            CaptureCommand::Window {
                title,
                process,
                id,
                output: path,
            } => capture::window(title.as_deref(), process.as_deref(), id, &path)?,
            CaptureCommand::Region {
                x,
                y,
                width,
                height,
                output: path,
            } => capture::region(x, y, width, height, &path)?,
        },
        Command::Window { command } => {
            let windows = window::list_windows()?;
            let selected = match command {
                WindowCommand::List => windows,
                WindowCommand::Info { title, process, id } => windows
                    .into_iter()
                    .filter(|item| {
                        id.is_none_or(|value| item.id == value)
                            && title
                                .as_ref()
                                .is_none_or(|value| item.title.contains(value))
                            && process.as_ref().is_none_or(|value| {
                                item.process_name
                                    .as_deref()
                                    .is_some_and(|name| name.eq_ignore_ascii_case(value))
                            })
                    })
                    .collect(),
                WindowCommand::Activate { id } => {
                    window::activate(id)?;
                    windows.into_iter().filter(|item| item.id == id).collect()
                }
            };
            output(&selected, cli.json)?;
        }
        Command::Mouse { command } => {
            let target = if cli.window_id.is_some()
                || cli.window_title.is_some()
                || cli.window_process.is_some()
            {
                let target = window::select_window(
                    cli.window_id,
                    cli.window_title.as_deref(),
                    cli.window_process.as_deref(),
                )?;
                window::activate(target.id)?;
                Some(target)
            } else {
                None
            };
            let mut mouse = input::Mouse::new()?;
            match command {
                MouseCommand::Position => println!("{:?}", mouse.position()),
                MouseCommand::Move { x, y } => {
                    let (x, y) = window::resolve_point(target.as_ref(), x, y, cli.relative_window);
                    mouse.move_to(x, y)?;
                }
                MouseCommand::Click { button, x, y } => {
                    if let (Some(x), Some(y)) = (x, y) {
                        let (x, y) =
                            window::resolve_point(target.as_ref(), x, y, cli.relative_window);
                        mouse.move_to(x, y)?;
                    }
                    mouse.click(&button)?;
                }
                MouseCommand::DoubleClick { button } => mouse.double_click(&button)?,
                MouseCommand::ButtonDown { button } => mouse.button_down(&button)?,
                MouseCommand::ButtonUp { button } => mouse.button_up(&button)?,
                MouseCommand::Drag {
                    from_x,
                    from_y,
                    to_x,
                    to_y,
                    duration,
                    button,
                } => {
                    let (from_x, from_y) =
                        window::resolve_point(target.as_ref(), from_x, from_y, cli.relative_window);
                    let (to_x, to_y) =
                        window::resolve_point(target.as_ref(), to_x, to_y, cli.relative_window);
                    mouse.move_to(from_x, from_y)?;
                    mouse.button_down(&button)?;
                    let steps = (duration / 10).max(1);
                    for step in 1..=steps {
                        let ratio = step as f64 / steps as f64;
                        let x = from_x + ((to_x - from_x) as f64 * ratio) as i32;
                        let y = from_y + ((to_y - from_y) as f64 * ratio) as i32;
                        mouse.move_to(x, y)?;
                        std::thread::sleep(std::time::Duration::from_millis(10));
                    }
                    mouse.button_up(&button)?;
                }
                MouseCommand::Scroll { delta } => mouse.scroll(delta)?,
            }
        }
        Command::Keyboard { command } => {
            if cli.window_id.is_some() || cli.window_title.is_some() || cli.window_process.is_some()
            {
                let target = window::select_window(
                    cli.window_id,
                    cli.window_title.as_deref(),
                    cli.window_process.as_deref(),
                )?;
                window::activate(target.id)?;
            }
            let mut keyboard = input::Keyboard::new()?;
            match command {
                KeyboardCommand::Type { text } => keyboard.type_text(&text)?,
                KeyboardCommand::Press { key } => keyboard.press(&key)?,
                KeyboardCommand::KeyDown { key } => keyboard.key_down(&key)?,
                KeyboardCommand::KeyUp { key } => keyboard.key_up(&key)?,
                KeyboardCommand::Hotkey { keys } => keyboard.hotkey(&keys)?,
            }
        }
        Command::Run { file } => script::run(&file, cli.dry_run, cli.timeout)?,
    }

    Ok(())
}

fn output<T: serde::Serialize + std::fmt::Debug>(value: &T, json: bool) -> Result<()> {
    if json {
        println!("{}", serde_json::to_string_pretty(value)?);
    } else {
        println!("{value:#?}");
    }
    Ok(())
}
