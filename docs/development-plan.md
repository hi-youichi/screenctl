# screenctl 详细开发方案

## 1. 项目定位

`screenctl` 是一个 Rust 桌面自动化 CLI。第一阶段面向 Windows 10/11，提供屏幕截图、窗口截图、窗口发现、鼠标操作和键盘操作；后续扩展为跨平台自动化工具。

第一版的输入操作采用“查找窗口 → 激活窗口 → 坐标转换 → 注入输入”的模型。所谓完全后台窗口输入无法对所有应用可靠保证，浏览器、游戏、Electron 和 GPU 程序可能要求窗口处于前台，因此不把后台注入作为 MVP 的强保证能力。

## 2. 目标能力

### 2.1 截图

```bash
screenctl capture screen -o screen.png
screenctl capture monitor --index 1 -o monitor.png
screenctl capture window --title "记事本" -o window.png
screenctl capture window --process notepad.exe -o window.png
screenctl capture region --x 100 --y 100 --width 800 --height 600 -o region.png
```

支持的截图目标：

- 所有屏幕组成的桌面
- 指定显示器
- 指定窗口
- 指定屏幕区域
- 指定窗口客户区区域

默认输出 PNG，后续增加 JPEG/WebP。截图需要处理最小化窗口、硬件加速窗口、DPI 缩放和多显示器负坐标等情况。

### 2.2 窗口管理

```bash
screenctl monitor list
screenctl window list
screenctl window find --title "记事本"
screenctl window info --process notepad.exe
screenctl window activate --title "记事本"
```

窗口过滤条件：

```text
--window-id
--window-title
--window-title-regex
--window-process
--window-pid
--window-class
```

匹配优先级：

```text
window-id > pid > process-name > exact-title > title-regex > title-contains
```

匹配到多个窗口时默认失败，要求用户提供更精确的条件。

### 2.3 鼠标

```bash
screenctl mouse position
screenctl mouse move --x 500 --y 300
screenctl mouse move --dx 100 --dy 50
screenctl mouse click --button left
screenctl mouse double-click --button left
screenctl mouse down --button left
screenctl mouse up --button left
screenctl mouse scroll --delta -5
screenctl mouse drag --from 100,100 --to 500,300 --duration 500
```

### 2.4 键盘

```bash
screenctl keyboard type "Hello Rust"
screenctl keyboard press enter
screenctl keyboard press escape
screenctl keyboard hotkey ctrl shift s
```

支持字母、数字、符号、功能键、方向键、修饰键以及 Unicode 文本输入。

### 2.5 窗口作用域

```bash
screenctl --window-title "记事本" mouse click --x 100 --y 80 --relative-window
screenctl --window-title "记事本" keyboard type "测试文本"
```

全局参数建议：

```text
--json
--quiet
--verbose
--timeout <milliseconds>
--dry-run
--no-activate
--relative-window
```

## 3. 总体架构

```text
CLI 参数
   |
   v
命令分发层 cli
   |
   +-- capture  截图
   +-- window   窗口发现、匹配和激活
   +-- input    鼠标、键盘和坐标转换
   +-- script   YAML/JSON 自动化脚本
   +-- output   文本、JSON、日志
   |
   v
平台适配层 platform
   +-- windows
   +-- macos       后续实现
   +-- linux       后续实现
```

设计原则：

1. CLI 层不直接调用 Windows API。
2. 业务逻辑不依赖具体平台。
3. 平台相关代码集中在 `platform` 模块。
4. 所有模块使用统一错误类型。
5. 截图、窗口查询和输入注入可以单独测试。

## 4. 项目结构

