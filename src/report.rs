use colored::Colorize;
use comfy_table::{presets::UTF8_FULL, Cell, Color, ContentArrangement, Table};

use crate::engine::{SimulationAnalytics, SimulationRecording};

pub fn print_terminal_analytics(a: &SimulationAnalytics) {
    println!(
        "\n{} v{}",
        "SWARMFORGE".bright_green().bold(),
        env!("CARGO_PKG_VERSION")
    );
    println!("{}", "No Central Command. Collective Intelligence.".dimmed());
    println!(
        "\nSCENARIO: {} ({})  |  SEED: {}",
        a.simulation_name.bold(),
        a.scenario.cyan(),
        a.seed
    );

    let mut tbl = Table::new();
    tbl.load_preset(UTF8_FULL);
    tbl.set_content_arrangement(ContentArrangement::Dynamic);
    tbl.set_header(vec!["Metric", "Value"]);

    tbl.add_row(vec![
        Cell::new("Agents (Surviving / Initial)"),
        Cell::new(format!(
            "{} / {} ({:.1}%)",
            a.surviving_agents, a.initial_agents, a.survival_rate_pct
        ))
        .fg(Color::Green),
    ]);
    tbl.add_row(vec![
        Cell::new("Simulation Ticks / Speed"),
        Cell::new(format!(
            "{} ticks in {:.1} ms ({:.1} steps/s)",
            a.total_ticks, a.wall_time_ms, a.steps_per_second
        )),
    ]);
    tbl.add_row(vec![
        Cell::new("Mission Tasks Completed"),
        Cell::new(format!(
            "{} / {} ({:.1}%)",
            a.tasks_completed, a.total_tasks, a.mission_completion_pct
        ))
        .fg(Color::Cyan),
    ]);
    tbl.add_row(vec![
        Cell::new("Swarm Exploration Coverage"),
        Cell::new(format!("{:.1}%", a.exploration_coverage_pct)),
    ]);
    if a.formation_accuracy_pct > 0.0 {
        tbl.add_row(vec![
            Cell::new("Formation Accuracy"),
            Cell::new(format!("{:.1}%", a.formation_accuracy_pct)),
        ]);
    }
    tbl.add_row(vec![
        Cell::new("Total Collisions"),
        Cell::new(a.total_collisions),
    ]);
    tbl.add_row(vec![
        Cell::new("Comm Links / Components (Final)"),
        Cell::new(format!(
            "{} links / {} components (avg deg {:.2})",
            a.final_network.active_links,
            a.final_network.connected_components,
            a.final_network.average_degree
        )),
    ]);
    tbl.add_row(vec![
        Cell::new("Total Messages Exchanged"),
        Cell::new(a.total_messages_exchanged),
    ]);
    tbl.add_row(vec![
        Cell::new("Consensus Variance (Final)"),
        Cell::new(format!("{:.3}", a.consensus_variance)),
    ]);
    tbl.add_row(vec![
        Cell::new("Avg Distance / Remaining Energy"),
        Cell::new(format!(
            "{:.1} u / {:.1}%",
            a.average_distance_traveled, a.average_remaining_energy
        )),
    ]);

    println!("\n{tbl}");

    if !a.failure_events.is_empty() {
        println!("\n{}", "Failure & Distributed Recovery Events:".yellow().bold());
        for ev in &a.failure_events {
            println!(
                "  Tick {:>4}: {} agents failed ({}) -> {} tasks released for local reallocation",
                ev.tick, ev.agents_failed, ev.reason, ev.tasks_released
            );
        }
    }
}

