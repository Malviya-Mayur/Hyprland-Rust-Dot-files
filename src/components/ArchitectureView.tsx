import { useState } from 'react';
import { ArrowRight, Code2, Cpu, Layers, Radio, Terminal, Wrench } from 'lucide-react';
import { CRATE_DECISIONS, INSPECTOR_TARGETS } from '../data/projectBundle';

interface ArchitectureViewProps {
  onOpenFile: (path: string) => void;
}

const TOPOLOGY_NODES = [
  {
    id: 'keybindings',
    column: 'Trigger Layer',
    title: 'Hyprland Keybindings',
    meta: 'keybindings.conf · relative ./ source',
    summary:
      'Super + Alt + Arrows/Mouse, solo Super tap, Super + 1..9, Super + Q / Return / W.',
    file: 'config/hypr/keybindings.conf',
  },
  {
    id: 'ctl',
    column: 'Control Bridge',
    title: 'hyprshell-ctl',
    meta: 'Unix socket · $XDG_RUNTIME_DIR',
    summary:
      'Sub-millisecond Rust CLI sending JSON actions without spawning a new GUI process.',
    file: 'crates/hyprshell-ctl/src/main.rs',
  },
  {
    id: 'daemon',
    column: 'Unified Runtime',
    title: 'hyprshell-daemon',
    meta: 'iced_layershell · single Tokio loop',
    summary:
      'Owns all 3 Wayland surfaces, shared ShellState, D-Bus sessions, and 0%-idle cursor gesture watcher.',
    file: 'crates/hyprshell-daemon/src/main.rs',
  },
  {
    id: 'ring',
    column: 'Wayland Surface',
    title: 'Radial Control Ring',
    meta: 'Layer::Overlay · 640×640 Canvas',
    summary:
      '6 polar-hit-tested wedges, outer value arc, concentric Power sub-arc, and morphing Center Hub.',
    file: 'crates/hyprshell-ui-ring/src/lib.rs',
  },
  {
    id: 'island',
    column: 'Wayland Surface',
    title: 'Dynamic Island',
    meta: 'Layer::Top · Idle / Hub / Search',
    summary:
      'Clock/waveform pill expanding into Calendar, Multi-Browser Media, Monitor, Power, and Launcher.',
    file: 'crates/hyprshell-ui-island/src/lib.rs',
  },
  {
    id: 'workspaces',
    column: 'Wayland Surface',
    title: 'Workspace Switcher',
    meta: 'Layer::Top · Right Edge · 1..9',
    summary:
      'Vertical dot strip synced live to Hyprland .socket2.sock with click and Super + Scroll.',
    file: 'crates/hyprshell-ui-workspaces/src/lib.rs',
  },
];

const EXTENSION_GUIDES = [
  {
    title: '01. Change Default Apps or Shortcuts',
    detail:
      'Edit only config/hypr/keybindings.conf ($terminal, $browser, $fileManager, or any bind line) and run hyprctl reload. No Rust recompilation required.',
    file: 'config/hypr/keybindings.conf',
  },
  {
    title: '02. Add a New Wayland Surface (e.g. Notification Center)',
    detail:
      'Add a new crate under crates/hyprshell-ui-notifications, register a SurfaceRole variant in hyprshell-daemon, and issue NewLayerShell with your anchor and layer.',
    file: 'crates/hyprshell-daemon/src/main.rs',
  },
  {
    title: '03. Swap a System Daemon (e.g. NetworkManager to iwd)',
    detail:
      'UI crates only read ShellState and emit ShellMessage. Replace the functions inside crates/hyprshell-services/src/network.rs without changing a single line of UI code.',
    file: 'crates/hyprshell-services/src/network.rs',
  },
  {
    title: '04. Add Support for Another Web Browser in Media Control',
    detail:
      'Every Chromium or Gecko browser emitting org.mpris.MediaPlayer2.* is already auto-detected; add a friendly display name match inside friendly_source_label if desired.',
    file: 'crates/hyprshell-services/src/mpris.rs',
  },
];

