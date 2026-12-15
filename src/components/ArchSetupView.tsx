import { useState } from 'react';
import { Check, Copy, Download, FolderCheck, Radio, Terminal } from 'lucide-react';

interface ArchSetupViewProps {
  onDownloadZip: () => void;
  onOpenFile: (path: string) => void;
  onNotify: (msg: string) => void;
}

interface CommandBlock {
  id: string;
  step: string;
  title: string;
  explanation: string;
  code: string;
}

const SETUP_STEPS: CommandBlock[] = [
  {
    id: 'unzip',
    step: '01',
    title: 'Extract Anywhere on Your Arch Linux Machine',
    explanation:
      'Every path in the project is relative ($XDG_CONFIG_HOME, $XDG_RUNTIME_DIR, ./keybindings.conf, systemd %h), so you can unzip into any directory under any username without path errors.',
    code: `unzip hyprshell-rs.zip
cd hyprshell-rs`,
  },
  {
    id: 'install',
    step: '02',
    title: 'Run the Automated Relative-Path Arch Installer',
    explanation:
      'Installs required Arch packages (Wayland, NetworkManager, PipeWire/WirePlumber, BlueZ, power-profiles-daemon, brightnessctl, grim, slurp, hyprlock, mako), compiles release binaries, installs to ~/.local/bin, copies configs, and registers the systemd user unit.',
    code: `chmod +x scripts/install-arch.sh
./scripts/install-arch.sh`,
  },
  {
    id: 'source',
    step: '03',
    title: 'Include HyprShell in Your hyprland.conf (Relative Path)',
    explanation:
      'Add one relative source line to ~/.config/hypr/hyprland.conf. HyprShell automatically imports ./keybindings.conf relative to its own folder.',
    code: `# Inside ~/.config/hypr/hyprland.conf
source = ./hyprshell/hyprshell.conf`,
  },
  {
    id: 'start',
    step: '04',
    title: 'Start the Daemon & Reload Hyprland',
    explanation:
      'Ensure ~/.local/bin is in your PATH, start the user service, and reload Hyprland so all shortcuts and the Super + Alt gesture trigger become active immediately.',
    code: `export PATH="$HOME/.local/bin:$PATH"
systemctl --user start hyprshell.service
hyprctl reload`,
  },
  {
    id: 'verify',
    step: '05',
    title: 'Verify Multi-Browser Media, Workspaces & IPC',
    explanation:
      'Confirm that hyprshell-ctl reaches the daemon socket and that your browser (Firefox, Chromium, Brave, Zen) exposes MPRIS media sessions on the user D-Bus.',
    code: `# Test sub-millisecond IPC control
hyprshell-ctl toggle-ring
hyprshell-ctl toggle-search

# Inspect active browser MPRIS media players on D-Bus
busctl --user list | grep org.mpris.MediaPlayer2`,
  },
];

