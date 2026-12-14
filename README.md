# 📋 Terminal Kanban Board

Written in Rust, this <1MB program helps you to manage your tasks directly in the terminal, with a simple user interface and keyboard shortcuts for peak efficiency.

<picture>
    <source srcset="images/program-preview.jpg" media="(orientation: portrait)" />
    <img src="images/program-preview.jpg" alt="Screenshot of the Terminal Kanban Board in use" />
</picture>

## How to access
1. Download the latest release (v1.0-beta) on GitHub -->
2. Click "Run anyway" if Windows Defender SmartScreen prevents the program from running (as seen below)

<picture>
    <source srcset="images/exe-instructions.jpg" media="(orientation: portrait)" />
    <img src="images/exe-instructions.jpg" alt="Windows Defender SmartScreen prompt with correct option highlighted" />
</picture>

### OR
- Download the project files as a `.ZIP` or clone the repo usingn `git clone https://github.com/matthew-seaber/terminal-kanban-board` in your terminal
- Install [Rust](https://rust-lang.org/tools/install) using rustup if you haven't already
- Run `cargo build` to compile the program and download any require dependencies
- Run `cargo run` to build and start the program
- To create your own .exe file, run `cargo build --release` in your terminal (the executable will appear in the `target/release` folder)

## Key features
- Array of keyboard shortcuts for easy interface navigation and quick task management
- Tasks save automatically to a local json file so you don't need to worry about tasks being lost when you close the program

*Note: since this is my first Rust project, AI was used for auto-complete suggestions and debugging if I had already attempted to solve the bug/error myself. I only accepted code changes if I understood why the new code worked and could explain it to someone if requested. I am open to reviewing and merging pull requests that improve the code structure in cases where more optimisation can be achieved.*
