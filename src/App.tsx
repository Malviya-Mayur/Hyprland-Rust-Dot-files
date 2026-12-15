import { useRef, useState } from 'react';
import { CheckCircle2, Download } from 'lucide-react';
import LivePreview from './components/LivePreview';
import ArchitectureView from './components/ArchitectureView';
import CodebaseView from './components/CodebaseView';
import ArchSetupView from './components/ArchSetupView';
import {
  DEFAULT_KEYBIND_PREFS,
  downloadProjectZip,
  type KeybindPreferences,
} from './data/projectBundle';

type ActiveTab = 'preview' | 'architecture' | 'codebase' | 'setup';

const NAV_ITEMS: { id: ActiveTab; label: string }[] = [
  { id: 'preview', label: 'Live Preview' },
  { id: 'architecture', label: 'Architecture' },
  { id: 'codebase', label: 'Codebase' },
  { id: 'setup', label: 'Arch Setup' },
];

export default function App() {
  const [activeTab, setActiveTab] = useState<ActiveTab>('preview');
  const [selectedCodePath, setSelectedCodePath] = useState<string>(
    'config/hypr/keybindings.conf',
  );
  const [keybindPrefs, setKeybindPrefs] = useState<KeybindPreferences>(DEFAULT_KEYBIND_PREFS);
  const [exporting, setExporting] = useState(false);
  const [toast, setToast] = useState<string | null>(null);
  const toastTimerRef = useRef<number | null>(null);

  const notify = (msg: string) => {
    setToast(msg);
    if (toastTimerRef.current) {
      window.clearTimeout(toastTimerRef.current);
    }
    toastTimerRef.current = window.setTimeout(() => setToast(null), 2600);
  };

  const handleOpenFile = (path: string) => {
    setSelectedCodePath(path);
    setActiveTab('codebase');
  };

  const handleDownloadZip = async () => {
    if (exporting) return;
    setExporting(true);
    try {
      const count = await downloadProjectZip(keybindPrefs);
      notify(`Downloaded hyprshell-rs.zip (${count} files with relative paths)`);
    } catch {
      notify('Could not generate ZIP archive');
    } finally {
      setExporting(false);
    }
  };

  return (
    <div className="min-h-screen bg-matte-base text-matte-text flex flex-col">
      {/* Strict 3-Zone Top Bar Contract: [Wordmark] — [4 single-line links] — [1 primary CTA] */}
      <header className="sticky top-0 z-50 h-16 bg-matte-base/95 border-b border-matte-border px-6 flex items-center justify-between gap-8">
        <a
          href="#preview"
          onClick={(e) => {
            e.preventDefault();
            setActiveTab('preview');
          }}
          className="text-lg font-bold tracking-tight text-matte-text whitespace-nowrap shrink-0"
        >
          HyprShell
        </a>

        <nav className="flex items-center gap-6 overflow-x-auto">
          {NAV_ITEMS.map((item) => {
            const active = activeTab === item.id;
            return (
              <button
                key={item.id}
                type="button"
                onClick={() => setActiveTab(item.id)}
                className={`py-1 text-sm font-medium transition-colors whitespace-nowrap shrink-0 border-b-2 ${
                  active
                    ? 'text-matte-text border-matte-accent'
                    : 'text-matte-muted border-transparent hover:text-matte-text'
                }`}
              >
                {item.label}
              </button>
            );
          })}
        </nav>

        <div className="shrink-0">
          <button
            type="button"
            onClick={handleDownloadZip}
            disabled={exporting}
            className="px-4 py-2 rounded-lg bg-matte-accent text-matte-on-accent text-xs font-semibold flex items-center gap-2 hover:opacity-90 disabled:opacity-60 transition-opacity whitespace-nowrap shrink-0"
          >
            <Download className="w-3.5 h-3.5" />
            <span>{exporting ? 'Packaging...' : 'Download .zip'}</span>
          </button>
        </div>
      </header>

      {/* Main Content */}
      <main className="flex-1">
        {activeTab === 'preview' && (
          <LivePreview
            keybindPrefs={keybindPrefs}
            onOpenFile={handleOpenFile}
            onNotify={notify}
          />
        )}
        {activeTab === 'architecture' && <ArchitectureView onOpenFile={handleOpenFile} />}
        {activeTab === 'codebase' && (
          <CodebaseView
            selectedPath={selectedCodePath}
            onSelectPath={setSelectedCodePath}
            keybindPrefs={keybindPrefs}
            onChangePrefs={setKeybindPrefs}
            onNotify={notify}
          />
        )}
        {activeTab === 'setup' && (
          <ArchSetupView
            onDownloadZip={handleDownloadZip}
            onOpenFile={handleOpenFile}
            onNotify={notify}
          />
        )}
      </main>

      {/* Subtle Action Toast */}
      {toast && (
        <div
          role="status"
          className="fixed bottom-5 right-5 z-50 bg-matte-surface border border-matte-accent rounded-lg px-4 py-2.5 flex items-center gap-2.5 shadow-xl"
        >
          <CheckCircle2 className="w-4 h-4 text-matte-accent shrink-0" />
          <span className="text-xs font-medium text-matte-text">{toast}</span>
        </div>
      )}
    </div>
  );
}