```text
screenctl/
├── Cargo.toml
├── Cargo.lock
├── README.md
├── LICENSE
├── examples/
│   ├── basic.yaml
│   └── notepad.yaml
├── src/
│   ├── main.rs
│   ├── lib.rs
│   ├── cli.rs
│   ├── config.rs
│   ├── error.rs
│   ├── output.rs
│   ├── capture/
│   │   ├── mod.rs
│   │   ├── monitor.rs
│   │   ├── window.rs
│   │   ├── region.rs
│   │   └── format.rs
│   ├── window/
│   │   ├── mod.rs
│   │   ├── model.rs
│   │   ├── finder.rs
│   │   ├── selector.rs
│   │   ├── geometry.rs
│   │   └── activate.rs
│   ├── input/
│   │   ├── mod.rs
│   │   ├── mouse.rs
│   │   ├── keyboard.rs
│   │   ├── coordinate.rs
│   │   └── executor.rs
│   ├── script/
│   │   ├── mod.rs
│   │   ├── model.rs
│   │   ├── parser.rs
│   │   ├── action.rs
│   │   └── runner.rs
│   └── platform/
│       ├── mod.rs
│       └── windows/
│           ├── mod.rs
│           ├── window.rs
│           ├── input.rs
│           ├── dpi.rs
│           └── process.rs
└── tests/
    ├── cli_capture.rs
    ├── window_selector.rs
    ├── coordinate.rs
    └── script_parser.rs
```

## 5. 技术选型

### 5.1 CLI

使用 `clap` derive API：

```toml
clap = { version = "4", features = ["derive"] }
```

### 5.2 截图

使用 `xcap`，配合 `image` 保存和处理图片：

```toml
xcap = "0.9"
image = "0.25"
```

`xcap` 提供显示器和窗口截图能力，支持 Windows、macOS 和 Linux。第一版只启用 Windows 路径，跨平台代码通过模块接口隔离。

### 5.3 输入

使用 `enigo`：

```toml
enigo = "0.6"
```

输入模块只暴露项目自己的接口，避免业务代码直接依赖 `enigo` 的枚举和错误类型。

### 5.4 Windows API

```toml
windows = { version = "0.61", features = [
    "Win32_Foundation",
    "Win32_UI_WindowsAndMessaging",
    "Win32_UI_Input_KeyboardAndMouse",
    "Win32_Graphics_Dwm",
    "Win32_System_Threading",
    "Win32_System_ProcessStatus"
] }
```

Windows API 用于：

- 枚举窗口和获取 HWND
- 获取窗口标题、类名和进程信息
- 获取窗口位置和客户区位置
- 激活、恢复和检测窗口状态
- 获取 DPI 信息

## 6. 核心数据模型

### 6.1 点和矩形

```rust
pub struct Point {
    pub x: i32,
    pub y: i32,
}

pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}
```

### 6.2 窗口信息

```rust
pub struct WindowInfo {
    pub id: u64,
    pub title: String,
    pub process_id: u32,
    pub process_name: Option<String>,
    pub class_name: Option<String>,
    pub bounds: Rect,
    pub client_bounds: Rect,
    pub visible: bool,
    pub minimized: bool,
    pub maximized: bool,
}
```

### 6.3 窗口选择器

```rust
pub struct WindowSelector {
    pub id: Option<u64>,
    pub title: Option<String>,
    pub title_regex: Option<String>,
    pub process: Option<String>,
    pub pid: Option<u32>,
    pub class_name: Option<String>,
}
```

## 7. 窗口作用域执行流程

```text
解析窗口选择器
    |
枚举窗口并匹配
    |
确认唯一窗口
    |
检查可见、最小化和权限状态
    |
按配置激活窗口
    |
等待窗口进入前台
    |
重新读取窗口几何信息
    |
本地坐标转换成屏幕坐标
    |
执行输入或截图
```

转换公式：

```text
screen_x = client_origin_x + local_x
screen_y = client_origin_y + local_y
```

每次执行窗口操作前都重新读取窗口位置，避免窗口在操作期间发生移动造成坐标失效。

## 8. 截图模块接口

```rust
pub trait ScreenCapturer {
    fn monitors(&self) -> Result<Vec<MonitorInfo>>;
    fn capture_screen(&self) -> Result<CapturedImage>;
    fn capture_monitor(&self, index: usize) -> Result<CapturedImage>;
    fn capture_window(&self, id: u64, options: CaptureOptions) -> Result<CapturedImage>;
    fn capture_region(&self, rect: Rect) -> Result<CapturedImage>;
}
```

