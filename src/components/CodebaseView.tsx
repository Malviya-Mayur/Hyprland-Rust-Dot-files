import { useMemo, useState } from 'react';
import { Check, Copy, FileCode2, FolderOpen, RotateCcw, Search, SlidersHorizontal } from 'lucide-react';
import {
  DEFAULT_KEYBIND_PREFS,
  getProjectFiles,
  type KeybindPreferences,
  type ProjectFile,
} from '../data/projectBundle';

interface CodebaseViewProps {
  selectedPath: string;
  onSelectPath: (path: string) => void;
  keybindPrefs: KeybindPreferences;
  onChangePrefs: (prefs: KeybindPreferences) => void;
  onNotify: (msg: string) => void;
}

const GROUPS: ProjectFile['group'][] = [
  'Hyprland & Shell Configs',
  'Workspace Root',
  'Rust Crates',
  'Systemd & Scripts',
];

export default function CodebaseView({
  selectedPath,
  onSelectPath,
  keybindPrefs,
  onChangePrefs,
  onNotify,
}: CodebaseViewProps) {
  const [filterText, setFilterText] = useState('');
  const [copied, setCopied] = useState(false);
  const [showCustomizer, setShowCustomizer] = useState(false);

  const files = useMemo(() => getProjectFiles(keybindPrefs), [keybindPrefs]);

  const filteredFiles = useMemo(() => {
    const q = filterText.trim().toLowerCase();
    if (!q) return files;
    return files.filter(
      (f) =>
        f.path.toLowerCase().includes(q) ||
        f.summary.toLowerCase().includes(q) ||
        f.content.toLowerCase().includes(q),
    );
  }, [files, filterText]);

  const activeFile = useMemo(
    () => files.find((f) => f.path === selectedPath) ?? files[0],
    [files, selectedPath],
  );

  const handleCopy = async () => {
    if (!activeFile) return;
    try {
      await navigator.clipboard.writeText(activeFile.content);
      setCopied(true);
      onNotify(`Copied ${activeFile.path}`);
      setTimeout(() => setCopied(false), 1800);
    } catch {
      onNotify('Clipboard copy unavailable in this browser context');
    }
  };

  const lines = activeFile ? activeFile.content.split('\n') : [];

  return (
    <div className="max-w-[1400px] mx-auto px-6 py-6 flex flex-col gap-5 h-[calc(100vh-64px)] min-h-[680px]">
      {/* Toolbar */}
      <div className="flex flex-wrap items-center justify-between gap-4 pb-4 border-b border-matte-border shrink-0">
        <div className="space-y-0.5">
          <h1 className="text-lg font-semibold text-matte-text">
            Complete Rust Cargo Workspace & Portable Configs
          </h1>
          <div className="text-xs text-matte-muted font-mono tabular-nums">
            <span>{files.length} files</span>
            <span className="mx-2" aria-hidden="true">·</span>
            <span>Synced with Download .zip</span>
            <span className="mx-2" aria-hidden="true">·</span>
            <span>Relative paths verified</span>
          </div>
        </div>

        <button
          type="button"
          onClick={() => {
            setShowCustomizer((v) => !v);
            if (!showCustomizer) {
              onSelectPath('config/hypr/keybindings.conf');
            }
          }}
          className={`px-3.5 py-2 rounded-lg text-xs font-medium border transition-colors flex items-center gap-2 whitespace-nowrap ${
            showCustomizer
              ? 'bg-matte-accent text-matte-on-accent border-matte-accent'
              : 'bg-matte-surface text-matte-text border-matte-border hover:border-matte-accent'
          }`}
        >
          <SlidersHorizontal className="w-3.5 h-3.5" />
          <span>{showCustomizer ? 'Hide Keybind Customizer' : 'Customize Default Apps & Keys'}</span>
        </button>
      </div>

      {/* Optional Inline Simplified Keybinding Customizer */}
      {showCustomizer && (
        <div className="bg-matte-surface border border-matte-accent rounded-xl p-4 shrink-0 space-y-3">
          <div className="flex items-center justify-between gap-4">
            <div>
              <h2 className="text-sm font-semibold text-matte-text">
                Quick Keybindings & Default Apps Editor
              </h2>
              <p className="text-xs text-matte-muted">
                Changes update <code className="font-mono text-matte-accent">keybindings.conf</code>{' '}
                and <code className="font-mono text-matte-accent">config.toml</code> live and are
                included when you download <code className="font-mono text-matte-text">hyprshell-rs.zip</code>.
              </p>
            </div>
            <button
              type="button"
              onClick={() => {
                onChangePrefs(DEFAULT_KEYBIND_PREFS);
                onNotify('Reset keybindings and default apps to defaults');
              }}
              className="px-2.5 py-1.5 rounded-lg bg-matte-base border border-matte-border text-xs text-matte-muted hover:text-matte-text flex items-center gap-1.5 whitespace-nowrap"
            >
              <RotateCcw className="w-3.5 h-3.5" />
              <span>Reset</span>
            </button>
          </div>

          <div className="grid grid-cols-2 sm:grid-cols-4 lg:grid-cols-8 gap-3 text-xs">
            <label className="space-y-1">
              <span className="text-matte-muted block">$terminal</span>
              <input
                type="text"
                value={keybindPrefs.terminal}
                onChange={(e) => onChangePrefs({ ...keybindPrefs, terminal: e.target.value })}
                className="w-full px-2.5 py-1.5 rounded-lg bg-matte-base border border-matte-border focus:border-matte-accent focus:outline-none font-mono text-matte-text"
              />
            </label>
            <label className="space-y-1">
              <span className="text-matte-muted block">$browser</span>
              <input
                type="text"
                value={keybindPrefs.browser}
                onChange={(e) => onChangePrefs({ ...keybindPrefs, browser: e.target.value })}
                className="w-full px-2.5 py-1.5 rounded-lg bg-matte-base border border-matte-border focus:border-matte-accent focus:outline-none font-mono text-matte-text"
              />
            </label>
            <label className="space-y-1">
              <span className="text-matte-muted block">$fileManager</span>
              <input
                type="text"
                value={keybindPrefs.fileManager}
                onChange={(e) => onChangePrefs({ ...keybindPrefs, fileManager: e.target.value })}
                className="w-full px-2.5 py-1.5 rounded-lg bg-matte-base border border-matte-border focus:border-matte-accent focus:outline-none font-mono text-matte-text"
              />
            </label>
            <label className="space-y-1">
              <span className="text-matte-muted block">$editor</span>
              <input
                type="text"
                value={keybindPrefs.editor}
                onChange={(e) => onChangePrefs({ ...keybindPrefs, editor: e.target.value })}
                className="w-full px-2.5 py-1.5 rounded-lg bg-matte-base border border-matte-border focus:border-matte-accent focus:outline-none font-mono text-matte-text"
              />
            </label>
            <label className="space-y-1">
              <span className="text-matte-muted block">Close (Super +)</span>
              <input
                type="text"
                value={keybindPrefs.closeKey}
                onChange={(e) => onChangePrefs({ ...keybindPrefs, closeKey: e.target.value })}
                className="w-full px-2.5 py-1.5 rounded-lg bg-matte-base border border-matte-border focus:border-matte-accent focus:outline-none font-mono text-matte-text"
              />
            </label>
            <label className="space-y-1">
              <span className="text-matte-muted block">Term (Super +)</span>
              <input
                type="text"
                value={keybindPrefs.terminalKey}
                onChange={(e) => onChangePrefs({ ...keybindPrefs, terminalKey: e.target.value })}
                className="w-full px-2.5 py-1.5 rounded-lg bg-matte-base border border-matte-border focus:border-matte-accent focus:outline-none font-mono text-matte-text"
              />
            </label>
            <label className="space-y-1">
              <span className="text-matte-muted block">Web (Super +)</span>
              <input
                type="text"
                value={keybindPrefs.browserKey}
                onChange={(e) => onChangePrefs({ ...keybindPrefs, browserKey: e.target.value })}
                className="w-full px-2.5 py-1.5 rounded-lg bg-matte-base border border-matte-border focus:border-matte-accent focus:outline-none font-mono text-matte-text"
              />
            </label>
            <label className="space-y-1">
              <span className="text-matte-muted block">Gesture px</span>
              <input
                type="number"
                min={6}
                max={60}
                value={keybindPrefs.mouseDeadzonePx}
                onChange={(e) =>
                  onChangePrefs({
                    ...keybindPrefs,
                    mouseDeadzonePx: Math.max(6, Number(e.target.value) || 14),
                  })
                }
                className="w-full px-2.5 py-1.5 rounded-lg bg-matte-base border border-matte-border focus:border-matte-accent focus:outline-none font-mono text-matte-text tabular-nums"
              />
            </label>
          </div>
        </div>
      )}

      {/* Split Sidebar + Code Pane */}
      <div className="grid grid-cols-1 lg:grid-cols-12 gap-5 flex-1 min-h-0">
        {/* Sidebar Tree */}
        <aside className="lg:col-span-4 xl:col-span-3 bg-matte-surface border border-matte-border rounded-xl flex flex-col min-h-0 overflow-hidden">
          <div className="p-3 border-b border-matte-border">
            <div className="relative">
              <Search className="w-3.5 h-3.5 text-matte-muted absolute left-3 top-1/2 -translate-y-1/2" />
              <input
                type="text"
                value={filterText}
                onChange={(e) => setFilterText(e.target.value)}
                placeholder="Filter files or Rust symbols..."
                className="w-full pl-8 pr-3 py-1.5 rounded-lg bg-matte-base border border-matte-border focus:border-matte-accent focus:outline-none text-xs text-matte-text placeholder:text-matte-muted"
              />
            </div>
          </div>

          <div className="flex-1 overflow-y-auto p-2 space-y-4">
            {filteredFiles.length === 0 ? (
              <div className="p-6 text-center space-y-2">
                <p className="text-xs text-matte-muted">No files match "{filterText}"</p>
                <button
                  type="button"
                  onClick={() => setFilterText('')}
                  className="text-xs text-matte-accent hover:underline"
                >
                  Clear search
                </button>
              </div>
            ) : (
              GROUPS.map((group) => {
                const items = filteredFiles.filter((f) => f.group === group);
                if (items.length === 0) return null;
                return (
                  <div key={group} className="space-y-1">
                    <div className="px-2 py-1 flex items-center gap-1.5 text-[11px] font-medium text-matte-muted">
                      <FolderOpen className="w-3.5 h-3.5 text-matte-accent" />
                      <span>{group}</span>
                    </div>
                    <div className="space-y-0.5">
                      {items.map((file) => {
                        const isActive = activeFile?.path === file.path;
                        const displayLabel = file.path.startsWith('crates/')
                          ? file.path.replace(/^crates\//, '')
                          : file.path;
                        return (
                          <button
                            key={file.path}
                            type="button"
                            onClick={() => onSelectPath(file.path)}
                            className={`w-full text-left px-2.5 py-1.5 rounded-lg text-xs font-mono transition-colors flex items-center gap-2 ${
                              isActive
                                ? 'bg-matte-raised text-matte-accent border border-matte-accent/60'
                                : 'text-matte-text hover:bg-matte-raised/60 border border-transparent'
                            }`}
                          >
                            <FileCode2 className="w-3.5 h-3.5 shrink-0 text-matte-muted" />
                            <span className="truncate">{displayLabel}</span>
                          </button>
                        );
                      })}
                    </div>
                  </div>
                );
              })
            )}
          </div>
        </aside>

        {/* Source Viewer */}
        <section className="lg:col-span-8 xl:col-span-9 bg-matte-surface border border-matte-border rounded-xl flex flex-col min-h-0 overflow-hidden">
          {activeFile && (
            <>
              <div className="px-4 py-3 border-b border-matte-border flex flex-wrap items-center justify-between gap-3 shrink-0">
                <div className="min-w-0">
                  <div className="font-mono text-xs text-matte-accent truncate">
                    hyprshell-rs/{activeFile.path}
                  </div>
                  <div className="text-xs text-matte-muted truncate mt-0.5">
                    {activeFile.summary}
                  </div>
                </div>
                <div className="flex items-center gap-3 shrink-0">
                  <span className="text-xs font-mono text-matte-muted tabular-nums">
                    {lines.length} lines · {activeFile.language}
                  </span>
                  <button
                    type="button"
                    onClick={handleCopy}
                    className="px-3 py-1.5 rounded-lg bg-matte-base border border-matte-border hover:border-matte-accent text-xs text-matte-text flex items-center gap-1.5 transition-colors whitespace-nowrap"
                  >
                    {copied ? (
                      <>
                        <Check className="w-3.5 h-3.5 text-matte-accent" />
                        <span>Copied</span>
                      </>
                    ) : (
                      <>
                        <Copy className="w-3.5 h-3.5 text-matte-muted" />
                        <span>Copy File</span>
                      </>
                    )}
                  </button>
                </div>
              </div>

              <div className="flex-1 overflow-auto bg-[#16171A] p-4 font-mono text-[12.5px] leading-6">
                <table className="w-full border-collapse">
                  <tbody>
                    {lines.map((line, i) => (
                      <tr key={i} className="hover:bg-matte-raised/30">
                        <td className="select-none pr-4 text-right text-matte-muted/50 w-10 align-top tabular-nums">
                          {i + 1}
                        </td>
                        <td className="text-matte-text whitespace-pre">{line || ' '}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            </>
          )}
        </section>
      </div>
    </div>
  );
}
