# Project Health Check

A CLI tool to verify the health of Node.js projects by running standard npm scripts and checking for project documentation.

## Features

- Runs `npm run lint` and reports success/failure
- Runs `npm run typecheck` and reports success/failure  
- Runs `npm run test` if available
- Checks for presence of `AGENTS.md` file
- Lists Claude agent files in `.claude/agents/*.md`

## Installation

### Install Globally (Recommended)

```bash
nix profile install github:craigdallimore/project-health-check
```

After installation, you can run `phc` from anywhere.

### Development/Local Build

#### Using Nix

```bash
git clone https://github.com/craigdallimore/project-health-check.git
cd project-health-check
nix build
./result/bin/phc
```

#### Using Cargo

```bash
git clone https://github.com/craigdallimore/project-health-check.git
cd project-health-check
cargo build --release
cargo install --path .
```

## Usage

```bash
# Check current directory
phc

# Check specific project
phc /path/to/project
```

## Example Output

```
Project Health Check
===================

Running npm run lint...
Running npm run typecheck...
Running npm run test...

Check Results:
--------------
✓ npm run lint passed
✓ npm run typecheck passed
⚬ npm run test not configured

✓ AGENTS.md found

✓ Claude agents found:
  • example-agent.md
  • another-agent.md
```