`CaptureOptions`：

```rust
pub struct CaptureOptions {
    pub include_border: bool,
    pub client_only: bool,
    pub allow_minimized: bool,
}
```

## 9. 输入模块接口

```rust
pub trait MouseController {
    fn position(&self) -> Result<Point>;
    fn move_to(&mut self, point: Point) -> Result<()>;
    fn move_relative(&mut self, dx: i32, dy: i32) -> Result<()>;
    fn click(&mut self, button: MouseButton) -> Result<()>;
    fn button_down(&mut self, button: MouseButton) -> Result<()>;
    fn button_up(&mut self, button: MouseButton) -> Result<()>;
    fn scroll(&mut self, delta: i32) -> Result<()>;
}

pub trait KeyboardController {
    fn key_down(&mut self, key: Key) -> Result<()>;
    fn key_up(&mut self, key: Key) -> Result<()>;
    fn press(&mut self, key: Key) -> Result<()>;
    fn type_text(&mut self, text: &str) -> Result<()>;
    fn hotkey(&mut self, keys: &[Key]) -> Result<()>;
}
```

## 10. 自动化脚本

示例：

```yaml
name: notepad-demo

target:
  title_contains: "记事本"
  activate: true
  timeout: 5000

steps:
  - wait: 500
  - click:
      x: 100
      y: 80
      coordinate: window
  - type:
      text: "你好，这是 screenctl"
  - hotkey:
      keys: [ctrl, s]
  - screenshot:
      path: "./artifacts/notepad.png"
```

第一版脚本动作：

- `activate`
- `move`
- `click`
- `double_click`
- `drag`
- `scroll`
- `type`
- `press`
- `hotkey`
- `wait`
- `screenshot`

脚本执行器要求：

- 每一步有独立日志
- 每一步有超时
- 失败后停止后续动作
- 可选失败截图
- 支持 `--dry-run`
- 支持最大步骤数和最大运行时间

## 11. 错误处理

统一错误码：

```text
WINDOW_NOT_FOUND
MULTIPLE_WINDOWS_MATCHED
WINDOW_ACTIVATION_FAILED
WINDOW_MINIMIZED
CAPTURE_FAILED
INPUT_FAILED
INVALID_COORDINATE
TIMEOUT
PERMISSION_DENIED
UNSUPPORTED_PLATFORM
OUTPUT_FAILED
```

JSON 错误格式：

```json
{
  "success": false,
  "error": {
    "code": "WINDOW_NOT_FOUND",
    "message": "No window matched the selector"
  }
}
```

退出码建议：

```text
0  成功
1  通用错误
2  参数错误
3  窗口未找到或匹配不唯一
4  截图失败
5  输入失败
6  超时
7  权限或平台不支持
```

## 12. 安全边界

该工具可以控制桌面输入，因此必须明确限制能力范围：

- 不实现键盘监听和键盘记录。
- 不隐藏进程或绕过操作系统权限。
- 默认支持 `--dry-run`。
- 脚本支持最大步骤数和最大运行时间。
- 输入操作记录目标窗口和目标坐标。
- 操作失败立即停止后续动作。
- 可选在失败时自动截图。
- 对批量脚本提供确认模式。

建议命令：

```bash
screenctl run workflow.yaml --dry-run
screenctl run workflow.yaml --max-steps 100
screenctl run workflow.yaml --confirm-input
```

## 13. 测试方案

### 13.1 单元测试

测试窗口选择器、标题过滤、进程过滤、坐标转换、多显示器负坐标、脚本解析和 CLI 参数。

### 13.2 Windows 集成测试

使用记事本、PowerShell、普通 Win32 测试窗口和浏览器验证：

- 普通窗口
- 最大化窗口
- 最小化窗口
- DPI 缩放
- 双显示器
- 窗口移动后重新定位
- 输入法和 Unicode 文本

### 13.3 截图测试

验证文件存在、格式正确、尺寸正确、区域正确，以及硬件加速窗口失败时错误信息正确。