pub fn render_markdown_report(a: &SimulationAnalytics) -> String {
    let mut md = format!(
        "# SWARMFORGE Simulation Report\n\n\
         **Scenario:** `{}` ({})  \n\
         **Seed:** `{}`  \n\
         **Measured Wall Time:** `{:.2} ms` (`{:.1} steps/s`)\n\n\
         ## Collective Analytics\n\n\
         | Metric | Value |\n|---|---|\n\
         | Agents (Surviving / Initial) | {} / {} ({:.1}%) |\n\
         | Mission Tasks Completed | {} / {} ({:.1}%) |\n\
         | Exploration Coverage | {:.1}% |\n\
         | Formation Accuracy | {:.1}% |\n\
         | Total Collisions | {} |\n\
         | Total Messages Exchanged | {} |\n\
         | Final Network Links / Components | {} / {} |\n\
         | Consensus Variance | {:.3} |\n\
         | Avg Remaining Energy | {:.1}% |\n",
        a.scenario,
        a.simulation_name,
        a.seed,
        a.wall_time_ms,
        a.steps_per_second,
        a.surviving_agents,
        a.initial_agents,
        a.survival_rate_pct,
        a.tasks_completed,
        a.total_tasks,
        a.mission_completion_pct,
        a.exploration_coverage_pct,
        a.formation_accuracy_pct,
        a.total_collisions,
        a.total_messages_exchanged,
        a.final_network.active_links,
        a.final_network.connected_components,
        a.consensus_variance,
        a.average_remaining_energy
    );

    if !a.failure_events.is_empty() {
        md.push_str("\n## Failure & Recovery Log\n\n| Tick | Agents Failed | Tasks Released | Reason |\n|---|---|---|---|\n");
        for ev in &a.failure_events {
            md.push_str(&format!(
                "| {} | {} | {} | `{}` |\n",
                ev.tick, ev.agents_failed, ev.tasks_released, ev.reason
            ));
        }
    }

    md
}