export default function ArchitectureView({ onOpenFile }: ArchitectureViewProps) {
  const [selectedNode, setSelectedNode] = useState<string>('daemon');

  const activeNode =
    TOPOLOGY_NODES.find((n) => n.id === selectedNode) ?? TOPOLOGY_NODES[2];
  const activeInspector = INSPECTOR_TARGETS[selectedNode] ?? INSPECTOR_TARGETS.daemon;

  return (
    <div className="max-w-[1320px] mx-auto px-6 py-8 space-y-10">
      {/* Section Header */}
      <div className="flex flex-col md:flex-row md:items-end justify-between gap-4 pb-6 border-b border-matte-border">
        <div className="space-y-1.5 max-w-2xl">
          <p className="text-xs font-mono text-matte-accent">
            Single Daemon · 8 Modular Cargo Crates · Strictly Relative Paths
          </p>
          <h1 className="text-2xl font-semibold tracking-tight text-matte-text text-balance">
            Rust Architecture & Crate Selection Blueprint
          </h1>
          <p className="text-sm text-matte-muted leading-relaxed">
            HyprShell compiles into one persistent GPU-accelerated Wayland daemon and a thin CLI
            controller. Every UI surface and Arch Linux backend lives in its own crate so future
            modifications stay isolated and fast to compile.
          </p>
        </div>
        <div className="flex items-center gap-4 text-xs font-mono text-matte-muted tabular-nums shrink-0">
          <span>iced 0.14</span>
          <span aria-hidden="true">·</span>
          <span>iced_layershell 0.19</span>
          <span aria-hidden="true">·</span>
          <span>zbus 5</span>
          <span aria-hidden="true">·</span>
          <span>Tokio 1</span>
        </div>
      </div>

      {/* Interactive System Topology */}
      <section className="space-y-4">
        <div className="flex items-center justify-between">
          <h2 className="text-base font-semibold text-matte-text">
            Interactive Runtime Topology
          </h2>
          <span className="text-xs text-matte-muted">
            Select any block to inspect protocol details and jump to source
          </span>
        </div>

        <div className="grid grid-cols-1 lg:grid-cols-12 gap-6 items-stretch">
          <div className="lg:col-span-8 grid grid-cols-1 sm:grid-cols-2 md:grid-cols-3 gap-3">
            {TOPOLOGY_NODES.map((node) => {
              const active = node.id === selectedNode;
              return (
                <button
                  key={node.id}
                  type="button"
                  onClick={() => setSelectedNode(node.id)}
                  className={`text-left p-4 rounded-xl border transition-colors flex flex-col justify-between gap-3 ${
                    active
                      ? 'bg-matte-raised border-matte-accent'
                      : 'bg-matte-surface border-matte-border hover:border-matte-muted'
                  }`}
                >
                  <div className="space-y-1.5">
                    <div className="text-xs text-matte-muted">{node.column}</div>
                    <div className="text-sm font-semibold text-matte-text">{node.title}</div>
                    <div className="text-xs font-mono text-matte-accent">{node.meta}</div>
                  </div>
                  <p className="text-xs text-matte-muted leading-relaxed">{node.summary}</p>
                </button>
              );
            })}
          </div>

          <div className="lg:col-span-4 bg-matte-surface border border-matte-border rounded-xl p-5 flex flex-col justify-between gap-5">
            <div className="space-y-4">
              <div className="space-y-1">
                <div className="text-xs font-mono text-matte-accent">
                  {activeInspector.crateName}
                </div>
                <h3 className="text-base font-semibold text-matte-text">{activeNode.title}</h3>
              </div>

              <div className="space-y-3 text-xs pt-3 border-t border-matte-border">
                <div>
                  <div className="text-matte-muted mb-0.5">Wayland / Runtime Layer</div>
                  <div className="font-mono text-matte-text">{activeInspector.waylandLayer}</div>
                </div>
                <div>
                  <div className="text-matte-muted mb-0.5">Protocol / Backend</div>
                  <div className="font-mono text-matte-text">{activeInspector.backendProtocol}</div>
                </div>
                <div>
                  <div className="text-matte-muted mb-0.5">Trigger / Activation</div>
                  <div className="font-mono text-matte-accent">{activeInspector.keyTrigger}</div>
                </div>
                <div>
                  <div className="text-matte-muted mb-0.5">Why This Design</div>
                  <p className="text-matte-text leading-relaxed">{activeInspector.rationale}</p>
                </div>
              </div>
            </div>

            <button
              type="button"
              onClick={() => onOpenFile(activeNode.file)}
              className="w-full py-2.5 px-4 rounded-lg bg-matte-accent text-matte-on-accent text-xs font-semibold flex items-center justify-center gap-2 hover:opacity-90 transition-opacity whitespace-nowrap"
            >
              <Code2 className="w-4 h-4" />
              <span>Open {activeNode.file.split('/').pop()} in Codebase</span>
              <ArrowRight className="w-3.5 h-3.5" />
            </button>
          </div>
        </div>
      </section>

      {/* Element-to-Rust-Crate Matrix */}
      <section className="space-y-4">
        <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-2">
          <h2 className="text-base font-semibold text-matte-text">
            Element-by-Element Rust Crate & Daemon Matrix
          </h2>
          <span className="text-xs text-matte-muted">
            Tailored for Arch Linux · NetworkManager · PipeWire · BlueZ · power-profiles-daemon
          </span>
        </div>

        <div className="bg-matte-surface border border-matte-border rounded-xl overflow-hidden">
          <div className="overflow-x-auto">
            <table className="w-full text-left border-collapse">
              <thead>
                <tr className="border-b border-matte-border text-xs text-matte-muted">
                  <th className="py-3 px-4 font-medium">Shell Element</th>
                  <th className="py-3 px-4 font-medium">Rust Crate / Module</th>
                  <th className="py-3 px-4 font-medium">Arch Linux Interface</th>
                  <th className="py-3 px-4 font-medium">Why We Chose It</th>
                  <th className="py-3 px-4 font-medium text-right">Source</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-matte-border text-xs">
                {CRATE_DECISIONS.map((row) => (
                  <tr
                    key={row.element}
                    className="hover:bg-matte-raised/50 transition-colors"
                  >
                    <td className="py-3 px-4 font-medium text-matte-text whitespace-nowrap">
                      {row.element}
                    </td>
                    <td className="py-3 px-4 font-mono text-matte-accent whitespace-nowrap">
                      {row.rustCrate}
                    </td>
                    <td className="py-3 px-4 font-mono text-matte-muted whitespace-nowrap">
                      {row.systemInterface}
                    </td>
                    <td className="py-3 px-4 text-matte-muted max-w-md leading-relaxed">
                      {row.whyChosen}
                    </td>
                    <td className="py-3 px-4 text-right whitespace-nowrap">
                      <button
                        type="button"
                        onClick={() => onOpenFile(row.filePath)}
                        className="text-matte-accent hover:underline font-mono"
                      >
                        Inspect
                      </button>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </div>
      </section>

      {/* Why Single Daemon + Future Extension Cookbook */}
      <section className="grid grid-cols-1 lg:grid-cols-12 gap-6">
        <div className="lg:col-span-5 bg-matte-surface border border-matte-border rounded-xl p-6 space-y-4">
          <div className="flex items-center gap-2 text-matte-accent">
            <Layers className="w-4 h-4" />
            <h2 className="text-base font-semibold text-matte-text">
              Why One Unified Daemon + Workspace Crates?
            </h2>
          </div>
          <div className="space-y-3 text-sm text-matte-muted leading-relaxed">
            <p>
              Running three separate GUI binaries duplicates Vulkan/OpenGL contexts, D-Bus
              connections, and Hyprland socket listeners—and makes cross-widget actions (like
              toggling the Radial Ring from the Dynamic Island search bar) awkward.
            </p>
            <p>
              Instead, HyprShell keeps <span className="text-matte-text font-medium">code modular at compile time</span>{' '}
              (8 focused crates) while running as <span className="text-matte-text font-medium">one lightweight process</span>{' '}
              at runtime. Hyprland keybinds call the tiny <code className="font-mono text-xs text-matte-accent">hyprshell-ctl</code>{' '}
              CLI over <code className="font-mono text-xs text-matte-accent">$XDG_RUNTIME_DIR/hyprshell.sock</code>{' '}
              for instant response.
            </p>
          </div>
          <div className="pt-3 border-t border-matte-border grid grid-cols-3 gap-3 text-xs font-mono tabular-nums">
            <div>
              <div className="text-matte-muted">Idle Gesture CPU</div>
              <div className="text-matte-text font-semibold mt-0.5">0.0%</div>
            </div>
            <div>
              <div className="text-matte-muted">Hardcoded Paths</div>
              <div className="text-matte-accent font-semibold mt-0.5">0</div>
            </div>
            <div>
              <div className="text-matte-muted">Cargo Crates</div>
              <div className="text-matte-text font-semibold mt-0.5">8</div>
            </div>
          </div>
        </div>

        <div className="lg:col-span-7 bg-matte-surface border border-matte-border rounded-xl p-6 space-y-4">
          <div className="flex items-center gap-2 text-matte-accent">
            <Wrench className="w-4 h-4" />
            <h2 className="text-base font-semibold text-matte-text">
              Future Modification Cookbook
            </h2>
          </div>
          <div className="divide-y divide-matte-border">
            {EXTENSION_GUIDES.map((guide) => (
              <div
                key={guide.title}
                className="py-3.5 first:pt-0 last:pb-0 flex items-start justify-between gap-4"
              >
                <div className="space-y-1">
                  <h3 className="text-sm font-medium text-matte-text">{guide.title}</h3>
                  <p className="text-xs text-matte-muted leading-relaxed">{guide.detail}</p>
                </div>
                <button
                  type="button"
                  onClick={() => onOpenFile(guide.file)}
                  className="shrink-0 text-xs font-mono text-matte-accent hover:underline pt-0.5"
                >
                  View file
                </button>
              </div>
            ))}
          </div>
        </div>
      </section>

      {/* Multi-Browser MPRIS & Relative Path Highlights */}
      <section className="grid grid-cols-1 md:grid-cols-3 gap-4">
        <div className="bg-matte-surface border border-matte-border rounded-xl p-5 space-y-2">
          <div className="flex items-center gap-2 text-matte-accent">
            <Radio className="w-4 h-4" />
            <h3 className="text-sm font-semibold text-matte-text">Multi-Browser MPRIS</h3>
          </div>
          <p className="text-xs text-matte-muted leading-relaxed">
            Automatically detects dynamic browser bus names like{' '}
            <code className="font-mono text-matte-text">firefox.instance*</code>,{' '}
            <code className="font-mono text-matte-text">chromium.instance*</code>, Brave, Vivaldi,
            and Zen—ranking Playing tabs first with an inline source switcher.
          </p>
        </div>
        <div className="bg-matte-surface border border-matte-border rounded-xl p-5 space-y-2">
          <div className="flex items-center gap-2 text-matte-accent">
            <Terminal className="w-4 h-4" />
            <h3 className="text-sm font-semibold text-matte-text">Zero-Root Mouse Gesture</h3>
          </div>
          <p className="text-xs text-matte-muted leading-relaxed">
            Holding <code className="font-mono text-matte-text">Super + Alt</code> sends{' '}
            <code className="font-mono text-matte-text">ring-arm</code> to the daemon, polling
            Hyprland <code className="font-mono text-matte-text">j/cursorpos</code> only while held
            so pointer movement launches the ring without root or evdev group hacks.
          </p>
        </div>
        <div className="bg-matte-surface border border-matte-border rounded-xl p-5 space-y-2">
          <div className="flex items-center gap-2 text-matte-accent">
            <Cpu className="w-4 h-4" />
            <h3 className="text-sm font-semibold text-matte-text">100% Portable Paths</h3>
          </div>
          <p className="text-xs text-matte-muted leading-relaxed">
            Uses <code className="font-mono text-matte-text">source = ./keybindings.conf</code>,{' '}
            <code className="font-mono text-matte-text">$XDG_CONFIG_HOME</code>,{' '}
            <code className="font-mono text-matte-text">$XDG_RUNTIME_DIR</code>, and systemd{' '}
            <code className="font-mono text-matte-text">%h</code>—zero usernames anywhere.
          </p>
        </div>
      </section>
    </div>
  );
}
