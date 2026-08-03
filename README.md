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

窗口输入默认会尝试激活目标窗口。Windows 的前台锁策略可能拒绝后台进程切换焦点；此时工具会返回错误，不会把输入继续发送到未知的前台窗口。
