import React, { useEffect, useMemo, useRef, useState } from 'react';
import {
  Activity,
  ArrowLeft,
  ArrowRight,
  BellOff,
  Bluetooth,
  BookOpen,
  Calculator,
  Camera,
  Check,
  ChevronDown,
  ChevronLeft,
  ChevronRight,
  Code2,
  Cpu,
  Crop,
  Disc,
  Disc3,
  Eye,
  EyeOff,
  Flame,
  Folder,
  Gamepad2,
  Gauge,
  Globe,
  HardDrive,
  Headphones,
  Keyboard,
  Leaf,
  Lock,
  LogOut,
  MemoryStick,
  Moon,
  Mouse,
  Music,
  Pause,
  Play,
  Power,
  RefreshCw,
  RotateCcw,
  RotateCw,
  ScanEye,
  Search,
  SkipBack,
  SkipForward,
  Sun,
  Terminal,
  Usb,
  Volume2,
  Wifi,
  X,
  Zap,
} from 'lucide-react';
import {
  INSPECTOR_TARGETS,
  type KeybindPreferences,
} from '../data/projectBundle';

const WALLPAPER_SRC = '/src/assets/images/wallpaper_matte_dark_1797339985720.jpg';

type WedgeId = 'wifi' | 'bluetooth' | 'volume' | 'brightness' | 'power' | 'dnd';
type PowerMode = 'saver' | 'balanced' | 'perf';
type IslandMode = 'idle' | 'hub' | 'search';
type HubTab = 'calendar' | 'media' | 'monitor' | 'power';
type SearchTab = 'all' | 'apps' | 'commands';

interface SimulatedWindow {
  id: string;
  title: string;
  kind: 'terminal' | 'browser' | 'editor' | 'files';
}

interface MediaPlayerSim {
  id: string;
  busName: string;
  source: string;
  title: string;
  artist: string;
  duration: string;
  playing: boolean;
}

const WEDGE_ORDER: WedgeId[] = ['wifi', 'bluetooth', 'volume', 'brightness', 'power', 'dnd'];
const POWER_ORDER: PowerMode[] = ['saver', 'balanced', 'perf'];

const POWER_META: Record<PowerMode, { short: string; tdp: string }> = {
  saver: { short: 'Saver', tdp: '15W TDP' },
  balanced: { short: 'Balanced', tdp: '28W TDP' },
  perf: { short: 'Perf', tdp: '45W TDP' },
};

const INITIAL_WIFI = [
  { id: 'Home_5G', saved: true, band: '5GHz · -52 dBm', ip: '192.168.1.42' },
  { id: 'Studio_Mesh', saved: true, band: '5GHz · -61 dBm', ip: '192.168.1.18' },
  { id: 'Cafe_Guest', saved: false, band: '2.4GHz · -70 dBm', ip: '10.0.4.112' },
  { id: 'Lab_Dev_Net', saved: true, band: '5GHz · -58 dBm', ip: '172.16.0.88' },
  { id: 'Phone_Hotspot', saved: true, band: '5GHz · -45 dBm', ip: '172.20.10.2' },
];

const INITIAL_BT = [
  { id: 'Keychron K2', icon: 'keyboard', batt: '84%', profile: 'HID', codec: 'Bluetooth 5.1' },
  { id: 'WH-1000XM5', icon: 'headphones', batt: '92%', profile: 'A2DP', codec: 'LDAC Audio' },
  { id: 'MX Master 3S', icon: 'mouse', batt: '65%', profile: 'HID', codec: 'Logi Bolt' },
  { id: 'Xbox Pad', icon: 'gamepad', batt: '51%', profile: 'HID', codec: 'BLE Gamepad' },
  { id: 'ThinkPad Dock', icon: 'usb', batt: 'AC', profile: 'Audio', codec: 'USB-C Hub' },
];

const INITIAL_PLAYERS: MediaPlayerSim[] = [
  {
    id: 'firefox',
    busName: 'org.mpris.MediaPlayer2.firefox.instance_1_42',
    source: 'Firefox',
    title: 'Rust Wayland Architecture Deep Dive',
    artist: 'YouTube · Firefox Tab',
    duration: '14:22',
    playing: false,
  },
  {
    id: 'chromium',
    busName: 'org.mpris.MediaPlayer2.chromium.instance8412',
    source: 'Chromium',
    title: 'Night Drive Synthwave Radio (Live)',
    artist: 'SoundCloud · Chromium Tab',
    duration: 'LIVE',
    playing: false,
  },
  {
    id: 'spotify',
    busName: 'org.mpris.MediaPlayer2.spotify',
    source: 'Spotify',
    title: 'Resonance (Matte Mix)',
    artist: 'HOME · Odyssey',
    duration: '03:32',
    playing: false,
  },
];

const INITIAL_WS_WINDOWS: Record<number, SimulatedWindow[]> = {
  1: [
    { id: 'w1', title: 'ghostty — cargo watch', kind: 'terminal' },
    { id: 'w2', title: 'nvim — hyprshell-daemon/src/main.rs', kind: 'editor' },
  ],
  2: [{ id: 'w3', title: 'firefox — Hyprland Wiki & iced docs', kind: 'browser' }],
  3: [{ id: 'w4', title: 'ghostty — btop', kind: 'terminal' }],
  4: [],
  5: [],
  6: [],
  7: [],
  8: [],
  9: [],
};

// Safe pure arithmetic evaluator mirroring crates/hyprshell-core/src/math.rs
function safeEvalMath(raw: string): string | null {
  const expr = raw.trim().startsWith('=') ? raw.trim().slice(1).trim() : raw.trim();
  if (!expr || !/[+\-*/%]/.test(expr) || !/^[0-9+\-*/().\s%]+$/.test(expr)) return null;
  const tokens = expr.match(/\d*\.?\d+|[+\-*/()%]/g);
  if (!tokens) return null;
  let pos = 0;

  const parseExpr = (): number => {
    let val = parseTerm();
    while (pos < tokens.length && (tokens[pos] === '+' || tokens[pos] === '-')) {
      const op = tokens[pos++];
      const rhs = parseTerm();
      val = op === '+' ? val + rhs : val - rhs;
    }
    return val;
  };
  const parseTerm = (): number => {
    let val = parseUnary();
    while (pos < tokens.length && ['*', '/', '%'].includes(tokens[pos])) {
      const op = tokens[pos++];
      const rhs = parseUnary();
      if ((op === '/' || op === '%') && rhs === 0) return Number.NaN;
      val = op === '*' ? val * rhs : op === '/' ? val / rhs : val % rhs;
    }
    return val;
  };
  const parseUnary = (): number => {
    if (tokens[pos] === '-') {
      pos++;
      return -parseUnary();
    }
    if (tokens[pos] === '+') {
      pos++;
      return parseUnary();
    }
    if (tokens[pos] === '(') {
      pos++;
      const inner = parseExpr();
      if (tokens[pos] !== ')') return Number.NaN;
      pos++;
      return inner;
    }
    const num = Number(tokens[pos++]);
    return num;
  };

  const res = parseExpr();
  if (pos !== tokens.length || !Number.isFinite(res)) return null;
  return Number.isInteger(res) ? String(res) : String(Number(res.toFixed(4)));
}

function arcStrokePath(cx: number, cy: number, r: number, a1Deg: number, a2Deg: number): string {
  const a1 = (a1Deg * Math.PI) / 180;
  const a2 = (a2Deg * Math.PI) / 180;
  const x1 = cx + r * Math.cos(a1);
  const y1 = cy + r * Math.sin(a1);
  const x2 = cx + r * Math.cos(a2);
  const y2 = cy + r * Math.sin(a2);
  return `M ${x1.toFixed(2)} ${y1.toFixed(2)} A ${r} ${r} 0 0 1 ${x2.toFixed(2)} ${y2.toFixed(2)}`;
}

function wedgeFromAngle(deg: number): WedgeId {
  const norm = ((deg % 360) + 360) % 360;
  if (norm >= 240 && norm < 300) return 'wifi';
  if (norm >= 300 && norm < 360) return 'bluetooth';
  if (norm < 60) return 'volume';
  if (norm < 120) return 'brightness';
  if (norm < 180) return 'power';
  return 'dnd';
}

interface LivePreviewProps {
  keybindPrefs: KeybindPreferences;
  onOpenFile: (path: string) => void;
  onNotify: (msg: string) => void;
}

