import { useEffect, useState } from "react";
import { cn } from "@/lib/utils";

export function NumberTicker({
  value,
  decimals = 0,
  suffix = "",
  className,
}: {
  value: number;
  decimals?: number;
  suffix?: string;
  className?: string;
}) {
  const [display, setDisplay] = useState(value);

  useEffect(() => {
    const start = display;
    const delta = value - start;
    if (Math.abs(delta) < 0.01) {
      setDisplay(value);
      return;
    }
    const t0 = performance.now();
    const dur = 180;
    let raf = 0;
    const step = (now: number) => {
      const k = Math.min(1, (now - t0) / dur);
      const eased = 1 - (1 - k) * (1 - k);
      setDisplay(start + delta * eased);
      if (k < 1) raf = requestAnimationFrame(step);
    };
    raf = requestAnimationFrame(step);
    return () => cancelAnimationFrame(raf);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [value]);

  return (
    <span className={cn("tabular-nums tracking-tight", className)}>
      {display.toFixed(decimals)}
      {suffix}
    </span>
  );
}