/// Generates a self-contained dark-charcoal & emerald interactive HTML5 Canvas
/// simulator viewer and analytics dashboard (zero external CDN dependencies).
pub fn render_interactive_html(recording: &SimulationRecording) -> String {
    let payload_json = serde_json::to_string(recording).unwrap_or_else(|_| "{}".to_string());
    let safe_json = payload_json.replace("</", "<\\/");

    let template = r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8" />
<meta name="viewport" content="width=device-width, initial-scale=1.0" />
<title>SWARMFORGE — Interactive Multi-Agent Replay & Analytics</title>
<style>
  :root {
    --bg: #090d0c;
    --panel: #101715;
    --border: #1e2d28;
    --text: #e6f4ef;
    --muted: #84a59d;
    --emerald: #10b981;
    --neon: #34d399;
    --cyan: #22d3ee;
    --red: #f87171;
    --amber: #fbbf24;
  }
  * { box-sizing: border-box; }
  body {
    margin: 0;
    padding: 20px;
    background: radial-gradient(circle at top right, #06281e 0%, var(--bg) 48%);
    color: var(--text);
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Inter, sans-serif;
  }
  .shell { max-width: 1280px; margin: 0 auto; }
  .header {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    align-items: center;
    gap: 12px;
    margin-bottom: 16px;
  }
  h1 { margin: 0; font-size: 24px; letter-spacing: 0.04em; }
  .brand { color: var(--neon); }
  .tagline { color: var(--muted); font-size: 13px; margin-top: 4px; }
  .grid {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 330px;
    gap: 16px;
  }
  @media (max-width: 960px) { .grid { grid-template-columns: 1fr; } }
  .card {
    background: var(--panel);
    border: 1px solid var(--border);
    border-radius: 14px;
    padding: 14px;
  }
  canvas {
    width: 100%;
    height: auto;
    display: block;
    background: #060908;
    border: 1px solid #162620;
    border-radius: 10px;
    cursor: crosshair;
  }
  .controls {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    margin-top: 12px;
  }
  button {
    background: #142520;
    color: var(--text);
    border: 1px solid #244037;
    padding: 7px 12px;
    border-radius: 8px;
    font-weight: 600;
    cursor: pointer;
    font-size: 12px;
  }
  button:hover { border-color: var(--neon); color: var(--neon); }
  button.primary { background: var(--emerald); color: #04120d; border-color: var(--emerald); }
  button.active { border-color: var(--neon); background: rgba(16,185,129,0.2); color: var(--neon); }
  input[type="range"] { flex: 1; min-width: 140px; accent-color: var(--emerald); }
  .stat-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
    margin-bottom: 12px;
  }
  .stat {
    background: #0b1110;
    border: 1px solid var(--border);
    border-radius: 10px;
    padding: 10px;
  }
  .stat-label { font-size: 11px; color: var(--muted); text-transform: uppercase; letter-spacing: 0.04em; }
  .stat-val { font-size: 18px; font-weight: 800; color: var(--neon); margin-top: 2px; }
  .inspector {
    background: #0b1110;
    border: 1px solid var(--border);
    border-radius: 10px;
    padding: 12px;
    font-size: 12px;
    line-height: 1.6;
  }
  .inspector h3 { margin: 0 0 6px; font-size: 13px; color: var(--cyan); }
  .legend { display: flex; flex-wrap: wrap; gap: 10px; font-size: 11px; color: var(--muted); margin-top: 10px; }
  .dot { width: 9px; height: 9px; border-radius: 50%; display: inline-block; margin-right: 4px; }
</style>
</head>
<body>
<div class="shell">
  <div class="header">
    <div>
      <h1><span class="brand">SWARMFORGE</span> // COLLECTIVE INTELLIGENCE VIEWER</h1>
      <div class="tagline" id="subtitle">No Central Command. Collective Intelligence.</div>
    </div>
    <div id="perfBadge" style="font-size:12px;color:#34d399;background:#0d1f19;border:1px solid #1e3f33;padding:6px 12px;border-radius:999px;"></div>
  </div>

  <div class="grid">
    <div class="card">
      <canvas id="arena" width="900" height="680"></canvas>
      <div class="controls">
        <button id="playBtn" class="primary">Pause</button>
        <button id="stepBtn">Step +1</button>
        <button id="resetBtn">Reset</button>
        <input id="scrubber" type="range" min="0" max="0" value="0" />
        <span id="tickLabel" style="font-size:12px;color:#84a59d;min-width:85px;text-align:right;">Tick 0</span>
      </div>
      <div class="controls">
        <button id="toggleLinks" class="active">Comm Links</button>
        <button id="toggleTrails" class="active">Trajectories</button>
        <button id="toggleSensors">Sensor Ranges</button>
        <button id="toggleTasks" class="active">Mission Tasks</button>
        <button id="speedBtn">Speed: 1x</button>
      </div>
      <div class="legend">
        <span><span class="dot" style="background:#34d399"></span>Active Robot</span>
        <span><span class="dot" style="background:#22d3ee"></span>Executing Task</span>
        <span><span class="dot" style="background:#f87171"></span>Failed / Shutdown</span>
        <span><span class="dot" style="background:#fbbf24"></span>Mission Target</span>
        <span><span class="dot" style="background:#475569"></span>Obstacle</span>
      </div>
    </div>

    <div class="card">
      <div class="stat-grid">
        <div class="stat"><div class="stat-label">Active Swarm</div><div class="stat-val" id="sActive">0</div></div>
        <div class="stat"><div class="stat-label">Mission Done</div><div class="stat-val" id="sMission">0%</div></div>
        <div class="stat"><div class="stat-label">Coverage</div><div class="stat-val" id="sCov">0%</div></div>
        <div class="stat"><div class="stat-label">Collisions</div><div class="stat-val" id="sCol">0</div></div>
        <div class="stat"><div class="stat-label">Messages</div><div class="stat-val" id="sMsg">0</div></div>
        <div class="stat"><div class="stat-label">Formation</div><div class="stat-val" id="sForm">--</div></div>
      </div>

      <div class="inspector" id="inspectorBox">
        <h3>Agent Inspector</h3>
        <div id="agentDetails">Click any robot on the arena canvas to inspect its live local state, velocity, battery, and task assignment.</div>
      </div>

      <div class="inspector" style="margin-top:12px;">
        <h3>Failure &amp; Recovery Log</h3>
        <div id="failureLog">No failure events recorded.</div>
      </div>
    </div>
  </div>
</div>

<script id="swarm-data" type="application/json">__SWARM_JSON__</script>
<script>
const DATA = JSON.parse(document.getElementById("swarm-data").textContent);
const frames = DATA.frames || [];
const worldW = DATA.config.world.width;
const worldH = DATA.config.world.height;
const sensorR = DATA.config.agents.perception_radius;

const canvas = document.getElementById("arena");
const ctx = canvas.getContext("2d");
const scrubber = document.getElementById("scrubber");
scrubber.max = Math.max(0, frames.length - 1);

document.getElementById("subtitle").textContent =
  `${DATA.analytics.simulation_name} • ${DATA.analytics.initial_agents} Agents • Seed ${DATA.analytics.seed}`;
document.getElementById("perfBadge").textContent =
  `Measured: ${DATA.analytics.steps_per_second.toFixed(1)} steps/s (${DATA.analytics.wall_time_ms.toFixed(1)} ms)`;
document.getElementById("sMsg").textContent = DATA.analytics.total_messages_exchanged.toLocaleString();
document.getElementById("sForm").textContent =
  DATA.analytics.formation_accuracy_pct > 0 ? `${DATA.analytics.formation_accuracy_pct.toFixed(1)}%` : "N/A";

const failBox = document.getElementById("failureLog");
if (DATA.analytics.failure_events && DATA.analytics.failure_events.length > 0) {
  failBox.innerHTML = DATA.analytics.failure_events.map(e =>
    `<div>• Tick <strong>${e.tick}</strong>: ${e.agents_failed} failed (${e.reason}), ${e.tasks_released} tasks reallocated</div>`
  ).join("");
}

let frameIdx = 0;
let playing = true;
let showLinks = true;
let showTrails = true;
let showSensors = false;
let showTasks = true;
let selectedAgentId = null;
const speeds = [1, 2, 4, 0.5];
let speedPos = 0;
let acc = 0;

function toCanvasX(wx) { return (wx / worldW) * canvas.width; }
function toCanvasY(wy) { return (wy / worldH) * canvas.height; }

function draw() {
  if (frames.length === 0) return;
  const fr = frames[frameIdx];
  const sx = canvas.width / worldW;

  ctx.fillStyle = "#060908";
  ctx.fillRect(0, 0, canvas.width, canvas.height);

  ctx.strokeStyle = "rgba(16, 185, 129, 0.06)";
  ctx.lineWidth = 1;
  for (let gx = 0; gx < canvas.width; gx += 45) {
    ctx.beginPath(); ctx.moveTo(gx, 0); ctx.lineTo(gx, canvas.height); ctx.stroke();
  }
  for (let gy = 0; gy < canvas.height; gy += 45) {
    ctx.beginPath(); ctx.moveTo(0, gy); ctx.lineTo(canvas.width, gy); ctx.stroke();
  }

  for (const obs of fr.obstacles) {
    ctx.beginPath();
    ctx.arc(toCanvasX(obs.position.x), toCanvasY(obs.position.y), obs.radius * sx, 0, Math.PI * 2);
    ctx.fillStyle = obs.dynamic ? "rgba(100, 116, 139, 0.35)" : "rgba(51, 65, 85, 0.55)";
    ctx.fill();
    ctx.strokeStyle = obs.dynamic ? "#94a3b8" : "#475569";
    ctx.lineWidth = 1.5;
    ctx.stroke();
  }

  if (showTasks) {
    for (const t of fr.tasks) {
      const tx = toCanvasX(t.x), ty = toCanvasY(t.y);
      ctx.beginPath();
      ctx.arc(tx, ty, t.done ? 3 : 4.5, 0, Math.PI * 2);
      ctx.fillStyle = t.done ? "rgba(16, 185, 129, 0.35)" : "#fbbf24";
      ctx.fill();
    }
  }

  if (showLinks && fr.links) {
    ctx.strokeStyle = "rgba(52, 211, 153, 0.14)";
    ctx.lineWidth = 1;
    ctx.beginPath();
    for (const [a, b] of fr.links) {
      const agA = fr.agents[a], agB = fr.agents[b];
      if (!agA || !agB) continue;
      ctx.moveTo(toCanvasX(agA.x), toCanvasY(agA.y));
      ctx.lineTo(toCanvasX(agB.x), toCanvasY(agB.y));
    }
    ctx.stroke();
  }

  if (showTrails && frameIdx > 0) {
    const prev = frames[Math.max(0, frameIdx - 1)];
    ctx.strokeStyle = "rgba(34, 211, 238, 0.22)";
    ctx.lineWidth = 1;
    ctx.beginPath();
    for (let i = 0; i < fr.agents.length; i++) {
      const cur = fr.agents[i], old = prev.agents[i];
      if (!old || cur.status !== "active") continue;
      ctx.moveTo(toCanvasX(old.x), toCanvasY(old.y));
      ctx.lineTo(toCanvasX(cur.x), toCanvasY(cur.y));
    }
    ctx.stroke();
  }

  const dotR = fr.agents.length > 400 ? 2.2 : 3.2;
  for (const a of fr.agents) {
    const ax = toCanvasX(a.x), ay = toCanvasY(a.y);
    if (showSensors && a.status === "active") {
      ctx.beginPath();
      ctx.arc(ax, ay, sensorR * sx, 0, Math.PI * 2);
      ctx.strokeStyle = "rgba(16, 185, 129, 0.08)";
      ctx.stroke();
    }
    ctx.beginPath();
    ctx.arc(ax, ay, selectedAgentId === a.id ? dotR + 3 : dotR, 0, Math.PI * 2);
    if (a.status !== "active") {
      ctx.fillStyle = "#f87171";
    } else if (a.task !== null) {
      ctx.fillStyle = "#22d3ee";
    } else {
      ctx.fillStyle = "#34d399";
    }
    ctx.fill();
    if (selectedAgentId === a.id) {
      ctx.strokeStyle = "#ffffff";
      ctx.lineWidth = 2;
      ctx.stroke();
    }
  }

  document.getElementById("tickLabel").textContent = `Tick ${fr.tick}`;
  scrubber.value = frameIdx;
  document.getElementById("sActive").textContent = `${fr.active_agents}/${fr.agents.length}`;
  document.getElementById("sMission").textContent = `${fr.mission_pct.toFixed(1)}%`;
  document.getElementById("sCov").textContent = `${fr.coverage_pct.toFixed(1)}%`;
  document.getElementById("sCol").textContent = fr.collisions_so_far;

  if (selectedAgentId !== null && fr.agents[selectedAgentId]) {
    const a = fr.agents[selectedAgentId];
    const spd = Math.hypot(a.vx, a.vy).toFixed(2);
    document.getElementById("agentDetails").innerHTML =
      `<strong>Robot #${a.id}</strong><br/>Status: <strong>${a.status}</strong><br/>` +
      `Position: (${a.x.toFixed(1)}, ${a.y.toFixed(1)})<br/>` +
      `Speed: ${spd} u/tick<br/>Battery: ${a.energy.toFixed(1)}%<br/>` +
      `Assigned Task: ${a.task !== null ? "#" + a.task : "Autonomous / Formation"}`;
  }
}

function loop() {
  if (playing && frames.length > 1) {
    acc += speeds[speedPos] * 0.35;
    if (acc >= 1) {
      frameIdx = (frameIdx + Math.floor(acc)) % frames.length;
      acc = acc % 1;
      draw();
    }
  }
  requestAnimationFrame(loop);
}

canvas.addEventListener("click", (e) => {
  if (frames.length === 0) return;
  const rect = canvas.getBoundingClientRect();
  const cx = ((e.clientX - rect.left) / rect.width) * canvas.width;
  const cy = ((e.clientY - rect.top) / rect.height) * canvas.height;
  const fr = frames[frameIdx];
  let best = null, bestDist = 400;
  for (const a of fr.agents) {
    const dx = toCanvasX(a.x) - cx;
    const dy = toCanvasY(a.y) - cy;
    const d2 = dx * dx + dy * dy;
    if (d2 < bestDist) { bestDist = d2; best = a.id; }
  }
  selectedAgentId = best;
  draw();
});

document.getElementById("playBtn").onclick = (e) => {
  playing = !playing;
  e.target.textContent = playing ? "Pause" : "Play";
};
document.getElementById("stepBtn").onclick = () => {
  playing = false;
  document.getElementById("playBtn").textContent = "Play";
  frameIdx = (frameIdx + 1) % Math.max(1, frames.length);
  draw();
};
document.getElementById("resetBtn").onclick = () => { frameIdx = 0; draw(); };
scrubber.oninput = (e) => { frameIdx = parseInt(e.target.value, 10); draw(); };
document.getElementById("toggleLinks").onclick = (e) => { showLinks = !showLinks; e.target.classList.toggle("active"); draw(); };
document.getElementById("toggleTrails").onclick = (e) => { showTrails = !showTrails; e.target.classList.toggle("active"); draw(); };
document.getElementById("toggleSensors").onclick = (e) => { showSensors = !showSensors; e.target.classList.toggle("active"); draw(); };
document.getElementById("toggleTasks").onclick = (e) => { showTasks = !showTasks; e.target.classList.toggle("active"); draw(); };
document.getElementById("speedBtn").onclick = (e) => {
  speedPos = (speedPos + 1) % speeds.length;
  e.target.textContent = `Speed: ${speeds[speedPos]}x`;
};

draw();
requestAnimationFrame(loop);
</script>
</body>
</html>
"##;

    template.replace("__SWARM_JSON__", &safe_json)
}