export default function LivePreview({
  keybindPrefs,
  onOpenFile,
  onNotify,
}: LivePreviewProps) {
  const [wallpaperOk, setWallpaperOk] = useState(true);
  const [inspectMode, setInspectMode] = useState(false);
  const [inspectedId, setInspectedId] = useState<string>('ring');

  // Workspace 1..9 state
  const [activeWs, setActiveWs] = useState<number>(1);
  const [wsWindows, setWsWindows] = useState<Record<number, SimulatedWindow[]>>(INITIAL_WS_WINDOWS);
  const [superHeld, setSuperHeld] = useState(false);
  const [altHeld, setAltHeld] = useState(false);
  const [simSuperScroll, setSimSuperScroll] = useState(false);

  // Radial Ring state
  const [ringOpen, setRingOpen] = useState(true);
  const [activeWedge, setActiveWedge] = useState<WedgeId | null>(null);
  const [focusedWedgeIdx, setFocusedWedgeIdx] = useState(0);
  const [wifiNetworks, setWifiNetworks] = useState(INITIAL_WIFI);
  const [wifiActive, setWifiActive] = useState<string | null>('Home_5G');
  const [wifiView, setWifiView] = useState<'list' | 'detail' | 'password'>('list');
  const [wifiPending, setWifiPending] = useState<string | null>(null);
  const [wifiPass, setWifiPass] = useState('hyprland26');
  const [showPass, setShowPass] = useState(false);
  const [btActive, setBtActive] = useState<string | null>('Keychron K2');
  const [btView, setBtView] = useState<'list' | 'detail'>('list');
  const [btDetailTarget, setBtDetailTarget] = useState<string>('Keychron K2');
  const [volume, setVolume] = useState(64);
  const [muted, setMuted] = useState(false);
  const [brightness, setBrightness] = useState(78);
  const [powerMode, setPowerMode] = useState<PowerMode>('balanced');
  const [dnd, setDnd] = useState(false);

  // Dynamic Island & Multi-Browser Media state
  const [islandMode, setIslandMode] = useState<IslandMode>('idle');
  const [hubTab, setHubTab] = useState<HubTab>('media');
  const [searchTab, setSearchTab] = useState<SearchTab>('all');
  const [query, setQuery] = useState('');
  const [selectedIdx, setSelectedIdx] = useState(0);
  const [players, setPlayers] = useState<MediaPlayerSim[]>(INITIAL_PLAYERS);
  const [activePlayerIdx, setActivePlayerIdx] = useState(0);
  const [calYear, setCalYear] = useState(2026);
  const [calMonth, setCalMonth] = useState(11);
  const [sysStats, setSysStats] = useState({
    cpu: 24,
    ramUsed: 8.6,
    ramTotal: 16,
    netDown: '14.2 MB/s',
    netUp: '2.1 MB/s',
    diskUsed: 184,
    diskTotal: 512,
    temp: 42,
  });

  const [clockText, setClockText] = useState(() => {
    const now = new Date();
    return `${String(now.getHours()).padStart(2, '0')}:${String(now.getMinutes()).padStart(2, '0')}`;
  });

  const superSoloRef = useRef(false);
  const gestureOriginRef = useRef<{ x: number; y: number } | null>(null);
  const searchInputRef = useRef<HTMLInputElement | null>(null);

  useEffect(() => {
    const timer = setInterval(() => {
      const now = new Date();
      setClockText(
        `${String(now.getHours()).padStart(2, '0')}:${String(now.getMinutes()).padStart(2, '0')}`,
      );
    }, 15000);
    return () => clearInterval(timer);
  }, []);

  const anyMediaPlaying = players.some((p) => p.playing);
  const activePlayer = players[activePlayerIdx] ?? players[0];

  const appsList = useMemo(
    () => [
      {
        id: 'term',
        type: 'apps' as const,
        name: keybindPrefs.terminal,
        desc: 'Default Wayland terminal emulator',
        icon: 'terminal',
        shortcut: `Super + ${keybindPrefs.terminalKey}`,
      },
      {
        id: 'browser',
        type: 'apps' as const,
        name: keybindPrefs.browser,
        desc: 'Default web browser · MPRIS media enabled',
        icon: 'globe',
        shortcut: `Super + ${keybindPrefs.browserKey}`,
      },
      {
        id: 'editor',
        type: 'apps' as const,
        name: keybindPrefs.editor,
        desc: 'Modal code editor',
        icon: 'code',
        shortcut: keybindPrefs.editor,
      },
      {
        id: 'files',
        type: 'apps' as const,
        name: keybindPrefs.fileManager,
        desc: 'File manager',
        icon: 'folder',
        shortcut: 'Super + E',
      },
      {
        id: 'obsidian',
        type: 'apps' as const,
        name: 'Obsidian',
        desc: 'Markdown knowledge base',
        icon: 'book',
        shortcut: 'obsidian',
      },
      {
        id: 'spotify',
        type: 'apps' as const,
        name: 'Spotify',
        desc: 'Native music streaming client',
        icon: 'music',
        shortcut: 'spotify',
      },
    ],
    [keybindPrefs],
  );

  const commandsList = useMemo(
    () => [
      {
        id: 'cmd-ring',
        type: 'commands' as const,
        name: 'Toggle Radial Control Ring',
        desc: 'Wi-Fi, Bluetooth, Volume, Brightness & Power',
        icon: 'disc',
        shortcut: 'Super + Alt',
      },
      {
        id: 'cmd-media',
        type: 'commands' as const,
        name: 'Toggle Active Browser Media',
        desc: `Play / Pause ${activePlayer.source}`,
        icon: 'music',
        shortcut: 'XF86AudioPlay',
      },
      {
        id: 'cmd-shot-region',
        type: 'commands' as const,
        name: 'Screenshot Region',
        desc: 'grim + slurp -> wl-copy',
        icon: 'crop',
        shortcut: 'Print',
      },
      {
        id: 'cmd-shot-full',
        type: 'commands' as const,
        name: 'Screenshot Fullscreen',
        desc: 'Capture active monitor to clipboard',
        icon: 'camera',
        shortcut: 'Shift + Print',
      },
      {
        id: 'cmd-calc',
        type: 'commands' as const,
        name: 'Inline Calculator',
        desc: 'Type any math expression (e.g. 24 * 18)',
        icon: 'calculator',
        shortcut: '=',
      },
      {
        id: 'cmd-lock',
        type: 'commands' as const,
        name: 'Lock Screen',
        desc: 'hyprlock matte session lock',
        icon: 'lock',
        shortcut: 'Super + L',
      },
    ],
    [activePlayer.source],
  );

  const searchItems = useMemo(() => {
    const raw = query.trim();
    const isCmd = raw.startsWith('>');
    const clean = (isCmd ? raw.slice(1) : raw).trim().toLowerCase();
    const pool = isCmd
      ? commandsList
      : searchTab === 'apps'
        ? appsList
        : searchTab === 'commands'
          ? commandsList
          : [...appsList, ...commandsList];

    const filtered = !clean
      ? pool
      : pool.filter(
          (item) =>
            item.name.toLowerCase().includes(clean) || item.desc.toLowerCase().includes(clean),
        );

    const calc = !isCmd ? safeEvalMath(raw) : null;
    if (calc !== null) {
      return [
        {
          id: 'calc-result',
          type: 'calc' as const,
          name: `= ${calc}`,
          desc: `Copy result for "${raw.replace(/^=/, '').trim()}"`,
          icon: 'calculator',
          shortcut: 'Enter Copy',
        },
        ...filtered,
      ];
    }
    return filtered;
  }, [appsList, commandsList, query, searchTab]);

  const spawnWindow = (kind: SimulatedWindow['kind'], title: string) => {
    setWsWindows((prev) => {
      const current = prev[activeWs] ?? [];
      if (current.length >= 4) {
        onNotify(`Workspace ${activeWs} reached 4 preview tiles`);
        return prev;
      }
      return {
        ...prev,
        [activeWs]: [...current, { id: `win-${Date.now()}`, title, kind }],
      };
    });
    onNotify(`Launched ${title} on Workspace ${activeWs}`);
  };

  const closeActiveWindow = () => {
    setWsWindows((prev) => {
      const current = prev[activeWs] ?? [];
      if (current.length === 0) {
        onNotify(`No windows to close on Workspace ${activeWs}`);
        return prev;
      }
      const removed = current[current.length - 1];
      onNotify(`Closed ${removed.title} (Super + ${keybindPrefs.closeKey})`);
      return {
        ...prev,
        [activeWs]: current.slice(0, -1),
      };
    });
  };

  const switchWorkspace = (id: number) => {
    const clamped = Math.max(1, Math.min(9, id));
    setActiveWs(clamped);
    onNotify(`Workspace ${clamped}`);
  };

  const selectWedge = (w: WedgeId) => {
    setFocusedWedgeIdx(WEDGE_ORDER.indexOf(w));
    if (w === 'dnd') {
      setDnd((v) => !v);
      setActiveWedge('dnd');
    } else if (w === 'power' && activeWedge === 'power') {
      setPowerMode((cur) => POWER_ORDER[(POWER_ORDER.indexOf(cur) + 1) % POWER_ORDER.length]);
    } else {
      setActiveWedge(w);
      if (w === 'wifi') setWifiView('list');
      if (w === 'bluetooth') setBtView('list');
    }
  };

  const triggerRingArrow = (dir: 'up' | 'down' | 'left' | 'right') => {
    if (!ringOpen) {
      const initial: WedgeId =
        dir === 'up'
          ? 'wifi'
          : dir === 'right'
            ? 'volume'
            : dir === 'down'
              ? 'brightness'
              : 'power';
      setFocusedWedgeIdx(WEDGE_ORDER.indexOf(initial));
      setRingOpen(true);
      onNotify(`Radial Ring opened (Super + Alt + ${dir})`);
      return;
    }
    const delta = dir === 'right' || dir === 'down' ? 1 : -1;
    const cur = activeWedge ? WEDGE_ORDER.indexOf(activeWedge) : focusedWedgeIdx;
    const nextIdx = (cur + delta + WEDGE_ORDER.length) % WEDGE_ORDER.length;
    setFocusedWedgeIdx(nextIdx);
    setActiveWedge(WEDGE_ORDER[nextIdx]);
  };

  const togglePlayPlayer = (idx?: number) => {
    const targetIdx = idx ?? activePlayerIdx;
    setPlayers((prev) =>
      prev.map((p, i) => (i === targetIdx ? { ...p, playing: !p.playing } : p)),
    );
    const target = players[targetIdx];
    if (target) {
      onNotify(`${target.playing ? 'Paused' : 'Playing'} ${target.source}: ${target.title}`);
    }
  };

  const runSearchItem = (item: (typeof searchItems)[number] | undefined) => {
    if (!item) return;
    if (item.id === 'cmd-ring') {
      setRingOpen((v) => !v);
    } else if (item.id === 'cmd-media') {
      togglePlayPlayer();
    } else if (item.id === 'cmd-calc') {
      setQuery('=');
      searchInputRef.current?.focus();
      return;
    } else if (item.id === 'term') {
      spawnWindow('terminal', `${keybindPrefs.terminal} — zsh`);
    } else if (item.id === 'browser') {
      spawnWindow('browser', `${keybindPrefs.browser} — Wayland`);
    } else if (item.type === 'calc') {
      onNotify(`Copied ${item.name.slice(2)} via wl-copy`);
    } else {
      onNotify(`${item.type === 'commands' ? 'Executed' : 'Launched'} ${item.name}`);
    }
    setIslandMode('idle');
    setQuery('');
    setSelectedIdx(0);
  };

  // Unified keyboard bindings matching user's revised specification
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      const target = e.target as HTMLElement | null;
      const inInput = target && (target.tagName === 'INPUT' || target.tagName === 'TEXTAREA');

      if (e.key === 'Meta' || e.key === 'OS') {
        setSuperHeld(true);
        superSoloRef.current = true;
      } else {
        superSoloRef.current = false;
      }
      if (e.key === 'Alt') {
        setAltHeld(true);
      }

      if (inInput && target?.id !== 'launcher-input') {
        if (e.key === 'Escape') {
          setWifiView('list');
        }
        return;
      }

      // Super + Alt + Arrow Keys -> Launch / Cycle Radial Ring
      if (
        (e.metaKey || e.ctrlKey) &&
        e.altKey &&
        ['ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight'].includes(e.key)
      ) {
        e.preventDefault();
        const dir = e.key.replace('Arrow', '').toLowerCase() as 'up' | 'down' | 'left' | 'right';
        triggerRingArrow(dir);
        return;
      }

      // Global Super + 1..9 (or Alt + 1..9 browser fallback) -> Workspaces 1..9
      if ((e.metaKey || e.altKey) && !e.shiftKey && e.key >= '1' && e.key <= '9') {
        e.preventDefault();
        switchWorkspace(Number(e.key));
        return;
      }

      // Core shortcuts when not typing in search
      if (!inInput && e.metaKey && !e.altKey) {
        if (e.key.toLowerCase() === keybindPrefs.closeKey.toLowerCase()) {
          e.preventDefault();
          closeActiveWindow();
          return;
        }
        if (e.key === 'Enter' && keybindPrefs.terminalKey.toLowerCase() === 'return') {
          e.preventDefault();
          spawnWindow('terminal', `${keybindPrefs.terminal} — zsh`);
          return;
        }
        if (e.key.toLowerCase() === keybindPrefs.browserKey.toLowerCase()) {
          e.preventDefault();
          spawnWindow('browser', `${keybindPrefs.browser} — Wayland`);
          return;
        }
      }

      if (e.key === 'Escape') {
        e.preventDefault();
        if (islandMode !== 'idle') {
          setIslandMode('idle');
          setQuery('');
        } else if (ringOpen) {
          if (activeWedge === 'wifi' && wifiView !== 'list') {
            setWifiView('list');
          } else if (activeWedge === 'bluetooth' && btView !== 'list') {
            setBtView('list');
          } else if (activeWedge) {
            setActiveWedge(null);
          } else {
            setRingOpen(false);
          }
        }
        return;
      }

      if (islandMode === 'search') {
        if (e.key === 'ArrowDown') {
          e.preventDefault();
          setSelectedIdx((i) => (searchItems.length ? (i + 1) % searchItems.length : 0));
          return;
        }
        if (e.key === 'ArrowUp') {
          e.preventDefault();
          setSelectedIdx((i) =>
            searchItems.length ? (i - 1 + searchItems.length) % searchItems.length : 0,
          );
          return;
        }
        if (e.key === 'Enter') {
          e.preventDefault();
          runSearchItem(searchItems[selectedIdx]);
          return;
        }
        return;
      }

      if (!ringOpen || inInput) return;

      if (activeWedge === 'volume') {
        if (e.key === 'ArrowRight' || e.key === 'ArrowUp') {
          e.preventDefault();
          setMuted(false);
          setVolume((v) => Math.min(100, v + 10));
        } else if (e.key === 'ArrowLeft' || e.key === 'ArrowDown') {
          e.preventDefault();
          setMuted(false);
          setVolume((v) => Math.max(0, v - 10));
        }
      } else if (activeWedge === 'brightness') {
        if (e.key === 'ArrowRight' || e.key === 'ArrowUp') {
          e.preventDefault();
          setBrightness((v) => Math.min(100, v + 10));
        } else if (e.key === 'ArrowLeft' || e.key === 'ArrowDown') {
          e.preventDefault();
          setBrightness((v) => Math.max(5, v - 10));
        }
      } else if (activeWedge === 'power') {
        if (e.key === 'ArrowRight' || e.key === 'ArrowDown') {
          e.preventDefault();
          setPowerMode((p) => POWER_ORDER[(POWER_ORDER.indexOf(p) + 1) % POWER_ORDER.length]);
        } else if (e.key === 'ArrowLeft' || e.key === 'ArrowUp') {
          e.preventDefault();
          setPowerMode(
            (p) => POWER_ORDER[(POWER_ORDER.indexOf(p) - 1 + POWER_ORDER.length) % POWER_ORDER.length],
          );
        }
      } else if (!activeWedge) {
        if (e.key === 'ArrowRight' || e.key === 'ArrowDown') {
          e.preventDefault();
          setFocusedWedgeIdx((i) => (i + 1) % WEDGE_ORDER.length);
        } else if (e.key === 'ArrowLeft' || e.key === 'ArrowUp') {
          e.preventDefault();
          setFocusedWedgeIdx((i) => (i - 1 + WEDGE_ORDER.length) % WEDGE_ORDER.length);
        } else if (e.key === 'Enter' || e.key === ' ') {
          e.preventDefault();
          selectWedge(WEDGE_ORDER[focusedWedgeIdx]);
        }
      }
    };

    const onKeyUp = (e: KeyboardEvent) => {
      if (e.key === 'Meta' || e.key === 'OS') {
        setSuperHeld(false);
        gestureOriginRef.current = null;
        if (superSoloRef.current) {
          superSoloRef.current = false;
          setIslandMode((m) => (m === 'search' ? 'idle' : 'search'));
          setTimeout(() => searchInputRef.current?.focus(), 30);
        }
      }
      if (e.key === 'Alt') {
        setAltHeld(false);
        gestureOriginRef.current = null;
      }
    };

    const onBlur = () => {
      setSuperHeld(false);
      setAltHeld(false);
      superSoloRef.current = false;
      gestureOriginRef.current = null;
    };

    window.addEventListener('keydown', onKeyDown);
    window.addEventListener('keyup', onKeyUp);
    window.addEventListener('blur', onBlur);
    return () => {
      window.removeEventListener('keydown', onKeyDown);
      window.removeEventListener('keyup', onKeyUp);
      window.removeEventListener('blur', onBlur);
    };
  });

  // Super + Alt + Mouse Movement gesture handler directly on desktop stage
  const handleStageMouseMove = (e: React.MouseEvent<HTMLDivElement>) => {
    const chordHeld = (e.metaKey || superHeld) && (e.altKey || altHeld);
    if (!chordHeld || ringOpen) {
      gestureOriginRef.current = null;
      return;
    }
    if (!gestureOriginRef.current) {
      gestureOriginRef.current = { x: e.clientX, y: e.clientY };
      return;
    }
    const dx = e.clientX - gestureOriginRef.current.x;
    const dy = e.clientY - gestureOriginRef.current.y;
    const dist = Math.hypot(dx, dy);
    if (dist >= keybindPrefs.mouseDeadzonePx) {
      const deg = (Math.atan2(dy, dx) * 180) / Math.PI;
      const targetWedge = wedgeFromAngle(deg);
      setFocusedWedgeIdx(WEDGE_ORDER.indexOf(targetWedge));
      setRingOpen(true);
      gestureOriginRef.current = null;
      onNotify(`Radial Ring summoned via Super + Alt + Mouse (${targetWedge})`);
    }
  };

  const handleWorkspaceWheel = (e: React.WheelEvent<HTMLDivElement>) => {
    if (!(e.metaKey || superHeld || simSuperScroll)) return;
    e.preventDefault();
    const dir = e.deltaY > 0 ? 1 : -1;
    const next = ((activeWs - 1 + dir + 9) % 9) + 1;
    switchWorkspace(next);
  };

  const currentWindows = wsWindows[activeWs] ?? [];
  const overlayVisible = ringOpen || islandMode !== 'idle';
  const activeInspector = INSPECTOR_TARGETS[inspectedId] ?? INSPECTOR_TARGETS.ring;

  const monthNames = [
    'January',
    'February',
    'March',
    'April',
    'May',
    'June',
    'July',
    'August',
    'September',
    'October',
    'November',
    'December',
  ];
  const firstDayOfMonth = new Date(calYear, calMonth, 1).getDay();
  const daysInMonth = new Date(calYear, calMonth + 1, 0).getDate();

  return (
    <div className="max-w-[1440px] mx-auto px-6 py-5 space-y-4">
      {/* Workspace Simulator Control Bar (Lives below top bar to preserve 3-zone header contract) */}
      <div className="flex flex-wrap items-center justify-between gap-3 bg-matte-surface border border-matte-border rounded-xl px-4 py-2.5">
        <div className="flex flex-wrap items-center gap-2 text-xs">
          <button
            type="button"
            onClick={() => setRingOpen((v) => !v)}
            className={`px-2.5 py-1.5 rounded-lg font-mono border transition-colors whitespace-nowrap ${
              ringOpen
                ? 'bg-matte-raised border-matte-accent text-matte-accent'
                : 'bg-matte-base border-matte-border text-matte-text hover:border-matte-accent'
            }`}
            title="Real Hyprland trigger: Super + Alt + Arrows or Mouse Move"
          >
            Super + Alt (Ring)
          </button>

          <button
            type="button"
            onClick={() => {
              setIslandMode((m) => (m === 'search' ? 'idle' : 'search'));
              setTimeout(() => searchInputRef.current?.focus(), 30);
            }}
            className={`px-2.5 py-1.5 rounded-lg font-mono border transition-colors whitespace-nowrap ${
              islandMode === 'search'
                ? 'bg-matte-raised border-matte-accent text-matte-accent'
                : 'bg-matte-base border-matte-border text-matte-text hover:border-matte-accent'
            }`}
          >
            Super (Launcher)
          </button>

          <button
            type="button"
            onClick={() => spawnWindow('terminal', `${keybindPrefs.terminal} — zsh`)}
            className="px-2.5 py-1.5 rounded-lg font-mono bg-matte-base border border-matte-border text-matte-text hover:border-matte-accent transition-colors whitespace-nowrap"
          >
            Super + {keybindPrefs.terminalKey} ({keybindPrefs.terminal})
          </button>

          <button
            type="button"
            onClick={() => spawnWindow('browser', `${keybindPrefs.browser} — Wayland`)}
            className="px-2.5 py-1.5 rounded-lg font-mono bg-matte-base border border-matte-border text-matte-text hover:border-matte-accent transition-colors whitespace-nowrap"
          >
            Super + {keybindPrefs.browserKey} ({keybindPrefs.browser})
          </button>

          <button
            type="button"
            onClick={closeActiveWindow}
            className="px-2.5 py-1.5 rounded-lg font-mono bg-matte-base border border-matte-border text-matte-muted hover:text-matte-text hover:border-matte-accent transition-colors whitespace-nowrap"
          >
            Super + {keybindPrefs.closeKey} (Close)
          </button>

          <button
            type="button"
            onClick={() => togglePlayPlayer(0)}
            className={`px-2.5 py-1.5 rounded-lg font-medium border transition-colors whitespace-nowrap ${
              anyMediaPlaying
                ? 'bg-matte-accent text-matte-on-accent border-matte-accent'
                : 'bg-matte-base border-matte-border text-matte-text hover:border-matte-accent'
            }`}
          >
            {anyMediaPlaying ? 'Pause Browser Audio' : 'Play Firefox Audio'}
          </button>
        </div>

        <div className="flex items-center gap-2 shrink-0">
          <button
            type="button"
            onClick={() => setSimSuperScroll((v) => !v)}
            className={`px-2.5 py-1.5 rounded-lg text-xs border transition-colors whitespace-nowrap ${
              simSuperScroll
                ? 'bg-matte-raised border-matte-accent text-matte-accent'
                : 'bg-matte-base border-matte-border text-matte-muted hover:text-matte-text'
            }`}
            title="Enable wheel scrolling on the right-edge workspace pill without holding OS Super key"
          >
            {simSuperScroll ? 'Super Scroll: Armed' : 'Wheel Test Mode'}
          </button>

          <button
            type="button"
            onClick={() => setInspectMode((v) => !v)}
            className={`px-3 py-1.5 rounded-lg text-xs font-medium border transition-colors flex items-center gap-1.5 whitespace-nowrap ${
              inspectMode
                ? 'bg-matte-accent text-matte-on-accent border-matte-accent'
                : 'bg-matte-base border-matte-border text-matte-text hover:border-matte-accent'
            }`}
          >
            <ScanEye className="w-3.5 h-3.5" />
            <span>{inspectMode ? 'Inspecting Rust Source' : 'Inspect Rust Source'}</span>
          </button>

          <button
            type="button"
            onClick={() => {
              setRingOpen(true);
              setActiveWedge(null);
              setIslandMode('idle');
              setQuery('');
              setWifiView('list');
              setBtView('list');
            }}
            className="p-1.5 rounded-lg bg-matte-base border border-matte-border text-matte-muted hover:text-matte-text"
            aria-label="Reset desktop preview"
            title="Reset preview"
          >
            <RotateCcw className="w-3.5 h-3.5" />
          </button>
        </div>
      </div>

      {/* Main Split: Live Matte Hyprland Desktop + Contextual Rust Inspector */}
      <div className="grid grid-cols-1 xl:grid-cols-12 gap-5 items-stretch">
        {/* Simulated 16:9 Hyprland Wayland Monitor */}
        <div
          onMouseMove={handleStageMouseMove}
          className={`${
            inspectMode ? 'xl:col-span-8' : 'xl:col-span-12'
          } relative h-[760px] rounded-2xl border border-matte-border overflow-hidden bg-matte-base select-none flex items-center justify-center`}
        >
          {/* Wallpaper + Fallback Gradient */}
          <div className="absolute inset-0 pointer-events-none bg-gradient-to-b from-[#17191C] via-[#1E2225] to-[#141618]">
            {wallpaperOk && (
              <img
                src={WALLPAPER_SRC}
                alt="Matte dark alpine wallpaper"
                referrerPolicy="no-referrer"
                onError={() => setWallpaperOk(false)}
                className="w-full h-full object-cover opacity-90"
              />
            )}

            {/* Simulated Hyprland Tiled Windows for Active Workspace 1..9 */}
            {currentWindows.length > 0 && (
              <div
                className={`absolute inset-3 grid gap-2.5 transition-all duration-150 ${
                  currentWindows.length === 1
                    ? 'grid-cols-1'
                    : currentWindows.length === 2
                      ? 'grid-cols-2'
                      : 'grid-cols-2 grid-rows-2'
                }`}
              >
                {currentWindows.map((win, idx) => (
                  <div
                    key={win.id}
                    className={`rounded-xl bg-matte-surface/92 border ${
                      idx === currentWindows.length - 1
                        ? 'border-matte-accent'
                        : 'border-matte-border'
                    } p-4 flex flex-col justify-between`}
                  >
                    <div className="flex items-center justify-between text-xs font-mono">
                      <span className="text-matte-text truncate">{win.title}</span>
                      <span className="text-matte-muted tabular-nums">WS {activeWs}</span>
                    </div>
                    <div className="font-mono text-[11px] text-matte-muted space-y-1 opacity-75">
                      {win.kind === 'terminal' && (
                        <>
                          <div>$ hyprshell-daemon --status</div>
                          <div className="text-matte-accent">
                            [ok] iced_layershell · 3 surfaces active · 0.0% idle gesture CPU
                          </div>
                        </>
                      )}
                      {win.kind === 'browser' && (
                        <>
                          <div>MPRIS bus: org.mpris.MediaPlayer2.{keybindPrefs.browser}.instance_42</div>
                          <div className="text-matte-accent">Wayland native · Hardware media keys enabled</div>
                        </>
                      )}
                      {win.kind === 'editor' && (
                        <>
                          <div>crates/hyprshell-daemon/src/main.rs</div>
                          <div className="text-matte-accent">iced 0.14 · zbus 5 · tokio 1</div>
                        </>
                      )}
                    </div>
                  </div>
                ))}
              </div>
            )}
          </div>

          {/* Crisp 30% Dark Scrim (Zero Blur per Visual Spec) */}
          {overlayVisible && (
            <div className="absolute inset-0 bg-black/30 pointer-events-none transition-opacity duration-150" />
          )}

          {/* Right-Edge Zero-Footprint 5-Dot Workspace Switcher */}
          <div
            onWheel={handleWorkspaceWheel}
            className="group absolute right-3 top-1/2 -translate-y-1/2 z-40 py-1.5 px-1 rounded-full bg-matte-surface/90 border border-matte-border hover:border-matte-accent flex flex-col items-center gap-1.5 transition-colors"
            title="Click or Hover + Super + Scroll to switch Workspaces (Super + 1–9)"
          >
            {(() => {
              const startWs =
                activeWs <= 3 ? 1 : activeWs >= 7 ? 5 : activeWs - 2;
              return [0, 1, 2, 3, 4].map((offset) => {
                const wsId = startWs + offset;
                const isActive = wsId === activeWs;
                const occupied = (wsWindows[wsId]?.length ?? 0) > 0;
                return (
                  <button
                    key={wsId}
                    type="button"
                    onClick={() => {
                      if (inspectMode) {
                        setInspectedId('workspaces');
                      }
                      switchWorkspace(wsId);
                    }}
                    aria-label={`Workspace ${wsId}`}
                    className="p-0.5 flex items-center justify-center focus:outline-none"
                  >
                    <span
                      className={`block rounded-full transition-all duration-150 ${
                        isActive
                          ? 'w-1.5 h-3.5 bg-matte-accent'
                          : occupied
                            ? 'w-1.5 h-1.5 bg-matte-muted group-hover:bg-matte-text'
                            : 'w-1.5 h-1.5 bg-matte-border group-hover:bg-matte-muted'
                      }`}
                    />
                  </button>
                );
              });
            })()}
          </div>

          {/* Inspect Mode Pins */}
          {inspectMode && (
            <>
              <button
                type="button"
                onClick={() => setInspectedId('ring')}
                className={`absolute top-16 left-1/2 -translate-x-1/2 z-40 px-2.5 py-1 rounded-md text-[11px] font-mono border ${
                  inspectedId === 'ring'
                    ? 'bg-matte-accent text-matte-on-accent border-matte-accent'
                    : 'bg-matte-surface text-matte-accent border-matte-accent'
                }`}
              >
                01 · hyprshell-ui-ring
              </button>
              <button
                type="button"
                onClick={() => setInspectedId('workspaces')}
                className={`absolute right-11 top-1/2 -translate-y-1/2 z-40 px-2.5 py-1 rounded-md text-[11px] font-mono border ${
                  inspectedId === 'workspaces'
                    ? 'bg-matte-accent text-matte-on-accent border-matte-accent'
                    : 'bg-matte-surface text-matte-accent border-matte-accent'
                }`}
              >
                02 · hyprshell-ui-workspaces
              </button>
              <button
                type="button"
                onClick={() => setInspectedId('island')}
                className={`absolute bottom-16 left-6 z-40 px-2.5 py-1 rounded-md text-[11px] font-mono border ${
                  inspectedId === 'island'
                    ? 'bg-matte-accent text-matte-on-accent border-matte-accent'
                    : 'bg-matte-surface text-matte-accent border-matte-accent'
                }`}
              >
                03 · hyprshell-ui-island
              </button>
              <button
                type="button"
                onClick={() => setInspectedId('media')}
                className={`absolute bottom-6 left-6 z-40 px-2.5 py-1 rounded-md text-[11px] font-mono border ${
                  inspectedId === 'media'
                    ? 'bg-matte-accent text-matte-on-accent border-matte-accent'
                    : 'bg-matte-surface text-matte-accent border-matte-accent'
                }`}
              >
                04 · services/mpris.rs (Multi-Browser)
              </button>
              <button
                type="button"
                onClick={() => setInspectedId('keybindings')}
                className={`absolute top-14 left-4 z-40 px-2.5 py-1 rounded-md text-[11px] font-mono border ${
                  inspectedId === 'keybindings'
                    ? 'bg-matte-accent text-matte-on-accent border-matte-accent'
                    : 'bg-matte-surface text-matte-accent border-matte-accent'
                }`}
              >
                05 · config/hypr/keybindings.conf
              </button>
            </>
          )}

          {/* 640x640 Radial Control Ring (Scaled gracefully to fit stage) */}
          {ringOpen && (
            <div className="relative z-10 w-[560px] h-[560px] sm:w-[600px] sm:h-[600px] flex items-center justify-center -mt-10 scale-[0.86] sm:scale-[0.92]">
              <svg
                viewBox="-40 -40 640 640"
                className="absolute inset-0 w-full h-full matte-ring-shadow"
                fill="none"
              >
                {(
                  [
                    [
                      'wifi',
                      'M 176.74 97.14 A 210 210 0 0 1 383.26 97.14 L 315.75 214.07 A 75 75 0 0 0 244.25 214.07 Z',
                    ],
                    [
                      'bluetooth',
                      'M 386.73 99.14 A 210 210 0 0 1 489.99 278.00 L 354.97 278.00 A 75 75 0 0 0 319.22 216.07 Z',
                    ],
                    [
                      'volume',
                      'M 489.99 282.00 A 210 210 0 0 1 386.73 460.86 L 319.22 343.93 A 75 75 0 0 0 354.97 282.00 Z',
                    ],
                    [
                      'brightness',
                      'M 383.26 462.86 A 210 210 0 0 1 176.74 462.86 L 244.25 345.93 A 75 75 0 0 0 315.75 345.93 Z',
                    ],
                    [
                      'power',
                      'M 173.27 460.86 A 210 210 0 0 1 70.01 282.00 L 205.03 282.00 A 75 75 0 0 0 240.78 343.93 Z',
                    ],
                    [
                      'dnd',
                      'M 70.01 278.00 A 210 210 0 0 1 173.27 99.14 L 240.78 216.07 A 75 75 0 0 0 205.03 278.00 Z',
                    ],
                  ] as [WedgeId, string][]
                ).map(([w, d], idx) => {
                  const isActive = activeWedge === w || (w === 'dnd' && dnd);
                  const isFocused = !activeWedge && focusedWedgeIdx === idx;
                  return (
                    <path
                      key={w}
                      d={d}
                      onClick={() => {
                        if (inspectMode) setInspectedId('ring');
                        selectWedge(w);
                      }}
                      className="cursor-pointer transition-colors duration-100 hover:fill-[#2C2D32]"
                      fill={isActive || isFocused ? '#2C2D32' : '#232428'}
                      stroke={isActive || isFocused ? '#8FA895' : '#34363D'}
                      strokeWidth={isActive || isFocused ? 1.8 : 1.2}
                    />
                  );
                })}

                {/* Outer Volume / Brightness Value Arc */}
                {(activeWedge === 'volume' || activeWedge === 'brightness') && (
                  <g>
                    <path
                      d={
                        activeWedge === 'volume'
                          ? arcStrokePath(280, 280, 217, 2, 58)
                          : arcStrokePath(280, 280, 217, 62, 118)
                      }
                      stroke="#34363D"
                      strokeWidth="6"
                      strokeLinecap="round"
                    />
                    {(() => {
                      const pct =
                        activeWedge === 'volume' ? (muted ? 0 : volume) : brightness;
                      if (pct <= 0) return null;
                      const start = activeWedge === 'volume' ? 2 : 62;
                      return (
                        <path
                          d={arcStrokePath(280, 280, 217, start, start + (56 * pct) / 100)}
                          stroke="#8FA895"
                          strokeWidth="6"
                          strokeLinecap="round"
                        />
                      );
                    })()}
                  </g>
                )}

                {/* Concentric 3-Segment Power Profile Sub-Arc */}
                {activeWedge === 'power' && (
                  <g>
                    {(
                      [
                        [
                          'perf',
                          'M 161.29 469.96 A 224 224 0 0 1 110.95 426.95 L 59.59 471.56 A 292 292 0 0 0 125.25 527.63 Z',
                        ],
                        [
                          'balanced',
                          'M 104.73 419.37 A 224 224 0 0 1 71.59 362.08 L 8.32 386.99 A 292 292 0 0 0 51.52 461.68 Z',
                        ],
                        [
                          'saver',
                          'M 68.21 352.92 A 224 224 0 0 1 56.14 287.82 L -11.82 290.19 A 292 292 0 0 0 3.92 375.05 Z',
                        ],
                      ] as [PowerMode, string][]
                    ).map(([mode, d]) => {
                      const active = powerMode === mode;
                      return (
                        <path
                          key={mode}
                          d={d}
                          onClick={(e) => {
                            e.stopPropagation();
                            setPowerMode(mode);
                            onNotify(`power-profiles-daemon -> ${mode}`);
                          }}
                          className="cursor-pointer transition-colors hover:stroke-[#8FA895]"
                          fill={active ? '#8FA895' : '#232428'}
                          stroke={active ? '#8FA895' : '#34363D'}
                          strokeWidth={active ? 1.4 : 1.2}
                        />
                      );
                    })}
                  </g>
                )}
              </svg>

              {/* Power Sub-Arc Labels */}
              {activeWedge === 'power' && (
                <div className="absolute inset-0 pointer-events-none">
                  <div
                    className="absolute -translate-x-1/2 -translate-y-1/2 flex flex-col items-center gap-0.5"
                    style={{ left: '10.4%', top: '57.3%' }}
                  >
                    <Leaf
                      className={`w-4 h-4 ${
                        powerMode === 'saver' ? 'text-matte-on-accent' : 'text-matte-muted'
                      }`}
                    />
                    <span
                      className={`text-[11px] font-medium ${
                        powerMode === 'saver' ? 'text-matte-on-accent' : 'text-matte-muted'
                      }`}
                    >
                      Saver
                    </span>
                  </div>
                  <div
                    className="absolute -translate-x-1/2 -translate-y-1/2 flex flex-col items-center gap-0.5"
                    style={{ left: '15.1%', top: '70.2%' }}
                  >
                    <Gauge
                      className={`w-4 h-4 ${
                        powerMode === 'balanced' ? 'text-matte-on-accent' : 'text-matte-muted'
                      }`}
                    />
                    <span
                      className={`text-[11px] font-medium ${
                        powerMode === 'balanced' ? 'text-matte-on-accent' : 'text-matte-muted'
                      }`}
                    >
                      Balanced
                    </span>
                  </div>
                  <div
                    className="absolute -translate-x-1/2 -translate-y-1/2 flex flex-col items-center gap-0.5"
                    style={{ left: '23.8%', top: '80.6%' }}
                  >
                    <Flame
                      className={`w-4 h-4 ${
                        powerMode === 'perf' ? 'text-matte-on-accent' : 'text-matte-muted'
                      }`}
                    />
                    <span
                      className={`text-[11px] font-medium ${
                        powerMode === 'perf' ? 'text-matte-on-accent' : 'text-matte-muted'
                      }`}
                    >
                      Perf
                    </span>
                  </div>
                </div>
              )}

              {/* Main 6 Wedge Icons & Labels */}
              <div className="absolute inset-0 pointer-events-none">
                {(
                  [
                    ['wifi', 'Wi-Fi', Wifi, '50%', '27.7%'],
                    ['bluetooth', 'Bluetooth', Bluetooth, '69.3%', '38.9%'],
                    ['volume', 'Volume', Volume2, '69.3%', '61.1%'],
                    ['brightness', 'Brightness', Sun, '50%', '72.3%'],
                    ['power', 'Power Profile', Zap, '30.7%', '61.1%'],
                    ['dnd', 'Do Not Disturb', BellOff, '30.7%', '38.9%'],
                  ] as const
                ).map(([id, label, Icon, left, top], idx) => {
                  const active =
                    activeWedge === id ||
                    (id === 'dnd' && dnd) ||
                    (!activeWedge && focusedWedgeIdx === idx);
                  return (
                    <div
                      key={id}
                      className="absolute -translate-x-1/2 -translate-y-1/2 flex flex-col items-center gap-1"
                      style={{ left, top }}
                    >
                      <Icon
                        className={`w-6 h-6 ${active ? 'text-matte-accent' : 'text-matte-muted'}`}
                        strokeWidth={1.6}
                      />
                      <span
                        className={`text-xs font-medium whitespace-nowrap ${
                          active ? 'text-matte-text' : 'text-matte-muted'
                        }`}
                      >
                        {label}
                      </span>
                    </div>
                  );
                })}
              </div>

              {/* Morphing Circular Center Hub */}
              <div
                className={`relative z-20 rounded-full flex flex-col items-center justify-center text-center transition-all duration-150 ${
                  !activeWedge || activeWedge === 'dnd' || activeWedge === 'power'
                    ? 'w-[110px] h-[110px] matte-hub px-2'
                    : activeWedge === 'volume' || activeWedge === 'brightness'
                      ? 'w-[164px] h-[164px] matte-hub-morph p-4 gap-2'
                      : 'w-[184px] h-[184px] matte-hub-morph p-4'
                }`}
              >
                {!activeWedge && (
                  <>
                    <span className="text-xs font-medium text-matte-accent">
                      {WEDGE_ORDER[focusedWedgeIdx].toUpperCase()}
                    </span>
                    <span className="text-[11px] font-mono text-matte-muted mt-1">
                      Enter / Click
                    </span>
                  </>
                )}

                {activeWedge === 'dnd' && (
                  <>
                    <span
                      className={`text-xs font-medium ${
                        dnd ? 'text-matte-accent' : 'text-matte-text'
                      }`}
                    >
                      {dnd ? 'DND On' : 'DND Off'}
                    </span>
                    <span className="text-[11px] font-mono text-matte-muted mt-1">
                      {dnd ? 'Silenced' : 'Alerts on'}
                    </span>
                  </>
                )}

                {activeWedge === 'power' && (
                  <>
                    <span className="text-xs font-medium text-matte-accent">
                      {POWER_META[powerMode].short}
                    </span>
                    <span className="text-[11px] font-mono text-matte-muted mt-1">
                      {POWER_META[powerMode].tdp}
                    </span>
                  </>
                )}

                {activeWedge === 'volume' && (
                  <>
                    <span className="text-xs text-matte-muted">Volume</span>
                    <div className="flex items-center gap-2.5">
                      <button
                        type="button"
                        onClick={() => {
                          setMuted(false);
                          setVolume((v) => Math.max(0, v - 10));
                        }}
                        className="w-7 h-7 rounded-full bg-matte-raised border border-matte-border text-matte-text flex items-center justify-center hover:border-matte-accent"
                      >
                        -
                      </button>
                      <span className="text-lg font-semibold font-mono text-matte-accent tabular-nums">
                        {muted ? '0%' : `${volume}%`}
                      </span>
                      <button
                        type="button"
                        onClick={() => {
                          setMuted(false);
                          setVolume((v) => Math.min(100, v + 10));
                        }}
                        className="w-7 h-7 rounded-full bg-matte-raised border border-matte-border text-matte-text flex items-center justify-center hover:border-matte-accent"
                      >
                        +
                      </button>
                    </div>
                    <button
                      type="button"
                      onClick={() => setMuted((m) => !m)}
                      className={`px-3 py-0.5 rounded-full text-xs ${
                        muted
                          ? 'bg-matte-accent text-matte-on-accent'
                          : 'bg-matte-base border border-matte-border text-matte-muted'
                      }`}
                    >
                      {muted ? 'Muted' : 'Mute'}
                    </button>
                  </>
                )}

                {activeWedge === 'brightness' && (
                  <>
                    <span className="text-xs text-matte-muted">Brightness</span>
                    <div className="flex items-center gap-2.5">
                      <button
                        type="button"
                        onClick={() => setBrightness((v) => Math.max(5, v - 10))}
                        className="w-7 h-7 rounded-full bg-matte-raised border border-matte-border text-matte-text flex items-center justify-center hover:border-matte-accent"
                      >
                        -
                      </button>
                      <span className="text-lg font-semibold font-mono text-matte-accent tabular-nums">
                        {brightness}%
                      </span>
                      <button
                        type="button"
                        onClick={() => setBrightness((v) => Math.min(100, v + 10))}
                        className="w-7 h-7 rounded-full bg-matte-raised border border-matte-border text-matte-text flex items-center justify-center hover:border-matte-accent"
                      >
                        +
                      </button>
                    </div>
                    <span className="text-[11px] font-mono text-matte-muted">eDP-1 · ←/→</span>
                  </>
                )}

                {activeWedge === 'wifi' && wifiView === 'list' && (
                  <div className="w-[140px] max-h-[118px] overflow-y-auto pr-1 flex flex-col gap-1.5">
                    {wifiNetworks.map((net) => {
                      const active = wifiActive === net.id;
                      return (
                        <button
                          key={net.id}
                          type="button"
                          onClick={() => {
                            if (active) {
                              setWifiView('detail');
                            } else if (net.saved) {
                              setWifiActive(net.id);
                              onNotify(`Connected to ${net.id}`);
                            } else {
                              setWifiPending(net.id);
                              setWifiView('password');
                            }
                          }}
                          className={`w-full shrink-0 px-2.5 py-1 rounded-full text-xs flex items-center justify-between gap-1 ${
                            active
                              ? 'bg-matte-accent text-matte-on-accent border border-matte-accent'
                              : 'bg-matte-base border border-matte-border text-matte-text hover:border-matte-accent'
                          }`}
                        >
                          <span className="truncate">{net.id}</span>
                          {active ? (
                            <Check className="w-3.5 h-3.5 shrink-0" />
                          ) : (
                            <Lock className="w-3 h-3 shrink-0 text-matte-muted" />
                          )}
                        </button>
                      );
                    })}
                  </div>
                )}

                {activeWedge === 'wifi' && wifiView === 'detail' && (
                  <div className="flex flex-col items-center gap-2 w-full">
                    <button
                      type="button"
                      onClick={() => setWifiView('list')}
                      className="flex items-center gap-1 text-xs text-matte-accent"
                    >
                      <ArrowLeft className="w-3.5 h-3.5 text-matte-muted" />
                      <span>{wifiActive ?? 'Wi-Fi'}</span>
                    </button>
                    <div className="text-[11px] font-mono leading-tight">
                      <div className="text-matte-text">
                        {wifiNetworks.find((n) => n.id === wifiActive)?.band ?? '5GHz'}
                      </div>
                      <div className="text-matte-muted">
                        {wifiNetworks.find((n) => n.id === wifiActive)?.ip ?? 'DHCP'}
                      </div>
                    </div>
                    <button
                      type="button"
                      onClick={() => {
                        setWifiActive(null);
                        setWifiView('list');
                      }}
                      className="w-[122px] py-1 rounded-full bg-matte-raised border border-matte-border text-xs text-matte-text"
                    >
                      Disconnect
                    </button>
                    <button
                      type="button"
                      onClick={() => {
                        setWifiActive(null);
                        setWifiView('list');
                      }}
                      className="w-[96px] py-0.5 rounded-full bg-matte-base border border-matte-border text-[11px] text-matte-muted"
                    >
                      Forget
                    </button>
                  </div>
                )}

                {activeWedge === 'wifi' && wifiView === 'password' && (
                  <div className="flex flex-col items-center gap-2.5 w-full">
                    <button
                      type="button"
                      onClick={() => setWifiView('list')}
                      className="flex items-center gap-1 text-xs text-matte-text"
                    >
                      <ArrowLeft className="w-3.5 h-3.5 text-matte-muted" />
                      <span>{wifiPending}</span>
                    </button>
                    <div className="w-full px-2.5 py-1 rounded-full bg-matte-base border border-matte-accent flex items-center gap-1">
                      <input
                        type={showPass ? 'text' : 'password'}
                        value={wifiPass}
                        onChange={(e) => setWifiPass(e.target.value)}
                        className="w-full bg-transparent text-xs font-mono text-matte-text focus:outline-none"
                      />
                      <button
                        type="button"
                        onClick={() => setShowPass((v) => !v)}
                        className="text-matte-muted shrink-0"
                      >
                        {showPass ? <Eye className="w-3.5 h-3.5" /> : <EyeOff className="w-3.5 h-3.5" />}
                      </button>
                    </div>
                    <button
                      type="button"
                      onClick={() => {
                        if (wifiPending) {
                          setWifiNetworks((prev) =>
                            prev.map((n) => (n.id === wifiPending ? { ...n, saved: true } : n)),
                          );
                          setWifiActive(wifiPending);
                          onNotify(`Connected to ${wifiPending}`);
                        }
                        setWifiView('list');
                      }}
                      className="w-[116px] py-1 rounded-full bg-matte-accent text-matte-on-accent text-xs font-medium"
                    >
                      Connect
                    </button>
                  </div>
                )}

                {activeWedge === 'bluetooth' && btView === 'list' && (
                  <div className="w-[140px] max-h-[118px] overflow-y-auto pr-1 flex flex-col gap-1.5">
                    {INITIAL_BT.map((dev) => {
                      const active = btActive === dev.id;
                      const DevIcon =
                        dev.icon === 'keyboard'
                          ? Keyboard
                          : dev.icon === 'headphones'
                            ? Headphones
                            : dev.icon === 'mouse'
                              ? Mouse
                              : dev.icon === 'gamepad'
                                ? Gamepad2
                                : Usb;
                      return (
                        <button
                          key={dev.id}
                          type="button"
                          onClick={() => {
                            if (active) {
                              setBtDetailTarget(dev.id);
                              setBtView('detail');
                            } else {
                              setBtActive(dev.id);
                              onNotify(`BlueZ connected: ${dev.id}`);
                            }
                          }}
                          className={`w-full shrink-0 px-2.5 py-1 rounded-full text-xs flex items-center justify-between gap-1 ${
                            active
                              ? 'bg-matte-accent text-matte-on-accent border border-matte-accent'
                              : 'bg-matte-base border border-matte-border text-matte-text hover:border-matte-accent'
                          }`}
                        >
                          <span className="truncate">{dev.id}</span>
                          {active ? (
                            <Check className="w-3.5 h-3.5 shrink-0" />
                          ) : (
                            <DevIcon className="w-3.5 h-3.5 shrink-0 text-matte-muted" />
                          )}
                        </button>
                      );
                    })}
                  </div>
                )}

                {activeWedge === 'bluetooth' && btView === 'detail' && (
                  <div className="flex flex-col items-center gap-2 w-full">
                    <button
                      type="button"
                      onClick={() => setBtView('list')}
                      className="flex items-center gap-1 text-xs text-matte-accent"
                    >
                      <ArrowLeft className="w-3.5 h-3.5 text-matte-muted" />
                      <span className="truncate max-w-[115px]">{btDetailTarget}</span>
                    </button>
                    {(() => {
                      const d = INITIAL_BT.find((x) => x.id === btDetailTarget) ?? INITIAL_BT[0];
                      return (
                        <div className="text-[11px] font-mono leading-tight">
                          <div className="text-matte-text">
                            {d.batt} · {d.profile}
                          </div>
                          <div className="text-matte-muted">{d.codec}</div>
                        </div>
                      );
                    })()}
                    <button
                      type="button"
                      onClick={() => {
                        setBtActive(null);
                        setBtView('list');
                      }}
                      className="w-[122px] py-1 rounded-full bg-matte-raised border border-matte-border text-xs text-matte-text"
                    >
                      Disconnect
                    </button>
                    <button
                      type="button"
                      onClick={() => {
                        setBtActive(null);
                        setBtView('list');
                      }}
                      className="w-[96px] py-0.5 rounded-full bg-matte-base border border-matte-border text-[11px] text-matte-muted"
                    >
                      Forget
                    </button>
                  </div>
                )}
              </div>
            </div>
          )}

          {/* Unified Bottom-Center Dynamic Island */}
          <div
            className={`dynamic-island-surface absolute bottom-5 left-1/2 -translate-x-1/2 z-30 flex flex-col overflow-hidden ${
              islandMode === 'idle'
                ? 'w-[108px] h-[34px] px-4 rounded-full items-center justify-center cursor-pointer'
                : islandMode === 'hub'
                  ? 'w-[456px] max-w-[92%] rounded-2xl p-3.5 gap-3'
                  : 'w-[560px] max-w-[94%] rounded-2xl p-3 gap-2.5'
            }`}
            onClick={
              islandMode === 'idle'
                ? () => {
                    if (inspectMode) setInspectedId('island');
                    setIslandMode('hub');
                    setHubTab(anyMediaPlaying ? 'media' : 'calendar');
                  }
                : undefined
            }
          >
            {/* IDLE PILL */}
            {islandMode === 'idle' &&
              (anyMediaPlaying ? (
                <div className="flex items-center gap-1" aria-label="Browser audio playing">
                  <span className="wave-bar" />
                  <span className="wave-bar" />
                  <span className="wave-bar" />
                  <span className="wave-bar" />
                  <span className="wave-bar" />
                </div>
              ) : (
                <span className="font-mono text-xs text-matte-text tabular-nums">{clockText}</span>
              ))}

            {/* HUB MODE */}
            {islandMode === 'hub' && (
              <>
                <div className="flex items-center justify-between gap-2">
                  <div className="flex items-center gap-1">
                    {(['calendar', 'media', 'monitor', 'power'] as HubTab[]).map((tab) => (
                      <button
                        key={tab}
                        type="button"
                        onClick={() => {
                          setHubTab(tab);
                          if (inspectMode && tab === 'media') setInspectedId('media');
                        }}
                        className={`px-2.5 py-1 rounded-full text-xs font-medium capitalize transition-colors ${
                          hubTab === tab
                            ? 'bg-matte-accent text-matte-on-accent'
                            : 'bg-matte-base border border-matte-border text-matte-muted hover:text-matte-text'
                        }`}
                      >
                        {tab}
                      </button>
                    ))}
                  </div>

                  <div className="flex items-center gap-1.5 shrink-0">
                    <button
                      type="button"
                      onClick={() => {
                        setIslandMode('search');
                        setTimeout(() => searchInputRef.current?.focus(), 30);
                      }}
                      className="px-2.5 py-1 rounded-full bg-matte-base border border-matte-border text-matte-text flex items-center gap-1.5 hover:border-matte-accent text-xs font-mono"
                    >
                      <Search className="w-3.5 h-3.5" />
                      <span>Super</span>
                    </button>
                    <button
                      type="button"
                      onClick={() => setIslandMode('idle')}
                      className="w-7 h-7 rounded-full bg-matte-base border border-matte-border text-matte-muted hover:text-matte-text flex items-center justify-center"
                      aria-label="Collapse island"
                    >
                      <ChevronDown className="w-3.5 h-3.5" />
                    </button>
                  </div>
                </div>

                {hubTab === 'calendar' && (
                  <div className="space-y-2">
                    <div className="flex items-center justify-between">
                      <div>
                        <div className="text-lg font-semibold font-mono tabular-nums text-matte-text">
                          {clockText}
                        </div>
                        <div className="text-xs text-matte-accent">Tuesday, Dec 15, 2026</div>
                      </div>
                      <div className="flex items-center gap-1.5">
                        <button
                          type="button"
                          onClick={() => {
                            if (calMonth === 0) {
                              setCalMonth(11);
                              setCalYear((y) => y - 1);
                            } else {
                              setCalMonth((m) => m - 1);
                            }
                          }}
                          className="w-7 h-7 rounded-md bg-matte-base border border-matte-border text-matte-text flex items-center justify-center hover:border-matte-accent"
                        >
                          <ChevronLeft className="w-3.5 h-3.5" />
                        </button>
                        <span className="text-xs text-matte-text px-1.5 font-medium">
                          {monthNames[calMonth]} {calYear}
                        </span>
                        <button
                          type="button"
                          onClick={() => {
                            if (calMonth === 11) {
                              setCalMonth(0);
                              setCalYear((y) => y + 1);
                            } else {
                              setCalMonth((m) => m + 1);
                            }
                          }}
                          className="w-7 h-7 rounded-md bg-matte-base border border-matte-border text-matte-text flex items-center justify-center hover:border-matte-accent"
                        >
                          <ChevronRight className="w-3.5 h-3.5" />
                        </button>
                      </div>
                    </div>

                    <div className="grid grid-cols-7 gap-1 text-center pt-1.5 border-t border-matte-border">
                      {['Su', 'Mo', 'Tu', 'We', 'Th', 'Fr', 'Sa'].map((d) => (
                        <div key={d} className="font-mono text-[11px] text-matte-muted py-0.5">
                          {d}
                        </div>
                      ))}
                      {Array.from({ length: firstDayOfMonth }).map((_, idx) => (
                        <div key={`empty-${idx}`} />
                      ))}
                      {Array.from({ length: daysInMonth }, (_, i) => i + 1).map((day) => {
                        const isToday = calYear === 2026 && calMonth === 11 && day === 15;
                        return (
                          <div
                            key={day}
                            className={`h-7 rounded-md flex items-center justify-center font-mono text-xs tabular-nums ${
                              isToday
                                ? 'bg-matte-accent text-matte-on-accent font-semibold'
                                : 'text-matte-text hover:bg-matte-raised'
                            }`}
                          >
                            {day}
                          </div>
                        );
                      })}
                    </div>
                  </div>
                )}

                {hubTab === 'media' && (
                  <div className="space-y-2.5">
                    {/* Multi-Browser MPRIS Player Switcher */}
                    <div className="flex items-center justify-between gap-2 pb-2 border-b border-matte-border">
                      <div className="flex items-center gap-1.5">
                        {players.map((p, idx) => (
                          <button
                            key={p.id}
                            type="button"
                            onClick={() => setActivePlayerIdx(idx)}
                            className={`px-2.5 py-0.5 rounded-full text-[11px] font-medium transition-colors ${
                              idx === activePlayerIdx
                                ? 'bg-matte-raised border border-matte-accent text-matte-accent'
                                : 'bg-matte-base border border-matte-border text-matte-muted hover:text-matte-text'
                            }`}
                          >
                            {p.source}
                            {p.playing ? ' · Playing' : ''}
                          </button>
                        ))}
                      </div>
                      <span className="font-mono text-[10px] text-matte-muted truncate max-w-[140px]">
                        MPRIS D-Bus
                      </span>
                    </div>

                    <div className="flex items-center justify-between gap-3">
                      <div className="flex items-center gap-3 min-w-0">
                        <div className="w-10 h-10 rounded-lg bg-matte-base border border-matte-border flex items-center justify-center text-matte-accent shrink-0">
                          <Disc3 className="w-5 h-5" />
                        </div>
                        <div className="min-w-0">
                          <div className="text-sm font-medium text-matte-text truncate">
                            {activePlayer.title}
                          </div>
                          <div className="text-xs text-matte-muted truncate">
                            {activePlayer.artist}
                          </div>
                        </div>
                      </div>
                      <span className="font-mono text-xs text-matte-accent shrink-0">
                        {activePlayer.playing ? 'Playing' : 'Paused'}
                      </span>
                    </div>

                    <div className="w-full h-1.5 rounded-full bg-matte-base overflow-hidden">
                      <div
                        className="h-full bg-matte-accent rounded-full transition-all duration-200"
                        style={{ width: activePlayer.playing ? '64%' : '35%' }}
                      />
                    </div>

                    <div className="flex items-center justify-between">
                      <span className="font-mono text-xs text-matte-muted tabular-nums">01:48</span>
                      <div className="flex items-center gap-2">
                        <button
                          type="button"
                          onClick={() =>
                            setActivePlayerIdx((i) => (i - 1 + players.length) % players.length)
                          }
                          className="w-8 h-8 rounded-full bg-matte-base border border-matte-border text-matte-text flex items-center justify-center hover:border-matte-accent"
                          aria-label="Previous media player"
                        >
                          <SkipBack className="w-4 h-4" />
                        </button>
                        <button
                          type="button"
                          onClick={() => togglePlayPlayer()}
                          className="w-9 h-9 rounded-full bg-matte-accent text-matte-on-accent flex items-center justify-center"
                          aria-label="Play or pause"
                        >
                          {activePlayer.playing ? (
                            <Pause className="w-4 h-4" />
                          ) : (
                            <Play className="w-4 h-4" />
                          )}
                        </button>
                        <button
                          type="button"
                          onClick={() => setActivePlayerIdx((i) => (i + 1) % players.length)}
                          className="w-8 h-8 rounded-full bg-matte-base border border-matte-border text-matte-text flex items-center justify-center hover:border-matte-accent"
                          aria-label="Next media player"
                        >
                          <SkipForward className="w-4 h-4" />
                        </button>
                      </div>
                      <span className="font-mono text-xs text-matte-muted tabular-nums">
                        {activePlayer.duration}
                      </span>
                    </div>
                  </div>
                )}

                {hubTab === 'monitor' && (
                  <div className="space-y-2">
                    <div className="grid grid-cols-2 gap-2">
                      <div className="p-2.5 rounded-lg bg-matte-base border border-matte-border space-y-1.5">
                        <div className="flex items-center justify-between text-xs">
                          <span className="flex items-center gap-1.5 text-matte-muted">
                            <Cpu className="w-3.5 h-3.5 text-matte-accent" />
                            CPU
                          </span>
                          <span className="font-mono text-matte-text tabular-nums">
                            {sysStats.cpu}%
                          </span>
                        </div>
                        <div className="w-full h-1.5 rounded-full bg-matte-raised overflow-hidden">
                          <div
                            className="h-full bg-matte-accent rounded-full transition-all"
                            style={{ width: `${sysStats.cpu}%` }}
                          />
                        </div>
                      </div>

                      <div className="p-2.5 rounded-lg bg-matte-base border border-matte-border space-y-1.5">
                        <div className="flex items-center justify-between text-xs">
                          <span className="flex items-center gap-1.5 text-matte-muted">
                            <MemoryStick className="w-3.5 h-3.5 text-matte-accent" />
                            RAM
                          </span>
                          <span className="font-mono text-matte-text tabular-nums">
                            {sysStats.ramUsed}/{sysStats.ramTotal}G
                          </span>
                        </div>
                        <div className="w-full h-1.5 rounded-full bg-matte-raised overflow-hidden">
                          <div
                            className="h-full bg-matte-accent rounded-full transition-all"
                            style={{ width: `${Math.round((sysStats.ramUsed / sysStats.ramTotal) * 100)}%` }}
                          />
                        </div>
                      </div>

                      <div className="p-2.5 rounded-lg bg-matte-base border border-matte-border space-y-1">
                        <div className="flex items-center justify-between text-xs">
                          <span className="flex items-center gap-1.5 text-matte-muted">
                            <Activity className="w-3.5 h-3.5 text-matte-accent" />
                            Network
                          </span>
                          <span className="font-mono text-matte-accent">wlan0</span>
                        </div>
                        <div className="flex items-center justify-between font-mono text-xs text-matte-text tabular-nums">
                          <span>↓ {sysStats.netDown}</span>
                          <span className="text-matte-muted">↑ {sysStats.netUp}</span>
                        </div>
                      </div>

                      <div className="p-2.5 rounded-lg bg-matte-base border border-matte-border space-y-1.5">
                        <div className="flex items-center justify-between text-xs">
                          <span className="flex items-center gap-1.5 text-matte-muted">
                            <HardDrive className="w-3.5 h-3.5 text-matte-accent" />
                            Disk
                          </span>
                          <span className="font-mono text-matte-text tabular-nums">
                            {sysStats.diskUsed}/{sysStats.diskTotal}G
                          </span>
                        </div>
                        <div className="w-full h-1.5 rounded-full bg-matte-raised overflow-hidden">
                          <div
                            className="h-full bg-matte-accent rounded-full"
                            style={{ width: `${Math.round((sysStats.diskUsed / sysStats.diskTotal) * 100)}%` }}
                          />
                        </div>
                      </div>
                    </div>

                    <div className="flex items-center justify-between pt-0.5 text-xs">
                      <span className="font-mono text-matte-muted tabular-nums">
                        Hyprland · {sysStats.temp}°C
                      </span>
                      <button
                        type="button"
                        onClick={() =>
                          setSysStats((s) => ({
                            ...s,
                            cpu: Math.max(8, Math.min(88, s.cpu + Math.round((Math.random() - 0.5) * 20))),
                            ramUsed: Number(
                              Math.max(4.4, Math.min(14.5, s.ramUsed + (Math.random() - 0.5) * 1.2)).toFixed(1),
                            ),
                          }))
                        }
                        className="px-2.5 py-0.5 rounded-full bg-matte-base border border-matte-border text-matte-text hover:border-matte-accent flex items-center gap-1"
                      >
                        <RefreshCw className="w-3 h-3 text-matte-accent" />
                        <span>Sample</span>
                      </button>
                    </div>
                  </div>
                )}

                {hubTab === 'power' && (
                  <div className="grid grid-cols-5 gap-1.5">
                    {(
                      [
                        ['Lock', Lock, 'Screen locked (hyprlock)'],
                        ['Sleep', Moon, 'logind Suspend triggered'],
                        ['Log Out', LogOut, 'Hyprland dispatch exit'],
                        ['Restart', RotateCw, 'logind Reboot triggered'],
                        ['Shut Down', Power, 'logind PowerOff triggered'],
                      ] as const
                    ).map(([label, Icon, msg]) => (
                      <button
                        key={label}
                        type="button"
                        onClick={() => {
                          onNotify(msg);
                          setIslandMode('idle');
                        }}
                        className="p-2.5 rounded-lg bg-matte-base border border-matte-border hover:border-matte-accent hover:bg-matte-raised flex flex-col items-center justify-center gap-1.5 text-matte-text transition-colors"
                      >
                        <Icon className="w-4 h-4 text-matte-accent" />
                        <span className="text-[11px] whitespace-nowrap">{label}</span>
                      </button>
                    ))}
                  </div>
                )}
              </>
            )}

            {/* SEARCH / LAUNCHER MODE */}
            {islandMode === 'search' && (
              <>
                <div className="flex items-center justify-between px-1">
                  <div className="flex items-center gap-1.5">
                    {(['all', 'apps', 'commands'] as SearchTab[]).map((tab) => {
                      const isCmd = query.trim().startsWith('>');
                      const active = isCmd ? tab === 'commands' : searchTab === tab;
                      return (
                        <button
                          key={tab}
                          type="button"
                          onClick={() => {
                            setSearchTab(tab);
                            if (isCmd) setQuery('');
                            setSelectedIdx(0);
                            searchInputRef.current?.focus();
                          }}
                          className={`px-3 py-1 rounded-full text-xs font-medium capitalize ${
                            active
                              ? 'bg-matte-accent text-matte-on-accent'
                              : 'bg-matte-base border border-matte-border text-matte-muted'
                          }`}
                        >
                          {tab}
                        </button>
                      );
                    })}
                  </div>
                  <div className="flex items-center gap-2">
                    <span className="font-mono text-xs text-matte-muted tabular-nums">
                      Tue, Dec 15 · {clockText}
                    </span>
                    <button
                      type="button"
                      onClick={() => {
                        setIslandMode('idle');
                        setQuery('');
                      }}
                      className="w-6 h-6 rounded-full bg-matte-base border border-matte-border text-matte-muted hover:text-matte-text flex items-center justify-center"
                      aria-label="Close launcher"
                    >
                      <X className="w-3.5 h-3.5" />
                    </button>
                  </div>
                </div>

                <div className="max-h-[240px] overflow-y-auto pr-1 flex flex-col gap-1">
                  {searchItems.length === 0 ? (
                    <div className="py-6 text-center text-xs text-matte-muted">
                      No matching apps, commands, or expressions
                    </div>
                  ) : (
                    searchItems.map((item, idx) => {
                      const sel = idx === selectedIdx;
                      const ItemIcon =
                        item.icon === 'terminal'
                          ? Terminal
                          : item.icon === 'globe'
                            ? Globe
                            : item.icon === 'code'
                              ? Code2
                              : item.icon === 'folder'
                                ? Folder
                                : item.icon === 'book'
                                  ? BookOpen
                                  : item.icon === 'music'
                                    ? Music
                                    : item.icon === 'disc'
                                      ? Disc
                                      : item.icon === 'crop'
                                        ? Crop
                                        : item.icon === 'camera'
                                          ? Camera
                                          : item.icon === 'calculator'
                                            ? Calculator
                                            : Lock;
                      return (
                        <button
                          key={item.id}
                          type="button"
                          onClick={() => runSearchItem(item)}
                          className={`w-full px-3 py-2 rounded-lg flex items-center justify-between gap-3 text-left transition-colors ${
                            sel
                              ? 'bg-matte-raised border border-matte-accent'
                              : 'border border-transparent hover:bg-matte-raised/60'
                          }`}
                        >
                          <div className="flex items-center gap-3 min-w-0">
                            <div
                              className={`w-8 h-8 rounded-lg flex items-center justify-center shrink-0 ${
                                sel
                                  ? 'bg-matte-accent text-matte-on-accent'
                                  : 'bg-matte-base border border-matte-border text-matte-accent'
                              }`}
                            >
                              <ItemIcon className="w-4 h-4" />
                            </div>
                            <div className="min-w-0">
                              <div className="text-sm font-medium text-matte-text truncate">
                                {item.name}
                              </div>
                              <div className="text-xs text-matte-muted truncate">{item.desc}</div>
                            </div>
                          </div>
                          <span className="font-mono text-xs px-2 py-0.5 rounded bg-matte-base border border-matte-border text-matte-muted shrink-0">
                            {item.shortcut}
                          </span>
                        </button>
                      );
                    })
                  )}
                </div>

                <div className="px-3.5 h-[46px] rounded-full bg-matte-base border border-matte-border focus-within:border-matte-accent flex items-center gap-3">
                  <Search className="w-4 h-4 text-matte-muted shrink-0" />
                  <input
                    id="launcher-input"
                    ref={searchInputRef}
                    type="text"
                    value={query}
                    onChange={(e) => {
                      setQuery(e.target.value);
                      setSelectedIdx(0);
                    }}
                    placeholder='Type ">" for commands or math (e.g. 24 * 18)'
                    className="w-full bg-transparent text-sm text-matte-text placeholder:text-matte-muted focus:outline-none"
                  />
                  <button
                    type="button"
                    onClick={() => {
                      setQuery((q) => (q.startsWith('>') ? q : `>${q}`));
                      setSelectedIdx(0);
                      searchInputRef.current?.focus();
                    }}
                    className="px-2.5 py-0.5 rounded-full bg-matte-raised border border-matte-border text-xs font-mono text-matte-text hover:text-matte-accent shrink-0"
                  >
                    &gt;_
                  </button>
                </div>
              </>
            )}
          </div>
        </div>

        {/* Contextual Rust Inspector Drawer (Appears cleanly when Inspect Mode is active) */}
        {inspectMode && (
          <aside className="xl:col-span-4 bg-matte-surface border border-matte-border rounded-2xl p-5 flex flex-col justify-between gap-5">
            <div className="space-y-5">
              <div className="space-y-1 pb-4 border-b border-matte-border">
                <div className="text-xs font-mono text-matte-accent">
                  {activeInspector.crateName}
                </div>
                <h2 className="text-base font-semibold text-matte-text">
                  {activeInspector.title}
                </h2>
                <p className="text-xs text-matte-muted">
                  Click any numbered target on the desktop canvas to trace its Rust crate and Linux
                  daemon.
                </p>
              </div>

              <div className="space-y-3.5 text-xs">
                <div>
                  <div className="text-matte-muted mb-1">Source File</div>
                  <div className="font-mono text-matte-text bg-matte-base border border-matte-border rounded-lg px-3 py-2">
                    hyprshell-rs/{activeInspector.filePath}
                  </div>
                </div>
                <div>
                  <div className="text-matte-muted mb-1">Wayland Surface / Role</div>
                  <div className="font-mono text-matte-text">{activeInspector.waylandLayer}</div>
                </div>
                <div>
                  <div className="text-matte-muted mb-1">Rust Crate & System Protocol</div>
                  <div className="font-mono text-matte-accent">
                    {activeInspector.backendProtocol}
                  </div>
                </div>
                <div>
                  <div className="text-matte-muted mb-1">Shortcut / Gesture Trigger</div>
                  <div className="font-mono text-matte-text">{activeInspector.keyTrigger}</div>
                </div>
                <div>
                  <div className="text-matte-muted mb-1">Architectural Rationale</div>
                  <p className="text-matte-text leading-relaxed">{activeInspector.rationale}</p>
                </div>
              </div>

              <div className="pt-3 border-t border-matte-border space-y-1.5">
                <div className="text-xs text-matte-muted">Quick Switch Inspector Target</div>
                <div className="flex flex-wrap gap-1.5">
                  {Object.values(INSPECTOR_TARGETS).map((t) => (
                    <button
                      key={t.id}
                      type="button"
                      onClick={() => setInspectedId(t.id)}
                      className={`px-2.5 py-1 rounded-md text-xs font-mono border transition-colors ${
                        inspectedId === t.id
                          ? 'bg-matte-raised border-matte-accent text-matte-accent'
                          : 'bg-matte-base border-matte-border text-matte-muted hover:text-matte-text'
                      }`}
                    >
                      {t.id}
                    </button>
                  ))}
                </div>
              </div>
            </div>

            <button
              type="button"
              onClick={() => onOpenFile(activeInspector.filePath)}
              className="w-full py-2.5 px-4 rounded-lg bg-matte-accent text-matte-on-accent text-xs font-semibold flex items-center justify-center gap-2 hover:opacity-90 transition-opacity"
            >
              <Code2 className="w-4 h-4" />
              <span>Open Source in Codebase</span>
              <ArrowRight className="w-3.5 h-3.5" />
            </button>
          </aside>
        )}
      </div>
    </div>
  );
}
