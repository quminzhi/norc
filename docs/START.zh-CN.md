# 用 Rust 做第一道 LeetCode 练习

在终端进入含有 `Cargo.toml` 的项目根目录。用 VS Code 时，打开整个项目文件夹。

## 先试运行

```sh
rustup show active-toolchain       # 项目选用 Rust 1.95.0
cargo doctor                       # 检查版本，编译并运行一个临时程序
cargo smoke                        # 测试实验、示例和两道热身题
cargo run --example playground     # 应输出 sum = 8
cargo run --example 01_move_and_copy
```

打开 [移动与复制实验](../learn/labs/01_move_and_copy.rs)，预测取消注释后哪一行会报错。运行 `cargo errors E0382` 可以看同类报错和修复验证，无需改动实验文件。

如果 Cargo 本身启动失败，在项目根目录运行 `python3 tools/doctor.py`。它会检查当前终端选用的 Rust 和 Cargo 版本、链接器、格式化工具、Clippy 和 Git。检查过程不会执行你的练习代码。

已导入[教材示例](../learn/README.md)时，可以运行 `learn/run 2 2` 看第一个程序，或运行 `learn/run 6 11` 观察共享借用何时结束。安装了 `rust-docs` 后，`rustup doc --book` 和 `rustup doc --std` 可打开离线教程与标准库文档。

## 练习回文数

1. 打开 [tests/p0009.rs](../tests/p0009.rs)，用自己的实现替换 `todo!()`。先想想 `-121`、`0` 和 `10` 分别应该返回什么。
2. 运行 `cargo lc p0009`。想单独看某组用例时，运行 `cargo lc p0009 signs_and_zeroes`。用例在 [tests/cases/p0009.rs](../tests/cases/p0009.rs)。
3. 运行 `cargo sol p0009`，对照[参考解](../solutions/p0009.rs)检查如何处理整数溢出。练习代码暂时无法编译时，参考解仍可单独运行。
4. 运行 `cargo done p0009` 复测并记录进度。用 `cargo export p0009 --copy` 在 macOS 上复制提交代码，手动提交到 LeetCode。网页判题通过后可用 `cargo done p0009 --accepted` 记录结果。

## 选题与复习

| 目的 | 命令 |
| --- | --- |
| 按[路线](../ROADMAP.md)推荐一道公开简单题 | `cargo next --web --easy` |
| 按[主题](TOPICS.md)练习哈希表 | `cargo next --web --topic hashmap` |
| 一次验证两道参考解，复用已编译的全量测试程序 | `cargo verify -- p0001:: p0009::` |
| 查看进度和最近验证结果 | `cargo stats` |
| 预览到期题目，保持记录不变 | `cargo review --due --list` |
| 复测到期题目并更新日程 | `cargo review --due` |
| 完整检查项目，不推进复习日期 | `cargo ci` |

个人记录保存在项目根目录的 `.progress.json`，Git 会忽略它。换机器时单独备份。详见[复习规则](PROGRESS.md)。

首次运行 `cargo verify` 会编译全部参考解。之后可以按题号筛选，注意保留题号后的两个冒号，并确认实际运行的测试数大于零。若其他题的参考解还没写完，用 `cargo sol p0009` 单独编译当前题。

## 在终端里调试

运行 `cargo debug example playground`，进入 LLDB 后依次输入以下命令。

```text
breakpoint set --file playground.rs --line 5
run
frame variable value total
next
frame variable total
```

第一次停下时，`value` 为 3，`total` 为 0。单步执行加法后，`total` 变成 3。用 `quit` 退出。macOS 上这些命令使用系统 LLDB，首次执行 `run` 时可能需要在系统弹窗里授权。普通测试不需要调试授权。

用 `cargo debug lc p0001` 调试自己的代码，或用 `cargo debug sol p0001` 调试参考解。两者都支持在末尾加 `-- --exact equal_values_need_two_indices` 只运行一个测试。

保存练习文件时，VS Code 会检查该题。按 **⇧⌘B** 检查全部练习和示例。需要单步调试时，先看[断点指南](DEBUGGING.md)。若终端仍显示旧版 Rust，重启终端和 VS Code，再在项目内运行 `rustup show active-toolchain`。
