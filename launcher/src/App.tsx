import { useEffect, useMemo, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { AnimatePresence, motion } from "motion/react";
import {
  ArrowUpRight,
  CarFront,
  Check,
  CheckCircle2,
  ChevronDown,
  Download,
  Flame,
  FolderOpen,
  Gauge,
  HardDriveDownload,
  Home,
  Layers,
  Play,
  RefreshCw,
  Settings,
  ShieldCheck,
  Sparkles,
  Volume2,
  Wand2,
  Zap,
} from "lucide-react";
import { Button } from "@/components/ui/button";
import { Badge } from "@/components/ui/badge";
import { Switch } from "@/components/ui/switch";
import { Input } from "@/components/ui/input";
import { Separator } from "@/components/ui/separator";
import { BorderBeam } from "@/components/magicui/border-beam";
import { ShimmerButton } from "@/components/magicui/shimmer-button";
import { NumberTicker } from "@/components/magicui/number-ticker";
import { AnimatedShinyText } from "@/components/magicui/animated-shiny-text";
import { cn } from "@/lib/utils";

import imgM3 from "@/assets/cars/m3-g80.jpg";
import imgGt3 from "@/assets/cars/gt3-296.jpg";
import imgLc26 from "@/assets/cars/lc26.jpg";
import imgLmh from "@/assets/cars/lmh-499.jpg";

type Tab = "home" | "garage" | "mods" | "settings";

interface SystemInfo {
  platformTag: string;
  platformLabel: string;
  launcherVersion: string;
  defaultInstallDir: string;
  modsDir: string;
  installedVersion: string | null;
  hasBinary: boolean;
  graphicsQuality: number;
}

interface ReleaseInfo {
  tagName: string;
  body: string;
  assetName: string | null;
  assetSizeBytes: number;
  launcherVersion: string;
  latestLauncherVersion: string;
  launcherUpdateAvailable: boolean;
  launcherAssetName: string | null;
  launcherAssetSizeBytes: number;
}

interface ProgressPayload {
  phase: string;
  step: string;
  percent: number;
  downloadedMb: number;
  totalMb: number;
  speedMbs: number;
  done: boolean;
  launcherRestarting: boolean;
  error: string | null;
}

interface LocalMods {
  cars: string[];
  tracks: string[];
}

interface CarEntry {
  id: string;
  short: string;
  name: string;
  sub: string;
  image: string;
  glow: string;
  dot: string;
  power: string;
  weight: string;
  vmax: string;
  tag: string;
  bars: { power: number; grip: number; speed: number };
}

const CARS: CarEntry[] = [
  {
    id: "m3-g80",
    short: "M3 G80",
    name: "BMW M3 Competition",
    sub: "G80 · S58 3.0L Biturbo · Rodovia Dark Fantasy",
    image: imgM3,
    glow: "rgba(16, 185, 129, 0.16)",
    dot: "bg-emerald-400",
    power: "510 cv",
    weight: "1.805 kg",
    vmax: "300 km/h",
    tag: "Estralos S58",
    bars: { power: 78, grip: 82, speed: 86 },
  },
  {
    id: "gt3-296",
    short: "296 GT3",
    name: "GT3 296 Endurance",
    sub: "3.0L V6 120° Biturbo · Faróis Amarelos",
    image: imgGt3,
    glow: "rgba(239, 68, 68, 0.15)",
    dot: "bg-rose-400",
    power: "600 cv",
    weight: "1.250 kg",
    vmax: "312 km/h",
    tag: "GT3",
    bars: { power: 84, grip: 92, speed: 88 },
  },
  {
    id: "lc26",
    short: "F1 2026",
    name: "F1 2026 (LC26)",
    sub: "Monoposto Híbrido · Aero Ativa",
    image: imgLc26,
    glow: "rgba(59, 130, 246, 0.18)",
    dot: "bg-sky-400",
    power: "750 kW",
    weight: "768 kg",
    vmax: "345 km/h",
    tag: "Aero Ativa",
    bars: { power: 98, grip: 100, speed: 100 },
  },
  {
    id: "lmh-499",
    short: "LMH 499",
    name: "Hypercar 499",
    sub: "Le Mans Prototype · AWD Híbrido",
    image: imgLmh,
    glow: "rgba(245, 158, 11, 0.16)",
    dot: "bg-amber-400",
    power: "500 kW",
    weight: "1.110 kg",
    vmax: "340 km/h",
    tag: "Endurance",
    bars: { power: 92, grip: 95, speed: 97 },
  },
];

const GRAPHICS_PRESETS = [
  { id: 0, label: "Baixa", hint: "Máximo FPS" },
  { id: 1, label: "Média", hint: "Equilibrado" },
  { id: 2, label: "Alta", hint: "PBR completo" },
  { id: 3, label: "Ultra", hint: "Sombras 4K" },
  { id: 4, label: "Cinema Ultra", hint: "MSAA 4× · Bloom · Reflexos 2×" },
];

const NAV: { id: Tab; label: string; icon: React.ComponentType<{ className?: string }> }[] = [
  { id: "home", label: "Início", icon: Home },
  { id: "garage", label: "Garagem", icon: CarFront },
  { id: "mods", label: "Mods", icon: Layers },
  { id: "settings", label: "Ajustes", icon: Settings },
];

const SPRING_SNAPPY = { type: "spring" as const, stiffness: 440, damping: 34, mass: 0.8 };
const SPRING_SOFT = { type: "spring" as const, stiffness: 280, damping: 28 };

function parseReleaseHighlights(body: string): string[] {
  if (!body) return [];
  return body
    .split("\n")
    .map((l) => l.trim())
    .filter((l) => l.startsWith("- "))
    .map((l) => l.replace(/^-\s+/, "").replace(/\*\*/g, "").replace(/`/g, ""))
    .slice(0, 8);
}

export default function App() {
  const [tab, setTab] = useState<Tab>("home");
  const [featuredIdx, setFeaturedIdx] = useState(0);
  const [sys, setSys] = useState<SystemInfo | null>(null);
  const [installDir, setInstallDir] = useState("");
  const [release, setRelease] = useState<ReleaseInfo | null>(null);
  const [checking, setChecking] = useState(true);
  const [checkError, setCheckError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [directHighway, setDirectHighway] = useState(true);
  const [autoUpdateLauncher, setAutoUpdateLauncher] = useState(true);
  const [notesOpen, setNotesOpen] = useState(false);
  const [mods, setMods] = useState<LocalMods>({ cars: [], tracks: [] });
  const [toast, setToast] = useState<string | null>(null);
  const [prog, setProg] = useState<ProgressPayload>({
    phase: "Pronto para acelerar.",
    step: "idle",
    percent: 0,
    downloadedMb: 0,
    totalMb: 0,
    speedMbs: 0,
    done: false,
    launcherRestarting: false,
    error: null,
  });

  const featured = CARS[featuredIdx];
  const highlights = useMemo(() => parseReleaseHighlights(release?.body ?? ""), [release?.body]);

  const flash = (msg: string) => {
    setToast(msg);
    setTimeout(() => setToast((cur) => (cur === msg ? null : cur)), 3400);
  };

  const refreshSystem = async (dir?: string) => {
    try {
      const info = await invoke<SystemInfo>("get_system_info", { installDir: dir ?? (installDir || null) });
      setSys(info);
      if (!dir && !installDir) setInstallDir(info.defaultInstallDir);
      const local = await invoke<LocalMods>("list_local_mods");
      setMods(local);
    } catch {
      // Running in browser preview without Tauri IPC
      setSys({
        platformTag: "macos-arm64",
        platformLabel: "macOS Apple Silicon",
        launcherVersion: "0.3.0",
        defaultInstallDir: "~/Applications/Monzaire",
        modsDir: "~/Library/Application Support/Monzaire",
        installedVersion: "v0.3.0",
        hasBinary: true,
        graphicsQuality: 4,
      });
    }
  };

  const checkUpdates = async () => {
    setChecking(true);
    setCheckError(null);
    try {
      const rel = await invoke<ReleaseInfo>("check_latest_release");
      setRelease(rel);
      setProg((p) => (p.percent === 0 ? { ...p, phase: `Versão ${rel.tagName} verificada no GitHub.` } : p));
    } catch (e) {
      const msg = String(e);
      if (!msg.includes("__TAURI_INTERNALS__") && !msg.includes("invoke")) {
        setCheckError(msg);
      } else {
        setRelease({
          tagName: "v0.3.0",
          body: "- Rodovia Dark Fantasy com catedrais 3D reais e carros de tráfego sem interior\n- Nova HUD Dark Fantasy sem Fim da Linha\n- Preset Cinema Ultra e auto-atualização do Launcher",
          assetName: "Monzaire-macos-arm64.tar.gz",
          assetSizeBytes: 122_000_000,
          launcherVersion: "0.3.0",
          latestLauncherVersion: "0.3.0",
          launcherUpdateAvailable: false,
          launcherAssetName: "Monzaire-Launcher-macos-arm64.app.tar.gz",
          launcherAssetSizeBytes: 5_800_000,
        });
      }
    } finally {
      setChecking(false);
    }
  };

  useEffect(() => {
    void refreshSystem();
    void checkUpdates();
    let unlisten: Promise<() => void> | null = null;
    try {
      unlisten = listen<ProgressPayload>("install-progress", (ev) => {
        setProg(ev.payload);
        if (ev.payload.done && !ev.payload.launcherRestarting) {
          setBusy(false);
          void refreshSystem();
          flash("Atualização concluída com integridade SHA-256!");
        }
        if (ev.payload.error) {
          setBusy(false);
        }
      });
    } catch {
      // Browser preview mode
    }
    return () => {
      if (unlisten) void unlisten.then((fn) => fn());
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const handleInstall = async () => {
    if (!release || busy) return;
    setBusy(true);
    setProg({
      phase: "Preparando atualização...",
      step: "game",
      percent: 2,
      downloadedMb: 0,
      totalMb: release.assetSizeBytes / 1_048_576,
      speedMbs: 0,
      done: false,
      launcherRestarting: false,
      error: null,
    });
    try {
      await invoke("install_or_update", {
        installDir: installDir || null,
        autoUpdateLauncher,
      });
    } catch (e) {
      setBusy(false);
      setProg((p) => ({ ...p, error: String(e), phase: "Falha na atualização." }));
    }
  };

  const handleLauncherUpdateOnly = async () => {
    if (!release?.launcherUpdateAvailable || busy) return;
    setBusy(true);
    setProg({
      phase: `Baixando Monzaire Launcher v${release.latestLauncherVersion}...`,
      step: "launcher",
      percent: 5,
      downloadedMb: 0,
      totalMb: release.launcherAssetSizeBytes / 1_048_576,
      speedMbs: 0,
      done: false,
      launcherRestarting: false,
      error: null,
    });
    try {
      await invoke("update_launcher_only");
    } catch (e) {
      setBusy(false);
      setProg((p) => ({ ...p, error: String(e), phase: "Falha ao atualizar Launcher." }));
    }
  };

  const handleLaunch = async (car?: string) => {
    try {
      await invoke("launch_game", {
        installDir: installDir || null,
        car: car ?? (directHighway ? "m3-g80" : null),
        costura: !car && directHighway,
      });
      flash(car ? `Iniciando Monzaire com ${car.toUpperCase()}...` : "Iniciando Monzaire...");
    } catch (e) {
      flash(String(e));
    }
  };

  const handleGraphicsChange = async (quality: number) => {
    setSys((prev) => (prev ? { ...prev, graphicsQuality: quality } : prev));
    try {
      await invoke("set_graphics_quality", { quality });
      const preset = GRAPHICS_PRESETS.find((g) => g.id === quality);
      flash(`Gráficos definidos para ${preset?.label ?? "Ultra"}!`);
    } catch (e) {
      flash(String(e));
    }
  };

  const hasBin = Boolean(sys?.hasBinary);
  const needsGameUpdate = Boolean(release && sys?.installedVersion && sys.installedVersion !== release.tagName);
  const needsLauncherUpdate = Boolean(release?.launcherUpdateAvailable);
  const upToDate = Boolean(hasBin && release && !needsGameUpdate && !needsLauncherUpdate);
  const showProgressTray = busy || prog.done || Boolean(prog.error) || Boolean(checkError);

  return (
    <div className="relative flex h-screen w-screen overflow-hidden bg-[#0a0b0e] text-zinc-100">
      {/* Dynamic soft ambient aurora synced to featured car */}
      <motion.div
        animate={{ backgroundColor: featured.glow }}
        transition={{ duration: 0.9, ease: "easeOut" }}
        className="pointer-events-none absolute -top-44 left-1/3 h-[460px] w-[640px] rounded-full blur-[150px]"
      />
      <div className="pointer-events-none absolute -bottom-48 right-0 h-[380px] w-[500px] rounded-full bg-[#e8c474]/[0.05] blur-[150px]" />

      {/* OpenDoc-style Calm Frosted Sidebar */}
      <aside className="relative z-10 flex w-[236px] shrink-0 flex-col border-r border-white/[0.06] bg-[#0f1116]/85 backdrop-blur-2xl">
        {/* Draggable macOS traffic-light safe header */}
        <div data-tauri-drag-region className="flex h-14 items-center px-5 pt-3">
          <div data-tauri-drag-region className="flex items-center gap-2.5 pl-[64px]">
            <motion.div
              whileHover={{ rotate: 8, scale: 1.06 }}
              transition={SPRING_SNAPPY}
              className="flex h-7 w-7 items-center justify-center rounded-[10px] bg-gradient-to-br from-[#3b82f6] via-[#2563eb] to-[#1d4ed8] shadow-[0_4px_14px_rgba(59,130,246,0.45),inset_0_1px_0_rgba(255,255,255,0.35)]"
            >
              <Zap className="h-3.5 w-3.5 fill-white text-white" />
            </motion.div>
            <div data-tauri-drag-region className="leading-tight">
              <div className="text-[14.5px] font-semibold tracking-[-0.02em] text-white">Monzaire</div>
              <div className="text-[10px] font-medium text-zinc-500">v{sys?.launcherVersion ?? "0.3.0"}</div>
            </div>
          </div>
        </div>

        {/* Spring-animated sliding pill navigation */}
        <nav className="mt-5 flex flex-1 flex-col gap-1 px-3">
          {NAV.map(({ id, label, icon: Icon }) => {
            const active = tab === id;
            return (
              <button
                key={id}
                onClick={() => setTab(id)}
                className={cn(
                  "relative flex h-9 w-full cursor-pointer items-center gap-2.5 rounded-xl px-3 text-[13.5px] font-medium transition-colors duration-200",
                  active ? "text-white" : "text-zinc-400 hover:text-zinc-200"
                )}
              >
                {active && (
                  <motion.span
                    layoutId="sidebar-pill"
                    transition={SPRING_SNAPPY}
                    className="absolute inset-0 -z-10 rounded-xl border border-white/[0.09] bg-white/[0.08] shadow-[inset_0_1px_0_rgba(255,255,255,0.08)]"
                  />
                )}
                <Icon className={cn("h-4 w-4 transition-colors", active ? "text-[#60a5fa]" : "text-zinc-500")} />
                <span>{label}</span>
                {id === "settings" && needsLauncherUpdate && (
                  <span className="ml-auto h-2 w-2 rounded-full bg-amber-400 shadow-[0_0_8px_rgba(251,191,36,0.9)]" />
                )}
              </button>
            );
          })}
        </nav>

        {/* Bottom Status Card */}
        <div className="space-y-2 p-3">
          <div className="glass-surface rounded-2xl p-3.5">
            <div className="flex items-center justify-between text-[11px] font-medium text-zinc-400">
              <span>Status</span>
              {upToDate ? (
                <Badge variant="green" className="gap-1">
                  <span className="h-1.5 w-1.5 rounded-full bg-emerald-400" />
                  Atualizado
                </Badge>
              ) : needsGameUpdate || needsLauncherUpdate ? (
                <Badge variant="blue" className="gap-1">
                  <span className="h-1.5 w-1.5 animate-pulse rounded-full bg-sky-400" />
                  Atualização
                </Badge>
              ) : (
                <Badge variant="amber">Instalar</Badge>
              )}
            </div>
            <Separator className="my-2.5 bg-white/[0.06]" />
            <div className="space-y-1.5 text-[11.5px] tabular-nums">
              <div className="flex justify-between">
                <span className="text-zinc-500">Jogo</span>
                <span className="font-medium text-zinc-200">{sys?.installedVersion ?? "Não instalado"}</span>
              </div>
              <div className="flex justify-between">
                <span className="text-zinc-500">Launcher</span>
                <span className={cn("font-medium", needsLauncherUpdate ? "text-amber-300" : "text-zinc-200")}>
                  v{sys?.launcherVersion ?? "0.3.0"}
                  {needsLauncherUpdate ? ` → v${release?.latestLauncherVersion}` : ""}
                </span>
              </div>
              <div className="flex justify-between">
                <span className="text-zinc-500">Release</span>
                <span className="font-medium text-[#e8c474]">{release?.tagName ?? "..."}</span>
              </div>
            </div>
          </div>

          <motion.button
            whileHover={{ x: 2 }}
            whileTap={{ scale: 0.98 }}
            onClick={() => void invoke("open_mods_folder").catch(() => flash("Disponível no app instalado."))}
            className="flex h-8 w-full cursor-pointer items-center gap-2 rounded-xl px-3 text-xs font-medium text-zinc-400 transition-colors hover:bg-white/[0.05] hover:text-zinc-200"
          >
            <FolderOpen className="h-3.5 w-3.5 text-zinc-500" />
            <span>Pasta de mods locais</span>
            <ArrowUpRight className="ml-auto h-3 w-3 opacity-50" />
          </motion.button>
        </div>
      </aside>

      {/* Main Content Stage */}
      <main className="relative z-10 flex flex-1 flex-col overflow-hidden">
        {/* Clean Minimal Top Bar */}
        <header data-tauri-drag-region className="flex h-12 shrink-0 items-center justify-between px-7">
          <div data-tauri-drag-region className="flex items-center gap-2 text-xs text-zinc-500">
            <span className="h-1.5 w-1.5 rounded-full bg-emerald-400/80" />
            <span>{sys?.platformLabel ?? "Desktop"}</span>
            <span className="text-zinc-700">·</span>
            <span>{GRAPHICS_PRESETS.find((g) => g.id === (sys?.graphicsQuality ?? 3))?.label ?? "Ultra"}</span>
          </div>
          <motion.button
            whileTap={{ scale: 0.95 }}
            disabled={checking || busy}
            onClick={() => void checkUpdates()}
            className="inline-flex h-7 cursor-pointer items-center gap-1.5 rounded-full border border-white/[0.07] bg-white/[0.03] px-3 text-[11.5px] font-medium text-zinc-400 transition-colors hover:border-white/[0.14] hover:text-zinc-100 disabled:opacity-40"
          >
            <RefreshCw className={cn("h-3 w-3", checking && "animate-spin")} />
            {checking ? "Verificando..." : "Verificar atualizações"}
          </motion.button>
        </header>

        <div className="relative flex-1 overflow-y-auto px-7 pb-7">
          {/* Smooth Launcher Self-Update Banner when a newer Launcher is published */}
          <AnimatePresence>
            {needsLauncherUpdate && !busy && (
              <motion.div
                initial={{ opacity: 0, y: -12, scale: 0.98 }}
                animate={{ opacity: 1, y: 0, scale: 1 }}
                exit={{ opacity: 0, y: -10, scale: 0.98 }}
                transition={SPRING_SNAPPY}
                className="mb-4 flex items-center justify-between rounded-2xl border border-amber-400/25 bg-gradient-to-r from-amber-500/[0.12] via-[#171923]/90 to-sky-500/[0.08] px-4 py-3 backdrop-blur-xl"
              >
                <div className="flex items-center gap-3">
                  <div className="flex h-8 w-8 items-center justify-center rounded-xl bg-amber-400/15 text-amber-300">
                    <Sparkles className="h-4 w-4" />
                  </div>
                  <div>
                    <div className="text-[13px] font-semibold text-white">
                      Novo Monzaire Launcher v{release?.latestLauncherVersion} disponível
                    </div>
                    <div className="text-[11.5px] text-zinc-400">
                      Será baixado, verificado por SHA-256 e aplicado automaticamente ao atualizar.
                    </div>
                  </div>
                </div>
                <Button size="sm" variant="secondary" onClick={() => void handleLauncherUpdateOnly()} className="shrink-0">
                  <Download className="h-3.5 w-3.5" />
                  Atualizar Launcher
                </Button>
              </motion.div>
            )}
          </AnimatePresence>

          <AnimatePresence mode="wait">
            {tab === "home" && (
              <motion.div
                key="home"
                initial={{ opacity: 0, y: 10 }}
                animate={{ opacity: 1, y: 0 }}
                exit={{ opacity: 0, y: -6 }}
                transition={SPRING_SOFT}
                className="space-y-4"
              >
                {/* Cinematic Studio Hero Showcase Card */}
                <div className="relative overflow-hidden rounded-[24px] border border-white/[0.09] bg-[#101218] shadow-[0_24px_64px_-24px_rgba(0,0,0,0.85)]">
                  <BorderBeam size={280} duration={13} colorFrom="#3b82f6" colorTo="#e8c474" />

                  {/* Crossfading Nano Banana 16:9 Studio Car Art */}
                  <div className="pointer-events-none absolute inset-0 overflow-hidden">
                    <AnimatePresence mode="popLayout">
                      <motion.img
                        key={featured.id}
                        src={featured.image}
                        alt={featured.name}
                        initial={{ opacity: 0, scale: 1.06 }}
                        animate={{ opacity: 0.92, scale: 1.01 }}
                        exit={{ opacity: 0, scale: 0.99 }}
                        transition={{ duration: 0.55, ease: [0.22, 1, 0.36, 1] }}
                        className="h-full w-full object-cover object-[72%_52%]"
                      />
                    </AnimatePresence>
                    {/* Tasteful editorial scrim keeping typography crisp */}
                    <div className="absolute inset-0 bg-gradient-to-r from-[#0a0b0e] via-[#0a0b0e]/88 to-[#0a0b0e]/15" />
                    <div className="absolute inset-0 bg-gradient-to-t from-[#0a0b0e]/95 via-transparent to-[#0a0b0e]/25" />
                  </div>

                  <div className="relative z-10 flex min-h-[348px] flex-col justify-between p-7">
                    <div className="max-w-[490px]">
                      <div className="inline-flex items-center gap-2 rounded-full border border-white/[0.12] bg-black/40 px-3 py-1 text-[11.5px] backdrop-blur-xl">
                        <Flame className="h-3 w-3 text-[#e8c474]" />
                        <AnimatedShinyText className="font-medium text-zinc-200">
                          {release ? `Monzaire ${release.tagName} · Rodovia Dark Fantasy` : "Monzaire · Simulador de Corrida"}
                        </AnimatedShinyText>
                      </div>

                      <h1 className="mt-4 text-[34px] font-semibold leading-[1.08] tracking-[-0.035em] text-white">
                        Velocidade pura em cada curva.
                      </h1>
                      <p className="mt-2.5 text-[13.5px] leading-relaxed text-zinc-300/85">
                        Física própria de 500 Hz, Rodovia Dark Fantasy sem fim com catedrais 3D e tráfego real, ronco encorpado com estralos S58, destruição em batidas e preset gráfico Cinema Ultra.
                      </p>

                      {/* Crisp feature pills */}
                      <div className="mt-4 flex flex-wrap gap-1.5">
                        <span className="inline-flex items-center gap-1.5 rounded-full border border-white/[0.08] bg-white/[0.05] px-2.5 py-1 text-[11px] font-medium text-zinc-200 backdrop-blur-md">
                          <Gauge className="h-3 w-3 text-[#e8c474]" />500 Hz Física Própria
                        </span>
                        <span className="inline-flex items-center gap-1.5 rounded-full border border-white/[0.08] bg-white/[0.05] px-2.5 py-1 text-[11px] font-medium text-zinc-200 backdrop-blur-md">
                          <Volume2 className="h-3 w-3 text-emerald-400" />Som 36 kHz + Estralos
                        </span>
                        <span className="inline-flex items-center gap-1.5 rounded-full border border-white/[0.08] bg-white/[0.05] px-2.5 py-1 text-[11px] font-medium text-zinc-200 backdrop-blur-md">
                          <ShieldCheck className="h-3 w-3 text-sky-400" />Auto-Update SHA-256
                        </span>
                      </div>
                    </div>

                    {/* Action Dock + Interactive Car Switcher */}
                    <div className="mt-6 flex flex-wrap items-end justify-between gap-4">
                      <div className="flex items-center gap-2.5">
                        {hasBin && !busy && !needsGameUpdate ? (
                          <ShimmerButton
                            onClick={() => void handleLaunch()}
                            className="h-11 rounded-2xl px-7 text-[14px]"
                          >
                            <Play className="h-4 w-4 fill-white" />
                            Jogar Agora
                          </ShimmerButton>
                        ) : (
                          <ShimmerButton
                            onClick={() => void handleInstall()}
                            disabled={!release || busy}
                            className="h-11 rounded-2xl px-7 text-[14px]"
                          >
                            <Download className="h-4 w-4" />
                            {busy
                              ? "Atualizando..."
                              : !hasBin
                                ? `Instalar ${release?.tagName ?? ""}`
                                : needsLauncherUpdate && autoUpdateLauncher
                                  ? `Atualizar Jogo + Launcher`
                                  : `Atualizar para ${release?.tagName ?? ""}`}
                          </ShimmerButton>
                        )}

                        {hasBin && release && !needsGameUpdate && (
                          <motion.div whileTap={{ scale: 0.97 }}>
                            <Button
                              variant="secondary"
                              size="lg"
                              disabled={busy}
                              onClick={() => void handleInstall()}
                              className="h-11 rounded-2xl border-white/[0.12] bg-black/45 backdrop-blur-xl"
                            >
                              <HardDriveDownload className="h-4 w-4" />
                              {needsLauncherUpdate ? "Atualizar Tudo" : "Reinstalar"}
                            </Button>
                          </motion.div>
                        )}

                        {hasBin && needsGameUpdate && !busy && (
                          <motion.div whileTap={{ scale: 0.97 }}>
                            <Button
                              variant="secondary"
                              size="lg"
                              onClick={() => void handleLaunch()}
                              className="h-11 rounded-2xl border-white/[0.12] bg-black/45 backdrop-blur-xl"
                            >
                              <Play className="h-3.5 w-3.5 fill-current" />
                              Jogar assim mesmo
                            </Button>
                          </motion.div>
                        )}
                      </div>

                      {/* Floating Hero Car Switcher Pills */}
                      <div className="flex items-center gap-1 rounded-full border border-white/[0.1] bg-black/55 p-1 backdrop-blur-xl">
                        {CARS.map((c, idx) => {
                          const selected = idx === featuredIdx;
                          return (
                            <button
                              key={c.id}
                              onClick={() => setFeaturedIdx(idx)}
                              className={cn(
                                "relative cursor-pointer rounded-full px-3 py-1 text-[11px] font-medium transition-colors",
                                selected ? "text-white" : "text-zinc-400 hover:text-zinc-200"
                              )}
                            >
                              {selected && (
                                <motion.span
                                  layoutId="hero-car-pill"
                                  transition={SPRING_SNAPPY}
                                  className="absolute inset-0 -z-10 rounded-full bg-white/[0.15] shadow-[inset_0_1px_0_rgba(255,255,255,0.2)]"
                                />
                              )}
                              {c.short}
                            </button>
                          );
                        })}
                      </div>
                    </div>
                  </div>
                </div>

                {/* Live Expandable Progress & Update Pipeline Card */}
                <motion.div layout transition={SPRING_SOFT} className="glass-surface rounded-2xl p-4">
                  <div className="flex items-center justify-between gap-4">
                    <div className="flex items-center gap-2.5 text-xs font-medium text-zinc-300">
                      {prog.done ? (
                        <CheckCircle2 className="h-4 w-4 text-emerald-400" />
                      ) : (
                        <Download className={cn("h-4 w-4", busy ? "animate-pulse text-[#60a5fa]" : "text-zinc-500")} />
                      )}
                      <span>{prog.phase}</span>
                    </div>
                    <div className="flex items-center gap-3.5 text-xs text-zinc-400 tabular-nums">
                      {busy && prog.speedMbs > 0 && (
                        <span className="font-medium text-zinc-200">
                          <NumberTicker value={prog.speedMbs} decimals={1} suffix=" MB/s" />
                        </span>
                      )}
                      {prog.totalMb > 0 && (busy || prog.done) && (
                        <span>
                          <NumberTicker value={prog.downloadedMb} decimals={1} /> / {prog.totalMb.toFixed(1)} MB
                        </span>
                      )}
                      {release && !busy && !prog.done && (
                        <span className="text-zinc-500">{(release.assetSizeBytes / 1_048_576).toFixed(1)} MB</span>
                      )}
                      {(busy || prog.done) && (
                        <span className="font-semibold text-white">
                          <NumberTicker value={prog.percent} decimals={0} suffix="%" />
                        </span>
                      )}
                    </div>
                  </div>

                  {/* Animated Progress Bar with Moving Sheen */}
                  <AnimatePresence>
                    {showProgressTray && (
                      <motion.div
                        initial={{ opacity: 0, height: 0 }}
                        animate={{ opacity: 1, height: "auto" }}
                        exit={{ opacity: 0, height: 0 }}
                        transition={SPRING_SOFT}
                        className="overflow-hidden"
                      >
                        <div className="relative mt-3 h-2 w-full overflow-hidden rounded-full bg-white/[0.07]">
                          <motion.div
                            animate={{ width: `${Math.max(2, Math.min(100, prog.percent))}%` }}
                            transition={{ type: "spring", stiffness: 140, damping: 24 }}
                            className={cn(
                              "relative h-full overflow-hidden rounded-full",
                              prog.done
                                ? "bg-gradient-to-r from-emerald-400 to-teal-300 shadow-[0_0_14px_rgba(52,211,153,0.55)]"
                                : "bg-gradient-to-r from-[#3b82f6] via-[#60a5fa] to-[#e8c474] shadow-[0_0_14px_rgba(96,165,250,0.55)]"
                            )}
                          >
                            {busy && (
                              <span className="absolute inset-y-0 left-0 w-1/3 animate-[progress-sheen_1.4s_ease-in-out_infinite] bg-gradient-to-r from-transparent via-white/45 to-transparent" />
                            )}
                          </motion.div>
                        </div>

                        {/* Pipeline Steps (Game -> SHA-256 -> Launcher) */}
                        {busy && (
                          <div className="mt-3 flex items-center gap-2 text-[11px]">
                            {[
                              { id: "game", label: "1. Pacote do Jogo" },
                              { id: "verify", label: "2. SHA-256 & Extração" },
                              { id: "launcher", label: "3. Launcher Self-Update" },
                            ].map((st, idx) => {
                              const order = ["game", "verify", "launcher", "done"];
                              const curIdx = order.indexOf(prog.step);
                              const completed = curIdx > idx || prog.done;
                              const active = curIdx === idx && !prog.done;
                              return (
                                <div
                                  key={st.id}
                                  className={cn(
                                    "inline-flex items-center gap-1.5 rounded-full border px-2.5 py-0.5 transition-colors",
                                    completed
                                      ? "border-emerald-400/25 bg-emerald-400/10 text-emerald-300"
                                      : active
                                        ? "border-sky-400/35 bg-sky-400/15 text-sky-200"
                                        : "border-white/[0.06] bg-white/[0.02] text-zinc-500"
                                  )}
                                >
                                  {completed ? <Check className="h-3 w-3" /> : <span className={cn("h-1.5 w-1.5 rounded-full", active ? "animate-pulse bg-sky-300" : "bg-zinc-600")} />}
                                  {st.label}
                                </div>
                              );
                            })}
                          </div>
                        )}

                        {(prog.error || checkError) && (
                          <p className="mt-2.5 text-xs text-rose-400">{prog.error ?? checkError}</p>
                        )}
                      </motion.div>
                    )}
                  </AnimatePresence>
                </motion.div>

                {/* Collapsible Clean Release Notes Card */}
                {highlights.length > 0 && (
                  <div className="glass-surface overflow-hidden rounded-2xl">
                    <button
                      onClick={() => setNotesOpen((v) => !v)}
                      className="flex w-full cursor-pointer items-center justify-between px-4 py-3 text-left transition-colors hover:bg-white/[0.02]"
                    >
                      <div className="flex items-center gap-2">
                        <Sparkles className="h-3.5 w-3.5 text-[#e8c474]" />
                        <span className="text-xs font-semibold text-zinc-200">
                          Novidades da {release?.tagName}
                        </span>
                        <span className="text-[11px] text-zinc-500">· {highlights.length} destaques</span>
                      </div>
                      <motion.span animate={{ rotate: notesOpen ? 180 : 0 }} transition={SPRING_SNAPPY}>
                        <ChevronDown className="h-4 w-4 text-zinc-500" />
                      </motion.span>
                    </button>
                    <AnimatePresence initial={false}>
                      {notesOpen && (
                        <motion.div
                          initial={{ height: 0, opacity: 0 }}
                          animate={{ height: "auto", opacity: 1 }}
                          exit={{ height: 0, opacity: 0 }}
                          transition={SPRING_SOFT}
                          className="overflow-hidden border-t border-white/[0.06]"
                        >
                          <ul className="space-y-2 px-4 py-3.5 text-[12.5px] leading-relaxed text-zinc-300">
                            {highlights.map((item, idx) => (
                              <li key={idx} className="flex items-start gap-2.5">
                                <span className="mt-1.5 h-1.5 w-1.5 shrink-0 rounded-full bg-[#e8c474]/80" />
                                <span>{item}</span>
                              </li>
                            ))}
                          </ul>
                        </motion.div>
                      )}
                    </AnimatePresence>
                  </div>
                )}
              </motion.div>
            )}

            {tab === "garage" && (
              <motion.div
                key="garage"
                initial={{ opacity: 0, y: 10 }}
                animate={{ opacity: 1, y: 0 }}
                exit={{ opacity: 0, y: -6 }}
                transition={SPRING_SOFT}
                className="space-y-4"
              >
                <div>
                  <h2 className="text-2xl font-semibold tracking-[-0.025em] text-white">Garagem</h2>
                  <p className="mt-0.5 text-[13px] text-zinc-400">
                    Escolha qualquer máquina para entrar direto na pista com modelo 3D PBR e som 36 kHz.
                  </p>
                </div>

                <div className="grid grid-cols-2 gap-4">
                  {CARS.map((car, idx) => (
                    <motion.div
                      key={car.id}
                      initial={{ opacity: 0, y: 14 }}
                      animate={{ opacity: 1, y: 0 }}
                      transition={{ ...SPRING_SOFT, delay: idx * 0.05 }}
                      whileHover={{ y: -3 }}
                      className="group glass-surface overflow-hidden rounded-[20px] transition-colors hover:border-white/[0.16]"
                    >
                      <div className="relative h-[142px] overflow-hidden bg-[#0c0d12]">
                        <img
                          src={car.image}
                          alt={car.name}
                          className="h-full w-full object-cover transition-transform duration-500 ease-out group-hover:scale-105"
                        />
                        <div className="absolute inset-0 bg-gradient-to-t from-[#0f1117] via-transparent to-black/20" />
                        <div className="absolute right-3 top-3">
                          <span className="rounded-full border border-white/15 bg-black/55 px-2.5 py-0.5 text-[10.5px] font-medium text-zinc-200 backdrop-blur-md">
                            {car.tag}
                          </span>
                        </div>
                        <div className="absolute bottom-2.5 left-3.5 flex items-center gap-2">
                          <span className={cn("h-2 w-2 rounded-full", car.dot)} />
                          <h3 className="text-[15px] font-semibold tracking-tight text-white">{car.name}</h3>
                        </div>
                      </div>

                      <div className="space-y-3 p-4">
                        <p className="text-[11.5px] text-zinc-400">{car.sub}</p>
                        <div className="grid grid-cols-3 gap-2 text-center tabular-nums">
                          {[
                            { label: "Potência", val: car.power, pct: car.bars.power },
                            { label: "Peso", val: car.weight, pct: car.bars.grip },
                            { label: "Máxima", val: car.vmax, pct: car.bars.speed },
                          ].map((st) => (
                            <div key={st.label} className="rounded-xl border border-white/[0.06] bg-white/[0.025] px-2 py-1.5">
                              <div className="text-[10px] text-zinc-500">{st.label}</div>
                              <div className="mt-0.5 text-xs font-semibold text-zinc-100">{st.val}</div>
                              <div className="mt-1.5 h-1 w-full overflow-hidden rounded-full bg-white/[0.08]">
                                <motion.div
                                  initial={{ width: 0 }}
                                  animate={{ width: `${st.pct}%` }}
                                  transition={{ duration: 0.65, delay: 0.1 + idx * 0.05, ease: [0.22, 1, 0.36, 1] }}
                                  className="h-full rounded-full bg-gradient-to-r from-[#3b82f6] to-[#e8c474]"
                                />
                              </div>
                            </div>
                          ))}
                        </div>
                        <motion.div whileTap={{ scale: 0.98 }}>
                          <Button
                            variant="secondary"
                            size="sm"
                            disabled={!hasBin}
                            onClick={() => void handleLaunch(car.id)}
                            className="h-9 w-full rounded-xl"
                          >
                            <Play className="h-3.5 w-3.5 fill-current" />
                            {hasBin ? "Correr com este carro" : "Instale o jogo primeiro"}
                          </Button>
                        </motion.div>
                      </div>
                    </motion.div>
                  ))}
                </div>
              </motion.div>
            )}

            {tab === "mods" && (
              <motion.div
                key="mods"
                initial={{ opacity: 0, y: 10 }}
                animate={{ opacity: 1, y: 0 }}
                exit={{ opacity: 0, y: -6 }}
                transition={SPRING_SOFT}
                className="space-y-4"
              >
                <div>
                  <h2 className="text-2xl font-semibold tracking-[-0.025em] text-white">Mods Locais</h2>
                  <p className="mt-0.5 text-[13px] text-zinc-400">
                    Carros e pistas colocados na sua pasta pessoal carregam automaticamente com prioridade.
                  </p>
                </div>

                <div className="glass-surface space-y-5 rounded-2xl p-5">
                  <div>
                    <div className="mb-2.5 text-[11px] font-semibold uppercase tracking-wider text-zinc-500">
                      Carros locais ({mods.cars.length})
                    </div>
                    <div className="flex flex-wrap gap-2">
                      {mods.cars.length === 0 ? (
                        <span className="text-xs text-zinc-500">Nenhum carro extra — usando os veículos 3D inclusos no pacote.</span>
                      ) : (
                        mods.cars.map((c) => (
                          <Badge key={c} variant="green" className="px-3 py-1">
                            {c}
                          </Badge>
                        ))
                      )}
                    </div>
                  </div>
                  <Separator className="bg-white/[0.06]" />
                  <div>
                    <div className="mb-2.5 text-[11px] font-semibold uppercase tracking-wider text-zinc-500">
                      Pistas locais ({mods.tracks.length})
                    </div>
                    <div className="flex flex-wrap gap-2">
                      {mods.tracks.length === 0 ? (
                        <span className="text-xs text-zinc-500">Nenhuma pista extra — usando Rodovia Dark Fantasy, RISE Short e Motordrome.</span>
                      ) : (
                        mods.tracks.map((t) => (
                          <Badge key={t} variant="blue" className="px-3 py-1">
                            {t}
                          </Badge>
                        ))
                      )}
                    </div>
                  </div>
                  <Separator className="bg-white/[0.06]" />
                  <div className="flex items-center justify-between gap-4">
                    <code className="truncate rounded-lg bg-black/40 px-2.5 py-1.5 text-[11.5px] text-zinc-400">
                      {sys?.modsDir}
                    </code>
                    <Button size="sm" onClick={() => void invoke("open_mods_folder")} className="shrink-0 rounded-xl">
                      <FolderOpen className="h-3.5 w-3.5" />
                      Abrir pasta
                    </Button>
                  </div>
                </div>
              </motion.div>
            )}

            {tab === "settings" && (
              <motion.div
                key="settings"
                initial={{ opacity: 0, y: 10 }}
                animate={{ opacity: 1, y: 0 }}
                exit={{ opacity: 0, y: -6 }}
                transition={SPRING_SOFT}
                className="space-y-4"
              >
                <div>
                  <h2 className="text-2xl font-semibold tracking-[-0.025em] text-white">Ajustes</h2>
                  <p className="mt-0.5 text-[13px] text-zinc-400">
                    Controle a qualidade gráfica, a auto-atualização do Launcher e a pasta do jogo.
                  </p>
                </div>

                {/* Graphics Preset Picker (Cinema Ultra!) */}
                <div className="glass-surface space-y-3 rounded-2xl p-5">
                  <div className="flex items-center justify-between">
                    <div className="flex items-center gap-2">
                      <Wand2 className="h-4 w-4 text-[#e8c474]" />
                      <div>
                        <div className="text-sm font-medium text-white">Qualidade gráfica do jogo</div>
                        <div className="text-xs text-zinc-400">
                          {GRAPHICS_PRESETS.find((g) => g.id === (sys?.graphicsQuality ?? 3))?.hint}
                        </div>
                      </div>
                    </div>
                  </div>
                  <div className="grid grid-cols-5 gap-1.5 rounded-xl border border-white/[0.06] bg-black/35 p-1">
                    {GRAPHICS_PRESETS.map((g) => {
                      const active = (sys?.graphicsQuality ?? 3) === g.id;
                      return (
                        <button
                          key={g.id}
                          onClick={() => void handleGraphicsChange(g.id)}
                          className={cn(
                            "relative cursor-pointer rounded-lg py-2 text-xs font-medium transition-colors",
                            active ? "text-white" : "text-zinc-400 hover:text-zinc-200"
                          )}
                        >
                          {active && (
                            <motion.span
                              layoutId="gfx-preset-pill"
                              transition={SPRING_SNAPPY}
                              className={cn(
                                "absolute inset-0 -z-10 rounded-lg border shadow-sm",
                                g.id === 4
                                  ? "border-[#e8c474]/40 bg-gradient-to-b from-[#e8c474]/25 to-[#e8c474]/10"
                                  : "border-white/15 bg-white/[0.11]"
                              )}
                            />
                          )}
                          {g.label}
                        </button>
                      );
                    })}
                  </div>
                </div>

                {/* Behavior & Self-Update Settings */}
                <div className="glass-surface space-y-4 rounded-2xl p-5">
                  <div className="flex items-center justify-between gap-4">
                    <div>
                      <div className="text-sm font-medium text-white">Auto-atualizar o Monzaire Launcher</div>
                      <div className="text-xs text-zinc-400">
                        Quando o Launcher mudar na release, baixa, valida SHA-256, aplica e reinicia sozinho.
                      </div>
                    </div>
                    <Switch checked={autoUpdateLauncher} onCheckedChange={setAutoUpdateLauncher} />
                  </div>
                  <Separator className="bg-white/[0.06]" />
                  <div className="flex items-center justify-between gap-4">
                    <div>
                      <div className="text-sm font-medium text-white">Iniciar direto na Rodovia Dark Fantasy</div>
                      <div className="text-xs text-zinc-400">
                        Abre a BMW M3 Competition (G80) direto na rodovia com tráfego real.
                      </div>
                    </div>
                    <Switch checked={directHighway} onCheckedChange={setDirectHighway} />
                  </div>
                  <Separator className="bg-white/[0.06]" />
                  <div className="space-y-2">
                    <label className="text-xs font-medium text-zinc-300">Pasta de instalação do jogo</label>
                    <div className="flex gap-2">
                      <Input
                        value={installDir}
                        disabled={busy}
                        onChange={(e) => setInstallDir(e.target.value)}
                        className="rounded-xl border-white/[0.09] bg-black/35"
                      />
                      <Button
                        variant="secondary"
                        disabled={busy}
                        className="rounded-xl"
                        onClick={() => {
                          if (sys) {
                            setInstallDir(sys.defaultInstallDir);
                            void refreshSystem(sys.defaultInstallDir);
                          }
                        }}
                      >
                        Padrão
                      </Button>
                    </div>
                  </div>
                  <Separator className="bg-white/[0.06]" />
                  <div className="flex items-center justify-between gap-4">
                    <div>
                      <div className="text-sm font-medium text-white">Atalho nativo do sistema</div>
                      <div className="text-xs text-zinc-400">Recria o ícone do Monzaire sem abrir janela de terminal.</div>
                    </div>
                    <Button
                      variant="secondary"
                      size="sm"
                      className="rounded-xl"
                      onClick={() => {
                        void invoke("recreate_shortcut", { installDir: installDir || null })
                          .then(() => flash("Atalho nativo recriado!"))
                          .catch((e) => flash(String(e)));
                      }}
                    >
                      Recriar atalho
                    </Button>
                  </div>
                </div>
              </motion.div>
            )}
          </AnimatePresence>
        </div>

        {/* Fluid Spring Floating Toast */}
        <AnimatePresence>
          {toast && (
            <motion.div
              initial={{ opacity: 0, y: 18, scale: 0.94 }}
              animate={{ opacity: 1, y: 0, scale: 1 }}
              exit={{ opacity: 0, y: 12, scale: 0.94 }}
              transition={SPRING_SNAPPY}
              className="pointer-events-none absolute bottom-5 right-6 z-50 flex items-center gap-2 rounded-full border border-white/15 bg-[#141720]/95 px-4 py-2 text-xs font-medium text-white shadow-[0_14px_40px_rgba(0,0,0,0.65)] backdrop-blur-2xl"
            >
              <CheckCircle2 className="h-3.5 w-3.5 text-emerald-400" />
              {toast}
            </motion.div>
          )}
        </AnimatePresence>
      </main>
    </div>
  );
}