export default function ArchSetupView({
  onDownloadZip,
  onOpenFile,
  onNotify,
}: ArchSetupViewProps) {
  const [copiedId, setCopiedId] = useState<string | null>(null);

  const copyBlock = async (block: CommandBlock) => {
    try {
      await navigator.clipboard.writeText(block.code);
      setCopiedId(block.id);
      onNotify(`Copied Step ${block.step} commands`);
      setTimeout(() => setCopiedId(null), 1600);
    } catch {
      onNotify('Clipboard copy unavailable');
    }
  };

  return (
    <div className="max-w-[1100px] mx-auto px-6 py-8 space-y-8">
      {/* Header */}
      <div className="flex flex-col md:flex-row md:items-end justify-between gap-4 pb-6 border-b border-matte-border">
        <div className="space-y-1.5 max-w-2xl">
          <p className="text-xs font-mono text-matte-accent">
            Arch Linux · Hyprland · NetworkManager · PipeWire · BlueZ · power-profiles-daemon
          </p>
          <h1 className="text-2xl font-semibold tracking-tight text-matte-text text-balance">
            Test & Deploy HyprShell on Your Arch Machine
          </h1>
          <p className="text-sm text-matte-muted leading-relaxed">
            Download the complete Cargo workspace archive below, unzip it on Linux, and run the
            portable installer. All config imports and runtime sockets resolve dynamically.
          </p>
        </div>

        <button
          type="button"
          onClick={onDownloadZip}
          className="px-4 py-2.5 rounded-lg bg-matte-accent text-matte-on-accent text-xs font-semibold flex items-center gap-2 hover:opacity-90 transition-opacity whitespace-nowrap shrink-0 self-start md:self-auto"
        >
          <Download className="w-4 h-4" />
          <span>Download hyprshell-rs.zip</span>
        </button>
      </div>

      {/* Step Cards */}
      <div className="space-y-4">
        {SETUP_STEPS.map((block) => (
          <div
            key={block.id}
            className="bg-matte-surface border border-matte-border rounded-xl p-5 space-y-3"
          >
            <div className="flex items-start justify-between gap-4">
              <div className="space-y-1">
                <div className="text-xs font-mono text-matte-accent">Step {block.step}</div>
                <h2 className="text-base font-semibold text-matte-text">{block.title}</h2>
                <p className="text-xs text-matte-muted leading-relaxed max-w-3xl">
                  {block.explanation}
                </p>
              </div>
              <button
                type="button"
                onClick={() => copyBlock(block)}
                className="px-3 py-1.5 rounded-lg bg-matte-base border border-matte-border hover:border-matte-accent text-xs text-matte-text flex items-center gap-1.5 shrink-0 whitespace-nowrap"
              >
                {copiedId === block.id ? (
                  <>
                    <Check className="w-3.5 h-3.5 text-matte-accent" />
                    <span>Copied</span>
                  </>
                ) : (
                  <>
                    <Copy className="w-3.5 h-3.5 text-matte-muted" />
                    <span>Copy</span>
                  </>
                )}
              </button>
            </div>
            <pre className="p-3.5 rounded-lg bg-[#16171A] border border-matte-border font-mono text-xs text-matte-text overflow-x-auto leading-relaxed">
              <code>{block.code}</code>
            </pre>
          </div>
        ))}
      </div>

      {/* Troubleshooting & Portability Notes */}
      <div className="grid grid-cols-1 md:grid-cols-3 gap-4 pt-2">
        <div className="bg-matte-surface border border-matte-border rounded-xl p-5 space-y-2">
          <div className="flex items-center gap-2 text-matte-accent">
            <Radio className="w-4 h-4" />
            <h3 className="text-sm font-semibold text-matte-text">Browser MPRIS Support</h3>
          </div>
          <p className="text-xs text-matte-muted leading-relaxed">
            Firefox enables MPRIS natively on Wayland. For Chromium/Brave/Chrome, ensure{' '}
            <code className="font-mono text-matte-text">chrome://flags/#hardware-media-key-handling</code>{' '}
            is enabled so tabs publish tracks to D-Bus.
          </p>
        </div>

        <div className="bg-matte-surface border border-matte-border rounded-xl p-5 space-y-2">
          <div className="flex items-center gap-2 text-matte-accent">
            <Terminal className="w-4 h-4" />
            <h3 className="text-sm font-semibold text-matte-text">Easy Shortcut Editing</h3>
          </div>
          <p className="text-xs text-matte-muted leading-relaxed">
            All default apps and bindings live in one clean file.{' '}
            <button
              type="button"
              onClick={() => onOpenFile('config/hypr/keybindings.conf')}
              className="text-matte-accent hover:underline font-mono"
            >
              Inspect keybindings.conf
            </button>{' '}
            to customize before downloading.
          </p>
        </div>

        <div className="bg-matte-surface border border-matte-border rounded-xl p-5 space-y-2">
          <div className="flex items-center gap-2 text-matte-accent">
            <FolderCheck className="w-4 h-4" />
            <h3 className="text-sm font-semibold text-matte-text">Multi-Machine Safe</h3>
          </div>
          <p className="text-xs text-matte-muted leading-relaxed">
            No <code className="font-mono text-matte-text">/home/user</code> strings exist anywhere
            in the Rust crates, systemd unit, or Hyprland configs—copy your dotfiles directly to
            another computer with any username.
          </p>
        </div>
      </div>
    </div>
  );
}
