import React from "react";
import { cn } from "@/lib/utils";

interface ShimmerButtonProps extends React.ButtonHTMLAttributes<HTMLButtonElement> {
  shimmerColor?: string;
  background?: string;
}

export const ShimmerButton = React.forwardRef<HTMLButtonElement, ShimmerButtonProps>(
  (
    {
      shimmerColor = "rgba(255,255,255,0.45)",
      background = "linear-gradient(180deg, #1E90FF 0%, #0A84FF 100%)",
      className,
      children,
      disabled,
      ...props
    },
    ref
  ) => {
    return (
      <button
        ref={ref}
        disabled={disabled}
        style={
          {
            "--spread": "90deg",
            "--shimmer-color": shimmerColor,
            "--speed": "3s",
            background,
          } as React.CSSProperties
        }
        className={cn(
          "group relative z-0 inline-flex cursor-pointer items-center justify-center gap-2 overflow-hidden whitespace-nowrap rounded-xl border border-white/20 px-6 py-2.5 text-sm font-semibold text-white shadow-[0_1px_0_rgba(255,255,255,0.3)_inset,0_10px_28px_rgba(10,132,255,0.38)] transition-all duration-200 hover:brightness-110 active:scale-[0.98] disabled:pointer-events-none disabled:opacity-45",
          className
        )}
        {...props}
      >
        <span className="pointer-events-none absolute inset-0 -z-10 overflow-hidden rounded-[inherit]">
          <span className="absolute -inset-full w-[200%] animate-[shimmer-slide_2.8s_ease-in-out_infinite] bg-[linear-gradient(110deg,transparent_38%,rgba(255,255,255,0.28)_50%,transparent_62%)]" />
        </span>
        {children}
      </button>
    );
  }
);
ShimmerButton.displayName = "ShimmerButton";