### 13.4 输入测试

输入测试必须显式执行，避免普通 `cargo test` 误操作当前桌面：

```bash
cargo test --test input -- --ignored --test-threads=1
```

### 13.5 CLI 测试

使用 `assert_cmd` 和 `predicates` 验证帮助、参数错误、JSON 输出、窗口不存在时的退出码以及 dry-run 行为。

## 14. 开发里程碑

### M1：项目初始化

- 创建 Cargo 项目
- 完成 CLI 框架
- 完成日志和错误处理
- 支持 `--help`、`--version`
- 建立格式化、Clippy 和测试流程

### M2：屏幕截图

- 显示器枚举
- 全屏截图
- 指定显示器截图
- PNG 保存
- JSON 输出

### M3：窗口发现

- 窗口枚举
- 标题匹配
- 进程名匹配
- HWND 查询
- 窗口信息输出

### M4：窗口截图

- 指定窗口截图
- 完整窗口截图
- 客户区截图
- 最小化窗口错误处理
- DPI 处理

### M5：鼠标和键盘

- 鼠标移动、点击、双击、按下/释放、拖动和滚轮
- 文本输入、按键和组合键
- dry-run

### M6：窗口作用域

- 自动激活窗口
- 窗口客户区坐标转换
- 窗口内鼠标操作
- 窗口内区域截图

### M7：自动化脚本

- YAML/JSON 脚本
- 等待和截图
- 超时和失败处理
- 失败自动截图
- 重试机制

### M8：发布准备

- Windows 二进制发布
- Shell 补全
- 完整 README 和 CHANGELOG
- GitHub Actions
- macOS/Linux 平台抽象

## 15. 当前实现进度

已实现：

- Cargo 项目和 CLI 子命令框架
- 显示器枚举、全桌面截图、指定显示器截图和区域截图
- 窗口枚举、窗口信息查询和窗口激活
- 指定窗口截图入口
- 全局鼠标移动、点击、双击、按下/释放、拖动和滚轮
- 全局键盘文本输入、按键、keydown/keyup 和组合键
- `--window-id` 窗口激活以及 `--relative-window` 坐标转换
- `--window-title` 和 `--window-process` 窗口级输入选择器
- 基础 YAML workflow runner，支持激活、等待、点击、文本输入、按键、组合键和截图
- workflow 失败重试和失败时自动截屏
- workflow 全局超时
- JSON 输出、dry-run 参数
- Windows 环境冒烟验证

待实现：

- 更完整的 YAML/JSON 自动化脚本（条件和等待条件）
- macOS/Linux 平台适配

窗口输入默认会尝试激活目标窗口。Windows 的前台锁策略可能拒绝后台进程切换焦点；此时程序会返回错误并停止输入，避免把事件发送到未知的前台窗口。

## 16. MVP 验收标准

```text
[ ] 能列出显示器
[ ] 能截取整个屏幕
[ ] 能截取指定显示器
[ ] 能列出窗口
[ ] 能按标题找到窗口
[ ] 能按进程找到窗口
[ ] 能截取指定窗口
[ ] 能移动、点击、拖动和滚动鼠标
[ ] 能输入文本
[ ] 能执行组合键
[ ] 能激活指定窗口
[ ] 能使用窗口相对坐标
[ ] 支持 JSON 输出
[ ] 支持 dry-run
[ ] 返回稳定错误码
[ ] 通过 cargo fmt、clippy 和测试
```

## 17. 实现顺序

```text
CLI 框架
  -> 显示器截图
  -> 窗口枚举
  -> 窗口截图
  -> 全局鼠标
  -> 全局键盘
  -> 窗口激活
  -> 窗口坐标转换
  -> YAML 自动化脚本
  -> Windows 深度适配
  -> macOS/Linux 支持
```

第一阶段明确限制为：Windows 10/11、Rust stable、PNG 截图、前台窗口输入和基础 YAML 脚本。后台窗口控制、录制、OCR 和跨平台能力放到后续版本。
