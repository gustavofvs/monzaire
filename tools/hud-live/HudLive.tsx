"use client";

/*
 * LibreCorsa's own F1-Like HUD, drawn over a host game: the host's physics is LibreCorsa's sim, so it hands this page
 * the same CarTelemetry the in-race HUD reads (window.__lcHud(telemetry)) and the circuit once (window.__lcMap(source)).
 * Rendered as HudHarness renders a layout, on a transparent page.
 */
import React, { useEffect, useMemo, useState } from "react";
import type { CarTelemetry } from "@/types/f1";
import { F1LikeHud } from "@/components/hud/styles/F1LikeHud";
import { buildHudMap, revRangeOf, setActiveHudParts, type HudMapSource } from "@/components/hud/styles/hud-style-parts";
import { HudRunProvider } from "@/components/hud/styles/third-party-parts";
import { useLapDeltaTracker } from "@/components/hud/useLapDelta";
import { DEFAULT_PLAYER_SETTINGS } from "@/lib/settings/player-settings";
import { StartLights } from "@/components/hud/StartLights";

declare global {
  interface Window {
    __lcHud?: (t: CarTelemetry) => void;
    __lcMap?: (m: HudMapSource) => void;
    __lcScale?: (s: number) => void;
  }
}

export function HudLive() {
  const [t, setT] = useState<CarTelemetry | null>(null);
  const [source, setSource] = useState<HudMapSource | null>(null);
  const [scale, setScale] = useState(1);
  useEffect(() => {
    for (const el of [document.documentElement, document.body]) {
      el.style.background = "transparent";
      el.style.backgroundColor = "transparent";
    }
    window.__lcHud = (next) => setT(next);
    window.__lcMap = (m) => setSource(m);
    window.__lcScale = (s) => setScale(s);
    return () => {
      window.__lcHud = undefined;
      window.__lcMap = undefined;
      window.__lcScale = undefined;
    };
  }, []);
  if (!t || !source) return null;
  return <Live t={t} source={source} scale={scale} />;
}

function Live({ t, source, scale }: { t: CarTelemetry; source: HudMapSource; scale: number }) {
  const map = useMemo(() => buildHudMap(source), [source]);
  const { deltaS } = useLapDeltaTracker(t, source.totalLengthM);
  setActiveHudParts({}, false);
  const lights = t.race?.phase === "lights";
  return (
    <>
    {/* Over a game's own picture a backdrop blur makes WebKit read the game's frames back every time the HUD redraws */}
    <style>{"*,*::before,*::after{backdrop-filter:none!important;-webkit-backdrop-filter:none!important}"}</style>
    <div dir="ltr" className="lc-safe-frame pointer-events-none fixed inset-0 z-20 mx-auto max-w-[calc(100vh*2.4)] select-none p-3 sm:p-4">
      <HudRunProvider t={t}>
        <F1LikeHud
          t={t}
          deltaS={deltaS}
          map={map}
          compound="soft"
          revRange={revRangeOf(t)}
          scale={scale}
          trackCode=""
          lapInvalid={Boolean(t.lapInvalid)}
          towerGaps="interval"
          mapMode="full"
          weather={null}
          showDeltaBar
          showRadar
          showTrace={false}
          cameraMode="chase"
          carId={(t.f12026?.carId ?? "lc26") as never}
          hudSettings={DEFAULT_PLAYER_SETTINGS.hud}
          touch={false}
          limiterKey="L"
        />
      </HudRunProvider>
      {lights && t.race ? <StartLights race={t.race} speedKmh={t.speedKmh} reactionMs={t.startReactionMs} /> : null}
    </div>
    </>
  );
}
