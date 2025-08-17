use clap::Parser;
use colored::*;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Parser, Debug)]
#[command(author, version, about = "Health check for Node.js projects", long_about = None)]
struct Args {
    #[arg(help = "Path to project directory (defaults to current directory)")]
    path: Option<PathBuf>,
}

#[derive(Debug)]
struct HealthCheckResult {
    lint: Option<bool>,
    typecheck: Option<bool>,
    test: Option<bool>,
    agents_md: bool,
    claude_agents: Vec<String>,
}

fn main() {
    let args = Args::parse();
    let project_path = args.path.unwrap_or_else(|| PathBuf::from("."));
    
    if !project_path.exists() {
        eprintln!("{} Project path does not exist", "✗".red());
        std::process::exit(1);
    }

    println!("{}", "Project Health Check".bold().cyan());
    println!("{}", "===================".cyan());
    println!();

    let result = run_health_check(&project_path);
    display_results(&result);
}

fn run_health_check(path: &Path) -> HealthCheckResult {
    let mut result = HealthCheckResult {
        lint: None,
        typecheck: None,
        test: None,
        agents_md: false,
        claude_agents: Vec::new(),
    };

    // Check if package.json exists
    let package_json_path = path.join("package.json");
    if !package_json_path.exists() {
        println!("{} No package.json found - not a Node.js project", "ℹ".yellow());
        println!();
    } else {
        // Run npm commands
        result.lint = run_npm_script(path, "lint");
        result.typecheck = run_npm_script(path, "typecheck");
        result.test = run_npm_script(path, "test");
    }

    // Check for AGENTS.md
    result.agents_md = path.join("AGENTS.md").exists();

    // Check for ~/.claude/agents/*.md
    if let Some(home_dir) = home::home_dir() {
        let claude_agents_dir = home_dir.join(".claude").join("agents");
        if claude_agents_dir.exists() {
            if let Ok(entries) = fs::read_dir(&claude_agents_dir) {
                for entry in entries.flatten() {
                    if let Some(name) = entry.file_name().to_str() {
                        if name.ends_with(".md") {
                            result.claude_agents.push(name.to_string());
                        }
                    }
                }
            }
        }
    }

    result
}

fn run_npm_script(path: &Path, script: &str) -> Option<bool> {
    // First check if script exists in package.json
    let package_json_path = path.join("package.json");
    if let Ok(content) = fs::read_to_string(&package_json_path) {
        if let Ok(package_json) = serde_json::from_str::<serde_json::Value>(&content) {
            if let Some(scripts) = package_json.get("scripts") {
                if !scripts.get(script).is_some() {
                    return None;
                }
            } else {
                return None;
            }
        }
    }

    println!("Running npm run {}...", script);
    
    let output = Command::new("npm")
        .args(&["run", script])
        .current_dir(path)
        .output();

    match output {
        Ok(output) => {
            let success = output.status.success();
            if !success {
                // Print stderr for debugging
                if !output.stderr.is_empty() {
                    eprintln!("{}", String::from_utf8_lossy(&output.stderr));
                }
            }
            Some(success)
        }
        Err(e) => {
            eprintln!("Failed to run npm command: {}", e);
            Some(false)
        }
    }
}

fn display_results(result: &HealthCheckResult) {
    println!();
    println!("{}", "Check Results:".bold());
    println!("{}", "--------------".dimmed());

    // NPM scripts
    display_check("npm run lint", result.lint);
    display_check("npm run typecheck", result.typecheck);
    display_check("npm run test", result.test);
    
    println!();
    
    // AGENTS.md
    if result.agents_md {
        println!("{} AGENTS.md found", "✓".green());
    } else {
        println!("{} AGENTS.md not found", "✗".red());
    }
    
    // Claude agents
    println!();
    if result.claude_agents.is_empty() {
        println!("{} ~/.claude/agents/ is empty or doesn't exist", "ℹ".yellow());
    } else {
        println!("{} Claude agents found:", "✓".green());
        for agent in &result.claude_agents {
            println!("  • {}", agent);
        }
    }
}

fn display_check(name: &str, result: Option<bool>) {
    match result {
        Some(true) => println!("{} {} passed", "✓".green(), name),
        Some(false) => println!("{} {} failed", "✗".red(), name),
        None => println!("{} {} not configured", "⚬".dimmed(), name),
    }
}