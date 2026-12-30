use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use clap::{Parser, Subcommand, ValueEnum};
use colored::Colorize;

use swarmforge::config::{SwarmConfig, DEFAULT_CONFIG_FILE};
use swarmforge::engine::{SimulationEngine, SimulationRecording};
use swarmforge::report::{
    print_terminal_analytics, render_interactive_html, render_markdown_report,
};
use swarmforge::scenarios::{configure_scenario, AVAILABLE_SCENARIOS};

#[derive(Parser)]
#[command(
    name = "swarmforge",
    version,
    about = "SWARMFORGE — Rust-powered multi-agent swarm intelligence, autonomous robotics & simulation engine."
)]
struct Cli {
    /// Path to swarmforge.toml configuration file.
    #[arg(short, long, global = true, default_value = DEFAULT_CONFIG_FILE)]
    config: PathBuf,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Clone, Copy, ValueEnum)]
enum ReportFormat {
    Html,
    Markdown,
    Json,
}

#[derive(Subcommand)]
enum Commands {
    /// Create a starter swarmforge.toml configuration file.
    Init {
        /// Overwrite existing swarmforge.toml if present.
        #[arg(long)]
        force: bool,
    },
    /// List all built-in signature swarm demonstrations.
    Scenarios,
    /// Run a multi-agent swarm simulation (headless or with interactive HTML replay).
    Run {
        /// Scenario name: formation, exploration, failure-test, dynamic-maze, 1000-agent-challenge.
        #[arg(long)]
        scenario: Option<String>,
        /// Override agent population count.
        #[arg(long)]
        agents: Option<usize>,
        /// Override number of fixed simulation ticks.
        #[arg(long)]
        ticks: Option<usize>,
        /// Override deterministic RNG seed.
        #[arg(long)]
        seed: Option<u64>,
        /// Override formation shape (circle, grid, line, triangle, diamond, spiral).
        #[arg(long)]
        formation: Option<String>,
        /// Inject a controlled failure of N agents mid-run.
        #[arg(long)]
        fail_agents: Option<usize>,
        /// Tick at which to inject the failure (defaults to midpoint).
        #[arg(long)]
        fail_at_tick: Option<usize>,
        /// Run in pure headless mode without recording visualization frames.
        #[arg(long)]
        headless: bool,
        /// Optional path to write an interactive HTML5 Canvas replay & analytics dashboard.
        #[arg(long)]
        html: Option<PathBuf>,
        /// Optional path to save raw JSON recording (.swarm).
        #[arg(long)]
        output: Option<PathBuf>,
    },
    /// Record a simulation directly into a replayable .swarm file.
    Record {
        /// Scenario to record.
        #[arg(long, default_value = "formation")]
        scenario: String,
        /// Override agent count.
        #[arg(long)]
        agents: Option<usize>,
        /// Override simulation ticks.
        #[arg(long)]
        ticks: Option<usize>,
        /// Output .swarm file path.
        #[arg(short, long, default_value = "mission.swarm")]
        output: PathBuf,
    },
    /// Replay a saved .swarm file by printing analytics and generating an interactive HTML viewer.
    Replay {
        /// Path to a saved .swarm recording file.
        file: PathBuf,
        /// Output HTML viewer file path.
        #[arg(long, default_value = "swarmforge_replay.html")]
        html: PathBuf,
    },
    /// Generate an HTML, Markdown, or JSON report from a saved .swarm recording.
    Report {
        /// Path to a saved .swarm recording file.
        #[arg(short, long, default_value = "mission.swarm")]
        input: PathBuf,
        /// Report format: html, markdown, or json.
        #[arg(short, long, value_enum, default_value_t = ReportFormat::Html)]
        format: ReportFormat,
        /// Output file path (prints to stdout if omitted for markdown/json).
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// Run a local multi-population scaling benchmark (100, 500, 1000 agents) with real measured timings.
    Bench {
        /// Simulation ticks per population tier.
        #[arg(long, default_value_t = 120)]
        ticks: usize,
    },
}

fn load_or_default_config(path: &Path) -> Result<SwarmConfig> {
    if path.exists() {
        SwarmConfig::load(path)
    } else {
        Ok(SwarmConfig::default())
    }
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Init { force } => {
            let created = SwarmConfig::write_starter(&cli.config, force)?;
            println!(
                "{} Created {}",
                "SWARMFORGE".bright_green().bold(),
                created.display()
            );
            println!("Try running your first signature simulation:");
            println!("  swarmforge run --scenario formation --html swarm_demo.html");
            println!("  swarmforge run --scenario 1000-agent-challenge --html swarm_1000.html");
        }

        Commands::Scenarios => {
            println!(
                "\n{} Signature Demonstrations:\n",
                "SWARMFORGE".bright_green().bold()
            );
            for (id, desc) in AVAILABLE_SCENARIOS {
                println!("  {:<22} {}", id.cyan().bold(), desc);
            }
            println!(
                "\nExample:\n  swarmforge run --scenario failure-test --html failure_demo.html"
            );
        }

        Commands::Run {
            scenario,
            agents,
            ticks,
            seed,
            formation,
            fail_agents,
            fail_at_tick,
            headless,
            html,
            output,
        } => {
            let mut cfg = load_or_default_config(&cli.config)?;
            if let Some(sc) = scenario {
                cfg = configure_scenario(cfg, &sc, agents, ticks);
            } else {
                if let Some(a) = agents {
                    cfg.simulation.agents = a;
                }
                if let Some(t) = ticks {
                    cfg.simulation.ticks = t;
                }
            }
            if let Some(s) = seed {
                cfg.simulation.seed = s;
            }
            if let Some(shape) = formation {
                cfg.behaviour.formation_control = true;
                cfg.behaviour.formation_shape = shape;
            }
            if let Some(fc) = fail_agents {
                cfg.failures.enabled = true;
                cfg.failures.scheduled_failure_count = fc;
                cfg.failures.scheduled_failure_tick =
                    Some(fail_at_tick.unwrap_or(cfg.simulation.ticks / 2));
            }

            let should_record = !headless && (html.is_some() || output.is_some());
            let mut engine = SimulationEngine::new(cfg);
            let recording = engine.run_to_completion(should_record);

            print_terminal_analytics(&recording.analytics);

            if let Some(out_path) = output {
                let json = serde_json::to_string(&recording)?;
                fs::write(&out_path, json)
                    .with_context(|| format!("Failed to write {}", out_path.display()))?;
                println!("\nRecording saved    -> {}", out_path.display());
            }
            if let Some(html_path) = html {
                let page = render_interactive_html(&recording);
                fs::write(&html_path, page)
                    .with_context(|| format!("Failed to write {}", html_path.display()))?;
                println!("Interactive viewer -> {}", html_path.display());
            }
        }

        Commands::Record {
            scenario,
            agents,
            ticks,
            output,
        } => {
            let base = load_or_default_config(&cli.config)?;
            let cfg = configure_scenario(base, &scenario, agents, ticks);
            let mut engine = SimulationEngine::new(cfg);
            let recording = engine.run_to_completion(true);

            print_terminal_analytics(&recording.analytics);
            let json = serde_json::to_string(&recording)?;
            fs::write(&output, json)
                .with_context(|| format!("Failed to write {}", output.display()))?;
            println!(
                "\nSaved {} frames -> {}",
                recording.frames.len(),
                output.display()
            );
        }

        Commands::Replay { file, html } => {
            let raw = fs::read_to_string(&file)
                .with_context(|| format!("Failed to read `{}`", file.display()))?;
            let recording: SimulationRecording = serde_json::from_str(&raw)
                .with_context(|| format!("Failed to parse recording `{}`", file.display()))?;

            print_terminal_analytics(&recording.analytics);
            let page = render_interactive_html(&recording);
            fs::write(&html, page)
                .with_context(|| format!("Failed to write {}", html.display()))?;
            println!("\nReplay viewer saved -> {}", html.display());
        }

        Commands::Report {
            input,
            format,
            output,
        } => {
            let raw = fs::read_to_string(&input)
                .with_context(|| format!("Failed to read `{}`", input.display()))?;
            let recording: SimulationRecording = serde_json::from_str(&raw)
                .with_context(|| format!("Failed to parse recording `{}`", input.display()))?;

            let rendered = match format {
                ReportFormat::Html => render_interactive_html(&recording),
                ReportFormat::Markdown => render_markdown_report(&recording.analytics),
                ReportFormat::Json => serde_json::to_string_pretty(&recording.analytics)?,
            };

            if let Some(path) = output {
                fs::write(&path, rendered)
                    .with_context(|| format!("Failed to write {}", path.display()))?;
                println!("Report saved -> {}", path.display());
            } else {
                println!("{rendered}");
            }
        }

        Commands::Bench { ticks } => {
            println!(
                "\n{} Measured Local Headless Scaling Benchmark ({ticks} ticks per population)\n",
                "SWARMFORGE".bright_green().bold()
            );
            println!(
                "{:<10} {:>12} {:>14} {:>12} {:>12}",
                "Agents", "Wall Time", "Steps / Sec", "Coverage", "Mission"
            );
            println!("{}", "─".repeat(64));
            for pop in [100usize, 500, 1000] {
                let cfg = configure_scenario(
                    SwarmConfig::default(),
                    "1000-agent-challenge",
                    Some(pop),
                    Some(ticks),
                );
                let mut engine = SimulationEngine::new(cfg);
                let rec = engine.run_to_completion(false);
                let a = rec.analytics;
                println!(
                    "{:<10} {:>9.1} ms {:>11.1} /s {:>11.1}% {:>11.1}%",
                    pop,
                    a.wall_time_ms,
                    a.steps_per_second,
                    a.exploration_coverage_pct,
                    a.mission_completion_pct
                );
            }
        }
    }

    Ok(())
}
