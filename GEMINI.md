# GEMINI.md

## Project Overview

This project, `html-to-clipboard`, is a simple Rust-based command-line utility. Its purpose is to copy a hardcoded HTML string to the system clipboard. 

The project uses the `arboard` crate for cross-platform clipboard access. The main logic is contained in `src/main.rs`.

## Building and Running

### Prerequisites

*   Rust and Cargo: [https://www.rust-lang.org/tools/install](https://www.rust-lang.org/tools/install)
*   It is recommended to keep your Rust toolchain up-to-date to avoid potential build issues. You can do this by running `rustup update`.

### Building

To build the project, run the following command in the project root:

```bash
cargo build
```

### Running

To run the project, you can use:

```bash
cargo run
```

This will compile and run the `main.rs` file. After execution, the HTML content will be available in your system's clipboard.

### Building the DLL (Windows x64)

To generate a `.dll` file for Windows x64, run the following command:

```bash
cargo build --release --target x86_64-pc-windows-msvc
```

**Note:** If you haven't already, you may need to add the Windows target to your Rust toolchain by running:
`rustup target add x86_64-pc-windows-msvc`

## Development Conventions

*   **Dependencies:** The project uses `arboard` for clipboard functionality. Dependencies are managed via `Cargo.toml`.
*   **Code Style:** The code follows standard Rust conventions. Formatting can be maintained using `rustfmt`.
*   **Testing:** There are currently no tests in the project. If you add functionality, please also add corresponding tests.
