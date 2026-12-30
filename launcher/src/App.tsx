import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { AnimatePresence } from "motion/react";
import {
  CarFront,
  CheckCircle2,
  Download,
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
  Zap,
} from "lucide-react";
import { Button } from "@/components/ui/button";
import { Card } from "@/components/ui/card";
import { Badge } from "@/components/ui/badge";
import { Progress } from "@/components/ui/progress";
import { Switch } from "@/components/ui/switch";
import { Input } from "@/components/ui/input";
import { Separator } from "@/components/ui/separator";
import { BorderBeam } from "@/components/magicui/border-beam";
import { ShimmerButton } from "@/components/magicui/shimmer-button";
import { NumberTicker } from "@/components/magicui/number-ticker";
import { AnimatedShinyText } from "@/components/magicui/animated-shiny-text";
import { DotPattern } from "@/components/magicui/dot-pattern";
import { BlurFade } from "@/components/magicui/blur-fade";
import { cn } from "@/lib/utils";

type Tab = "home" | "garage" | "mods" | "settings";

interface SystemInfo {
  platformTag: string;
  platformLabel: string;
  defaultInstallDir: string;
  modsDir: string;
  installedVersion: string | null;
  hasBinary: boolean;
}

interface ReleaseInfo {
  tagName: string;
  body: string;
  assetName: string | null;
  assetSizeBytes: number;
}

interface ProgressPayload {
  phase: string;
  percent: number;
  downloadedMb: number;
  totalMb: number;
  speedMbs: number;
  done: boolean;
  error: string | null;
}

interface LocalMods {
  cars: string[];
  tracks: string[];
}

const CARS = [
  {
    id: "m3-g80",
    name: "BMW M3 Competition",
    sub: "G80 · S58 3.0L Biturbo",
    accent: "from-emerald-500/25 via-emerald-500/5 to-transparent",
    dot: "bg-emerald-400",
    power: "510 cv",
    weight: "1805 kg",
    vmax: "300 km/h",
    tag: "Estralos S58",
  },
  {
    id: "lc26",
    name: "F1 2026 (LC26)",
    sub: "Monoposto Híbrido · CC BY 4.0",
    accent: "from-sky-500/25 via-sky-500/5 to-transparent",
    dot: "bg-[#0A84FF]",
    power: "750 kW",
    weight: "768 kg",
    vmax: "345 km/h",
    tag: "Aero Ativa",
  },
  {
    id: "lmh-499",
    name: "Hypercar 499",
    sub: "Le Mans Prototype · AWD Híbrido",
    accent: "from-red-500/25 via-red-500/5 to-transparent",
    dot: "bg-red-400",
    power: "500 kW",
    weight: "1110 kg",
    vmax: "340 km/h",
    tag: "Endurance",
  },
  {
    id: "sr3-xxr",
    name: "SR3 XXR",
    sub: "Protótipo Aberto · 10.500 RPM",
    accent: "from-orange-500/25 via-orange-500/5 to-transparent",
    dot: "bg-orange-400",
    power: "232 cv",
    weight: "742 kg",
    vmax: "245 km/h",
    tag: "Pista Pura",
  },
];

const NAV: { id: Tab; label: string; icon: React.ComponentType<{ className?: string }> }[] = [
  { id: "home", label: "Início", icon: Home },
  { id: "garage", label: "Garagem 3D", icon: CarFront },
  { id: "mods", label: "Mods", icon: Layers },
  { id: "settings", label: "Ajustes", icon: Settings },
];

