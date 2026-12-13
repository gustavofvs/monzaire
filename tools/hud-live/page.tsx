import type { Metadata } from "next";
import { HudLive } from "./HudLive";

export const metadata: Metadata = { title: "HUD", robots: { index: false, follow: false } };

/** The F1-Like HUD alone on a clear page, fed live by a host game (Monzaire) through window.__lcHud / __lcMap */
export default function HudLivePage() {
  return <HudLive />;
}
