# Project AutoRootAI

```text
 █████╗ ██╗   ██╗████████╗ ██████╗ ██████╗  ██████╗  ██████╗ ████████╗ █████╗ ██╗
██╔══██╗██║   ██║╚══██╔══╝██╔═══██╗██╔══██╗██╔═══██╗██╔═══██╗╚══██╔══╝██╔══██╗██║
███████║██║   ██║   ██║   ██║   ██║██████╔╝██║   ██║██║   ██║   ██║   ███████║██║
██╔══██║██║   ██║   ██║   ██║   ██║██╔══██╗██║   ██║██║   ██║   ██║   ██╔══██║██║
██║  ██║╚██████╔╝   ██║   ╚██████╔╝██║  ██║╚██████╔╝╚██████╔╝   ██║   ██║  ██║██║
╚═╝  ╚═╝ ╚═════╝    ╚═╝    ╚═════╝ ╚═╝  ╚═╝ ╚═════╝  ╚═════╝    ╚═╝   ╚═╝  ╚═╝╚═╝
                       v1.0 - AI Powered Privilege Escalation
```

**AutoRootAI** is a Rust tool that uses AI and automation to gain root access on a Linux machine in a single run. 

## About the Project
This tool looks for weak spots on a Linux system and tries to raise user permissions to the highest level, known as root. It runs automated checks, such as scanning for SUID files, and uses AI to help find the best path forward without needing step by step human input. Security researchers and ethical hackers use tools like this to test Linux systems and fix weak points before attackers find them.
 
## What Is Inside
The project is organized into several standard Rust folders and files:
* **src:** The main folder holding the Rust source code and modules (such as the SUID check module).
* **deploy:** Files and scripts used for setting up or running the tool.
* **tests:** Code used to test that the tool works as expected.
* **Cargo.toml & Cargo.lock:** Files that manage the Rust project settings and required packages.

## Getting Started

### What You Need   
* A Linux system for testing
* Rust and Cargo installed on your machine
* Any required AI API keys (if used by your setup)

### How to Build and Run
1. Clone the project to your computer:
   ```bash
   git clone https://github.com/AutoRootAI
   cd AutoRootAI
   ```
2. Build the project using Cargo:
   ```bash
   cargo build --release
   ```
3. Run the tool:
   ```bash
   ./target/release/AutoRootAI
   ```

## Safety Warning
This tool is meant for learning and authorized security testing only. Do not run it on any computer or network without clear permission from the owner.