export default function App() {
  const [tab, setTab] = useState<Tab>("home");
  const [sys, setSys] = useState<SystemInfo | null>(null);
  const [installDir, setInstallDir] = useState("");
  const [release, setRelease] = useState<ReleaseInfo | null>(null);
  const [checking, setChecking] = useState(true);
  const [checkError, setCheckError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [directHighway, setDirectHighway] = useState(false);
  const [mods, setMods] = useState<LocalMods>({ cars: [], tracks: [] });
  const [toast, setToast] = useState<string | null>(null);
  const [prog, setProg] = useState<ProgressPayload>({
    phase: "Pronto para instalar ou jogar.",
    percent: 0,
    downloadedMb: 0,
    totalMb: 0,
    speedMbs: 0,
    done: false,
    error: null,
  });

  const flash = (msg: string) => {
    setToast(msg);
    setTimeout(() => setToast((cur) => (cur === msg ? null : cur)), 3200);
  };

  const refreshSystem = async (dir?: string) => {
    const info = await invoke<SystemInfo>("get_system_info", { installDir: dir ?? (installDir || null) });
    setSys(info);
    if (!dir && !installDir) setInstallDir(info.defaultInstallDir);
    const local = await invoke<LocalMods>("list_local_mods");
    setMods(local);
  };

  const checkUpdates = async () => {
    setChecking(true);
    setCheckError(null);
    try {
      const rel = await invoke<ReleaseInfo>("check_latest_release");
      setRelease(rel);
      setProg((p) => (p.percent === 0 ? { ...p, phase: `Versão ${rel.tagName} disponível no GitHub.` } : p));
    } catch (e) {
      setCheckError(String(e));
    } finally {
      setChecking(false);
    }
  };

  useEffect(() => {
    void refreshSystem();
    void checkUpdates();
    const unlisten = listen<ProgressPayload>("install-progress", (ev) => {
      setProg(ev.payload);
      if (ev.payload.done) {
        setBusy(false);
        void refreshSystem();
        flash("Instalação concluída com verificação SHA-256!");
      }
      if (ev.payload.error) {
        setBusy(false);
      }
    });
    return () => {
      void unlisten.then((fn) => fn());
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const handleInstall = async () => {
    if (!release || busy) return;
    setBusy(true);
    setProg({
      phase: "Preparando download...",
      percent: 1,
      downloadedMb: 0,
      totalMb: release.assetSizeBytes / 1_048_576,
      speedMbs: 0,
      done: false,
      error: null,
    });
    try {
      await invoke("install_or_update", { installDir: installDir || null });
    } catch (e) {
      setBusy(false);
      setProg((p) => ({ ...p, error: String(e), phase: "Falha na instalação." }));
    }
  };

  const handleLaunch = async (car?: string) => {
    try {
      await invoke("launch_game", {
        installDir: installDir || null,
        car: car ?? (directHighway ? "m3-g80" : null),
        costura: !car && directHighway,
      });
      flash(car ? `Abrindo Monzaire com ${car.toUpperCase()}...` : "Abrindo Monzaire...");
    } catch (e) {
      flash(String(e));
    }
  };

  const hasBin = Boolean(sys?.hasBinary);
  const needsUpdate = Boolean(release && sys?.installedVersion && sys.installedVersion !== release.tagName);
  const upToDate = Boolean(hasBin && release && sys?.installedVersion === release.tagName);

  return (
    <div className="relative flex h-screen w-screen overflow-hidden bg-[#09090b] text-zinc-100">
      {/* Subtle Apple ambient glow */}
      <div className="pointer-events-none absolute -top-32 left-1/4 h-[380px] w-[520px] rounded-full bg-[#0A84FF]/[0.12] blur-[120px]" />
      <div className="pointer-events-none absolute -bottom-40 right-10 h-[320px] w-[420px] rounded-full bg-[#CCFF00]/[0.06] blur-[120px]" />

      {/* macOS Sidebar */}
      <aside className="relative z-10 flex w-[244px] shrink-0 flex-col border-r border-white/[0.08] bg-[#121216]/85 backdrop-blur-2xl">
        {/* Draggable traffic light header zone */}
        <div data-tauri-drag-region className="flex h-14 items-center px-5 pt-4">
          <div data-tauri-drag-region className="flex items-center gap-2.5 pl-[64px]">
            <div className="flex h-6 w-6 items-center justify-center rounded-lg bg-gradient-to-br from-[#0A84FF] to-[#0055D4] shadow-[0_2px_10px_rgba(10,132,255,0.45)]">
              <Zap className="h-3.5 w-3.5 fill-white text-white" />
            </div>
            <span className="text-[15px] font-semibold tracking-tight text-white">Monzaire</span>
          </div>
        </div>

        <nav className="mt-4 flex flex-1 flex-col gap-1 px-3">
          {NAV.map(({ id, label, icon: Icon }) => {
            const active = tab === id;
            return (
              <button
                key={id}
                onClick={() => setTab(id)}
                className={cn(
                  "flex h-9 w-full cursor-pointer items-center gap-2.5 rounded-xl px-3 text-[13.5px] font-medium transition-all duration-150",
                  active
                    ? "bg-white/[0.1] text-white shadow-[0_1px_0_rgba(255,255,255,0.1)_inset]"
                    : "text-zinc-400 hover:bg-white/[0.05] hover:text-zinc-100"
                )}
              >
                <Icon className={cn("h-4 w-4", active ? "text-[#0A84FF]" : "text-zinc-500")} />
                {label}
              </button>
            );
          })}
        </nav>

        <div className="p-3">
          <Card className="rounded-xl p-3">
            <div className="flex items-center justify-between text-[11px] text-zinc-400">
              <span>Status</span>
              {upToDate ? (
                <Badge variant="green">Pronto</Badge>
              ) : needsUpdate ? (
                <Badge variant="blue">Atualizar</Badge>
              ) : (
                <Badge variant="amber">Instalar</Badge>
              )}
            </div>
            <Separator className="my-2.5" />
            <div className="space-y-1 text-xs">
              <div className="flex justify-between">
                <span className="text-zinc-500">Instalado</span>
                <span className="font-medium text-zinc-200">{sys?.installedVersion ?? "—"}</span>
              </div>
              <div className="flex justify-between">
                <span className="text-zinc-500">Disponível</span>
                <span className="font-medium text-[#CCFF00]">{release?.tagName ?? "..."}</span>
              </div>
              <div className="flex justify-between">
                <span className="text-zinc-500">Sistema</span>
                <span className="text-zinc-300">{sys?.platformLabel ?? "..."}</span>
              </div>
            </div>
          </Card>

          <Button
            variant="ghost"
            size="sm"
            className="mt-2 w-full justify-start gap-2 text-zinc-400"
            onClick={() => void invoke("open_mods_folder")}
          >
            <FolderOpen className="h-3.5 w-3.5" />
            Abrir pasta de mods
          </Button>
        </div>
      </aside>

      {/* Main Content Stage */}
      <main className="relative z-10 flex flex-1 flex-col overflow-hidden">
        <DotPattern className="opacity-50 [mask-image:radial-gradient(ellipse_at_top,white,transparent_75%)]" />

        {/* Subtle draggable top strip */}
        <div data-tauri-drag-region className="flex h-12 shrink-0 items-center justify-end px-6">
          <Button
            variant="ghost"
            size="sm"
            disabled={checking || busy}
            onClick={() => void checkUpdates()}
            className="gap-1.5 text-xs text-zinc-400"
          >
            <RefreshCw className={cn("h-3.5 w-3.5", checking && "animate-spin")} />
            Verificar
          </Button>
        </div>

        <div className="relative flex-1 overflow-y-auto px-8 pb-8">
          <AnimatePresence mode="wait">
            {tab === "home" && (
              <BlurFade key="home" className="space-y-5">
                {/* Apple Hero Download Card with Magic UI BorderBeam */}
                <Card className="overflow-hidden border-white/[0.1] bg-gradient-to-br from-[#161922]/95 via-[#11131a]/90 to-[#0e1015]/95 p-7">
                  <BorderBeam size={240} duration={11} colorFrom="#0A84FF" colorTo="#CCFF00" />
                  <div className="relative z-10">
                    <div className="inline-flex items-center gap-2 rounded-full border border-white/[0.1] bg-white/[0.05] px-3 py-1 text-xs">
                      <Sparkles className="h-3 w-3 text-[#CCFF00]" />
                      <AnimatedShinyText className="font-medium">
                        {release ? `Monzaire ${release.tagName}` : "Simulador de Corrida"}
                      </AnimatedShinyText>
                    </div>

                    <h1 className="mt-4 text-4xl font-semibold tracking-[-0.03em] text-white">
                      Baixe, acelere e sinta cada curva.
                    </h1>
                    <p className="mt-2 max-w-xl text-[14.5px] leading-relaxed text-zinc-400">
                      Física de 500 Hz do LibreCorsa, 4 carros 3D prontos (incluindo BMW M3 G80 com estralos reais S58 e F1 2026 CC BY 4.0), Rodovia de 7 faixas e Node.js embutido — zero configuração e zero CMD.
                    </p>

                    <div className="mt-4 flex flex-wrap gap-2">
                      <Badge variant="default">
                        <CarFront className="h-3 w-3 text-[#0A84FF]" />4 Carros 3D .glb
                      </Badge>
                      <Badge variant="default">
                        <Gauge className="h-3 w-3 text-[#CCFF00]" />500 Hz Física Real
                      </Badge>
                      <Badge variant="default">
                        <Volume2 className="h-3 w-3 text-emerald-400" />Som S58 + Estralos
                      </Badge>
                      <Badge variant="default">
                        <ShieldCheck className="h-3 w-3 text-sky-400" />Verificado SHA-256
                      </Badge>
                    </div>

                    <div className="mt-6 flex items-center gap-3">
                      {hasBin && !busy ? (
                        <ShimmerButton onClick={() => void handleLaunch()} className="h-11 px-7">
                          <Play className="h-4 w-4 fill-white" />
                          Jogar Agora
                        </ShimmerButton>
                      ) : (
                        <ShimmerButton
                          onClick={() => void handleInstall()}
                          disabled={!release || busy}
                          className="h-11 px-7"
                        >
                          <Download className="h-4 w-4" />
                          {busy ? "Instalando..." : release ? `Baixar ${release.tagName}` : "Carregando..."}
                        </ShimmerButton>
                      )}

                      {hasBin && release && (
                        <Button
                          variant="secondary"
                          size="lg"
                          disabled={busy}
                          onClick={() => void handleInstall()}
                        >
                          <HardDriveDownload className="h-4 w-4" />
                          {needsUpdate ? `Atualizar para ${release.tagName}` : "Reinstalar"}
                        </Button>
                      )}

                      {release && (
                        <span className="ml-2 text-xs text-zinc-500">
                          {(release.assetSizeBytes / 1_048_576).toFixed(1)} MB · Pacote completo
                        </span>
                      )}
                    </div>
                  </div>
                </Card>

                {/* Download Telemetry Panel */}
                <Card className="p-5">
                  <div className="flex items-center justify-between">
                    <div className="flex items-center gap-2 text-xs font-medium text-zinc-400">
                      {prog.done ? (
                        <CheckCircle2 className="h-4 w-4 text-[#30D158]" />
                      ) : (
                        <Download className={cn("h-4 w-4", busy ? "text-[#0A84FF] animate-pulse" : "text-zinc-500")} />
                      )}
                      <span>{prog.phase}</span>
                    </div>
                    <div className="flex items-center gap-4 text-xs text-zinc-400">
                      {busy && prog.speedMbs > 0 && (
                        <span>
                          <NumberTicker value={prog.speedMbs} decimals={1} suffix=" MB/s" className="font-medium text-zinc-200" />
                        </span>
                      )}
                      {prog.totalMb > 0 && (busy || prog.done) && (
                        <span>
                          <NumberTicker value={prog.downloadedMb} decimals={1} /> / {prog.totalMb.toFixed(1)} MB
                        </span>
                      )}
                      <span className="font-semibold text-white">
                        <NumberTicker value={prog.percent} decimals={0} suffix="%" />
                      </span>
                    </div>
                  </div>
                  <Progress value={prog.percent} done={prog.done} className="mt-3" />
                  {(prog.error || checkError) && (
                    <p className="mt-2.5 text-xs text-red-400">{prog.error ?? checkError}</p>
                  )}
                </Card>

                {/* Release Notes */}
                {release?.body && (
                  <Card className="p-5">
                    <div className="mb-2 text-[11px] font-semibold uppercase tracking-wider text-zinc-500">
                      Novidades da versão {release.tagName}
                    </div>
                    <div className="max-h-36 overflow-y-auto whitespace-pre-wrap text-[12.5px] leading-relaxed text-zinc-400">
                      {release.body}
                    </div>
                  </Card>
                )}
              </BlurFade>
            )}

            {tab === "garage" && (
              <BlurFade key="garage" className="space-y-5">
                <div>
                  <h2 className="text-2xl font-semibold tracking-tight text-white">Garagem 3D</h2>
                  <p className="mt-1 text-sm text-zinc-400">
                    Todos os 4 veículos vêm prontos com modelo 3D `.glb` e áudio dedicado.
                  </p>
                </div>
                <div className="grid grid-cols-2 gap-4">
                  {CARS.map((car) => (
                    <Card key={car.id} className={cn("overflow-hidden bg-gradient-to-br p-5 transition-all hover:border-white/[0.18]", car.accent)}>
                      <div className="flex items-start justify-between">
                        <div className="flex items-center gap-2.5">
                          <span className={cn("h-2.5 w-2.5 rounded-full", car.dot)} />
                          <div>
                            <h3 className="text-[15.5px] font-semibold text-white">{car.name}</h3>
                            <p className="text-xs text-zinc-400">{car.sub}</p>
                          </div>
                        </div>
                        <Badge variant="default">{car.tag}</Badge>
                      </div>
                      <div className="mt-4 flex gap-2">
                        <Badge variant="default">{car.power}</Badge>
                        <Badge variant="default">{car.weight}</Badge>
                        <Badge variant="volt">{car.vmax}</Badge>
                      </div>
                      <div className="mt-4">
                        <Button
                          variant="secondary"
                          size="sm"
                          disabled={!hasBin}
                          onClick={() => void handleLaunch(car.id)}
                          className="w-full"
                        >
                          <Play className="h-3 w-3 fill-current" />
                          {hasBin ? "Correr com este carro" : "Instale o jogo primeiro"}
                        </Button>
                      </div>
                    </Card>
                  ))}
                </div>
              </BlurFade>
            )}

            {tab === "mods" && (
              <BlurFade key="mods" className="space-y-5">
                <div>
                  <h2 className="text-2xl font-semibold tracking-tight text-white">Mods Locais</h2>
                  <p className="mt-1 text-sm text-zinc-400">
                    Carros e pistas na sua pasta de usuário têm prioridade sobre os pacotes padrão.
                  </p>
                </div>
                <Card className="space-y-4 p-5">
                  <div>
                    <div className="mb-2 text-[11px] font-semibold uppercase tracking-wider text-zinc-500">
                      Carros importados ({mods.cars.length})
                    </div>
                    <div className="flex flex-wrap gap-2">
                      {mods.cars.length === 0 ? (
                        <span className="text-xs text-zinc-500">Nenhum carro extra — usando os 4 carros 3D embutidos.</span>
                      ) : (
                        mods.cars.map((c) => (
                          <Badge key={c} variant="green">
                            {c}
                          </Badge>
                        ))
                      )}
                    </div>
                  </div>
                  <Separator />
                  <div>
                    <div className="mb-2 text-[11px] font-semibold uppercase tracking-wider text-zinc-500">
                      Pistas importadas ({mods.tracks.length})
                    </div>
                    <div className="flex flex-wrap gap-2">
                      {mods.tracks.length === 0 ? (
                        <span className="text-xs text-zinc-500">Nenhuma pista extra — usando Anel Expresso e RISE Motordrome.</span>
                      ) : (
                        mods.tracks.map((t) => (
                          <Badge key={t} variant="blue">
                            {t}
                          </Badge>
                        ))
                      )}
                    </div>
                  </div>
                  <Separator />
                  <div className="flex items-center justify-between">
                    <span className="truncate pr-4 text-xs text-zinc-500">{sys?.modsDir}</span>
                    <Button size="sm" onClick={() => void invoke("open_mods_folder")}>
                      <FolderOpen className="h-3.5 w-3.5" />
                      Abrir pasta
                    </Button>
                  </div>
                </Card>
              </BlurFade>
            )}

            {tab === "settings" && (
              <BlurFade key="settings" className="space-y-5">
                <div>
                  <h2 className="text-2xl font-semibold tracking-tight text-white">Ajustes</h2>
                  <p className="mt-1 text-sm text-zinc-400">Gerencie a instalação e o comportamento de inicialização.</p>
                </div>
                <Card className="space-y-5 p-5">
                  <div className="space-y-2">
                    <label className="text-xs font-medium text-zinc-300">Pasta de instalação do jogo</label>
                    <div className="flex gap-2">
                      <Input
                        value={installDir}
                        disabled={busy}
                        onChange={(e) => setInstallDir(e.target.value)}
                      />
                      <Button
                        variant="secondary"
                        disabled={busy}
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
                  <Separator />
                  <div className="flex items-center justify-between">
                    <div>
                      <div className="text-sm font-medium text-white">Iniciar direto na Rodovia</div>
                      <div className="text-xs text-zinc-500">Abre o modo Costura com a BMW M3 G80 sem passar pelo menu.</div>
                    </div>
                    <Switch checked={directHighway} onCheckedChange={setDirectHighway} />
                  </div>
                  <Separator />
                  <div className="flex items-center justify-between">
                    <div>
                      <div className="text-sm font-medium text-white">Atalho nativo do sistema</div>
                      <div className="text-xs text-zinc-500">Cria o ícone do Monzaire sem abrir terminal ou CMD.</div>
                    </div>
                    <Button
                      variant="secondary"
                      size="sm"
                      onClick={() => {
                        void invoke("recreate_shortcut", { installDir: installDir || null })
                          .then(() => flash("Atalho nativo recriado!"))
                          .catch((e) => flash(String(e)));
                      }}
                    >
                      Recriar atalho
                    </Button>
                  </div>
                </Card>
              </BlurFade>
            )}
          </AnimatePresence>
        </div>

        {/* Subtle Apple Toast */}
        <AnimatePresence>
          {toast && (
            <BlurFade className="pointer-events-none absolute bottom-5 right-6 z-50 rounded-full border border-white/15 bg-zinc-900/95 px-4 py-2 text-xs font-medium text-white shadow-xl backdrop-blur-xl">
              {toast}
            </BlurFade>
          )}
        </AnimatePresence>
      </main>
    </div>
  );
}
