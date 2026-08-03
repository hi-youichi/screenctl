# screenctl

`screenctl` 是一个使用 Rust 编写的桌面自动化 CLI 工具，目标是支持屏幕截图、窗口截图、鼠标操作和键盘操作。

当前开发方向：Windows 优先，并为后续支持 macOS/Linux 保留平台抽象层。

详细开发方案见：[docs/development-plan.md](docs/development-plan.md)

## 规划中的能力

- 截取整个屏幕、指定显示器和指定窗口
- 按窗口标题、进程名或 HWND 查找窗口
- 全局鼠标和键盘操作
- 激活指定窗口后执行窗口坐标操作
- JSON 输出和 YAML 自动化脚本
- dry-run、超时、日志和失败截图

## 当前状态

已完成 Windows MVP 骨架和第一批功能：

- 显示器枚举和全桌面/显示器/区域截图
- 按标题、进程名或 ID 的窗口截图入口
- Windows 窗口枚举和激活
- 全局鼠标、键盘操作
- 鼠标双击、按下/释放和拖动；键盘 keydown/keyup
- `--window-id` 和 `--relative-window` 窗口作用域输入
- `--window-title` 和 `--window-process` 窗口作用域选择
- JSON 输出、dry-run 参数和基础错误处理
- workflow 超时、步骤重试和失败截图

常用命令：

```bash
cargo run -- monitor list --json
cargo run -- window list --json
cargo run -- capture screen --output screen.png
cargo run -- capture window --title "记事本" --output notepad.png
cargo run -- --window-id 123456 --relative-window mouse move --x 100 --y 80
cargo run -- --window-title "记事本" --relative-window mouse click --x 100 --y 80
cargo run -- --window-process notepad.exe keyboard type "hello"
```

## 鼠标操作

鼠标坐标默认使用屏幕绝对坐标，原点位于主屏幕左上角：

```bash
# 查询当前位置
cargo run -- mouse position

# 移动、点击、双击
cargo run -- mouse move --x 500 --y 300
cargo run -- mouse click --button left
cargo run -- mouse double-click --button left

# 按下和释放鼠标键
cargo run -- mouse button-down --button left
cargo run -- mouse button-up --button left

# 滚轮，正数和负数分别表示不同方向
cargo run -- mouse scroll --delta -5

# 拖动
cargo run -- mouse drag \
  --from-x 100 --from-y 100 \
  --to-x 500 --to-y 300 \
  --duration 500 --button left
```

支持的鼠标键：`left`、`right`、`middle`。

点击命令也可以同时移动到指定位置：

```bash
cargo run -- mouse click --button left --x 500 --y 300
```

## 键盘操作

```bash
# 输入文本
cargo run -- keyboard type "Hello Rust"

# 按键
cargo run -- keyboard press enter
cargo run -- keyboard press escape

# 手动按下和释放
cargo run -- keyboard key-down shift
cargo run -- keyboard key-up shift

# 组合键
cargo run -- keyboard hotkey ctrl c
cargo run -- keyboard hotkey ctrl shift s
```

常用按键名称包括：

```text
enter escape tab backspace delete space
up down left right
ctrl shift alt win
```

单字符可以直接作为按键使用，例如 `keyboard press a`。输入任意 Unicode 文本时使用 `keyboard type`。

## 窗口级鼠标和键盘操作

窗口级操作会先根据窗口 ID、标题或进程名定位并激活窗口，然后执行输入：

```bash
# 按窗口标题定位，使用窗口客户区坐标
cargo run -- \
  --window-title "记事本" \
  --relative-window \
  mouse click --button left --x 100 --y 80

# 按进程名定位并输入文本
cargo run -- \
  --window-process notepad.exe \
  keyboard type "hello"

# 使用 HWND/窗口 ID
cargo run -- \
  --window-id 123456 \
  --relative-window \
  mouse drag --from-x 10 --from-y 10 --to-x 300 --to-y 200
```

窗口选择器匹配到多个窗口时会报错，需要增加筛选条件或直接使用 `--window-id`。可以使用以下命令查看窗口 ID、标题和进程名：

```bash
cargo run -- window list --json
cargo run -- window info --process notepad.exe --json
```

窗口输入默认会尝试激活目标窗口。Windows 的前台锁策略可能拒绝后台进程切换焦点；此时工具会返回错误，不会把输入继续发送到未知的前台窗口。
