import * as React from "react";
import { cn } from "@/lib/utils";

export function Progress({ value = 0, className, done = false }: { value?: number; className?: string; done?: boolean }) {
  const clamped = Math.max(0, Math.min(100, value));
  return (
    <div className={cn("relative h-2 w-full overflow-hidden rounded-full bg-white/[0.08]", className)}>
      <div
        className={cn(
          "h-full rounded-full transition-all duration-200 ease-out",
          done
            ? "bg-gradient-to-r from-[#30D158] to-[#5EE27E] shadow-[0_0_12px_rgba(48,209,88,0.5)]"
            : "bg-gradient-to-r from-[#0A84FF] via-[#4EA8FF] to-[#0A84FF] shadow-[0_0_12px_rgba(10,132,255,0.5)]"
        )}
        style={{ width: `${clamped}%` }}
      />
    </div>
  );
}
